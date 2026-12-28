# The MCP server passes `--working-directory <cwd>`, so recipes run in the
# host's project directory, not in this file's directory. No `no-cd` needed.

# ==============================================================================
# cargo.just - Non-destructive Cargo checks/preparation for small LLMs
# All paths are relative to the current working directory (the project).
# ==============================================================================

set shell := ["bash", "-uc"]
set quiet := true

# ------------------------------------------------------------------------------
# Checks (read-only: never rewrite sources or lockfiles)
# ------------------------------------------------------------------------------

# Type-check workspace and all targets (read-only): cargo check --workspace --all-targets
check:
    cargo check --workspace --all-targets

# Check formatting without rewriting files: cargo fmt --all -- --check
fmt-check:
    cargo fmt --all -- --check

# Lint workspace and all targets, fail on warnings: cargo clippy --workspace --all-targets -- -D warnings
clippy:
    cargo clippy --workspace --all-targets -- -D warnings

# Run the workspace test suite: cargo test --workspace
test:
    cargo test --workspace

# Run checks in order: fmt-check, clippy, test
verify: fmt-check clippy test
    echo "all checks passed"

# ------------------------------------------------------------------------------
# Preparation (build artifacts only; never modifies sources)
# ------------------------------------------------------------------------------

# Build workspace (debug artifacts, read-only): cargo build --workspace
build:
    cargo build --workspace

# Build the optimized release binary: cargo build --release (target/release)
release:
    cargo build --release
