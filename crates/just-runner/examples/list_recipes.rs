//! Call `recipes` on the crate-local demo justfile and print the result.
//!
//! Run from the crate directory with:
//!     cargo run --example list_recipes

use std::path::Path;

use just_runner::recipes;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    raalog::init()?
        .set_stderr_mode()
        .set_level(raalog::LevelFilter::Debug);

    let path = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/demo-tools.just"
    ));

    let recipes = recipes(path)?;
    println!("{recipes:#?}");

    Ok(())
}
