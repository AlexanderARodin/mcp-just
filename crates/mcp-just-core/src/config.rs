//! Everything the server needs to know, assembled by the caller (the binary
//! translates CLI args into this; the crate itself stays clap-free).

use std::path::PathBuf;

//  //  //  //  //  //  //  //
/// Server configuration: the attached justfile (plus future behavior knobs).
/// Plain public fields — transparent state, no builder yet. Future knobs
/// (recipe timeout, strict jsonrpc validation, ...) are added as fields here.
#[derive(Debug, Clone)]
pub struct Config {
    /// Justfile whose recipes are exposed as tools. `None` = start without
    /// one: valid server, zero tools. A *bad* path is still an error.
    pub justfile: Option<PathBuf>,
    /// Directory where recipes run, passed to `just` as `--working-directory`.
    pub working_directory: PathBuf,
}
