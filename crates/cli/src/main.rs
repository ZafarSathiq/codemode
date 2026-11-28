//! The `codemode` binary.
//!
//! One executable, one entrypoint per way a host invokes it: the MCP server,
//! the hook path, and the administrative commands. The hook path is kept free
//! of the async runtime so that a per-tool-call hook stays in the millisecond
//! range.

#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use tracing_subscriber::EnvFilter;

#[derive(Debug, Parser)]
#[command(
    name = "codemode",
    version = codemode_core::VERSION,
    about = "Code intelligence and context economy for coding agents",
    long_about = None
)]
struct Cli {
    #[command(subcommand)]
    mode: Mode,
}

#[derive(Debug, Subcommand)]
enum Mode {
    /// Serve the MCP tool surface over stdio.
    Mcp,

    /// Run one host hook event, reading a JSON document from stdin.
    Hook {
        /// Event name, for example `pre-tool`.
        event: String,
    },

    /// Index a file, directory, or URL.
    Index {
        /// What to index; defaults to the current directory.
        target: Option<PathBuf>,
    },

    /// Report installation, project, and language-server health.
    Doctor,

    /// Report context savings.
    Stats,

    /// Delete stored sources, events, or a whole project index.
    Purge,

    /// Check for and install a newer release.
    Upgrade,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    init_tracing();

    match run(cli.mode) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("codemode: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run(mode: Mode) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    match mode {
        Mode::Mcp => serve_mcp(),
        Mode::Hook { event } => Err(planned("hook", 16, Some(&event))),
        Mode::Index { .. } => Err(planned("index", 11, None)),
        Mode::Doctor => Err(planned("doctor", 19, None)),
        Mode::Stats => Err(planned("stats", 17, None)),
        Mode::Purge => Err(planned("purge", 19, None)),
        Mode::Upgrade => Err(planned("upgrade", 24, None)),
    }
}

/// Serves the MCP protocol on stdin/stdout.
fn serve_mcp() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;

    runtime.block_on(codemode_mcp::serve_stdio())
}

/// Reports a command that is planned but not implemented yet.
fn planned(mode: &str, pr: u8, detail: Option<&str>) -> Box<dyn std::error::Error + Send + Sync> {
    let detail = detail.map_or_else(String::new, |d| format!(" ({d})"));

    std::io::Error::other(format!(
        "`{mode}`{detail} is not implemented yet; it lands in PR #{pr}"
    ))
    .into()
}

/// Configures logging to stderr, never to the protocol stream.
fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("warn"));

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .init();
}
