use std::ffi::OsString;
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
pub fn run(
    justfile: &Path,
    working_directory: Option<&Path>,
    recipe: &str,
    args: &[&str],
) -> Result<RunOutput, Error> {
    let argv = build_argv(justfile, working_directory, recipe, args);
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
/// Paths stay `OsString` so non-UTF-8 paths survive unchanged.
fn build_argv(
    justfile: &Path,
    working_directory: Option<&Path>,
    recipe: &str,
    args: &[&str],
) -> Vec<OsString> {
    let mut argv = Vec::new();
    if let Some(dir) = working_directory {
        argv.push(OsString::from("--working-directory"));
        argv.push(dir.as_os_str().to_os_string());
    }
    argv.push(OsString::from("-f"));
    argv.push(justfile.as_os_str().to_os_string());
    argv.push(OsString::from("--"));
    argv.push(OsString::from(recipe));
    argv.extend(args.iter().map(OsString::from));
    argv
}

//  //  //  //  //  //  //  //
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_argv_uses_positional_values() {
        let argv = build_argv(
            Path::new("/tmp/demo.just"),
            Some(Path::new("/tmp/project")),
            "demo-arg",
            &["bob", "-x"],
        );
        assert_eq!(
            argv,
            vec![
                "--working-directory",
                "/tmp/project",
                "-f",
                "/tmp/demo.just",
                "--",
                "demo-arg",
                "bob",
                "-x"
            ]
        );
    }

    #[cfg(unix)]
    #[test]
    fn build_argv_preserves_non_utf8_paths() {
        use std::os::unix::ffi::OsStrExt;

        let justfile = Path::new(std::ffi::OsStr::from_bytes(b"/tmp/x\xff.just"));
        let argv = build_argv(justfile, Some(Path::new("/tmp/project")), "r", &[]);
        assert_eq!(argv[3].as_os_str().as_bytes(), b"/tmp/x\xff.just");
    }

    #[test]
    fn run_without_working_dir_uses_just_default() {
        let cwd = std::env::current_dir().unwrap();
        let dir = std::env::temp_dir();
        let plain = dir.join(format!("just-runner-pwd-{}.just", std::process::id()));
        let no_cd = dir.join(format!("just-runner-pwd-nocd-{}.just", std::process::id()));
        std::fs::write(&plain, "show:\n\t@pwd\n").unwrap();
        std::fs::write(&no_cd, "set no-cd := true\nshow:\n\t@pwd\n").unwrap();

        // No `--working-directory`: just defaults to the justfile's directory.
        let out = run(&plain, None, "show", &[]).unwrap();
        assert!(!out.is_error, "stderr: {}", out.stderr);
        assert_eq!(out.stdout.trim(), dir.display().to_string());

        // `no-cd` keeps the invocation cwd.
        let out = run(&no_cd, None, "show", &[]).unwrap();
        assert!(!out.is_error, "stderr: {}", out.stderr);
        assert_eq!(out.stdout.trim(), cwd.display().to_string());

        let _ = std::fs::remove_file(&plain);
        let _ = std::fs::remove_file(&no_cd);
    }

    #[test]
    fn build_argv_omits_working_directory_when_none() {
        let argv = build_argv(Path::new("/tmp/demo.just"), None, "demo-arg", &["bob"]);
        assert_eq!(
            argv,
            vec!["-f", "/tmp/demo.just", "--", "demo-arg", "bob"]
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
        let out = run(demo_path(), None, "demo-arg", &["hi there"]).unwrap();
        assert_eq!(out.stdout, "hi there\n");
        assert_eq!(out.stderr, "");
        assert_eq!(out.exit_code, Some(0));
        assert!(!out.is_error);
        assert_eq!(out.text(), "hi there\n");
    }

    #[test]
    fn run_passes_variadic_arguments() {
        let out = run(demo_path(), None, "demo-variadic", &["a", "b", "c"]).unwrap();
        assert_eq!(out.stdout, "a b c\n");
        assert_eq!(out.stderr, "");
        assert_eq!(out.exit_code, Some(0));
        assert!(!out.is_error);

        // `*params` accepts zero arguments too
        let out = run(demo_path(), None, "demo-variadic", &[]).unwrap();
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
        let out = run(demo_path(), None, "demo-arg", &[]).unwrap();
        assert_eq!(out.stdout, "\n");
        assert!(!out.is_error);
    }

    #[test]
    fn run_arity_error_is_is_error() {
        let out = run(demo_path(), None, "demo-arg", &["a", "b"]).unwrap();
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
        let out = run(demo_path(), None, "demo-arg", &["--help"]).unwrap();
        assert_eq!(out.stdout, "--help\n");
        assert!(!out.is_error);

        let out = run(demo_path(), None, "demo-arg", &["-f"]).unwrap();
        assert_eq!(out.stdout, "-f\n");
        assert!(!out.is_error);
    }

    #[test]
    fn run_reports_recipe_failure_as_is_error() {
        let out = run(demo_path(), None, "no-such-recipe", &[]).unwrap();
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
