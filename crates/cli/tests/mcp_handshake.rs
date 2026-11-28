//! End-to-end check of the MCP handshake over stdio.
//!
//! The host-facing contract of this change is that a client can initialize the
//! server and list its tools; this test exercises exactly that, through the
//! real binary.

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

const INITIALIZE: &str = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"0"}}}"#;
const INITIALIZED: &str = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
const LIST_TOOLS: &str = r#"{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}"#;

#[test]
fn server_announces_itself_and_lists_its_tools() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_codemode"))
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("codemode mcp starts");

    {
        let stdin = child.stdin.as_mut().expect("stdin is piped");

        for line in [INITIALIZE, INITIALIZED, LIST_TOOLS] {
            writeln!(stdin, "{line}").expect("write request");
        }
    }

    // closing stdin ends the session
    drop(child.stdin.take());

    let stdout = child.stdout.take().expect("stdout is piped");
    let mut replies = BufReader::new(stdout).lines();

    let initialize = replies.next().expect("initialize reply").expect("read");
    assert!(
        initialize.contains(r#""name":"codemode""#),
        "server did not identify itself: {initialize}"
    );

    let tools = replies.next().expect("tools/list reply").expect("read");
    assert!(
        tools.contains(r#""tools":[]"#),
        "server did not answer tools/list: {tools}"
    );

    let status = child.wait().expect("server exits");
    assert!(status.success(), "server exited with {status}");
}
