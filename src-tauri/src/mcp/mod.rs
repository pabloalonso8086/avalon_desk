//! Avalon MCP server: lets the Claude Code launched from a terminal (option "claude" of
//! the terminal menu) read the workspace of the project and plan work in Avalon (epics and
//! macros in Triage with the draft of their specs as notes).
//!
//! Streamable HTTP transport of MCP, reduced to what Claude Code needs: JSON-RPC with
//! `POST /mcp`, one JSON response per request (no SSE stream, no sessions). It listens on
//! `127.0.0.1` on a free port chosen at start-up. Each launch gets a token that fixes its
//! scope (project and repo); it goes in `mcp.json` of the workspace folder
//! (`claude_launch.rs`), which Claude Code reads with `--mcp-config`.

pub mod http;
mod rpc;
pub mod tools;

use std::collections::hash_map::RandomState;
use std::collections::HashMap;
use std::hash::{BuildHasher, Hasher};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Manager};

pub use tools::Scope;

/// Path of the endpoint.
const ENDPOINT: &str = "/mcp";
/// A connection that sends nothing for this long is closed.
const READ_TIMEOUT: Duration = Duration::from_secs(30);

/// Where Claude Code connects: URL and `Authorization` header.
pub struct McpAccess {
    pub url: String,
    pub token: String,
}

/// State of the server: its port (once listening) and the tokens given to the launches.
#[derive(Default)]
pub struct McpServer {
    port: OnceLock<u16>,
    tokens: Mutex<HashMap<String, Scope>>,
}

impl McpServer {
    /// Access for a terminal of `repo_id` in `project_id`. The token is the same for every
    /// launch of that scope while Avalon runs. `None`: the server is not listening.
    pub fn access(&self, project_id: i64, repo_id: i64) -> Option<McpAccess> {
        let port = *self.port.get()?;
        let scope = Scope { project_id, repo_id };
        let mut tokens = self.tokens.lock().ok()?;
        let token = match tokens.iter().find(|(_, value)| **value == scope) {
            Some((token, _)) => token.clone(),
            None => {
                let token = new_token();
                tokens.insert(token.clone(), scope);
                token
            }
        };
        Some(McpAccess { url: format!("http://127.0.0.1:{port}{ENDPOINT}"), token })
    }

    fn scope(&self, token: &str) -> Option<Scope> {
        self.tokens.lock().ok()?.get(token).copied()
    }
}

/// Starts listening. If the port cannot be opened, Claude Code is launched without the MCP.
pub fn start(app: AppHandle) {
    let listener = match TcpListener::bind(("127.0.0.1", 0)) {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("avalon mcp: could not listen: {error}");
            return;
        }
    };
    let Ok(address) = listener.local_addr() else {
        return;
    };
    let _ = app.state::<McpServer>().port.set(address.port());
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let app = app.clone();
            thread::spawn(move || serve(&app, stream));
        }
    });
}

fn serve(app: &AppHandle, stream: TcpStream) {
    let _ = stream.set_read_timeout(Some(READ_TIMEOUT));
    let request = match http::read_request(&stream) {
        Ok(Some(request)) => request,
        Ok(None) => return,
        Err(_) => {
            let _ = http::write_response(&stream, 400, "");
            return;
        }
    };
    let (status, body) = respond(app, &request);
    let _ = http::write_response(&stream, status, &body);
}

/// Status and body of the response to one request.
fn respond(app: &AppHandle, request: &http::Request) -> (u16, String) {
    // A web page could reach localhost from the browser: only local origins.
    if let Some(origin) = request.header("origin") {
        if !is_local_origin(origin) {
            return (403, String::new());
        }
    }
    if request.path != ENDPOINT {
        return (404, String::new());
    }
    if request.method != "POST" {
        return (405, String::new());
    }
    let server = app.state::<McpServer>();
    let scope = request
        .header("authorization")
        .and_then(|value| value.strip_prefix("Bearer "))
        .and_then(|token| server.scope(token.trim()));
    let Some(scope) = scope else {
        return (401, String::new());
    };
    match rpc::handle(app, scope, &request.body) {
        rpc::Reply::Response(value) => (200, value.to_string()),
        rpc::Reply::Accepted => (202, String::new()),
        rpc::Reply::Invalid(value) => (400, value.to_string()),
    }
}

fn is_local_origin(origin: &str) -> bool {
    let rest = origin.split("://").nth(1).unwrap_or("");
    if rest.starts_with("[::1]") {
        return true;
    }
    let host = rest.split(['/', ':']).next().unwrap_or("");
    matches!(host, "127.0.0.1" | "localhost")
}

/// Random token without a crate: hashers seeded by the OS, the time and a counter.
fn new_token() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let count = COUNTER.fetch_add(1, Ordering::Relaxed);
    (0..2u8)
        .map(|part| {
            let mut hasher = RandomState::new().build_hasher();
            hasher.write_u128(nanos);
            hasher.write_u64(count);
            hasher.write_u8(part);
            format!("{:016x}", hasher.finish())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_long_and_different() {
        let first = new_token();
        assert_eq!(first.len(), 32);
        assert_ne!(first, new_token());
    }

    #[test]
    fn only_local_origins() {
        assert!(is_local_origin("http://localhost:3000"));
        assert!(is_local_origin("http://127.0.0.1"));
        assert!(!is_local_origin("https://example.com"));
        assert!(!is_local_origin("http://localhost.example.com"));
    }

    #[test]
    fn one_token_per_scope() {
        let server = McpServer::default();
        assert!(server.access(1, 2).is_none());
        server.port.set(4000).unwrap();
        let first = server.access(1, 2).unwrap();
        assert_eq!(first.url, "http://127.0.0.1:4000/mcp");
        assert_eq!(server.access(1, 2).unwrap().token, first.token);
        assert_ne!(server.access(1, 3).unwrap().token, first.token);
        assert_eq!(server.scope(&first.token), Some(Scope { project_id: 1, repo_id: 2 }));
    }
}
