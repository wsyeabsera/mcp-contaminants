# MCP Contaminants Server

A professional [Model Context Protocol (MCP)](https://modelcontextprotocol.io/) server built in Rust. It exposes read-only access to **Facility** and **Contaminant** data stored in MongoDB over SSE transport, so you can connect it to Cursor or Claude Desktop.

## Prerequisites

- **Rust** 1.75 or later ([rustup](https://rustup.rs/))
- **MongoDB** running locally (e.g. `mongod` on default port 27017)

## Quick Start

1. **Clone and build**

   ```bash
   cd mcp-contaminants
   cargo build --release
   ```

2. **Configure (optional)**

   Copy `.env.example` to `.env` and adjust if needed:

   ```bash
   cp .env.example .env
   ```

   Defaults:

   - `MONGODB_URI=mongodb://localhost:27017`
   - `MONGODB_DATABASE=mcp_contaminants`
   - `SERVER_HOST=0.0.0.0`
   - `SERVER_PORT=3000`

3. **Run the server**

   ```bash
   cargo run
   # or
   ./target/release/mcp-contaminants
   ```

4. **Check health**

   ```bash
   curl http://localhost:3000/health
   ```

## Connecting to Cursor or Claude

**Important:** Use `http://localhost:3000/sse` or `http://127.0.0.1:3000/sse`. Do **not** use `http://0.0.0.0:3000/sse` — `0.0.0.0` is a server bind address and is not connectable from Cursor.

### Cursor

Add the MCP server in Cursor settings (e.g. **Settings → MCP** or `~/.cursor/config.json`):

```json
{
  "mcpServers": {
    "contaminants": {
      "url": "http://localhost:3000/sse",
      "description": "Facility and Contaminant data access"
    }
  }
}
```

### Claude Desktop

In `~/Library/Application Support/Claude/claude_desktop_config.json` (macOS) or the equivalent config file on your OS:

```json
{
  "mcpServers": {
    "contaminants": {
      "url": "http://localhost:3000/sse"
    }
  }
}
```

Ensure the MCP server is running (`cargo run` or the release binary) before using it from Cursor or Claude.

## API Overview

- **GET /sse** – SSE endpoint. Clients connect here and receive an `endpoint` event with the URL to send messages (e.g. `http://localhost:3000/message`).
- **POST /message** – JSON-RPC 2.0 endpoint for MCP requests (e.g. `initialize`, `tools/list`, `tools/call`).
- **GET /health** – Health check; returns 200 when the server is up.

## MCP Tools (read-only)

| Tool | Description |
|------|-------------|
| `list_facilities` | List all facilities (optional `limit`, default 100). |
| `get_facility` | Get a facility by UID (`uid` required). |
| `list_contaminants` | List contaminants (optional `limit`, optional `facility_uid` filter). |
| `get_contaminant` | Get a contaminant by UID (`uid` required). |
| `list_contaminants_by_facility` | List contaminants for a facility (`facility_uid` required, optional `limit`). |

## Data Model

- **Facilities** – Stored in the `facilities` collection.
- **Contaminants** – Stored in the `contaminants` collection; reference facilities via `facility__uid`.

Populate MongoDB with your data in these collections (e.g. via the seed script or your own imports). Field names and structure should match the Facility and Contaminant schemas used by the server.

### Seeding the database

A seed binary inserts sample facilities and contaminants:

```bash
# Insert sample data (3 facilities, 3 contaminants)
cargo run --bin seed

# Drop existing collections and then insert (fresh seed)
cargo run --bin seed -- --clear
```

Uses `MONGODB_URI` and `MONGODB_DATABASE` from the environment (or `.env`). Ensure MongoDB is running before seeding.

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `MONGODB_URI` | `mongodb://localhost:27017` | MongoDB connection string. |
| `MONGODB_DATABASE` | `mcp_contaminants` | Database name. |
| `SERVER_HOST` | `0.0.0.0` | Host used in the advertised message endpoint URL. |
| `SERVER_PORT` | `3000` | Port the server listens on. |
| `RUST_LOG` | `info` | Log level: `debug`, `info`, `warn`, `error`. |

## Manual Testing Checklist

1. **Start MongoDB**: `mongod` (or your usual MongoDB start command).
2. **Run the server**: `cargo run` (or `./target/release/mcp-contaminants`).
3. **Health check**: `curl http://localhost:3000/health` (expect 200).
4. **SSE endpoint**: `curl -N http://localhost:3000/sse` (expect an SSE stream with an `endpoint` event).
5. **MCP initialize** (replace with your session if needed):
   ```bash
   curl -X POST http://localhost:3000/message \
     -H "Content-Type: application/json" \
     -d '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test","version":"0.1.0"}}}'
   ```
   Expect a JSON response with `result.serverInfo.name` = `"mcp-contaminants"`.
6. **MCP tools/list**:
   ```bash
   curl -X POST http://localhost:3000/message \
     -H "Content-Type: application/json" \
     -d '{"jsonrpc":"2.0","id":2,"method":"tools/list"}'
   ```
   Expect `result.tools` with 5 tools.
7. **Configure Cursor or Claude** as above and invoke the MCP tools from the UI.

## Running Tests

```bash
cargo test
```

Integration tests use MongoDB if it is running at `MONGODB_URI` (default `mongodb://localhost:27017`). If MongoDB is not available, tests that require it are skipped without failing.

## License

MIT
