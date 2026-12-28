//! RPC mechanisms between host and guest

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::communication::{
    ByteHandlerFunction, CommunicationChannel, HOST_FUNCTION_FAILED, MALFORMED_REQUEST, RpcChannel,
    StringHandlerFunction, UNKNOWN_FUNCTION,
};
use crate::error::{Error, Result};

/// JSON-RPC implementation
///
/// A guest request reaches a registered function only when the host calls
/// [`JsonRpcChannel::serve_guest_request`].
pub struct JsonRpcChannel {
    /// Communication channel
    channel: Arc<dyn CommunicationChannel>,

    /// Host functions
    host_functions: Mutex<HashMap<String, Arc<StringHandlerFunction>>>,

    /// Function call ID counter
    #[allow(dead_code)]
    call_id: Mutex<u64>,
}

impl JsonRpcChannel {
    /// Create a new JSON-RPC channel
    pub fn new(channel: Arc<dyn CommunicationChannel>) -> Self {
        Self {
            channel,
            host_functions: Mutex::new(HashMap::new()),
            call_id: Mutex::new(0),
        }
    }

    /// Receive one request from the guest, run the host function it names, and send the reply.
    ///
    /// The request is `{"id": u64, "method": string, "params": string}` and the reply is
    /// `{"id", "result", "error"}`. `error` is a fixed text: a host error's own message is
    /// returned to the caller of this method and never sent to the guest.
    ///
    /// The params are untrusted guest input.
    pub fn serve_guest_request(&self) -> Result<()> {
        let bytes = self.channel.receive_from_guest()?;

        let request: RpcRequest = match serde_json::from_slice(&bytes) {
            Ok(request) => request,
            Err(e) => {
                self.reply(None, Err(MALFORMED_REQUEST))?;
                return Err(Error::Json(e));
            }
        };

        // The lock is released before the call, so a slow or panicking function cannot hold it
        let function = self
            .host_functions
            .lock()
            .unwrap()
            .get(&request.method)
            .cloned();
        let Some(function) = function else {
            self.reply(Some(request.id), Err(UNKNOWN_FUNCTION))?;
            return Err(Error::Communication {
                channel: "json_rpc".to_string(),
                reason: format!("{UNKNOWN_FUNCTION}: {}", request.method),
                instance_id: None,
            });
        };

        match function(&request.params) {
            Ok(result) => self.reply(Some(request.id), Ok(result)).inspect_err(|_| {
                // Most likely too large; the guest is still waiting for an answer
                let _ = self.reply(Some(request.id), Err(HOST_FUNCTION_FAILED));
            }),
            Err(e) => {
                self.reply(Some(request.id), Err(HOST_FUNCTION_FAILED))?;
                Err(e)
            }
        }
    }

    fn reply(&self, id: Option<u64>, outcome: std::result::Result<String, &str>) -> Result<()> {
        let (result, error) = match outcome {
            Ok(result) => (Some(result), None),
            Err(reason) => (None, Some(reason.to_string())),
        };
        let response = RpcResponse { id, result, error };
        self.channel
            .send_to_guest(&serde_json::to_vec(&response).map_err(Error::Json)?)
    }

    /// Get the next call ID
    #[allow(dead_code)]
    fn next_call_id(&self) -> u64 {
        let mut id = self.call_id.lock().unwrap();
        *id += 1;
        *id
    }

    /// Serialize a value to JSON
    #[allow(dead_code)]
    fn serialize<T: Serialize>(&self, value: &T) -> Result<String> {
        serde_json::to_string(value).map_err(|e| Error::Json(e))
    }

    /// Deserialize a value from JSON
    #[allow(dead_code)]
    fn deserialize<T: DeserializeOwned>(&self, data: &str) -> Result<T> {
        serde_json::from_str(data).map_err(|e| Error::Json(e))
    }
}

/// RPC request
#[derive(Debug, Serialize, Deserialize)]
struct RpcRequest {
    /// Request ID
    id: u64,

    /// Function name
    method: String,

    /// Function parameters (JSON string)
    params: String,
}

/// RPC response
#[derive(Debug, Serialize, Deserialize)]
struct RpcResponse {
    /// Request ID, `None` when the request could not be read
    id: Option<u64>,

    /// Response result (JSON string)
    result: Option<String>,

    /// Error message
    error: Option<String>,
}

impl RpcChannel for JsonRpcChannel {
    fn register_host_function_json(
        &mut self,
        name: &str,
        function: StringHandlerFunction,
    ) -> Result<()> {
        let mut functions = self.host_functions.lock().unwrap();
        functions.insert(name.to_string(), Arc::new(function));
        Ok(())
    }

    fn call_guest_function_json(&self, function_name: &str, params_json: &str) -> Result<String> {
        // Create JSON-RPC request
        let _request = RpcRequest {
            id: 1,
            method: function_name.to_string(),
            params: serde_json::from_str(params_json).map_err(|e| Error::Json(e))?,
        };

        // For now, return a mock response
        // In a real implementation, this would send the request through the communication channel
        let response = RpcResponse {
            id: Some(1),
            result: Some("mock_result".to_string()),
            error: None,
        };

        serde_json::to_string(&response).map_err(|e| Error::Json(e))
    }

    fn register_host_function_msgpack(
        &mut self,
        name: &str,
        function: ByteHandlerFunction,
    ) -> Result<()> {
        // Convert to JSON function for now
        let json_function = move |params_json: &str| -> Result<String> {
            let params_bytes = params_json.as_bytes();
            let result_bytes = function(params_bytes)?;
            Ok(String::from_utf8_lossy(&result_bytes).to_string())
        };

        self.register_host_function_json(name, Box::new(json_function))
    }

    fn call_guest_function_msgpack(
        &self,
        function_name: &str,
        params_msgpack: &[u8],
    ) -> Result<Vec<u8>> {
        let params_json = String::from_utf8_lossy(params_msgpack);
        let result_json = self.call_guest_function_json(function_name, &params_json)?;
        Ok(result_json.into_bytes())
    }
}

/// RPC channel factory
pub struct RpcFactory {
    /// Communication channel factory
    channel_factory: Arc<dyn crate::communication::CommunicationFactory>,
}

impl RpcFactory {
    /// Create a new RPC factory
    pub fn new(channel_factory: Arc<dyn crate::communication::CommunicationFactory>) -> Self {
        Self { channel_factory }
    }

    /// Create a new RPC channel
    pub fn create_channel(&self, _name: &str) -> Result<Arc<dyn RpcChannel>> {
        // Create the communication channel
        let channel = self.channel_factory.create_channel()?;

        // Create the RPC channel
        let rpc_channel = JsonRpcChannel::new(channel);

        Ok(Arc::new(rpc_channel))
    }
}
