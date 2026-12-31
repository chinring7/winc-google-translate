//! The process of a Winc code plugin.
//!
//! Winc starts this program the first time the plugin is needed and talks to it with JSON-RPC
//! 2.0 over standard input and output. Every message is a Content-Length header, a blank line
//! and a JSON body, the same framing as the Language Server Protocol. Text written to standard
//! error appears in the plugin's output log ("Show Output" in the command palette).

use std::io::{self, BufRead, Write};

use serde_json::{Value, json};

/// Reads one message, or returns `None` when Winc closes standard input.
fn read_message(input: &mut impl BufRead) -> Option<Value> {
    let mut length = None;
    loop {
        let mut line = String::new();
        if input.read_line(&mut line).ok()? == 0 {
            return None;
        }
        let line = line.trim();
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.trim().eq_ignore_ascii_case("content-length")
        {
            length = value.trim().parse().ok();
        }
    }
    let mut body = vec![0; length.filter(|&size| size <= 32 * 1024 * 1024)?];
    input.read_exact(&mut body).ok()?;
    serde_json::from_slice(&body).ok()
}

fn write(mut message: Value) {
    message["jsonrpc"] = json!("2.0");
    let body = message.to_string();
    let mut out = io::stdout().lock();
    let _ = write!(out, "Content-Length: {}\r\n\r\n{body}", body.len());
    let _ = out.flush();
}

/// Handles one message from Winc. Returns `false` when the process should exit.
fn handle(message: &Value) -> bool {
    let Some(method) = message["method"].as_str() else {
        // An answer to a request this process sent.
        return true;
    };
    match method {
        "winc/exit" => return false,
        _ => {
            if let Some(id) = message.get("id") {
                let error =
                    json!({ "code": -32601, "message": format!("{method} is not handled") });
                write(json!({ "id": id, "error": error }));
            }
        }
    }
    true
}

pub fn serve() -> std::process::ExitCode {
    let mut input = io::stdin().lock();
    while let Some(message) = read_message(&mut input) {
        if !handle(&message) {
            break;
        }
    }
    std::process::ExitCode::SUCCESS
}
