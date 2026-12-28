# The MCP server passes `--working-directory <cwd>`, so recipes run in the
# host's project directory, not in this file's directory. No `no-cd` needed.

# ==============================================================================
# explore.just - Minimal read-only workspace exploration for small LLMs
# All paths are relative to the current working directory (the project).
# ==============================================================================

set shell := ["bash", "-uc"]
set quiet := true

# Block actual credential/key files without blocking source code like token.rs
secret_re := '(^|/)(\.env(\..*)?|.*\.(pem|key|p12|pfx|crt|der|kdbx|keystore)|id_rsa|id_ed25519|credentials\.json|service-account[a-z0-9-]*\.json|\.netrc|\.npmrc|\.pypirc|\.git-credentials)$'

# Validate a parameter is a plain non-negative integer (blocks injection and
# bash arithmetic errors; quote() would break $(( )), so we validate instead).
_num n:
    case {{quote(n)}} in ''|*[!0-9]*) echo "Error: expected a number, got " {{quote(n)}} >&2; exit 1 ;; esac


# ------------------------------------------------------------------------------
# Internal helpers (hidden from MCP tools/list)
# ------------------------------------------------------------------------------

_deny_secret path:
    if printf '%s' {{quote(path)}} | grep -Eiq {{quote(secret_re)}}; then \
        echo "Error: access denied to sensitive file" >&2; exit 1; \
    fi

_check_dir dir:
    if [ ! -d {{quote(dir)}} ]; then \
        echo "Error: directory not found" >&2; exit 1; \
    fi

# ------------------------------------------------------------------------------
# Structure & Discovery
# ------------------------------------------------------------------------------

# List directory structure (max depth 4): tree [dir=.] [depth=2]
tree dir="." depth="2": (_check_dir dir) (_num depth)
    D={{depth}}; [ "$D" -gt 4 ] && D=4; \
    find {{quote(dir)}} -maxdepth "$D" \
        -not -path '*/.git*' -not -path '*/target*' -not -path '*/node_modules*' \
        | sort | head -n 120

# Find files by glob pattern: find <pattern> [dir=.] (e.g. "*.rs")
find pattern dir=".": (_check_dir dir)
    OUT=$(find {{quote(dir)}} -type f -name {{quote(pattern)}} \
        -not -path '*/.git*' -not -path '*/target*' -not -path '*/node_modules*' \
        | sort | head -n 80); \
    [ -n "$OUT" ] && printf '%s\n' "$OUT" || echo "(no matches)"

# ------------------------------------------------------------------------------
# Search & Reading
# ------------------------------------------------------------------------------

# Search regex or text pattern across workspace files: grep <pattern> [dir=.]
grep pattern dir=".": (_check_dir dir)
    if command -v rg >/dev/null 2>&1; then \
        OUT=$(rg -n --max-count 5 --max-filesize 256K \
            --glob '!.env*' --glob '!*.pem' --glob '!*.key' --glob '!credentials.json' \
            -- {{quote(pattern)}} {{quote(dir)}} | head -n 80 || true); \
    else \
        OUT=$(grep -rnE --exclude-dir={.git,target,node_modules} \
            --exclude={.env*,'*.pem','*.key',credentials.json} \
            -- {{quote(pattern)}} {{quote(dir)}} | head -n 80 || true); \
    fi; \
    [ -n "$OUT" ] && printf '%s\n' "$OUT" || echo "(no matches)"


# Read file lines: read <file> [start_line=1] [max_lines=120]
read file start_line="1" max_lines="120": (_deny_secret file) (_num start_line) (_num max_lines)
    if [ ! -f {{quote(file)}} ]; then echo "Error: file not found" >&2; exit 1; fi; \
    START={{start_line}}; COUNT={{max_lines}}; \
    END=$(( START + COUNT - 1 )); \
    nl -ba {{quote(file)}} | sed -n "${START},${END}p"

# Read the last N lines of a file (useful for logs): tail <file> [lines=80]
tail file lines="80": (_deny_secret file) (_num lines)
    if [ ! -f {{quote(file)}} ]; then echo "Error: file not found" >&2; exit 1; fi; \
    tail -n {{quote(lines)}} {{quote(file)}}


# ------------------------------------------------------------------------------
# Git Inspection
# ------------------------------------------------------------------------------

# Show short git status and diff stat: git-status [dir=.]
git-status dir=".": (_check_dir dir)
    git -C {{quote(dir)}} status -sb; \
    echo "---"; \
    git -C {{quote(dir)}} diff --stat | head -n 60

