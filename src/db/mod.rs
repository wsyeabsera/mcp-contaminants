//! Database layer for the MCP Contaminants server.
//!
//! This module provides MongoDB integration, including connection management and
//! read-only CRUD operations for facilities and contaminants. The main entry point
//! is [`MongoRepo`], which is used by the MCP server to fulfill tool calls.

mod mongodb;

pub use mongodb::MongoRepo;
