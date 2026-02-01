//! Integration tests for the MCP Contaminants server.
//!
//! Run with: cargo test
//! For MongoDB-dependent tests, ensure MongoDB is running and MONGODB_URI is set (default: mongodb://localhost:27017).

use mcp_contaminants::{handle_message, list_tools, tools_list_result, MongoRepo};
use serde_json::json;

#[test]
fn test_tools_list_returns_five_tools() {
    let tools = list_tools();
    assert_eq!(tools.len(), 5, "expected 5 MCP tools");
    let names: Vec<&str> = tools.iter().map(|t| t.name).collect();
    assert!(names.contains(&"list_facilities"));
    assert!(names.contains(&"get_facility"));
    assert!(names.contains(&"list_contaminants"));
    assert!(names.contains(&"get_contaminant"));
    assert!(names.contains(&"list_contaminants_by_facility"));
}

#[test]
fn test_tools_list_result_has_tools_array() {
    let result = tools_list_result();
    let tools = result.get("tools").expect("result has tools key");
    assert!(tools.is_array());
    assert_eq!(tools.as_array().unwrap().len(), 5);
}

#[tokio::test]
async fn test_initialize_returns_server_info() {
    let uri = std::env::var("MONGODB_URI").unwrap_or_else(|_| "mongodb://localhost:27017".to_string());
    let db = std::env::var("MONGODB_DATABASE").unwrap_or_else(|_| "mcp_contaminants".to_string());
    let repo = match MongoRepo::new(&uri, &db).await {
        Ok(r) => r,
        Err(_) => {
            eprintln!("Skipping test: MongoDB not available");
            return;
        }
    };

    let req = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2024-11-05",
            "capabilities": {},
            "clientInfo": { "name": "test", "version": "0.1.0" }
        }
    });
    let body = serde_json::to_string(&req).unwrap();
    let response_str = handle_message(&repo, &body).await.unwrap().expect("expected response");
    let response: serde_json::Value = serde_json::from_str(&response_str).unwrap();

    assert_eq!(response["result"]["protocolVersion"], "2024-11-05");
    assert_eq!(response["result"]["serverInfo"]["name"], "mcp-contaminants");
    assert_eq!(response["result"]["serverInfo"]["version"], "0.1.0");
}

#[tokio::test]
async fn test_tools_list_request() {
    let uri = std::env::var("MONGODB_URI").unwrap_or_else(|_| "mongodb://localhost:27017".to_string());
    let db = std::env::var("MONGODB_DATABASE").unwrap_or_else(|_| "mcp_contaminants".to_string());
    let repo = match MongoRepo::new(&uri, &db).await {
        Ok(r) => r,
        Err(_) => {
            eprintln!("Skipping test: MongoDB not available");
            return;
        }
    };

    let req = json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": "tools/list"
    });
    let body = serde_json::to_string(&req).unwrap();
    let response_str = handle_message(&repo, &body).await.unwrap().expect("expected response");
    let response: serde_json::Value = serde_json::from_str(&response_str).unwrap();

    assert!(response.get("result").is_some());
    let tools = &response["result"]["tools"];
    assert!(tools.is_array());
    assert_eq!(tools.as_array().unwrap().len(), 5);
}

#[tokio::test]
async fn test_unknown_method_returns_error() {
    let uri = std::env::var("MONGODB_URI").unwrap_or_else(|_| "mongodb://localhost:27017".to_string());
    let db = std::env::var("MONGODB_DATABASE").unwrap_or_else(|_| "mcp_contaminants".to_string());
    let repo = match MongoRepo::new(&uri, &db).await {
        Ok(r) => r,
        Err(_) => {
            eprintln!("Skipping test: MongoDB not available");
            return;
        }
    };

    let req = json!({
        "jsonrpc": "2.0",
        "id": 3,
        "method": "unknown/method"
    });
    let body = serde_json::to_string(&req).unwrap();
    let response_str = handle_message(&repo, &body).await.unwrap().expect("expected response");
    let response: serde_json::Value = serde_json::from_str(&response_str).unwrap();

    assert!(response.get("error").is_some());
    assert_eq!(response["error"]["code"], -32601);
}

#[tokio::test]
async fn test_list_facilities_tool_with_mongodb() {
    let uri = std::env::var("MONGODB_URI").unwrap_or_else(|_| "mongodb://localhost:27017".to_string());
    let db = std::env::var("MONGODB_DATABASE").unwrap_or_else(|_| "mcp_contaminants".to_string());
    let repo = match MongoRepo::new(&uri, &db).await {
        Ok(r) => r,
        Err(_) => {
            eprintln!("Skipping test: MongoDB not available");
            return;
        }
    };

    let req = json!({
        "jsonrpc": "2.0",
        "id": 4,
        "method": "tools/call",
        "params": {
            "name": "list_facilities",
            "arguments": { "limit": 10 }
        }
    });
    let body = serde_json::to_string(&req).unwrap();
    let response_str = handle_message(&repo, &body).await.unwrap().expect("expected response");
    let response: serde_json::Value = serde_json::from_str(&response_str).unwrap();

    assert!(response.get("result").is_some());
    let content = &response["result"]["content"];
    assert!(content.is_array());
    assert_eq!(response["result"]["isError"], false);
}

#[tokio::test]
async fn test_notifications_initialized_returns_no_content() {
    let uri = std::env::var("MONGODB_URI").unwrap_or_else(|_| "mongodb://localhost:27017".to_string());
    let db = std::env::var("MONGODB_DATABASE").unwrap_or_else(|_| "mcp_contaminants".to_string());
    let repo = match MongoRepo::new(&uri, &db).await {
        Ok(r) => r,
        Err(_) => {
            eprintln!("Skipping test: MongoDB not available");
            return;
        }
    };

    let req = json!({
        "jsonrpc": "2.0",
        "method": "notifications/initialized"
    });
    let body = serde_json::to_string(&req).unwrap();
    let result = handle_message(&repo, &body).await.unwrap();

    // Notifications get no response (None)
    assert!(result.is_none());
}
