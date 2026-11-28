//! The error type shared across crate boundaries.

use std::path::PathBuf;

/// Anything that can go wrong inside CodeMode.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The data directory cannot be derived because no home is set.
    #[error("cannot determine the data directory: neither CODEMODE_HOME nor HOME is set")]
    NoHome,

    /// A filesystem operation failed at a known path.
    #[error("i/o error at {path}: {source}")]
    Io {
        /// Path the operation was working on.
        path: PathBuf,
        /// Underlying operating-system error.
        #[source]
        source: std::io::Error,
    },
}

/// Convenience alias for results carrying [`Error`].
pub type Result<T> = std::result::Result<T, Error>;
