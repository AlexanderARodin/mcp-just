use super::*;
use std::path::Path;

#[test]
fn recipes_demo_justfile() {
    let path = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/demo-tools.just"
    ));
    let recipes = recipes(path).unwrap();
    let names: Vec<&str> = recipes.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(
        names,
        vec!["demo-arg", "demo-echo", "demo-private", "demo-variadic"]
    );
    assert_eq!(recipes[0].description, "Print param");
    assert_eq!(recipes[1].description, "Print 123");
    assert_eq!(recipes[2].description, "Invoke private");
    assert_eq!(recipes[3].description, "Print variadic");
    // private helper `_priv_recepy` must not be exposed
    assert!(!names.contains(&"_priv_recepy"));
}

#[test]
fn recipes_errors_on_missing_file() {
    let err = recipes(Path::new("/nonexistent/nope.just")).unwrap_err();
    assert!(err.to_string().contains("just --list failed"), "got: {err}");
}
