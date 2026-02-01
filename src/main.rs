//! MCP Contaminants server binary.
//!
//! Runs the HTTP server that exposes the MCP protocol over SSE transport. Clients
//! (e.g. Cursor, Claude Desktop) connect to the SSE endpoint, receive the message
//! URL, then send JSON-RPC requests to the message endpoint.
//!
//! # Endpoints
//!
//! - **GET /health** — Health check; returns 200 when the server is up.
//! - **GET /sse** — SSE stream; clients receive an `endpoint` event with the URL to
//!   send messages (e.g. `http://127.0.0.1:3000/message`).
//! - **POST /sse** and **POST /message** — JSON-RPC 2.0 message handler for MCP
//!   requests (`initialize`, `tools/list`, `tools/call`).
//!
//! # Configuration
//!
//! Environment variables (see crate root docs): `MONGODB_URI`, `MONGODB_DATABASE`,
//! `SERVER_HOST`, `SERVER_PORT`, `RUST_LOG`. When binding to `0.0.0.0`, the
//! advertised message endpoint uses `127.0.0.1` so local clients can connect.

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::response::sse::{Event, Sse};
use axum::routing::{get, post};
use axum::{Json, Router};
use bytes::Bytes;
use futures_util::stream::Stream;
use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tower_http::cors::{Any, CorsLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use mcp_contaminants::{handle_message, MongoRepo};

#[derive(Clone)]
struct AppState {
    repo: Arc<MongoRepo>,
    message_endpoint: String,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv::dotenv().ok();
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let mongodb_uri = std::env::var("MONGODB_URI").unwrap_or_else(|_| "mongodb://localhost:27017".to_string());
    let mongodb_database = std::env::var("MONGODB_DATABASE").unwrap_or_else(|_| "mcp_contaminants".to_string());
    let server_host = std::env::var("SERVER_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let server_port: u16 = std::env::var("SERVER_PORT").unwrap_or_else(|_| "3000".to_string()).parse()?;

    let repo = MongoRepo::new(&mongodb_uri, &mongodb_database).await?;
    let repo = Arc::new(repo);

    let scheme = if server_port == 443 { "https" } else { "http" };
    // Advertise 127.0.0.1 when binding to 0.0.0.0 so Cursor/Claude can POST to the message endpoint
    let advertised_host = if server_host == "0.0.0.0" {
        tracing::warn!("Binding to 0.0.0.0. Message endpoint advertised as 127.0.0.1 for local clients.");
        "127.0.0.1"
    } else {
        server_host.as_str()
    };
    let message_endpoint = format!("{}://{}:{}/message", scheme, advertised_host, server_port);

    tracing::info!("Message endpoint: {}", message_endpoint);
    let state = AppState { repo, message_endpoint };

    let cors = CorsLayer::new().allow_origin(Any).allow_methods(Any).allow_headers(Any);

    let app = Router::new()
        .route("/health", get(health))
        .route("/sse", get(sse_handler).post(message_handler))
        .route("/message", post(message_handler))
        .layer(cors)
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], server_port));
    tracing::info!("MCP server listening on http://{}", addr);
    tracing::info!("SSE endpoint: http://{}:{}/sse", advertised_host, server_port);
    tracing::info!("Cursor will POST JSON-RPC messages directly to /sse");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

async fn health() -> StatusCode {
    StatusCode::OK
}

async fn sse_handler(State(state): State<AppState>) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let endpoint = state.message_endpoint.clone();
    let stream = async_stream::stream! {
        yield Ok(Event::default().event("endpoint").data(endpoint));
        loop {
            tokio::time::sleep(Duration::from_secs(3600)).await;
        }
    };
    Sse::new(stream).keep_alive(axum::response::sse::KeepAlive::new().interval(Duration::from_secs(15)))
}

async fn message_handler(
    State(state): State<AppState>,
    body: Bytes,
) -> Result<Response, StatusCode> {
    let body_str = std::str::from_utf8(&body).map_err(|_| StatusCode::BAD_REQUEST)?;

    match handle_message(state.repo.as_ref(), body_str).await {
        Ok(Some(response_str)) => {
            let response: serde_json::Value =
                serde_json::from_str(&response_str).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
            Ok(Json(response).into_response())
        }
        Ok(None) => {
            // Notification - no response needed (204 No Content)
            Ok(StatusCode::NO_CONTENT.into_response())
        }
        Err(e) => {
            tracing::error!("MCP handle_message error: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}
