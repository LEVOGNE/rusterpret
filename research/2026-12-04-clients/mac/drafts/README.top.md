## Use with Codex or Claude Code

Start in an empty folder after [installing Rusterpret](#install). Choose one client. Each command starts a local MCP server for this folder and opens port 8787 for the browser preview.

**Codex**

```sh
codex -c 'mcp_servers.rusterpret={command="rusterpret",args=["mcp",".","--port","8787"]}'
```

**Claude Code**

```sh
claude --mcp-config '{"mcpServers":{"rusterpret":{"command":"rusterpret","args":["mcp",".","--port","8787"]}}}'
```

Give the agent this prompt and approve the writes to your example folder when asked:

> Find the Rusterpret tools and use them to create `index.rs`. In `pub fn run() -> String`, set `let total: i32 = "42";` and return `format!("<h1>Rusterpret</h1><p>Total: {total}</p>")`. Request `/` and show me what the compiler says. Then change the assignment to `let total: i32 = 6 * 7;` and request `/` again.

Both clients received Rust error `E0308` on line 2: the assignment expects `i32` and gets `&str`. After the edit the same server returned HTTP 200. With the client still open, visit [the local preview](http://127.0.0.1:8787/) to see **Total: 42**.
