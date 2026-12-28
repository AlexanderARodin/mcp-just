# MUST stay true when deployed with the MCP server: recipes then run in the
# server's cwd (= the MCP host's project), not in this file's directory.
set no-cd := true

# ==============================================================================
# cargo.just - Non-destructive Cargo checks/preparation for small LLMs
# All paths are relative to the current working directory (the project).
# ==============================================================================

set shell := ["bash", "-uc"]
set quiet := true

# ------------------------------------------------------------------------------
# Checks (read-only: never rewrite sources or lockfiles)
# ------------------------------------------------------------------------------

# Check that all crates and targets compile
check:
    cargo check --workspace --all-targets

# Check formatting without rewriting files
fmt-check:
    cargo fmt --all -- --check

# Run lints and fail on any warning
clippy:
    cargo clippy --workspace --all-targets -- -D warnings

# Run the test suite
test:
    cargo test --workspace

# Run all checks above in order
verify: fmt-check clippy test
    echo "all checks passed"

# ------------------------------------------------------------------------------
# Preparation (build artifacts only; never modifies sources)
# ------------------------------------------------------------------------------

# Build the workspace in debug mode
build:
    cargo build --workspace

# Build the optimized release binary
release:
    cargo build --release
