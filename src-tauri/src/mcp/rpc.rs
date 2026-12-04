//! JSON-RPC messages of MCP: `initialize`, `ping`, `tools/list` and `tools/call`.

use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager};

use super::tools::{self, Outcome, Scope};
use crate::commands::Database;
use crate::notes::Notes;

/// Event sent to the views when a tool created or changed items, so they reload them.
pub const ITEMS_CHANGED_EVENT: &str = "items-changed";

/// Versions of the protocol the server speaks, newest first.
const PROTOCOL_VERSIONS: &[&str] = &["2025-06-18", "2025-03-26", "2024-11-05"];

/// Instructions for Claude, in Spanish like the workspace map.
const INSTRUCTIONS: &str = "Servidor de Avalon, el gestor de proyectos de este workspace. \
    Úsalo para consultar los repositorios del proyecto (list_workspace) y para planificar trabajo \
    en otros repositorios: no los modifiques, crea una macro en Triage por repositorio (create_macro) \
    con el borrador de sus specs en las notas, agrupadas en una épica si forman una misma funcionalidad. \
    Una persona revisará esas macros en Avalon y decidirá cuándo convertirlas en cambios de Faro.";

pub enum Reply {
    /// 200 with a JSON-RPC response.
    Response(Value),
    /// 202 without body: a notification or a response of the client.
    Accepted,
    /// 400 with a JSON-RPC error.
    Invalid(Value),
}

/// Handles the body of a request with the tools of `scope`.
pub fn handle(app: &AppHandle, scope: Scope, body: &[u8]) -> Reply {
    dispatch(body, |name, args| {
        let outcome = {
            let db = app.state::<Database>();
            let conn = db.0.lock().map_err(|e| e.to_string())?;
            tools::call(&conn, &app.state::<Notes>(), scope, name, args)?
        };
        if outcome.changed {
            let _ = app.emit(ITEMS_CHANGED_EVENT, json!({ "project_id": scope.project_id }));
        }
        Ok(outcome)
    })
}

/// Answers one message. `call_tool` runs the tools (the database is behind it).
fn dispatch(body: &[u8], call_tool: impl FnOnce(&str, &Value) -> Result<Outcome, String>) -> Reply {
    let Ok(message) = serde_json::from_slice::<Value>(body) else {
        return Reply::Invalid(error(Value::Null, -32700, "Parse error"));
    };
    if !message.is_object() {
        return Reply::Invalid(error(Value::Null, -32600, "Only single JSON-RPC messages are supported"));
    }
    let Some(method) = message.get("method").and_then(Value::as_str) else {
        // A response of the client (we never send requests to it).
        return Reply::Accepted;
    };
    let Some(id) = message.get("id").cloned() else {
        // Notification (`notifications/initialized`, `notifications/cancelled`…).
        return Reply::Accepted;
    };
    let params = message.get("params").cloned().unwrap_or(Value::Null);
    let response = match method {
        "initialize" => result(id, initialize(&params)),
        "ping" => result(id, json!({})),
        "tools/list" => result(id, json!({ "tools": tools::definitions() })),
        "tools/call" => {
            let Some(name) = params.get("name").and_then(Value::as_str) else {
                return Reply::Response(error(id, -32602, "Missing tool name"));
            };
            let empty = json!({});
            let args = params.get("arguments").filter(|args| args.is_object()).unwrap_or(&empty);
            result(id, tool_result(call_tool(name, args)))
        }
        _ => error(id, -32601, &format!("Method not found: {method}")),
    };
    Reply::Response(response)
}

fn initialize(params: &Value) -> Value {
    let asked = params.get("protocolVersion").and_then(Value::as_str);
    let version = asked.filter(|asked| PROTOCOL_VERSIONS.contains(asked)).unwrap_or(PROTOCOL_VERSIONS[0]);
    json!({
        "protocolVersion": version,
        "capabilities": { "tools": { "listChanged": false } },
        "serverInfo": { "name": "avalon", "version": env!("CARGO_PKG_VERSION") },
        "instructions": INSTRUCTIONS,
    })
}

/// Result of `tools/call`: the data as JSON text, or the error with `isError`.
fn tool_result(outcome: Result<Outcome, String>) -> Value {
    match outcome {
        Ok(outcome) => {
            let text = serde_json::to_string_pretty(&outcome.value).unwrap_or_default();
            json!({ "content": [{ "type": "text", "text": text }], "isError": false })
        }
        Err(message) => json!({ "content": [{ "type": "text", "text": message }], "isError": true }),
    }
}

fn result(id: Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn error(id: Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn response(body: Value) -> Value {
        let no_tools = |_: &str, _: &Value| -> Result<Outcome, String> { Err("no tools".into()) };
        match dispatch(body.to_string().as_bytes(), no_tools) {
            Reply::Response(value) | Reply::Invalid(value) => value,
            Reply::Accepted => Value::Null,
        }
    }

    #[test]
    fn negotiates_the_protocol_version() {
        let known = response(json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-03-26" } }));
        assert_eq!(known["result"]["protocolVersion"], "2025-03-26");
        assert_eq!(known["result"]["serverInfo"]["name"], "avalon");
        let unknown = response(json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "1999-01-01" } }));
        assert_eq!(unknown["result"]["protocolVersion"], PROTOCOL_VERSIONS[0]);
    }

    #[test]
    fn notifications_get_no_response() {
        let body = json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }).to_string();
        assert!(matches!(dispatch(body.as_bytes(), |_, _| unreachable!()), Reply::Accepted));
    }

    #[test]
    fn lists_tools_and_reports_their_errors() {
        let list = response(json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }));
        assert!(list["result"]["tools"].as_array().unwrap().iter().any(|tool| tool["name"] == "create_macro"));
        let call = response(json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": { "name": "list_epics" } }));
        assert_eq!(call["result"]["isError"], true);
        assert_eq!(call["id"], 3);
    }

    #[test]
    fn rejects_unknown_methods_and_bad_json() {
        assert_eq!(response(json!({ "jsonrpc": "2.0", "id": 4, "method": "resources/list" }))["error"]["code"], -32601);
        assert_eq!(response(json!([1, 2]))["error"]["code"], -32600);
        match dispatch(b"{", |_, _| unreachable!()) {
            Reply::Invalid(value) => assert_eq!(value["error"]["code"], -32700),
            _ => panic!("expected a parse error"),
        }
    }
}
