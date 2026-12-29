mod cli;
use clap::Parser;

#[allow(unused_imports)]
use raalog::{debug, error, info, trace, warn};
use std::result::Result;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let lg = log_init()?;

    let cli = cli::CliArgs::parse();

    if cli.debug {
        lg.set_file_and_stderr_mode(log_path())?;
    } else {
        lg.set_file_mode(log_path())?;
    }

    // Resolve where recipes will run: explicit flag, otherwise the server's cwd.
    let working_directory = match cli.working_directory.as_deref() {
        Some(dir) => dir.to_path_buf(),
        None => std::env::current_dir()?,
    };
    log_paths(cli.justfile.as_deref(), &working_directory);

    info!("\n.\n----->\n############");
    {
        // Cli -> mcp_just_core::Config: plain copy for now (we will improve it later).
        let cfg = mcp_just_core::Config {
            justfile: cli.justfile.clone(),
            working_directory,
        };
        mcp_just_core::run(&cfg)?;
    }
    info!("############\n<-----\n.\n ");
    Ok(())
}

//  //  //  //  //  //  //  //
/// One startup log block showing every directory that can affect justfile lookup
/// and recipe execution. Log-only: the configured path is never rewritten.
fn log_paths(justfile: Option<&std::path::Path>, working_directory: &std::path::Path) {
    let cwd = std::env::current_dir();
    let cwd_text = cwd
        .as_deref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|e| format!("<unavailable: {e}>"));
    let project_text = working_directory.display();
    let text = match justfile {
        None => format!(
            "startup paths:\n  cwd: {cwd_text}\n  recipes run in: {project_text}\n  justfile: <none> (serving zero tools)"
        ),
        Some(given) => {
            let joined = if given.is_absolute() {
                given.to_path_buf()
            } else {
                cwd.as_deref()
                    .map(|c| c.join(given))
                    .unwrap_or_else(|_| given.to_path_buf())
            };
            let resolved = std::fs::canonicalize(&joined)
                .map(|p| p.display().to_string())
                .unwrap_or_else(|_| format!("{} (not resolvable)", joined.display()));
            let dir = joined
                .parent()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| ".".to_string());
            format!(
                "startup paths:\n  cwd: {cwd_text}\n  recipes run in: {project_text}\n  justfile (given): {}\n  justfile (resolved): {resolved}\n  justfile dir: {dir} (where the justfile lives)",
                given.display()
            )
        }
    };
    debug!("{text}");
}

//  //  //  //  //  //  //  //
fn log_init() -> Result<&'static raalog::RaaLogger, Box<dyn std::error::Error>> {
    let lg = raalog::init()?
        .set_stderr_mode()
        .set_level(raalog::LevelFilter::Trace)
        .set_id(format!("PPID={}", parent_pid()));
    set_panic_hook();
    Ok(lg)
}

//  //  //  //  //  //  //  //
fn log_path() -> std::path::PathBuf {
    // Log file next to the binary, named after it: <binary-dir>/<binary-stem>.log
    let exe = std::env::current_exe().unwrap_or_else(|_| std::path::PathBuf::from("mcp-just"));
    let stem = exe.file_stem().unwrap_or_default().to_string_lossy();
    exe.with_file_name(format!("{stem}.log"))
}

//  //  //  //  //  //  //  //
fn parent_pid() -> u32 {
    // Linux: PPid line in /proc/self/status
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("PPid:"))
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|v| v.parse().ok())
        })
        .unwrap_or(0)
}

//  //  //  //  //  //  //  //
fn set_panic_hook() {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        error!("############\nFATAL!\n{}\n<-----\n.\n ", info);
        hook(info);
    }));
}
