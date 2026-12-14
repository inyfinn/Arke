//! `arke.exe --mcp`: the integration API (`api.rs`, `docs/integration.md`) as a Model Context
//! Protocol server, so an AI assistant (Claude, Cursor...) can read what Arke shows, search the
//! computer's index and open folders.
//!
//! - The transport is MCP's stdio: one JSON-RPC 2.0 message per line on stdin, replies on stdout.
//! - Every tool is one integration API request, asked the way `arke.exe --api` asks it
//!   (`api_host::api_cli_reply`), so the server can do exactly what that API can: nothing that
//!   changes files.

use std::io::{BufRead as _, Write as _};

use serde_json::{Map, Value, json};

use crate::api;

/// `arke.exe --mcp`.
pub(crate) const ARG: &str = "--mcp";

/// The protocol version answered when the client names none.
const PROTOCOL: &str = "2025-06-18";

/// Tool name, the integration API `cmd` it runs, what it does, and its parameters' JSON schema.
fn tools() -> [(&'static str, &'static str, &'static str, Value); 5] {
    let none = json!({ "type": "object", "properties": {} });
    [
        (
            "arke_state",
            "state",
            "Lists every Arke window with its tabs and panes: the folder each shows and the \
             selected items.",
            json!({
                "type": "object",
                "properties": {
                    "selection": {
                        "type": "boolean",
                        "description": "Include the selected items (default true)."
                    }
                }
            }),
        ),
        (
            "arke_open",
            "open",
            "Shows a folder in Arke and brings its window to the front. A file's path opens its \
             folder with the file selected.",
            json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Full path of a folder or file." },
                    "new_tab": { "type": "boolean", "description": "Open in a new tab." },
                    "select": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "Names of items in that folder to select."
                    }
                },
                "required": ["path"]
            }),
        ),
        (
            "arke_search",
            "search",
            "Searches the whole computer's file name index, as Arke's This PC search does. The \
             query takes words and filters such as ext:pdf, size:>10mb or dm:today.",
            json!({
                "type": "object",
                "properties": {
                    "query": { "type": "string" },
                    "limit": {
                        "type": "integer",
                        "description": "Most hits returned (default 50, at most 1000)."
                    }
                },
                "required": ["query"]
            }),
        ),
        (
            "arke_commands",
            "commands",
            "Lists the ids and names of the commands arke_run takes.",
            none,
        ),
        (
            "arke_run",
            "run",
            "Runs a command palette command in Arke's active pane (none of them changes files).",
            json!({
                "type": "object",
                "properties": {
                    "id": { "type": "string", "description": "A command id from arke_commands." }
                },
                "required": ["id"]
            }),
        ),
    ]
}

/// The reply to one JSON-RPC message, or `None` for a notification. `ask` answers an
/// integration API request (JSON text) with its JSON reply.
fn handle(line: &str, ask: &dyn Fn(&str) -> Vec<u8>) -> Option<String> {
    let error = |id: Value, code: i32, message: &str| {
        Some(json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } }).to_string())
    };
    let Ok(message) = serde_json::from_str::<Value>(line) else {
        return error(Value::Null, -32700, "Parse error");
    };
    // No id: a notification (`notifications/initialized`), which is never answered.
    let id = message.get("id").cloned()?;
    let params = message.get("params");
    let result = match message.get("method").and_then(Value::as_str) {
        Some("initialize") => json!({
            "protocolVersion": params
                .and_then(|p| p.get("protocolVersion"))
                .and_then(Value::as_str)
                .unwrap_or(PROTOCOL),
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "arke", "version": env!("CARGO_PKG_VERSION") },
        }),
        Some("ping") => json!({}),
        Some("tools/list") => json!({
            "tools": tools()
                .into_iter()
                .map(|(name, _, description, schema)| {
                    json!({ "name": name, "description": description, "inputSchema": schema })
                })
                .collect::<Vec<_>>(),
        }),
        Some("tools/call") => {
            let name = params.and_then(|p| p.get("name")).and_then(Value::as_str);
            let Some((_, cmd, ..)) = tools().into_iter().find(|(tool, ..)| Some(*tool) == name)
            else {
                return error(id, -32602, "Unknown tool");
            };
            // The tool's arguments are the request's parameters; `v` and `cmd` are Arke's own.
            let mut request = params
                .and_then(|p| p.get("arguments"))
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_else(Map::new);
            request.insert("v".into(), json!(api::VERSION));
            request.insert("cmd".into(), json!(cmd));
            let reply = ask(&Value::Object(request).to_string());
            json!({
                "content": [{ "type": "text", "text": String::from_utf8_lossy(&reply) }],
                "isError": api::is_error(&reply),
            })
        }
        _ => return error(id, -32601, "Method not found"),
    };
    Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }).to_string())
}

/// Serves MCP on stdin and stdout until the client closes stdin.
pub(crate) fn run() -> std::process::ExitCode {
    rust_i18n::set_locale(&crate::platform::sys::ui_locale());
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        if let Some(reply) = handle(&line, &|json| crate::api_host::api_cli_reply(json))
            && (writeln!(out, "{reply}").is_err() || out.flush().is_err())
        {
            break;
        }
    }
    std::process::ExitCode::SUCCESS
}

/// What an MCP client's configuration needs to start this copy of Arke as a server.
pub(crate) fn client_config() -> String {
    let exe = std::env::current_exe().unwrap_or_else(|_| "arke.exe".into());
    serde_json::to_string_pretty(&json!({
        "mcpServers": { "arke": { "command": exe, "args": [ARG] } }
    }))
    .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(line: &str) -> Value {
        // The reply stands in for the API's: the request it was asked, as JSON.
        let asked = |request: &str| request.as_bytes().to_vec();
        serde_json::from_str(&handle(line, &asked).expect("a reply")).unwrap()
    }

    #[test]
    fn a_client_can_start_list_the_tools_and_call_one() {
        let hello = call(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05"}}"#);
        assert_eq!(hello["result"]["protocolVersion"], "2024-11-05");
        assert_eq!(hello["result"]["serverInfo"]["name"], "arke");
        // The notification after it gets no reply.
        let done = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
        assert!(handle(done, &|_| Vec::new()).is_none());

        let list = call(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#);
        let names: Vec<&str> = list["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap())
            .collect();
        assert_eq!(
            names,
            ["arke_state", "arke_open", "arke_search", "arke_commands", "arke_run"]
        );

        // A call is the integration API request of that name, with the arguments as parameters.
        let found = call(
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"arke_search","arguments":{"query":"ext:pdf"}}}"#,
        );
        let text = found["result"]["content"][0]["text"].as_str().unwrap();
        let request: Value = serde_json::from_str(text).unwrap();
        assert_eq!(request, json!({ "v": 1, "cmd": "search", "query": "ext:pdf" }));
        assert_eq!(found["result"]["isError"], false);
    }

    #[test]
    fn what_it_does_not_know_is_an_error() {
        let unknown = call(r#"{"jsonrpc":"2.0","id":"a","method":"resources/list"}"#);
        assert_eq!(unknown["error"]["code"], -32601);
        assert_eq!(unknown["id"], "a");
        let tool = call(r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"delete"}}"#);
        assert_eq!(tool["error"]["code"], -32602);
        assert_eq!(call("not json")["error"]["code"], -32700);
        // An error reply of the API is the tool's error.
        let failed = handle(
            r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"arke_state"}}"#,
            &|_| api::error_reply(&api::ApiError::new(api::ErrorCode::Unavailable, "no")),
        );
        let failed: Value = serde_json::from_str(&failed.unwrap()).unwrap();
        assert_eq!(failed["result"]["isError"], true);
    }
}
