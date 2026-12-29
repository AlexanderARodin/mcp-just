//! Hand-rolled MCP stdio server exposing a justfile's recipes as tools.
//!
//! Module map:
//! - [`server`]: startup + stdin/stdout loop (`run`)
//! - [`info`]: [`ServerInfo`] identity shown to the host
//! - [`rpc`]: JSON-RPC 2.0 dispatcher and response helpers
//! - [`tools`]: tool definitions (`tools/list`) and execution (`tools/call`)
//! - [`config`]: [`Config`] — what the caller tells the server (justfile, knobs)
//!
//! NOTE: MCP stdio rule — stdout is ONLY for protocol messages; all logs go
//! through the `log` facade to the host-chosen backend (stderr/file).

pub use just_runner;

mod config;
mod info;
mod rpc;
mod server;
mod tools;

pub use config::Config;
pub use info::ServerInfo;
pub use rpc::handle;
pub use server::run;

//  //  //  //  //  //  //  //
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};
    use std::path::Path;

    fn info() -> ServerInfo {
        ServerInfo::new(Some(Path::new("crates/just-runner/assets/demo-tools.just")))
    }

    /// Demo justfile lives in just-runner; path is anchored at this crate's dir.
    fn jf() -> &'static Path {
        Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../just-runner/assets/demo-tools.just"
        ))
    }

    /// Stateless dispatch over the demo justfile.
    fn dispatch(req: &Value) -> Option<Value> {
        handle(
            req,
            &info(),
            &Config {
                justfile: Some(jf().to_path_buf()),
                working_directory: std::path::PathBuf::from("."),
            },
        )
    }

    /// Dispatch with no justfile attached: must behave like an empty justfile.
    fn dispatch_no_jf(req: &Value) -> Option<Value> {
        handle(
            req,
            &ServerInfo::new(None),
            &Config {
                justfile: None,
                working_directory: std::path::PathBuf::from("."),
            },
        )
    }

    fn req(method: &str, id: Option<Value>) -> Value {
        let mut v = json!({ "jsonrpc": "2.0", "method": method });
        if let Some(id) = id {
            v["id"] = id;
        }
        v
    }

    #[test]
    fn server_info_uses_justfile_stem() {
        let i = ServerInfo::new(Some(Path::new("/x/y/demo-tools.just")));
        assert!(i.name.ends_with("[demo-tools]"), "got {}", i.name);
        assert_eq!(i.version, env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn server_info_without_justfile_says_none() {
        let i = ServerInfo::new(None);
        assert!(i.name.ends_with("[none]"), "got {}", i.name);
    }

    #[test]
    fn no_justfile_lists_no_tools_and_rejects_calls() {
        let init = dispatch_no_jf(&req("initialize", Some(json!(0)))).unwrap();
        assert!(
            init["result"]["instructions"]
                .as_str()
                .unwrap()
                .contains("No justfile attached")
        );

        let r = dispatch_no_jf(&req("tools/list", Some(json!(1)))).unwrap();
        assert_eq!(r["result"]["tools"], json!([]));

        let call = json!({
            "jsonrpc": "2.0", "id": 2, "method": "tools/call",
            "params": { "name": "demo-echo", "arguments": {} }
        });
        let r = dispatch_no_jf(&call).unwrap();
        assert_eq!(r["error"]["code"], json!(-32602));
    }

    #[test]
    fn initialize_reports_server_info() {
        let r = dispatch(&req("initialize", Some(json!(1)))).expect("reply");
        assert_eq!(r["id"], json!(1));
        assert_eq!(r["result"]["serverInfo"]["name"], json!(info().name));
        assert!(r["result"]["capabilities"].is_object());
        assert!(r["result"].get("instructions").is_none());
    }

    #[test]
    fn initialize_negotiates_protocol_version() {
        let init_with = |version: Value| {
            let mut r = req("initialize", Some(json!(1)));
            r["params"] = json!({ "protocolVersion": version });
            dispatch(&r).unwrap()["result"]["protocolVersion"].clone()
        };
        // supported versions are echoed back
        assert_eq!(init_with(json!("2025-06-18")), json!("2025-06-18"));
        assert_eq!(init_with(json!("2024-11-05")), json!("2024-11-05"));
        // unknown or missing -> latest supported
        assert_eq!(init_with(json!("1999-01-01")), json!("2025-06-18"));
        assert_eq!(
            dispatch(&req("initialize", Some(json!(1)))).unwrap()["result"]["protocolVersion"],
            json!("2025-06-18")
        );
    }

    #[test]
    fn notification_without_id_gets_no_reply() {
        assert!(dispatch(&req("notifications/initialized", None)).is_none());
    }

    #[test]
    fn tools_list_exposes_justfile_recipes() {
        let r = dispatch(&req("tools/list", Some(json!("a")))).unwrap();
        let names: Vec<&str> = r["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x["name"].as_str().unwrap())
            .collect();
        assert_eq!(
            names,
            vec!["demo-arg", "demo-echo", "demo-private", "demo-variadic"]
        );
        assert_eq!(r["result"]["tools"][0]["description"], json!("Print param"));
        // pass-through schema: one optional `args` array of strings
        assert_eq!(
            r["result"]["tools"][0]["inputSchema"]["properties"]["args"]["type"],
            json!("array")
        );
        assert_eq!(
            r["result"]["tools"][0]["inputSchema"]["properties"]["args"]["items"]["type"],
            json!("string")
        );
        assert_eq!(
            r["result"]["tools"][0]["inputSchema"]["required"],
            json!([])
        );
        assert_eq!(r["id"], json!("a")); // string ids must survive
    }

    #[test]
    fn tools_call_echo_runs_recipe() {
        let req = json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": "demo-echo", "arguments": {} }
        });
        let r = dispatch(&req).unwrap();
        assert_eq!(r["result"]["isError"], json!(false));
        assert_eq!(r["result"]["content"][0]["text"], json!("123\n"));
    }

    #[test]
    fn tools_call_uses_configured_working_directory() {
        let dir = std::env::temp_dir().join(format!("mcp-wd-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("wd.just");
        std::fs::write(&path, "# Show cwd\nshow:\n\t@pwd\n").unwrap();
        let cfg = Config {
            justfile: Some(path),
            working_directory: dir.clone(),
        };
        let req = json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": "show", "arguments": {} }
        });
        let r = handle(&req, &info(), &cfg).unwrap();
        assert_eq!(r["result"]["isError"], json!(false));
        assert_eq!(
            r["result"]["content"][0]["text"].as_str().unwrap().trim(),
            dir.display().to_string()
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn tools_call_passes_args() {
        let req = json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": "demo-arg", "arguments": { "args": ["hello world"] } }
        });
        let r = dispatch(&req).unwrap();
        assert_eq!(r["result"]["isError"], json!(false));
        assert_eq!(r["result"]["content"][0]["text"], json!("hello world\n"));
    }

    #[test]
    fn tools_call_variadic_joins_args() {
        let req = json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": {
                "name": "demo-variadic",
                "arguments": { "args": ["one", "two three"] }
            }
        });
        let r = dispatch(&req).unwrap();
        assert_eq!(r["result"]["isError"], json!(false));
        assert_eq!(r["result"]["content"][0]["text"], json!("one two three\n"));
    }

    #[test]
    fn tools_call_rejects_unknown_tool_and_arg() {
        let unknown_tool = json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": "nope", "arguments": {} }
        });
        let r = dispatch(&unknown_tool).unwrap();
        assert_eq!(r["error"]["code"], json!(-32602));

        let unknown_arg = json!({
            "jsonrpc": "2.0", "id": 2, "method": "tools/call",
            "params": { "name": "demo-arg", "arguments": { "bogus": "x" } }
        });
        let r = dispatch(&unknown_arg).unwrap();
        assert_eq!(r["error"]["code"], json!(-32602));
    }

    #[test]
    fn unknown_method_is_jsonrpc_error() {
        let r = dispatch(&req("resources/read", Some(json!(7)))).unwrap();
        assert_eq!(r["error"]["code"], json!(-32601));
        assert!(r.get("result").is_none());
    }

    #[test]
    fn invalid_request_shape_is_jsonrpc_error() {
        // valid JSON but not a request object
        for bad in [json!([1, 2]), json!("hi"), json!(null), json!(42)] {
            let id = bad.clone();
            let r = dispatch(&bad).unwrap();
            assert_eq!(r["error"]["code"], json!(-32600), "for input {id}");
            assert_eq!(r["id"], json!(null)); // id was untrusted
        }
        // object with an id but no usable method
        let r = dispatch(&json!({ "jsonrpc": "2.0", "id": 5 })).unwrap();
        assert_eq!(r["error"]["code"], json!(-32600));
        assert_eq!(r["id"], json!(5));
        // notification without a method gets no reply
        assert!(dispatch(&json!({ "jsonrpc": "2.0" })).is_none());
    }

    #[test]
    fn ping_returns_empty_result() {
        let r = dispatch(&req("ping", Some(json!(9)))).unwrap();
        assert_eq!(r["result"], json!({}));
    }

    /// Stateless behavior: every request re-reads the justfile, so edits are
    /// live immediately and a broken file fails both tools/list and tools/call
    /// with -32603 (no stale snapshot to fall back on).
    #[test]
    fn requests_reflect_edits_immediately_and_broken_file_fails_calls() {
        use std::fs;
        use std::io::Write;

        let i = info();

        // copy of the demo justfile into a unique temp dir (parallel tests)
        let dir = std::env::temp_dir().join(format!("mcp-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("edit.just");
        fs::copy(jf(), &path).unwrap();
        let cfg = Config {
            justfile: Some(path.clone()),
            working_directory: std::path::PathBuf::from("."),
        };

        let list_names = || -> Vec<String> {
            let r = handle(&req("tools/list", Some(json!(1))), &i, &cfg).unwrap();
            r["result"]["tools"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| x["name"].as_str().unwrap().to_string())
                .collect()
        };
        assert_eq!(
            list_names(),
            vec!["demo-arg", "demo-echo", "demo-private", "demo-variadic"]
        );

        // add a recipe -> the very next tools/list sees it (nothing cached)
        fs::OpenOptions::new()
            .append(true)
            .open(&path)
            .and_then(|mut f| f.write_all(b"\n# New\n@demo-new:\n\techo 'new'\n"))
            .unwrap();
        assert!(list_names().contains(&"demo-new".to_string()));

        // break the file -> tools/list errors for this request...
        fs::write(&path, "this is not a valid justfile: :").unwrap();
        let r = handle(&req("tools/list", Some(json!(2))), &i, &cfg).unwrap();
        assert_eq!(r["error"]["code"], json!(-32603));

        // ...and tools/call too: without a listing there is no whitelist,
        // so nothing runs (stateless trade-off vs. the old snapshot mode)
        let call = json!({
            "jsonrpc": "2.0", "id": 3, "method": "tools/call",
            "params": { "name": "demo-echo", "arguments": {} }
        });
        let r = handle(&call, &i, &cfg).unwrap();
        assert_eq!(r["error"]["code"], json!(-32603));

        fs::remove_dir_all(&dir).ok();
    }
}
