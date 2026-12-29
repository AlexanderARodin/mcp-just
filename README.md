# mcp-just

Small MCP stdio server that exposes the recipes of a [`just`](https://github.com/casey/just) justfile as MCP tools.

## Status

Alpha, and deliberately **straightforward, thin, synchronous and primitive**: no async runtime, no protocol crates, one thread, one `just` process per request, no caching. The release build is a single stripped binary of roughly 0.8 MB (LTO, `strip = true`). The whole MCP flow stays readable end to end — that is the point of this project.

For production use, prefer maintained, fuller implementations: [`rmcp`](https://github.com/modelcontextprotocol/rust-sdk) (the official Rust SDK) or a broader justfile server such as [`just-mcp`](https://github.com/PromptExecution/just-mcp). Come back here when you want to understand the protocol rather than delegate it.

## Layout

- `src/` — binary entry point, CLI, logging
- `crates/mcp-just-core/` — MCP JSON-RPC stdio server crate (hand-rolled, no async runtime)
- `crates/just-runner/` — local crate wrapping the `just` command (list recipes, run them); also ships the demo justfile
- `crates/just-runner/assets/demo-tools.just` — tiny example justfile used by tests and examples
- `assets/explore.just` — read-only project exploration toolkit
- `assets/cargo.just` — non-destructive Cargo checks and builds
- `assets/websearch.just` — keyless web search via DuckDuckGo (needs `python3`, stdlib only)

## Requirements

- Rust (edition 2024)
- `just` on `PATH` (used both to list recipes and to run them; tested with 1.60.0)

## Usage

```bash
cargo run -- --justfile crates/just-runner/assets/demo-tools.just
```

Options (translated into `mcp_just_core::Config` in `main`):

- `--justfile <PATH>` — justfile to expose (relative paths resolve against cwd); optional — without it the server starts with zero tools, reports `mcp-just [none]`, and `initialize` tells the host that no justfile is attached
- `--debug` — also log to stderr (otherwise file only)
- `--help` / `--version`

Logs go to `<binary-dir>/<binary-stem>.log`, never stdout. Stdout carries only MCP messages.

## Deploying a justfile with an MCP host

The server exposes whatever justfile you point it at — `assets/explore.just` below, or your own. Three things to know:

- **Pass `--justfile` as an absolute path.** The host launches the server with cwd = the user's project, and a relative path is resolved against that cwd, not the binary's directory. Put a copy of the justfile next to the binary and reference it absolutely:
  ```jsonc
  ["/path/to/mcp-just", "--justfile", "/path/to/my-tools.just"]
  ```
- **Recipes run in the server's cwd** (i.e. the host's project): the server passes `--working-directory <cwd>` to `just`, so it does not matter where the justfile lives. You don't need `set no-cd := true`; if your justfile sets it, `just` resolves recipes to the same process cwd anyway.
- **The justfile name becomes part of the server name.** The host sees `mcp-just [<justfile-stem>]` (e.g. `mcp-just [explore]`), so several servers from one binary stay distinguishable — name your justfile copies accordingly.

### assets/explore.just

Read-only exploration toolkit intended for small LLMs: `tree`, `find`, `grep`, `read`, `tail`, `git-status`. It guards paths itself (private recipes `_num`, `_deny_secret`, `_check_dir`) because every exposed recipe is callable by the model: credential-looking files are refused, numeric parameters validated, `grep` skips secret files. Copy it next to the binary and serve it, or use it as a starting point for your own toolset.

### assets/cargo.just

Non-destructive Cargo checks and builds: `check`, `fmt-check` (never rewrites files), `clippy`, `test`, `verify` (all checks in order), `build`, `release`. Served as `mcp-just [cargo]`; runs against the host's project cwd via `--working-directory` passed by the server.

### assets/websearch.just

Keyless web search: `search <query> [max_results=8]` queries DuckDuckGo's HTML endpoint and prints numbered title, URL and snippet lines. Implemented as a self-contained `python3` shebang recipe (stdlib only; `set positional-arguments` passes the query as argv, never through a shell), so it needs `python3` and network access but no API key. DuckDuckGo has no official search API; if it returns a bot-challenge page the recipe fails with a clear rate-limit error rather than empty results.

## How it works

- The server is stateless: every request re-reads the justfile, so edits are live immediately (one extra `just` process per request).
- Recipes are discovered with `just --list`; private recipes are hidden by `just` itself.
- Each recipe becomes a tool with a single optional `args` input: an array of strings passed verbatim to `just`.
- `tools/call` runs the recipe as `just --working-directory <cwd> -f <file> -- <recipe> <args...>`; `just` validates arity and applies defaults.
- Recipe failures are returned as tool results with `isError: true`; invalid requests return JSON-RPC errors.

## Example

```bash
printf '%s\n' \
  '{"jsonrpc":"2.0","id":1,"method":"tools/list"}' \
  '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"demo-arg","arguments":{"args":["hi"]}}}' \
  | cargo run -q -- --justfile crates/just-runner/assets/demo-tools.just
```

## Tests

```bash
cargo test --workspace
```
