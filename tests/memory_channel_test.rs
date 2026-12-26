//! Tests for `communication::memory_channel`: config, control flags, the send/receive protocol
//! over the two shared regions, close, and the RPC wrapper's message framing.
//!
//! The protocol is driven through the real regions. A fresh control region holds flag 0, which is
//! not a valid flag, so the host side must write `WritingReady` (3) before the first send; the
//! tests do that explicitly and inspect the regions to see what each call really wrote.

use std::sync::Arc;

use wasm_sandbox::Error;
use wasm_sandbox::communication::memory::SharedMemoryRegion;
use wasm_sandbox::communication::memory_channel::ControlFlag;
use wasm_sandbox::communication::{
    CommunicationChannel, MemoryChannel, MemoryChannelConfig, MemoryRpcChannel, RpcChannel,
};

const READY: u8 = 1;
const READING: u8 = 2;
const WRITING_READY: u8 = 3;
const WRITING: u8 = 4;
const CLOSED: u8 = 5;

struct Rig {
    channel: Arc<MemoryChannel>,
    data: Arc<SharedMemoryRegion>,
    control: Arc<SharedMemoryRegion>,
}

fn rig_with(data_size: usize, control_size: usize, capacity: usize, flag: Option<u8>) -> Rig {
    let config = MemoryChannelConfig {
        name: "t".to_string(),
        data_size,
        control_size,
        queue_capacity: capacity,
    };
    let data = Arc::new(SharedMemoryRegion::new("d", data_size));
    let control = Arc::new(SharedMemoryRegion::new("c", control_size));
    if let Some(f) = flag {
        control.write(0, &[f]).unwrap();
    }
    let channel = Arc::new(MemoryChannel::new(&config, data.clone(), control.clone()));
    Rig {
        channel,
        data,
        control,
    }
}

/// A channel whose control flag is `WritingReady`, so the first send can proceed.
fn rig() -> Rig {
    rig_with(1024, 64, 8, Some(WRITING_READY))
}

fn flag(r: &Rig) -> u8 {
    let mut b = [0u8; 1];
    r.control.read(0, &mut b).unwrap();
    b[0]
}

fn set_flag(r: &Rig, f: u8) {
    r.control.write(0, &[f]).unwrap();
}

fn is_comm<T: std::fmt::Debug>(r: Result<T, Error>, needle: &str) -> bool {
    matches!(r, Err(Error::Communication { ref reason, .. }) if reason.contains(needle))
}

// ------------------------------------------------------------- config and flags

#[test]
fn config_default_values_are_the_documented_ones() {
    let c = MemoryChannelConfig::default();
    assert_eq!(c.name, "default");
    assert_eq!(c.data_size, 64 * 1024);
    assert_eq!(c.control_size, 1024);
    assert_eq!(c.queue_capacity, 32);
}

#[test]
fn control_flag_values_are_the_wire_values() {
    assert_eq!(ControlFlag::Ready as u8, READY);
    assert_eq!(ControlFlag::Reading as u8, READING);
    assert_eq!(ControlFlag::WritingReady as u8, WRITING_READY);
    assert_eq!(ControlFlag::Writing as u8, WRITING);
    assert_eq!(ControlFlag::Closed as u8, CLOSED);
    assert!(ControlFlag::Ready == ControlFlag::Ready);
    assert!(ControlFlag::Ready != ControlFlag::Closed);
}

#[test]
fn channel_reports_the_configured_name() {
    assert_eq!(rig().channel.name(), "t");
}

// ------------------------------------------------------------------- send_to_guest

#[test]
fn send_writes_length_data_and_leaves_the_flag_ready() {
    let r = rig();
    r.channel.send_to_guest(b"hello").unwrap();

    assert_eq!(flag(&r), READY);
    let mut len = [0u8; 4];
    r.control.read(1, &mut len).unwrap();
    assert_eq!(u32::from_le_bytes(len), 5);
    let mut data = [0u8; 5];
    r.data.read(0, &mut data).unwrap();
    assert_eq!(&data, b"hello");
}

#[test]
fn send_encodes_the_length_little_endian_across_all_four_bytes() {
    let r = rig();
    let msg = vec![7u8; 300];
    r.channel.send_to_guest(&msg).unwrap();
    let mut len = [0u8; 4];
    r.control.read(1, &mut len).unwrap();
    assert_eq!(len, [44, 1, 0, 0]);
}

#[test]
fn send_makes_has_messages_true() {
    let r = rig();
    assert!(!r.channel.has_messages());
    r.channel.send_to_guest(b"x").unwrap();
    assert!(r.channel.has_messages());
}

#[test]
fn second_message_is_placed_after_the_first_in_the_data_region() {
    let r = rig();
    r.channel.send_to_guest(b"hello").unwrap();
    set_flag(&r, WRITING_READY);
    r.channel.send_to_guest(b"world!").unwrap();
    let mut data = [0u8; 11];
    r.data.read(0, &mut data).unwrap();
    assert_eq!(&data, b"helloworld!");
}

#[test]
fn send_to_a_full_queue_is_rejected_before_touching_the_regions() {
    let r = rig_with(1024, 64, 1, Some(WRITING_READY));
    r.channel.send_to_guest(b"a").unwrap();
    set_flag(&r, WRITING_READY);
    assert!(is_comm(r.channel.send_to_guest(b"b"), "Channel is full"));
    assert_eq!(flag(&r), WRITING_READY);
}

#[test]
fn send_with_a_capacity_of_two_accepts_two_messages() {
    let r = rig_with(1024, 64, 2, Some(WRITING_READY));
    r.channel.send_to_guest(b"a").unwrap();
    set_flag(&r, WRITING_READY);
    assert!(r.channel.send_to_guest(b"b").is_ok());
    set_flag(&r, WRITING_READY);
    assert!(is_comm(r.channel.send_to_guest(b"c"), "Channel is full"));
}

#[test]
fn send_waits_then_times_out_when_the_flag_never_becomes_writing_ready() {
    let r = rig();
    set_flag(&r, READY);
    let start = std::time::Instant::now();
    assert!(is_comm(
        r.channel.send_to_guest(b"x"),
        "Timeout waiting for channel to be ready"
    ));
    // 100 retries of 10 ms.
    assert!(start.elapsed() >= std::time::Duration::from_millis(900));
}

#[test]
fn send_gives_up_within_seconds_when_the_flag_never_becomes_writing_ready() {
    // Bounded by a deadline so a wait loop that never ends fails by assertion, not by hanging.
    // The `&&` in the wait condition becoming `||` loops forever here (mutant :166:69).
    let r = rig();
    set_flag(&r, READY);
    let channel = r.channel.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(channel.send_to_guest(b"x"));
    });
    let res = rx
        .recv_timeout(std::time::Duration::from_secs(10))
        .expect("send_to_guest must give up within 10 s");
    assert!(is_comm(res, "Timeout waiting for channel to be ready"));
}

#[test]
fn send_proceeds_when_the_flag_becomes_writing_ready_during_the_wait() {
    let r = rig();
    set_flag(&r, READY);
    let control = r.control.clone();
    let t = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(100));
        control.write(0, &[WRITING_READY]).unwrap();
    });
    assert!(r.channel.send_to_guest(b"late").is_ok());
    t.join().unwrap();
}

#[test]
fn send_on_a_fresh_control_region_fails_with_an_invalid_flag() {
    // Flag byte 0 is not a valid flag, so a channel nobody initialised cannot send.
    let r = rig_with(1024, 64, 8, None);
    assert!(is_comm(
        r.channel.send_to_guest(b"x"),
        "Invalid control flag"
    ));
}

#[test]
fn send_rejects_every_out_of_range_flag_value() {
    for bad in [0u8, 6, 9, 255] {
        let r = rig_with(1024, 64, 8, Some(bad));
        assert!(
            is_comm(r.channel.send_to_guest(b"x"), "Invalid control flag"),
            "flag {bad}"
        );
    }
}

#[test]
fn send_propagates_a_region_error() {
    // A zero-sized control region cannot even hold the flag.
    let r = rig_with(1024, 0, 8, None);
    assert!(is_comm(r.channel.send_to_guest(b"x"), "Invalid offset"));
}

// --------------------------------------------------------------- receive_from_guest

#[test]
fn receive_returns_what_was_sent_and_hands_the_flag_back() {
    let r = rig();
    r.channel.send_to_guest(b"hello").unwrap();
    let got = r.channel.receive_from_guest().unwrap();
    assert_eq!(got, b"hello");
    assert_eq!(flag(&r), WRITING_READY);
    assert!(!r.channel.has_messages());
}

#[test]
fn receive_reads_exactly_the_recorded_length() {
    let r = rig();
    r.channel.send_to_guest(&[1, 2, 3, 4, 5, 6, 7]).unwrap();
    assert_eq!(
        r.channel.receive_from_guest().unwrap(),
        [1, 2, 3, 4, 5, 6, 7]
    );
}

#[test]
fn receive_of_an_empty_message_is_an_empty_vec() {
    let r = rig();
    r.channel.send_to_guest(b"").unwrap();
    assert!(r.channel.receive_from_guest().unwrap().is_empty());
}

#[test]
fn receive_waits_then_times_out_when_nothing_is_ready() {
    let r = rig();
    let start = std::time::Instant::now();
    assert!(is_comm(
        r.channel.receive_from_guest(),
        "Timeout waiting for message"
    ));
    assert!(start.elapsed() >= std::time::Duration::from_millis(900));
}

#[test]
fn receive_gives_up_within_seconds_when_the_flag_never_becomes_ready() {
    // Deadline-bounded so a wait loop that never ends (mutants :219:62 `&&` -> `||`,
    // :221:21 `+=` -> `-=` / `*=`) fails by assertion, not by hanging. The same shape guards
    // the send loop's `+=` (mutants :168:21) in the test above.
    let r = rig();
    set_flag(&r, WRITING_READY);
    let channel = r.channel.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(channel.receive_from_guest());
    });
    let res = rx
        .recv_timeout(std::time::Duration::from_secs(10))
        .expect("receive_from_guest must give up within 10 s");
    assert!(is_comm(res, "Timeout waiting for message"));
}

#[test]
fn receive_picks_up_a_message_that_becomes_ready_during_the_wait() {
    let r = rig();
    let data = r.data.clone();
    let control = r.control.clone();
    let t = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(100));
        data.write(0, b"guest").unwrap();
        control.write(1, &5u32.to_le_bytes()).unwrap();
        control.write(0, &[READY]).unwrap();
    });
    assert_eq!(r.channel.receive_from_guest().unwrap(), b"guest");
    t.join().unwrap();
}

#[test]
fn receive_on_a_fresh_control_region_fails_with_an_invalid_flag() {
    let r = rig_with(1024, 64, 8, None);
    assert!(is_comm(
        r.channel.receive_from_guest(),
        "Invalid control flag"
    ));
}

// --------------------------------------------------------------------- has_messages

#[test]
fn has_messages_is_true_only_for_the_ready_flag() {
    let r = rig();
    for (f, expected) in [
        (READY, true),
        (READING, false),
        (WRITING_READY, false),
        (WRITING, false),
        (CLOSED, false),
        (0, false),
        (200, false),
    ] {
        set_flag(&r, f);
        assert_eq!(r.channel.has_messages(), expected, "flag {f}");
    }
}

// ------------------------------------------------------------------------- close

#[test]
fn close_sets_the_closed_flag() {
    let r = rig();
    r.channel.close().unwrap();
    assert_eq!(flag(&r), CLOSED);
}

#[test]
fn closed_channel_rejects_send_and_receive_and_reports_no_messages() {
    let r = rig();
    r.channel.send_to_guest(b"pending").unwrap();
    r.channel.close().unwrap();
    assert!(is_comm(r.channel.send_to_guest(b"x"), "Channel is closed"));
    assert!(is_comm(r.channel.receive_from_guest(), "Channel is closed"));
    assert!(!r.channel.has_messages());
}

#[test]
fn close_twice_is_fine() {
    let r = rig();
    r.channel.close().unwrap();
    assert!(r.channel.close().is_ok());
}

#[test]
fn close_on_an_unusable_control_region_reports_the_error_but_still_closes() {
    let r = rig_with(1024, 0, 8, None);
    assert!(is_comm(r.channel.close(), "Invalid offset"));
    assert!(is_comm(r.channel.send_to_guest(b"x"), "Channel is closed"));
}

// --------------------------------------------------------------- MemoryRpcChannel

fn rpc() -> (MemoryRpcChannel, Rig) {
    let r = rig();
    (MemoryRpcChannel::new(r.channel.clone()), r)
}

#[test]
fn rpc_msgpack_call_frames_name_length_name_then_params() {
    let (rpc, r) = rpc();
    // With no guest attached the message loops straight back, so the response is the frame.
    let resp = rpc.call_guest_function_msgpack("add", &[9, 8, 7]).unwrap();
    assert_eq!(resp, [3, b'a', b'd', b'd', 9, 8, 7]);
    assert_eq!(flag(&r), WRITING_READY);
}

#[test]
fn rpc_json_call_frames_name_length_name_then_params() {
    let (rpc, _r) = rpc();
    let resp = rpc.call_guest_function_json("sum", "{\"a\":1}").unwrap();
    assert_eq!(resp, "\u{3}sum{\"a\":1}");
}

#[test]
fn rpc_call_with_an_empty_name_and_params_is_just_the_length_byte() {
    let (rpc, _r) = rpc();
    assert_eq!(rpc.call_guest_function_msgpack("", &[]).unwrap(), [0]);
}

#[test]
fn rpc_calls_report_a_closed_channel() {
    let (rpc, r) = rpc();
    r.channel.close().unwrap();
    assert!(is_comm(
        rpc.call_guest_function_json("f", "{}"),
        "Channel is closed"
    ));
    assert!(is_comm(
        rpc.call_guest_function_msgpack("f", &[]),
        "Channel is closed"
    ));
}

#[test]
fn rpc_calls_report_an_uninitialised_channel() {
    let r = rig_with(1024, 64, 8, None);
    let rpc = MemoryRpcChannel::new(r.channel.clone());
    assert!(is_comm(
        rpc.call_guest_function_json("f", "{}"),
        "Invalid control flag"
    ));
}

#[test]
fn rpc_host_function_registration_succeeds_for_both_encodings() {
    let (mut rpc, _r) = rpc();
    assert!(
        rpc.register_host_function_json("j", Box::new(|s: &str| Ok(s.to_uppercase())))
            .is_ok()
    );
    assert!(
        rpc.register_host_function_msgpack("m", Box::new(|b: &[u8]| Ok(b.to_vec())))
            .is_ok()
    );
    // Re-registering a name replaces it without error.
    assert!(
        rpc.register_host_function_json("j", Box::new(|s: &str| Ok(s.to_string())))
            .is_ok()
    );
}

#[test]
fn send_waits_out_each_valid_flag_that_is_not_writing_ready_instead_of_calling_it_invalid() {
    // READING (2), WRITING (4) and CLOSED (5) are valid wire values: the sender waits for
    // WritingReady and times out, it does not report an invalid flag.
    for f in [READING, WRITING, CLOSED] {
        let r = rig();
        set_flag(&r, f);
        assert!(
            is_comm(
                r.channel.send_to_guest(b"x"),
                "Timeout waiting for channel to be ready"
            ),
            "flag {f}"
        );
    }
}
