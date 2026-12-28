//! Minimal JSON-RPC 2.0 dispatcher for the MCP handshake and tool methods.

use serde_json::{Value, json};

use super::config::Config;
use super::info::ServerInfo;
use super::tools;

//  //  //  //  //  //  //  //
/// Protocol versions this server supports, newest first.
const SUPPORTED_VERSIONS: &[&str] = &["2025-06-18", "2024-11-05"];

/// Negotiate the protocol version: echo back a supported version requested by
/// the client, otherwise reply with our latest one (the client then decides
/// whether it can continue).
fn negotiate_version(params: &Value) -> &'static str {
    match params.get("protocolVersion").and_then(|v| v.as_str()) {
        Some(wanted) => SUPPORTED_VERSIONS.iter().copied().find(|v| *v == wanted),
        None => None,
    }
    .unwrap_or(SUPPORTED_VERSIONS[0])
}

//  //  //  //  //  //  //  //
/// JSON-RPC error codes used by this server.
pub(crate) mod code {
    pub const PARSE_ERROR: i64 = -32700;
    pub const INVALID_REQUEST: i64 = -32600;
    pub const METHOD_NOT_FOUND: i64 = -32601;
    pub const INVALID_PARAMS: i64 = -32602;
    pub const INTERNAL_ERROR: i64 = -32603;
}

//  //  //  //  //  //  //  //
/// Dispatch one parsed request. The server is stateless: every method reads
/// the justfile fresh (`tools/list` lists, `tools/call` lists + runs), so
/// edits show up immediately and there is no snapshot to keep in sync.
/// Returns `None` for notifications (messages without an `id`).
/// Public so that tests can drive it without spawning the binary.
pub fn handle(req: &Value, info: &ServerInfo, cfg: &Config) -> Option<Value> {
    // A request must be a JSON object with a string `method`.
    let obj = match req.as_object() {
        Some(obj) => obj,
        None => return invalid_request(Value::Null, "request must be a JSON object"),
    };
    let id = obj.get("id").cloned(); // None for notifications
    let method = match obj.get("method").and_then(|m| m.as_str()) {
        Some(m) => m,
        // Without a method we cannot tell request from notification: answer
        // only when an id was provided (a real request must get a response).
        None => {
            return match id {
                Some(id) => invalid_request(id, "missing method"),
                None => None,
            };
        }
    };
    log::debug!("method: {method}");

    // Notification: no id -> no reply.
    let id = id?;

    match method {
        // ---- handshake: host asks for capabilities ----
        // TODO: declare capabilities beyond `tools` when resources/prompts are supported
        "initialize" => Some(ok(id, initialize(info, req))),

        // ---- host confirms it is ready (usually a notification, safe anyway) ----
        // TODO: hook server-side post-initialize setup here (if ever needed)
        "notifications/initialized" => None,

        // ---- host lists available tools (fresh listing every time) ----
        "tools/list" => Some(match &cfg.justfile {
            // No justfile attached: behave like an empty one — valid server, no tools.
            None => ok(id, json!({ "tools": [] })),
            Some(path) => match just_runner::recipes(path) {
                Ok(recipes) => ok(id, json!({ "tools": tools::definitions(&recipes) })),
                Err(e) => err(id, code::INTERNAL_ERROR, &e.to_string()),
            },
        }),

        // ---- host calls a tool (lists internally to whitelist the name) ----
        "tools/call" => Some(match tools::call(req, cfg) {
            Ok(result) => ok(id, result),
            Err((code, message)) => err(id, code, &message),
        }),

        // ---- liveness check ----
        "ping" => Some(ok(id, json!({}))),

        other => Some(err(
            id,
            code::METHOD_NOT_FOUND,
            &format!("method not found: {other}"),
        )),
    }
}

/// `-32600 Invalid Request` response builder.
fn invalid_request(id: Value, reason: &str) -> Option<Value> {
    Some(err(id, code::INVALID_REQUEST, reason))
}

/// Build the `initialize` result: negotiated version + capabilities + info.
fn initialize(info: &ServerInfo, req: &Value) -> Value {
    let params = req.get("params").unwrap_or(&Value::Null);
    let version = negotiate_version(params);
    log::debug!("negotiated protocolVersion: {version}");
    let mut result = json!({
        "protocolVersion": version,
        "capabilities": { "tools": {} },
        "serverInfo": { "name": info.name, "version": info.version }
    });
    // Optional MCP `instructions` field: tell the host/model why there are no tools.
    if !info.has_justfile {
        result["instructions"] = json!(
            "No justfile attached: this server exposes no tools. Restart with --justfile <PATH>."
        );
    }
    result
}

//  //  //  //  //  //  //  //
/// JSON-RPC success response.
pub(crate) fn ok(id: Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

/// JSON-RPC error response.
pub(crate) fn err(id: Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}
