//! A guest request reaches a registered host function and the result returns to the guest.
//! The guest is simulated by writing the shared regions the way a guest would.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use wasm_sandbox::Error;
use wasm_sandbox::communication::memory::SharedMemoryRegion;
use wasm_sandbox::communication::rpc::JsonRpcChannel;
use wasm_sandbox::communication::{
    CommunicationChannel, MemoryChannel, MemoryChannelConfig, MemoryRpcChannel, RpcChannel,
};

const READY: u8 = 1;
const WRITING_READY: u8 = 3;

struct Rig {
    channel: Arc<MemoryChannel>,
    data: Arc<SharedMemoryRegion>,
    control: Arc<SharedMemoryRegion>,
}

fn rig() -> Rig {
    let config = MemoryChannelConfig::default();
    let data = Arc::new(SharedMemoryRegion::new("d", config.data_size));
    let control = Arc::new(SharedMemoryRegion::new("c", config.control_size));
    control.write(0, &[WRITING_READY]).unwrap();
    let channel = Arc::new(MemoryChannel::new(&config, data.clone(), control.clone()));
    Rig {
        channel,
        data,
        control,
    }
}

impl Rig {
    fn guest_sends(&self, message: &[u8]) {
        self.data.write(0, message).unwrap();
        self.control
            .write(1, &(message.len() as u32).to_le_bytes())
            .unwrap();
        self.control.write(0, &[READY]).unwrap();
    }

    fn guest_reads(&self) -> Vec<u8> {
        let mut flag = [0u8; 1];
        self.control.read(0, &mut flag).unwrap();
        assert_eq!(flag[0], READY, "no reply waiting for the guest");
        let mut len = [0u8; 4];
        self.control.read(1, &mut len).unwrap();
        let mut message = vec![0u8; u32::from_le_bytes(len) as usize];
        self.data.read(0, &mut message).unwrap();
        self.control.write(0, &[WRITING_READY]).unwrap();
        message
    }
}

/// `[name length][name][params]`, the framing the host uses for guest calls.
fn frame(name: &str, params: &[u8]) -> Vec<u8> {
    let mut m = vec![name.len() as u8];
    m.extend_from_slice(name.as_bytes());
    m.extend_from_slice(params);
    m
}

// --------------------------------------------------------------- MemoryRpcChannel

#[test]
fn memory_dispatch_runs_the_function_and_replies_with_status_zero() {
    let r = rig();
    let mut rpc = MemoryRpcChannel::new(r.channel.clone());
    rpc.register_host_function_msgpack(
        "rev",
        Box::new(|b: &[u8]| Ok(b.iter().rev().copied().collect())),
    )
    .unwrap();

    r.guest_sends(&frame("rev", &[1, 2, 3]));
    rpc.serve_guest_request().unwrap();
    assert_eq!(r.guest_reads(), [0, 3, 2, 1]);
}

#[test]
fn memory_dispatch_reaches_a_json_function() {
    let r = rig();
    let mut rpc = MemoryRpcChannel::new(r.channel.clone());
    rpc.register_host_function_json("up", Box::new(|s: &str| Ok(s.to_uppercase())))
        .unwrap();

    r.guest_sends(&frame("up", b"\"a\""));
    rpc.serve_guest_request().unwrap();
    assert_eq!(r.guest_reads(), b"\0\"A\"");
}

#[test]
fn memory_dispatch_keeps_working_past_the_queue_capacity() {
    let r = rig();
    let mut rpc = MemoryRpcChannel::new(r.channel.clone());
    let calls = Arc::new(AtomicUsize::new(0));
    let seen = calls.clone();
    rpc.register_host_function_msgpack(
        "n",
        Box::new(move |_| Ok(vec![seen.fetch_add(1, Ordering::SeqCst) as u8])),
    )
    .unwrap();

    for i in 0..100u8 {
        r.guest_sends(&frame("n", &[]));
        rpc.serve_guest_request().unwrap();
        assert_eq!(r.guest_reads(), [0, i]);
    }
}

#[test]
fn memory_dispatch_of_an_unknown_name_tells_both_sides() {
    let r = rig();
    let rpc = MemoryRpcChannel::new(r.channel.clone());
    r.guest_sends(&frame("nope", &[]));
    let err = rpc.serve_guest_request().unwrap_err();
    assert!(err.to_string().contains("nope"), "{err}");
    assert_eq!(r.guest_reads(), b"\x01unknown host function");
}

#[test]
fn memory_dispatch_does_not_leak_a_host_error_to_the_guest() {
    let r = rig();
    let mut rpc = MemoryRpcChannel::new(r.channel.clone());
    rpc.register_host_function_msgpack(
        "boom",
        Box::new(|_| {
            Err(Error::Communication {
                channel: "c".to_string(),
                reason: "secret path".to_string(),
                instance_id: None,
            })
        }),
    )
    .unwrap();

    r.guest_sends(&frame("boom", &[]));
    let err = rpc.serve_guest_request().unwrap_err();
    assert!(err.to_string().contains("secret path"), "{err}");
    assert_eq!(r.guest_reads(), b"\x01host function failed");
}

#[test]
fn memory_dispatch_rejects_a_malformed_frame() {
    // Empty, a name length past the end of the message, and a name that is not UTF-8.
    for bad in [&[][..], &[5, b'a'][..], &[1, 0xff][..]] {
        let r = rig();
        let rpc = MemoryRpcChannel::new(r.channel.clone());
        r.guest_sends(bad);
        assert!(rpc.serve_guest_request().is_err(), "{bad:?}");
        assert_eq!(r.guest_reads(), b"\x01malformed request", "{bad:?}");
    }
}

#[test]
fn memory_dispatch_answers_when_the_result_is_too_large() {
    let r = rig();
    let mut rpc = MemoryRpcChannel::new(r.channel.clone());
    let too_large = MemoryChannelConfig::default().data_size;
    rpc.register_host_function_msgpack("big", Box::new(move |_| Ok(vec![0; too_large])))
        .unwrap();

    r.guest_sends(&frame("big", &[]));
    assert!(rpc.serve_guest_request().is_err());
    assert_eq!(r.guest_reads(), b"\x01host function failed");
}

// --------------------------------------------------------------- JsonRpcChannel

fn json_rpc(r: &Rig) -> JsonRpcChannel {
    let channel: Arc<dyn CommunicationChannel> = r.channel.clone();
    JsonRpcChannel::new(channel)
}

fn reply(r: &Rig) -> serde_json::Value {
    serde_json::from_slice(&r.guest_reads()).unwrap()
}

#[test]
fn json_dispatch_returns_the_result_under_the_request_id() {
    let r = rig();
    let mut rpc = json_rpc(&r);
    rpc.register_host_function_json("up", Box::new(|s: &str| Ok(s.to_uppercase())))
        .unwrap();

    r.guest_sends(br#"{"id":7,"method":"up","params":"abc"}"#);
    rpc.serve_guest_request().unwrap();
    assert_eq!(
        reply(&r),
        serde_json::json!({"id": 7, "result": "ABC", "error": null})
    );
}

#[test]
fn json_dispatch_reports_unknown_and_failing_functions_without_detail() {
    let r = rig();
    let mut rpc = json_rpc(&r);
    rpc.register_host_function_json(
        "boom",
        Box::new(|_| {
            Err(Error::Communication {
                channel: "c".to_string(),
                reason: "secret path".to_string(),
                instance_id: None,
            })
        }),
    )
    .unwrap();

    for (method, told) in [
        ("nope", "unknown host function"),
        ("boom", "host function failed"),
    ] {
        r.guest_sends(format!(r#"{{"id":1,"method":"{method}","params":""}}"#).as_bytes());
        assert!(rpc.serve_guest_request().is_err(), "{method}");
        assert_eq!(
            reply(&r),
            serde_json::json!({"id": 1, "result": null, "error": told})
        );
    }
}

#[test]
fn json_dispatch_of_an_unparsable_request_replies_with_no_id() {
    let r = rig();
    let rpc = json_rpc(&r);
    r.guest_sends(b"not json");
    assert!(rpc.serve_guest_request().is_err());
    assert_eq!(
        reply(&r),
        serde_json::json!({"id": null, "result": null, "error": "malformed request"})
    );
}
