# just-runner

Minimal Rust wrapper around the [`just`](https://github.com/casey/just) command: list recipes and run them with positional arguments.

Requires `just` on `PATH`.

## API

```rust
use std::path::Path;

let path = Path::new("Justfile");

// Recipes sorted by name (private recipes excluded)
let recipes = just_runner::recipes(path)?;
for r in &recipes {
    println!("{} — {}", r.name, r.description);
}

// Run a recipe: just -f <path> -- <recipe> <args...>
let out = just_runner::run(path, "demo-arg", &["hello"])?;
println!("{} (error: {})", out.text(), out.is_error);
```

- `recipes(path)` runs `just --list` and minimally parses each line into `Recipe { name, description }` (quote-aware doc split); private recipes are hidden by `just`, and recipe parameters are ignored.
- `run(path, recipe, args)` passes `args` straight as positional values to `just`; `just` itself validates arity and applies defaults.
- `RunOutput { stdout, stderr, exit_code, is_error }` — separate streams, exit code, and success flag; `text()` combines stdout + stderr. Recipe failures are normal results.
- `Error` — `Io` or `ListFailed { path, stderr }` (missing `just` binary vs. broken justfile).

## Logging

Uses the `log` facade: `debug` for command invocations/results, `trace` for raw output, `warn` on command failure. The host application chooses the logger backend; callers should not log `just` invocations themselves to avoid duplicates.

## Example

Interactive REPL using the bundled `assets/demo-tools.just` (debug logs go to stderr via `raalog`):

From the crate directory:

```bash
cargo run --example repl
```

```text
  demo-arg — Print param
  demo-echo — Print 123
  demo-private — Invoke private
  demo-variadic — Print variadic
> demo-arg hello
hello
> demo-variadic one two three
one two three
> quit
```

Non-interactive example that just lists the demo recipes and prints the result:

```bash
cargo run --example list_recipes
```

## Tests

```bash
cargo test
```
