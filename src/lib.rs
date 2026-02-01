//! MCP Contaminants Server
//!
//! A [Model Context Protocol (MCP)](https://modelcontextprotocol.io/) server built in Rust that
//! exposes read-only access to **Facility** and **Contaminant** data stored in MongoDB. It can be
//! connected to Cursor, Claude Desktop, or any MCP client over SSE transport.
//!
//! # Features
//!
//! - Read-only access to facility and contaminant data
//! - MongoDB integration for persistent storage
//! - SSE (Server-Sent Events) transport for MCP protocol
//! - JSON-RPC 2.0 message handling
//! - Five MCP tools: list facilities, get facility, list contaminants, get contaminant,
//!   list contaminants by facility
//!
//! # Quick Start
//!
//! ```no_run
//! use mcp_contaminants::{MongoRepo, handle_message};
//!
//! # async fn example() -> anyhow::Result<()> {
//! let repo = MongoRepo::new("mongodb://localhost:27017", "mcp_contaminants").await?;
//!
//! // Handle an MCP tools/list request
//! let response = handle_message(
//!     &repo,
//!     r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#
//! ).await?;
//!
//! assert!(response.is_some());
//! # Ok(())
//! # }
//! ```
//!
//! # Environment Variables
//!
//! When running the server binary, the following environment variables are used (with defaults):
//!
//! - `MONGODB_URI` — MongoDB connection string (default: `mongodb://localhost:27017`)
//! - `MONGODB_DATABASE` — Database name (default: `mcp_contaminants`)
//! - `SERVER_HOST` — Server bind address (default: `0.0.0.0`)
//! - `SERVER_PORT` — Server port (default: `3000`)
//! - `RUST_LOG` — Log level: `debug`, `info`, `warn`, `error` (default: `info`)
//!
//! # Key Types
//!
//! - [`MongoRepo`] — MongoDB repository for facility and contaminant queries
//! - [`Facility`] — Waste management facility model
//! - [`Contaminant`] — Contaminant record model (references facilities)
//! - [`handle_message`] — Main entry point for processing MCP JSON-RPC messages

pub mod db;
pub mod mcp;
pub mod models;

pub use db::MongoRepo;
pub use mcp::{handle_message, list_tools, tools_list_result};
pub use models::{Contaminant, Facility};
