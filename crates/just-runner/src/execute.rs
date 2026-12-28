use std::path::Path;
use std::process::Command;

use crate::Error;

//  //  //  //  //  //  //  //

/// Output of a recipe run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunOutput {
    pub stdout: String,
    pub stderr: String,
    /// Process exit code, if the process was terminated normally.
    pub exit_code: Option<i32>,
    pub is_error: bool,
}

impl RunOutput {
    /// Stdout followed by stderr, as a single string.
    pub fn text(&self) -> String {
        let mut text = self.stdout.clone();
        text.push_str(&self.stderr);
        text
    }
}

/// Run a recipe with `just` and return its output.
/// Err means `just` could not be started or waited for; recipe failures are
/// normal results with `is_error: true`.
pub fn run(justfile: &Path, recipe: &str, args: &[&str]) -> Result<RunOutput, Error> {
    let argv = build_argv(justfile, recipe, args);
    log::debug!("exec: just {argv:?}");
    let output = Command::new("just").args(&argv).output()?;

    let out = RunOutput {
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        exit_code: output.status.code(),
        is_error: !output.status.success(),
    };
    log::debug!("just {} exited: status={}", recipe, output.status);
    log::trace!(
        "just {} stdout:\n{}\nstderr:\n{}",
        recipe,
        out.stdout,
        out.stderr
    );
    Ok(out)
}

/// Build the argv for `just` from a recipe name and positional values.
fn build_argv(justfile: &Path, recipe: &str, args: &[&str]) -> Vec<String> {
    let mut argv = vec![
        "-f".to_string(),
        justfile.display().to_string(),
        "--".to_string(),
        recipe.to_string(),
    ];
    argv.extend(args.iter().map(|a| a.to_string()));
    argv
}

//  //  //  //  //  //  //  //
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_argv_uses_positional_values() {
        let argv = build_argv(Path::new("/tmp/demo.just"), "demo-arg", &["bob", "-x"]);
        assert_eq!(
            argv,
            vec!["-f", "/tmp/demo.just", "--", "demo-arg", "bob", "-x"]
        );
    }

    fn demo_path() -> &'static Path {
        Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/demo-tools.just"
        ))
    }

    #[test]
    fn run_executes_recipe() {
        let out = run(demo_path(), "demo-arg", &["hi there"]).unwrap();
        assert_eq!(out.stdout, "hi there\n");
        assert_eq!(out.stderr, "");
        assert_eq!(out.exit_code, Some(0));
        assert!(!out.is_error);
        assert_eq!(out.text(), "hi there\n");
    }

    #[test]
    fn run_passes_variadic_arguments() {
        let out = run(demo_path(), "demo-variadic", &["a", "b", "c"]).unwrap();
        assert_eq!(out.stdout, "a b c\n");
        assert_eq!(out.stderr, "");
        assert_eq!(out.exit_code, Some(0));
        assert!(!out.is_error);

        // `*params` accepts zero arguments too
        let out = run(demo_path(), "demo-variadic", &[]).unwrap();
        assert_eq!(out.stdout, "\n");
        assert!(!out.is_error);
    }

    #[test]
    fn run_output_text_combines_stdout_then_stderr() {
        let out = RunOutput {
            stdout: "out\n".to_string(),
            stderr: "err\n".to_string(),
            exit_code: Some(2),
            is_error: true,
        };
        assert_eq!(out.text(), "out\nerr\n");

        let ok = RunOutput {
            stdout: "only\n".to_string(),
            stderr: String::new(),
            exit_code: Some(0),
            is_error: false,
        };
        assert_eq!(ok.text(), "only\n");
    }

    #[test]
    fn run_uses_default_for_omitted_param() {
        let out = run(demo_path(), "demo-arg", &[]).unwrap();
        assert_eq!(out.stdout, "\n");
        assert!(!out.is_error);
    }

    #[test]
    fn run_arity_error_is_is_error() {
        let out = run(demo_path(), "demo-arg", &["a", "b"]).unwrap();
        assert!(out.is_error);
        assert_ne!(out.exit_code, Some(0));
        // extra positional words are treated by `just` as additional recipes
        assert!(
            !out.stderr.is_empty(),
            "expected just to explain the failure"
        );
    }

    #[test]
    fn run_passes_flag_like_args_literally() {
        let out = run(demo_path(), "demo-arg", &["--help"]).unwrap();
        assert_eq!(out.stdout, "--help\n");
        assert!(!out.is_error);

        let out = run(demo_path(), "demo-arg", &["-f"]).unwrap();
        assert_eq!(out.stdout, "-f\n");
        assert!(!out.is_error);
    }

    #[test]
    fn run_reports_recipe_failure_as_is_error() {
        let out = run(demo_path(), "no-such-recipe", &[]).unwrap();
        assert!(out.is_error);
        assert_ne!(out.exit_code, Some(0));
        assert!(out.stdout.is_empty());
        assert!(
            out.stderr.to_lowercase().contains("no-such-recipe"),
            "got: {}",
            out.stderr
        );
        assert_eq!(out.text(), out.stderr);
    }
}
