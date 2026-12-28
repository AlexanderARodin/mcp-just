# mcp-just-core

Hand-rolled MCP stdio server crate: exposes the recipes of a [`just`](https://github.com/casey/just) justfile as MCP tools, on top of the local [`just-runner`](../just-runner/README.md) crate. No async runtime, no protocol crates — `serde_json` + stdin/stdout.

Part of the [`mcp-just`](../../README.md) binary; not a general-purpose MCP transport layer (it hardcodes `just_runner`). For production use, prefer [`rmcp`](https://github.com/modelcontextprotocol/rust-sdk) or a fuller server such as [`just-mcp`](https://github.com/PromptExecution/just-mcp).

## Modules

- `server.rs` — startup and the stdin/stdout line loop (stdout is protocol-only; logs go through `log`)
- `info.rs` — `ServerInfo`: name/version shown to the host
- `rpc.rs` — JSON-RPC 2.0 dispatcher: `initialize` (with `protocolVersion` negotiation), `tools/list`, `tools/call`, `ping`
- `tools.rs` — tool definitions and execution against `just_runner::recipes` / `just_runner::run`
- `config.rs` — `Config`: what the caller tells the server (optional justfile path, future knobs); the crate stays clap-free, the binary translates CLI args into it. `justfile: None` is a valid "empty server" (zero tools, name `mcp-just [none]`); a bad path still fails at startup.

## Stateless design

Nothing is stored between requests: every `tools/list` re-reads the justfile, so edits are live immediately. `tools/call` also lists first and executes the found recipe — the fresh listing doubles as a whitelist (unlisted names get `-32602`, flags can't be smuggled into `just`). A broken justfile fails both with `-32603`. Cost: one extra `just` process per request, negligible at human scale. If snapshotting returns later, its knobs become `Config` fields.

## Pass-through model

Each recipe becomes a tool with one optional input:

```json
{ "args": ["positional", "values"] }
```

The strings are handed verbatim to `just -f <file> -- <recipe> <args...>`; `just` validates arity, applies defaults, and expands variadics. Unknown argument keys are rejected with `-32602`; recipe failures come back as results with `isError: true`.

## Usage

```rust
// stdout must stay protocol-only: init your logger elsewhere first
let cfg = mcp_just_core::Config { justfile: Some(std::path::PathBuf::from("crates/just-runner/assets/demo-tools.just")), auto_check: false };
mcp_just_core::run(&cfg)?;
```

## Tests

```bash
cargo test -p mcp-just-core
```

Integration tests drive `mcp_just_core::handle()` directly; `tools/call` tests execute real recipes from the workspace demo justfile, so `just` must be on `PATH`.
