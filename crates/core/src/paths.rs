//! Filesystem locations owned by CodeMode.
//!
//! Per-project state lives under a single root so that a worktree can be
//! removed without touching any other project. Nothing is written into the
//! user's repository from this module.

use std::path::{Path, PathBuf};

use crate::error::{Error, Result};

/// Root of all CodeMode state on this machine.
#[derive(Debug, Clone)]
pub struct Paths {
    root: PathBuf,
}

impl Paths {
    /// Locations derived from the environment.
    ///
    /// `CODEMODE_HOME` wins when set; otherwise `XDG_DATA_HOME/codemode`,
    /// falling back to `~/.local/share/codemode`.
    pub fn from_env() -> Result<Self> {
        // an explicit override always wins
        if let Some(home) = std::env::var_os("CODEMODE_HOME") {
            return Ok(Self::at(home));
        }

        // XDG data directory, or the conventional fallback below it
        let base = match std::env::var_os("XDG_DATA_HOME") {
            Some(dir) => PathBuf::from(dir),
            None => std::env::var_os("HOME")
                .map(|home| PathBuf::from(home).join(".local").join("share"))
                .ok_or(Error::NoHome)?,
        };

        Ok(Self::at(base.join("codemode")))
    }

    /// Locations rooted at an explicit directory.
    pub fn at(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// The root all other paths are derived from.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Directory holding the state of one project.
    pub fn project_dir(&self, project_id: &str) -> PathBuf {
        self.root.join("projects").join(project_id)
    }

    /// The SQLite index of one project.
    pub fn index_db(&self, project_id: &str) -> PathBuf {
        self.project_dir(project_id).join("index.db")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_paths_are_derived_from_the_root() {
        let paths = Paths::at("/state");

        assert_eq!(
            paths.project_dir("abc"),
            PathBuf::from("/state/projects/abc")
        );
        assert_eq!(
            paths.index_db("abc"),
            PathBuf::from("/state/projects/abc/index.db")
        );
    }

    #[test]
    fn explicit_root_is_kept_verbatim() {
        let paths = Paths::at("/tmp/codemode");

        assert_eq!(paths.root(), Path::new("/tmp/codemode"));
    }
}
