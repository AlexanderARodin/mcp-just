use std::path::PathBuf;

/// Errors returned by this crate.
#[derive(Debug)]
pub enum Error {
    /// Failed to start `just` or wait for it.
    Io(std::io::Error),
    /// `just --list` exited non-zero.
    ListFailed { path: PathBuf, stderr: String },
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Io(e) => write!(f, "failed to run just: {e}"),
            Error::ListFailed { path, stderr } => {
                write!(f, "just --list failed for {}: {}", path.display(), stderr)
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(e) => Some(e),
            Error::ListFailed { .. } => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn io_error_display_and_source() {
        let err: Error = std::io::Error::new(std::io::ErrorKind::NotFound, "no such file").into();
        assert_eq!(err.to_string(), "failed to run just: no such file");
        assert!(std::error::Error::source(&err).is_some());
    }

    #[test]
    fn list_failed_display_and_source() {
        let err = Error::ListFailed {
            path: PathBuf::from("/tmp/demo.just"),
            stderr: "boom".to_string(),
        };
        assert_eq!(
            err.to_string(),
            "just --list failed for /tmp/demo.just: boom"
        );
        assert!(std::error::Error::source(&err).is_none());
    }
}
