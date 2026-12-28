use std::path::Path;
use std::process::Command;

use crate::Error;
use crate::helpers::split_doc;

//  //  //  //  //  //  //  //

/// A justfile recipe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recipe {
    /// Recipe name as accepted by `just` (e.g. `demo-arg`).
    pub name: String,
    /// Doc comment shown by `just --list`, or an empty string if absent.
    pub description: String,
}

/// List a justfile's recipes by asking `just` to list them:
///
/// ```text
/// just -f <path> --list --list-heading "" --list-prefix "" --unsorted --no-aliases
/// ```
///
/// Returns recipes sorted by name. Private recipes are already hidden by `just`;
/// recipe parameters are ignored (they are passed through to `just` at call time).
pub fn recipes(path: &Path) -> Result<Vec<Recipe>, Error> {
    log::debug!("just --list: {}", path.display());
    let output = Command::new("just")
        .arg("-f")
        .arg(path)
        .args([
            "--list",
            "--list-heading",
            "",
            "--list-prefix",
            "",
            "--unsorted",
            "--no-aliases",
        ])
        .output()?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        log::warn!("just --list failed for {}: {}", path.display(), stderr);
        return Err(Error::ListFailed {
            path: path.to_path_buf(),
            stderr,
        });
    }

    let text = String::from_utf8_lossy(&output.stdout);
    log::trace!("just --list output:\n{text}");
    let recipes = recipes_from_list(&text);
    log::debug!("found {} recipes in {}", recipes.len(), path.display());
    Ok(recipes)
}

/// Parse raw `just --list` lines (header `# doc` per line).
fn recipes_from_list(text: &str) -> Vec<Recipe> {
    let mut recipes = Vec::new();

    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        // separate header from `# doc` (quote-aware: `a="x # y"` is not a doc)
        let (header, description) = split_doc(line);
        let Some(name) = header.split_whitespace().next() else {
            continue;
        };

        recipes.push(Recipe {
            name: name.to_string(),
            description: description.to_string(),
        });
    }

    recipes.sort_by(|a, b| a.name.cmp(&b.name));
    recipes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recipes_from_list_parses_docs_and_sorts() {
        let list = "b # Print all\na x=\"hello world\" y=\"x # y\" # Real doc\n";
        let recipes = recipes_from_list(list);
        assert_eq!(
            recipes,
            vec![
                Recipe {
                    name: "a".to_string(),
                    description: "Real doc".to_string(),
                },
                Recipe {
                    name: "b".to_string(),
                    description: "Print all".to_string(),
                },
            ]
        );
    }

    #[test]
    fn recipes_from_list_keeps_variadic_and_no_doc() {
        let list = "hello who name='world' # Greet\nmany *args\n";
        let recipes = recipes_from_list(list);
        let names: Vec<&str> = recipes.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, vec!["hello", "many"]);
        assert_eq!(recipes[0].description, "Greet");
        assert_eq!(recipes[1].description, "");
    }

    #[test]
    fn recipes_from_list_ignores_blank_lines_and_extra_spaces() {
        let list = "\n   \nz   a=1   b=2   # Last\n\na # First\n";
        let recipes = recipes_from_list(list);
        let names: Vec<&str> = recipes.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, vec!["a", "z"]);
        assert_eq!(recipes[0].description, "First");
        assert_eq!(recipes[1].description, "Last");
    }
}
