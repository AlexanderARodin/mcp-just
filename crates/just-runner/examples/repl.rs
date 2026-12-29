//! Tiny interactive REPL over the crate-local demo justfile.
//!
//! Run from the crate directory with:
//!     cargo run --example repl
//!
//! Type `list` to show recipes, `<recipe> [args...]` to run one,
//! `quit` (or Ctrl-D) to exit.

use std::io::{self, Write};
use std::path::Path;

use just_runner::{Recipe, recipes, run};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    raalog::init()?
        .set_stderr_mode()
        .set_level(raalog::LevelFilter::Debug);

    let path = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/demo-tools.just"
    ));
    let recipes = recipes(path)?;

    print_recipes(&recipes);
    println!("Type `list` to show recipes, `<recipe> [args...]` to run, `quit` to exit.");

    let mut line = String::new();
    loop {
        print!("> ");
        io::stdout().flush()?;
        line.clear();
        if io::stdin().read_line(&mut line)? == 0 {
            break;
        }
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        match line {
            "quit" | "exit" => break,
            "list" | "ls" => print_recipes(&recipes),
            _ => {
                let mut parts = line.split_whitespace();
                let recipe = parts.next().unwrap();
                let args: Vec<&str> = parts.collect();
                match run(path, None, recipe, &args) {
                    Ok(out) => {
                        print!("{}", out.stdout);
                        eprint!("{}", out.stderr);
                        if out.is_error {
                            eprintln!("(recipe failed)");
                        }
                    }
                    Err(e) => eprintln!("{e}"),
                }
            }
        }
    }
    Ok(())
}

fn print_recipes(recipes: &[Recipe]) {
    for r in recipes {
        println!("  {} — {}", r.name, r.description);
    }
}
