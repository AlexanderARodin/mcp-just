use clap::Parser;

//  //  //  //  //  //  //  //
#[derive(Parser, Debug)]
#[command(version, about)]
pub struct CliArgs {
    /// Path to justfile
    #[arg(long)]
    pub justfile: Option<std::path::PathBuf>,

    /// Enable debug output
    #[arg(long, default_value_t = false)]
    pub debug: bool,
}
