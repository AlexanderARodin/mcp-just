//! Server startup and the stdio message loop.

use std::io::{BufRead, BufReader, Write};

use serde_json::Value;

use super::config::Config;
use super::info::ServerInfo;
use super::rpc;

//  //  //  //  //  //  //  //
/// Serve MCP over stdin/stdout until the host closes the pipe (EOF).
/// Stateless: each request reads the justfile fresh; nothing is stored
/// between them except the server identity.
pub fn run(cfg: &Config) -> Result<(), Box<dyn std::error::Error>> {
    // NOTE: stdout is ONLY for protocol messages; logs go through `log`.
    let info = ServerInfo::new(cfg.justfile.as_deref());
    // One startup listing purely to fail fast on a bad justfile; the result
    // itself is not kept — requests re-read the file as they arrive.
    // `None` means "serve zero tools", so there is nothing to check.
    let count = match &cfg.justfile {
        Some(path) => just_runner::recipes(path)?.len(),
        None => 0,
    };
    let justfile_or_none = match &cfg.justfile {
        Some(path) => path.display().to_string(),
        None => "<none>".to_string(),
    };
    // No justfile attached is legal (zero tools) but worth flagging once —
    // a host config without --justfile usually indicates a mistake.
    if cfg.justfile.is_none() {
        log::warn!("no justfile attached: serving zero tools (pass --justfile <PATH>)");
    }
    log::info!(
        "mcp server started as {} v{} (justfile: {}, {} tools)",
        info.name,
        info.version,
        justfile_or_none,
        count,
    );

    let stdin = BufReader::new(std::io::stdin());
    let mut stdout = std::io::stdout().lock();

    // Read stdin line by line; each non-empty line is one JSON-RPC message.
    for line in stdin.lines() {
        let reply = serve(&line?, &info, cfg);
        if let Some(msg) = reply {
            write_line(&mut stdout, &msg)?;
        }
    }

    log::info!("stdin closed, exiting");
    Ok(())
}

/// Process one input line: parse it and produce the reply, if any.
/// A request with an `id` expects exactly one response; a notification
/// (no `id`) must NOT get a response — hence `Option`.
fn serve(line: &str, info: &ServerInfo, cfg: &Config) -> Option<Value> {
    if line.trim().is_empty() {
        return None;
    }
    log::debug!("recv: {line}");

    // Malformed JSON is a protocol error: reply with -32700 (id null,
    // since the id could not be trusted) instead of silently dropping it.
    let req: Value = match serde_json::from_str(line) {
        Ok(v) => v,
        Err(e) => {
            log::warn!("bad json: {e}");
            return Some(rpc::err(Value::Null, rpc::code::PARSE_ERROR, "parse error"));
        }
    };

    rpc::handle(&req, info, cfg)
}

/// Write one protocol message as a single line and flush immediately:
/// the host is blocked waiting for this line.
fn write_line<W: Write>(out: &mut W, msg: &Value) -> std::io::Result<()> {
    writeln!(out, "{msg}")?;
    out.flush()
}
