mod cli;
use clap::Parser;

#[allow(unused_imports)]
use raalog::{debug, error, info, trace, warn};
use std::result::Result;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let lg = log_init()?;

    // temporary: prove log_path() resolves where expected
    info!("log file: {}", log_path().display());

    let cli = cli::CliArgs::parse();

    if cli.debug {
        lg.set_file_and_stderr_mode(&log_path())?;
    } else {
        lg.set_file_mode(&log_path())?;
    }

    info!("\n.\n----->\n############");
    {
        match &cli.justfile {
            Some(path) => info!("justfile: {}", path.display()),
            None => warn!("no --justfile given: serving zero tools"),
        }

        // Cli -> mcp_just_core::Config: plain copy for now (we will improve it later).
        let cfg = mcp_just_core::Config {
            justfile: cli.justfile.clone(),
            auto_check: cli.auto_check,
        };
        mcp_just_core::run(&cfg)?;
    }
    info!("############\n<-----\n.\n ");
    Ok(())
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
