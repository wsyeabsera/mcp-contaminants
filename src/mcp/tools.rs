//! MCP tool definitions.
//!
//! Defines the five read-only tools exposed by the server: list facilities,
//! get facility, list contaminants, get contaminant, and list contaminants by facility.

use serde_json::{json, Value};

/// A single MCP tool definition for the `tools/list` response.
///
/// Each tool has a name, description, and JSON Schema for its arguments.
/// Used by [`list_tools`] and serialized by [`tools_list_result`].
///
/// # Examples
///
/// ```
/// use mcp_contaminants::list_tools;
///
/// let tools = list_tools();
/// assert_eq!(tools.len(), 5);
/// assert_eq!(tools[0].name, "list_facilities");
/// ```
#[derive(Debug, Clone)]
pub struct McpTool {
    /// Tool name (e.g. `list_facilities`, `get_facility`).
    pub name: &'static str,
    /// Human-readable description shown to the client.
    pub description: &'static str,
    /// JSON Schema for the tool's arguments.
    pub input_schema: Value,
}

/// Returns all MCP tools (read-only).
///
/// The server exposes five tools: `list_facilities`, `get_facility`,
/// `list_contaminants`, `get_contaminant`, and `list_contaminants_by_facility`.
/// Each tool's `input_schema` describes its parameters for the client.
///
/// # Returns
///
/// A vector of [`McpTool`] instances.
///
/// # Examples
///
/// ```
/// use mcp_contaminants::list_tools;
///
/// let tools = list_tools();
/// let names: Vec<&str> = tools.iter().map(|t| t.name).collect();
/// assert!(names.contains(&"list_facilities"));
/// assert!(names.contains(&"get_facility"));
/// ```
pub fn list_tools() -> Vec<McpTool> {
    vec![
        McpTool {
            name: "list_facilities",
            description: "List all facilities",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "limit": {
                        "type": "integer",
                        "description": "Maximum number of facilities to return (default 100)"
                    }
                }
            }),
        },
        McpTool {
            name: "get_facility",
            description: "Get a specific facility by UID",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "uid": {
                        "type": "string",
                        "description": "Facility UID"
                    }
                },
                "required": ["uid"]
            }),
        },
        McpTool {
            name: "list_contaminants",
            description: "List all contaminants, optionally filtered by facility",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "limit": {
                        "type": "integer",
                        "description": "Maximum number of contaminants to return (default 100)"
                    },
                    "facility_uid": {
                        "type": "string",
                        "description": "Optional facility UID to filter by"
                    }
                }
            }),
        },
        McpTool {
            name: "get_contaminant",
            description: "Get a specific contaminant by UID",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "uid": {
                        "type": "string",
                        "description": "Contaminant UID"
                    }
                },
                "required": ["uid"]
            }),
        },
        McpTool {
            name: "list_contaminants_by_facility",
            description: "List contaminants for a specific facility",
            input_schema: json!({
                "type": "object",
                "properties": {
                    "facility_uid": {
                        "type": "string",
                        "description": "Facility UID"
                    },
                    "limit": {
                        "type": "integer",
                        "description": "Maximum number of contaminants to return (default 100)"
                    }
                },
                "required": ["facility_uid"]
            }),
        },
    ]
}

/// Converts the tool list to the MCP `tools/list` result format.
///
/// Returns a JSON object with a `tools` array, each element having `name`,
/// `description`, and `inputSchema`. This is the value returned in the
/// `result` field of the JSON-RPC response for `tools/list`.
///
/// # Returns
///
/// A [`serde_json::Value`] object: `{ "tools": [ ... ] }`.
///
/// # Examples
///
/// ```
/// use mcp_contaminants::tools_list_result;
///
/// let result = tools_list_result();
/// let tools = result.get("tools").and_then(|t| t.as_array()).unwrap();
/// assert_eq!(tools.len(), 5);
/// ```
pub fn tools_list_result() -> Value {
    let tools: Vec<Value> = list_tools()
        .into_iter()
        .map(|t| {
            json!({
                "name": t.name,
                "description": t.description,
                "inputSchema": t.input_schema
            })
        })
        .collect();
    json!({ "tools": tools })
}
