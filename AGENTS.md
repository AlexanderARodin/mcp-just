# AGENTS.md

## Project
`mcp-just` — a small, thin, synchronous MCP stdio server in Rust (edition 2024) that exposes the recipes of a `just` justfile as MCP tools (hand-rolled JSON-RPC, no async runtime, one `just` process per request).

- `src/main.rs` — binary entry point, logging setup, `--justfile`/`--debug` wiring
- `src/cli.rs` — CLI args (`clap`)
- `crates/mcp-just-core/` — MCP server (`server`, `rpc`, `tools`, `info`, `config`); stdout is protocol-only, logs go through `log` to stderr/file
- `crates/just-runner/` — minimal wrapper around the `just` command (`recipes`, `run`); requires `just` on `PATH`
- `crates/just-runner/assets/demo-tools.just` — demo justfile used by tests and examples
- `assets/explore.just`, `assets/cargo.just` — read-only exploration / non-destructive Cargo tool justfiles served via mcp-just
- `assets/websearch.wip.just` — WIP DuckDuckGo search draft, not ready for use
- `README.md` — usage and architecture details

## Tools
- `tools.mcp_explore.*` — read-only exploration; each takes `{ args?: string[] }`:
  `tree [dir=.] [depth=2]`, `find <pattern> [dir=.]`, `grep <pattern> [dir=.]`,
  `read <file> [start_line=1] [max_lines=120]`, `tail <file> [lines=80]`, `git-status [dir=.]`
- `tools.mcp_cargo.*` — non-destructive checks/builds; each takes `{ args?: string[] }`:
  `check`, `fmt-check` (read-only), `clippy`, `test`, `verify`, `build`, `release`
- Prefer to use these tools instead of built-in shell/read/grep/glob if possible; `verify` runs `fmt-check` → `clippy` → `test`.
- If a needed operation is not exposed, ask the user via `question`.

## Conventions
- Keep dependencies minimal: only `serde_json`, `log`, `clap` where needed; no async runtimes or protocol crates (that is the point of the project).
- Write all code, doc-comments, and comments in English; comments explain intent, keep them short.
- Never write anything but MCP protocol messages to stdout; use `log` (debug/info/warn/error) for diagnostics.
- Keep it stateless: every request re-reads the justfile (`just --list`); no caching.
- Recipes run in the caller's cwd or the `--working-directory <DIR>` override: pass it to `just` as `--working-directory` along with `-f <justfile> -- <recipe> <args...>`.
- Recipe failures are normal tool results (`is_error: true`); invalid requests are JSON-RPC errors (see `RunOutput`, `just_runner::Error`).
- Tests use the bundled demo justfile via `env!("CARGO_MANIFEST_DIR")`; run `cargo test --workspace`.

## Limitations
- No shell access: ask the user via `question` for git commits/pushes, adding dependencies, or running custom commands.
- Do not modify `Cargo.lock` or `target/` manually; a stale `target/` can break path-based tests — `cargo clean` if paths look wrong.
- Do not edit `assets/template-AGENTS.md` (template); keep this file short and update it only when layout/conventions change.

## Workflow
1. Explore and read relevant files before editing.
2. Make small, focused edits matching existing style.
3. Run `tools.mcp_cargo.check` while iterating and `tools.mcp_cargo.verify` (`fmt-check`, `clippy`, `test`) before finishing.
4. Update `README.md` and crate-level doc-comments when public API, CLI, or usage examples change.
