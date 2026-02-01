//! MCP JSON-RPC message handling.
//!
//! Parses incoming JSON-RPC 2.0 messages, routes them by method (`initialize`,
//! `tools/list`, `tools/call`), and returns formatted responses. Notifications
//! (messages without `id`) do not produce a response.

use anyhow::Result;
use serde_json::{json, Value};

use crate::db::MongoRepo;

const PROTOCOL_VERSION: &str = "2024-11-05";
const SERVER_NAME: &str = "mcp-contaminants";
const SERVER_VERSION: &str = "0.1.0";

/// JSON-RPC 2.0 request structure.
///
/// Deserialized from incoming MCP messages. The `id` field is present for
/// requests (which require a response) and absent for notifications.
///
/// # Example request
///
/// ```json
/// {"jsonrpc":"2.0","id":1,"method":"tools/list"}
/// ```
#[derive(Debug, serde::Deserialize)]
pub struct JsonRpcRequest {
    /// Protocol version; typically `"2.0"`.
    pub jsonrpc: Option<String>,
    /// Request ID; absent for notifications.
    pub id: Option<Value>,
    /// Method name (e.g. `initialize`, `tools/list`, `tools/call`).
    pub method: String,
    /// Optional parameters object.
    pub params: Option<Value>,
}

/// Handles a single MCP JSON-RPC message and returns the response string.
///
/// This is the main entry point for processing MCP protocol messages. It parses
/// the JSON-RPC request, routes it to the appropriate handler (initialize,
/// tools/list, tools/call), and returns a properly formatted JSON-RPC response.
///
/// # Arguments
///
/// * `repo` - MongoDB repository for data access during tool calls.
/// * `body` - Raw JSON-RPC message string.
///
/// # Returns
///
/// - `Ok(Some(String))` — JSON-RPC response string for requests.
/// - `Ok(None)` — No response (for notifications).
/// - `Err(anyhow::Error)` — Parsing or processing error.
///
/// # Errors
///
/// Returns an error if:
/// - The JSON is malformed.
/// - A tool call fails (e.g. database error).
/// - Response serialization fails.
///
/// # Examples
///
/// ```no_run
/// use mcp_contaminants::{MongoRepo, handle_message};
///
/// # async fn example() -> anyhow::Result<()> {
/// let repo = MongoRepo::new("mongodb://localhost:27017", "mcp_contaminants").await?;
///
/// // List available tools
/// let response = handle_message(
///     &repo,
///     r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#
/// ).await?;
///
/// assert!(response.is_some());
/// # Ok(())
/// # }
/// ```
pub async fn handle_message(repo: &MongoRepo, body: &str) -> Result<Option<String>> {
    let req: JsonRpcRequest = serde_json::from_str(body).map_err(|e| anyhow::anyhow!("Invalid JSON: {}", e))?;
    let id = req.id.clone();
    let is_notification = id.is_none();
    let method = req.method.as_str();
    let params = req.params.unwrap_or(Value::Object(serde_json::Map::new()));

    // Handle notifications (no response)
    if is_notification {
        match method {
            "notifications/initialized" => {
                tracing::info!("Client initialized and ready");
                return Ok(None);
            }
            _ => {
                tracing::debug!("Ignoring unknown notification: {}", method);
                return Ok(None);
            }
        }
    }

    // Handle requests (require response)
    let result: Result<Value, anyhow::Error> = match method {
        "initialize" => handle_initialize(&params),
        "tools/list" => Ok(crate::mcp::tools_list_result()),
        "tools/call" => Ok(handle_tools_call(repo, id.as_ref(), &params).await?),
        _ => {
            let err = json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": {
                    "code": -32601,
                    "message": format!("Method not found: {}", method)
                }
            });
            return Ok(Some(serde_json::to_string(&err)?));
        }
    };

    let response = match result {
        Ok(res) => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": res
        }),
        Err(e) => {
            let msg: String = e.to_string();
            json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": {
                    "code": -32603,
                    "message": msg
                }
            })
        }
    };
    Ok(Some(serde_json::to_string(&response)?))
}

fn handle_initialize(_params: &Value) -> Result<Value> {
    Ok(json!({
        "protocolVersion": PROTOCOL_VERSION,
        "capabilities": {
            "tools": {
                "listChanged": false
            }
        },
        "serverInfo": {
            "name": SERVER_NAME,
            "version": SERVER_VERSION
        }
    }))
}

async fn handle_tools_call(
    repo: &MongoRepo,
    _id: Option<&Value>,
    params: &Value,
) -> Result<Value> {
    let empty = serde_json::Map::new();
    let args = params.get("arguments").and_then(|a| a.as_object()).unwrap_or(&empty);
    let name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");

    let (content_text, is_error) = match name {
        "list_facilities" => {
            let limit = args.get("limit").and_then(|v| v.as_i64());
            let facilities = repo.list_facilities(limit).await?;
            let json = serde_json::to_string_pretty(&facilities)?;
            (json, false)
        }
        "get_facility" => {
            let uid = args.get("uid").and_then(|v| v.as_str()).unwrap_or("");
            if uid.is_empty() {
                ("Missing required argument: uid".to_string(), true)
            } else {
                match repo.get_facility(uid).await? {
                    Some(f) => (serde_json::to_string_pretty(&f)?, false),
                    None => (format!("Facility not found: {}", uid), true),
                }
            }
        }
        "list_contaminants" => {
            let limit = args.get("limit").and_then(|v| v.as_i64());
            let facility_uid = args.get("facility_uid").and_then(|v| v.as_str());
            let contaminants = repo.list_contaminants(limit, facility_uid).await?;
            let json = serde_json::to_string_pretty(&contaminants)?;
            (json, false)
        }
        "get_contaminant" => {
            let uid = args.get("uid").and_then(|v| v.as_str()).unwrap_or("");
            if uid.is_empty() {
                ("Missing required argument: uid".to_string(), true)
            } else {
                match repo.get_contaminant(uid).await? {
                    Some(c) => (serde_json::to_string_pretty(&c)?, false),
                    None => (format!("Contaminant not found: {}", uid), true),
                }
            }
        }
        "list_contaminants_by_facility" => {
            let facility_uid = args.get("facility_uid").and_then(|v| v.as_str()).unwrap_or("");
            if facility_uid.is_empty() {
                ("Missing required argument: facility_uid".to_string(), true)
            } else {
                let limit = args.get("limit").and_then(|v| v.as_i64());
                let contaminants = repo.list_contaminants_by_facility(facility_uid, limit).await?;
                let json = serde_json::to_string_pretty(&contaminants)?;
                (json, false)
            }
        }
        _ => (
            format!("Unknown tool: {}", name),
            true,
        ),
    };

    Ok(json!({
        "content": [
            {
                "type": "text",
                "text": content_text
            }
        ],
        "isError": is_error
    }))
}
