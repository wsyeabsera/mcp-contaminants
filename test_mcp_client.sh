#!/bin/bash

# Test MCP client that mimics what Claude/Cursor might do

echo "=== Testing MCP Server ==="
echo

# Step 1: Connect to SSE endpoint
echo "1. Connecting to SSE endpoint..."
SSE_RESPONSE=$(curl -s -N -m 2 http://127.0.0.1:3000/sse 2>&1 | head -5)
echo "$SSE_RESPONSE"
echo

# Extract the message endpoint from SSE response
MESSAGE_ENDPOINT=$(echo "$SSE_RESPONSE" | grep "data:" | sed 's/data: //')
echo "Message endpoint: $MESSAGE_ENDPOINT"
echo

# Step 2: Send initialize request
echo "2. Sending initialize request..."
INIT_RESPONSE=$(curl -s -X POST "$MESSAGE_ENDPOINT" \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test-client","version":"1.0"}}}')
echo "$INIT_RESPONSE" | python3 -m json.tool 2>/dev/null || echo "$INIT_RESPONSE"
echo

# Step 3: Send tools/list request
echo "3. Sending tools/list request..."
TOOLS_RESPONSE=$(curl -s -X POST "$MESSAGE_ENDPOINT" \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}')
echo "$TOOLS_RESPONSE" | python3 -m json.tool 2>/dev/null || echo "$TOOLS_RESPONSE"
echo

# Step 4: Call a tool
echo "4. Calling list_facilities tool..."
TOOL_RESPONSE=$(curl -s -X POST "$MESSAGE_ENDPOINT" \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"list_facilities","arguments":{"limit":2}}}')
echo "$TOOL_RESPONSE" | python3 -m json.tool 2>/dev/null || echo "$TOOL_RESPONSE"
echo

echo "=== Test Complete ==="
