//! Minimal wrapper around the `just` command.
//!
//! - [`recipes`]: discover recipes (by asking `just --list`)
//! - [`run`]: execute a recipe with positional arguments
//!
//! Requires the `just` binary on `PATH`.
//!
//! ```no_run
//! use std::path::Path;
//!
//! let path = Path::new("Justfile");
//! let recipes = just_runner::recipes(path).unwrap();
//! if let Some(recipe) = recipes.first() {
//!     let out = just_runner::run(path, None, &recipe.name, &[]).unwrap();
//!     println!("{} (error: {})", out.text(), out.is_error);
//! }
//! ```

mod error;
mod execute;
mod helpers;
mod recipes;

#[cfg(test)]
mod tests;

pub use error::Error;
pub use execute::{RunOutput, run};
pub use recipes::{Recipe, recipes};
