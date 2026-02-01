use serde_json::{json, Value};

/// MCP tool definition for tools/list response.
#[derive(Debug, Clone)]
pub struct McpTool {
    pub name: &'static str,
    pub description: &'static str,
    pub input_schema: Value,
}

/// Return all MCP tools (read-only: list_facilities, get_facility, list_contaminants, get_contaminant, list_contaminants_by_facility).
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

/// Convert tools to MCP tools/list result format.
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
