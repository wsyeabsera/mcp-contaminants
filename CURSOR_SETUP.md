# Cursor MCP Setup Guide

## Quick Fix - If Tools Not Showing Up

**RESTART CURSOR COMPLETELY** - This is the most common fix. Cursor needs to be fully restarted after:
- Adding a new MCP server to `~/.cursor/mcp.json`
- Modifying MCP server configuration
- Starting/restarting your MCP server

### Steps to Restart Cursor:
1. Quit Cursor completely (Cmd+Q on Mac, not just close the window)
2. Wait 5 seconds
3. Reopen Cursor
4. Check if tools appear in the MCP settings

## Current Configuration

Your MCP server is already configured in `~/.cursor/mcp.json`:

```json
{
  "mcpServers": {
    "mcp-contaminants": {
      "url": "http://127.0.0.1:3000/sse",
      "description": "Contaminants MCP Server - Facilities, Contaminants, Inspections, Shipments, and Contracts"
    }
  }
}
```

## Verification Checklist

### 1. Server is Running ✓
```bash
# Check if server is running
curl http://127.0.0.1:3000/health
# Should return: 200 OK

# Check SSE endpoint
curl -N -m 2 http://127.0.0.1:3000/sse
# Should return: event: endpoint
#                data: http://127.0.0.1:3000/message
```

### 2. Test MCP Protocol
```bash
# Test initialize
curl -X POST http://127.0.0.1:3000/message \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test","version":"1.0"}}}'

# Test tools/list
curl -X POST http://127.0.0.1:3000/message \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}'

# Test a tool call
curl -X POST http://127.0.0.1:3000/message \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"list_facilities","arguments":{"limit":2}}}'
```

### 3. Cursor Configuration Check

Open Cursor and check:
1. **Settings → MCP Servers** (or search "MCP" in settings)
2. Look for "mcp-contaminants" in the list
3. Check if it shows as "Connected" or has an error
4. Toggle it off/on if needed
5. **Restart Cursor if tools don't appear**

## Troubleshooting

### Issue: "MCP Server Errored"

**Cause**: Server not running or connection failed

**Fix**:
```bash
# Start the server
cd /Users/yab/Projects/claude-agent/mcp-contaminants
cargo run

# Or use the release build
cargo build --release
./target/release/mcp-contaminants
```

### Issue: Tools Not Showing in Cursor

**Cause**: Cursor hasn't refreshed the MCP configuration

**Fix**:
1. **Quit Cursor completely** (Cmd+Q on Mac)
2. Ensure server is running: `curl http://127.0.0.1:3000/health`
3. Reopen Cursor
4. Check Settings → MCP Servers
5. If still not working, toggle the server off/on in settings

### Issue: "Tool not found" Error

**Cause**: MCP server registered but tools not loaded

**Fix**:
1. Restart Cursor (full quit and reopen)
2. Check server logs for errors
3. Verify tools/list returns all 5 tools (see test above)

### Issue: Connection Timeout

**Cause**: Server not responding or wrong URL

**Fix**:
- Verify server is running on port 3000
- Check `~/.cursor/mcp.json` has correct URL
- Use `127.0.0.1` not `localhost` (more reliable)
- Don't use `0.0.0.0` (that's a bind address, not connectable)

## Available Tools

Once connected, you'll have access to these tools:

| Tool | Description | Required Args | Optional Args |
|------|-------------|---------------|---------------|
| `list_facilities` | List all facilities | - | `limit` (integer) |
| `get_facility` | Get facility by UID | `uid` (string) | - |
| `list_contaminants` | List contaminants | - | `limit` (integer), `facility_uid` (string) |
| `get_contaminant` | Get contaminant by UID | `uid` (string) | - |
| `list_contaminants_by_facility` | List contaminants for facility | `facility_uid` (string) | `limit` (integer) |

## Running the Server

### Development Mode
```bash
cd /Users/yab/Projects/claude-agent/mcp-contaminants
cargo run
```

### Production Mode
```bash
cargo build --release
./target/release/mcp-contaminants
```

### With Custom Port
```bash
SERVER_PORT=3001 cargo run
# Then update ~/.cursor/mcp.json to use port 3001
```

## Logs

Server logs will show when Cursor connects:
```
2026-02-01T09:53:18.088884Z  INFO mcp_contaminants: MCP server listening on http://0.0.0.0:3000
2026-02-01T09:53:18.088933Z  INFO mcp_contaminants: SSE endpoint: http://0.0.0.0:3000/sse
2026-02-01T09:56:42.443534Z  INFO mcp_contaminants::mcp::server: Client initialized and ready
```

The "Client initialized and ready" message confirms Cursor successfully connected.

## Common Mistakes

1. ❌ Using `http://0.0.0.0:3000/sse` in mcp.json
   - ✅ Use `http://127.0.0.1:3000/sse` instead

2. ❌ Not restarting Cursor after configuration changes
   - ✅ Always fully quit and restart Cursor

3. ❌ Server not running when starting Cursor
   - ✅ Start server first, then start/restart Cursor

4. ❌ Using `localhost` (can have DNS issues)
   - ✅ Use `127.0.0.1` for more reliability

5. ❌ Editing mcp.json while Cursor is running
   - ✅ Quit Cursor, edit config, restart Cursor

## Success Indicators

You'll know it's working when:
1. ✅ Server logs show "Client initialized and ready"
2. ✅ Cursor Settings → MCP Servers shows "mcp-contaminants" as connected
3. ✅ You can see the 5 tools listed in Cursor's MCP settings
4. ✅ AI can call tools like `list_facilities` without errors

## Still Not Working?

If you've tried everything above:

1. Check Cursor version (needs 0.47.x or later for MCP support)
2. Look for Cursor logs:
   - Mac: `~/Library/Logs/Cursor/`
   - Check for MCP-related errors
3. Try a different port (in case 3000 is conflicting)
4. Verify MongoDB is running (server needs it for data)
5. Test with curl commands above to isolate if it's server or Cursor issue

## Next Steps After Setup

Once working, try these commands in Cursor:
- "List all facilities"
- "Show me facility fac-001"
- "What contaminants are at facility fac-001?"
- "List the first 5 contaminants"
