//! Static info about this server instance, resolved once at startup.

use std::path::Path;

//  //  //  //  //  //  //  //
/// The name combines the binary and the attached justfile so that several
/// profiles of the same server are distinguishable in the host UI:
///     mcp-just [demo-tools]
#[derive(Debug, Clone)]
pub struct ServerInfo {
    pub(crate) name: String,
    pub(crate) version: &'static str,
    /// Whether a justfile is attached; drives the `initialize` hint when not.
    pub(crate) has_justfile: bool,
}

impl ServerInfo {
    pub fn new(justfile: Option<&Path>) -> Self {
        // Binary side: real executable name (survives renames/symlinks),
        // falling back to the compile-time package name.
        let bin = std::env::current_exe()
            .ok()
            .and_then(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()))
            .unwrap_or_else(|| env!("CARGO_PKG_NAME").to_string());

        // Justfile side: file stem of the attached justfile.
        let profile = match justfile {
            None => "none".to_string(),
            Some(p) => p
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| "default".to_string()),
        };

        Self {
            name: format!("{bin} [{profile}]"),
            version: env!("CARGO_PKG_VERSION"),
            has_justfile: justfile.is_some(),
        }
    }
}
