//! Model Context Protocol (MCP) server implementation.
//!
//! This module handles JSON-RPC 2.0 messages from MCP clients: initialization,
//! tool listing, and tool invocation. The main entry point is [`handle_message`],
//! which parses incoming requests and routes them to the appropriate handlers.
//! Tool definitions are provided by the [`list_tools`] and [`tools_list_result`] functions.

mod tools;
mod server;

pub use tools::*;
pub use server::*;
