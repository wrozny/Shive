//! Shive MCP server: newline-delimited JSON-RPC over stdio, one thread, no runtime.
//!
//! Serves both protocol eras: stateless requests (2026-07-28) and clients that still open
//! with an `initialize` handshake.

mod prompts;
mod text;
mod tools;

use serde_json::{Value, json};
use std::io::{BufRead, Write};

const MODERN: &str = "2026-07-28";
/// Newest first; an unknown request is answered with the first one.
const LEGACY: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

/// Clients cut instructions after about 2 000 characters, so they have to stay below that.
const INSTRUCTIONS: &str = "Shive is the shared task board of this project. Start every session with `brief`: \
it replaces reading old tasks and most of the code. Then start_task, do the work, finish_task. Without other \
orders take the first task under Next. Notes and answers of the `owner` are binding. Only the owner accepts tasks.

A task is a direction, not a specification. You are responsible for a result that is good to use:
- See the task within the whole app: what comes before and after it, with nothing, with too much and on errors. \
Fill such gaps yourself.
- If the literal wording would make the app worse, serve its purpose instead and say so in the summary. Keep what works.
- Neighbouring work goes on the board with add_tasks, not into this task.
- If the direction itself is open, or a wrong guess would be costly, propose a solution with ask_owner.
- Check the result by using it as the owner will. What cannot be used is not finished, even if every point is met.

Keep context where it is needed, and short:
- Overview (write_digest without area): the whole app on one screen. What it is for, what works, where things are. \
Update it when that picture changes.
- Digest of an area: its current state, decisions and pitfalls that the code does not show.
- Summary of a task: for an agent that will not read your diff.
- A fix or chore that teaches the next agent nothing needs none of this: one line and `routine`.

The owner reads all of it, so write short: descriptions, notes, proposals and summaries have two to five short \
sentences or points. Drop introductions, repetition and the obvious, never the why, what, where or a pitfall.

These texts are Markdown. Begin a summary and a digest with a plain sentence: lists show only the first line.

Write tasks, notes, summaries and digests in the language the owner speaks with you, whatever the repository uses; \
without a conversation match the existing tasks.";

/// JSON-RPC error: code, message, optional data.
type Failure = (i64, String, Option<Value>);

fn main() -> std::io::Result<()> {
    let mut tools = tools::Tools::default();
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(reply) = answer(&mut tools, &line) {
            writeln!(out, "{reply}")?;
            out.flush()?;
        }
    }
    Ok(())
}

/// The reply to one incoming line; notifications get none.
fn answer(tools: &mut tools::Tools, line: &str) -> Option<Value> {
    let Ok(request) = serde_json::from_str::<Value>(line) else {
        return Some(error(Value::Null, (-32700, "Parse error".into(), None)));
    };
    let id = request.get("id")?.clone();
    let method = request["method"].as_str()?;
    let params = &request["params"];
    let requested = params["_meta"]["io.modelcontextprotocol/protocolVersion"].as_str();
    if let Some(version) = requested.filter(|v| *v != MODERN) {
        let data = json!({ "supported": [MODERN], "requested": version });
        return Some(error(id, (-32022, "Unsupported protocol version".into(), Some(data))));
    }
    let modern = &params["_meta"]["io.modelcontextprotocol/clientInfo"];
    let client = if method == "initialize" { &params["clientInfo"] } else { modern };
    client["name"].as_str().into_iter().for_each(|name| tools.meet(name));
    Some(match dispatch(tools, method, params) {
        Ok(mut result) => {
            if requested.is_some() || method == "server/discover" {
                result["resultType"] = json!("complete");
                result["_meta"] = json!({ "io.modelcontextprotocol/serverInfo": server_info() });
                if method.ends_with("/list") || method == "server/discover" {
                    result["ttlMs"] = json!(3_600_000);
                    result["cacheScope"] = json!("public");
                }
            }
            json!({ "jsonrpc": "2.0", "id": id, "result": result })
        }
        Err(failure) => error(id, failure),
    })
}

fn dispatch(tools: &mut tools::Tools, method: &str, params: &Value) -> Result<Value, Failure> {
    let capabilities = || json!({ "tools": {}, "prompts": {} });
    match method {
        "server/discover" => Ok(json!({
            "supportedVersions": [MODERN],
            "capabilities": capabilities(),
            "instructions": INSTRUCTIONS,
        })),
        "initialize" => {
            let asked = params["protocolVersion"].as_str().unwrap_or_default();
            let version = LEGACY.into_iter().find(|v| *v == asked).unwrap_or(LEGACY[0]);
            Ok(json!({
                "protocolVersion": version,
                "capabilities": capabilities(),
                "serverInfo": server_info(),
                "instructions": INSTRUCTIONS,
            }))
        }
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tools::definitions() })),
        "tools/call" => {
            let name = params["name"].as_str().unwrap_or_default();
            let (text, failed) = match tools.call(name, &params["arguments"]) {
                Some(Ok(text)) => (text, false),
                Some(Err(e)) => (e.to_string(), true),
                None => return Err((-32602, format!("Unknown tool: {name}"), None)),
            };
            Ok(json!({ "content": [{ "type": "text", "text": text }], "isError": failed }))
        }
        "prompts/list" => Ok(json!({ "prompts": prompts::definitions() })),
        "prompts/get" => {
            let name = params["name"].as_str().unwrap_or_default();
            let text = prompts::render(name, &params["arguments"])
                .ok_or_else(|| (-32602, format!("Unknown prompt: {name}"), None))?;
            Ok(json!({ "messages": [{ "role": "user", "content": { "type": "text", "text": text } }] }))
        }
        _ => Err((-32601, format!("Method not found: {method}"), None)),
    }
}

fn server_info() -> Value {
    json!({ "name": "shive", "version": env!("CARGO_PKG_VERSION") })
}

fn error(id: Value, (code, message, data): Failure) -> Value {
    let mut error = json!({ "code": code, "message": message });
    if let Some(data) = data {
        error["data"] = data;
    }
    json!({ "jsonrpc": "2.0", "id": id, "error": error })
}
