# AGENTS.md

<!-- Copy to a project root as AGENTS.md and fill in the placeholders. -->
<!-- Keep this file short; move details to linked docs. -->

## Project
[One or two sentences: what this project is, main language/tooling.]

- `[path/]` — [what lives here]
- `[path/]` — [what lives here]
- `[README.md]` — [usage / architecture details]

## Tools
<!-- List the MCP tools or commands the agent should use, with minimal syntax. -->
<!-- Example: `tools.<server>.<tool>({ args: [...] })` — positional args, no named args. -->

- `[tool / command]` — [what it does; args/defaults if any]
- `[tool / command]` — [what it does]
- Prefer `[MCP tool set]` over `[built-in equivalent]`; `[disabled built-ins]` are off.
- `[verification command]` — [what it checks; when to run]

<!-- Ready-made block when the project is served by mcp-just (delete if unused):
     adjust namespaces if your config calls the servers differently). -->
- `tools.explore.*` — read-only exploration; one positional `args: string[]`:
  `tree [dir=.] [depth=2]`, `find <pattern> [dir=.]`, `grep <pattern> [dir=.]`,
  `read <file> [start_line=1] [max_lines=120]`, `tail <file> [lines=80]`, `git-status [dir=.]`
- `tools.cargo.*` — non-destructive checks/builds; take no arguments:
  `check`, `fmt-check` (read-only), `clippy`, `test`, `verify`, `build`, `release`
- Use these instead of built-in shell/read/grep/glob; `verify` runs fmt-check → clippy → test.
- If a needed operation is not exposed, ask the user via `question`.

## Conventions
- [Language/style/formatting rules, e.g. "comments explain intent, keep them short".]
- [Architecture invariants, e.g. "keep crate X dependency-free".]
- [Naming, file layout, or generated-file rules.]

## Limitations
<!-- What the agent cannot do, and what is risky or off-limits. -->
- [Output caps / paging / timeouts.]
- [Paths or data that must not be touched, e.g. secrets, generated files.]
- [Missing capabilities, e.g. "no shell: ask the user for git writes".]
- Ask via `[question tool]` when blocked or requirements are unclear.

## Workflow
1. Explore / read before changing.
2. Make small, focused edits; match surrounding style.
3. Verify with `[quick check]` while iterating and `[full check]` before finishing.
4. Update docs when behavior or usage changes.

<!-- Optional additions per project: -->
<!-- ## Testing -->
<!-- ## Release / deploy -->
<!-- ## Domain glossary -->
