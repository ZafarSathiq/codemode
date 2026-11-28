//! MCP surface of CodeMode.
//!
//! The server is deliberately stateless: every call derives what it needs from
//! its arguments, so parallel agents in separate worktrees never share state.
//! Tools are registered here as they land; the transport is stdio only.

#![forbid(unsafe_code)]

use rmcp::{ServerHandler, ServiceExt, tool_handler, tool_router};

/// CodeMode's MCP server.
///
/// Holds no project state. Tool implementations arrive in later changes; the
/// server answers `initialize` and `tools/list` from the first release so that
/// hosts can be wired up before the tools exist.
#[derive(Debug, Clone, Default)]
pub struct CodeModeServer;

impl CodeModeServer {
    /// A server with no tools yet.
    pub fn new() -> Self {
        Self
    }
}

#[tool_router(allow_empty)]
impl CodeModeServer {}

#[tool_handler(
    name = "codemode",
    instructions = "Code intelligence and context economy for coding agents."
)]
impl ServerHandler for CodeModeServer {}

/// Serves the MCP protocol on stdin/stdout until the client disconnects.
///
/// Diagnostics must never go to stdout: that stream carries the protocol.
pub async fn serve_stdio() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let server = CodeModeServer::new()
        .serve((tokio::io::stdin(), tokio::io::stdout()))
        .await?;

    server.waiting().await?;

    Ok(())
}
