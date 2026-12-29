use clap::Parser;

//  //  //  //  //  //  //  //
#[derive(Parser, Debug)]
#[command(version, about)]
pub struct CliArgs {
    /// Path to justfile
    #[arg(long)]
    pub justfile: Option<std::path::PathBuf>,

    /// Directory where recipes run (defaults to the current directory)
    #[arg(long, value_name = "DIR")]
    pub working_directory: Option<std::path::PathBuf>,

    /// Enable debug output
    #[arg(long, default_value_t = false)]
    pub debug: bool,
}
