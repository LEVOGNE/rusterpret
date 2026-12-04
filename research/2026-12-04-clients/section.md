Draft of the section "Use with Codex or Claude Code", 2026-12-04

This is the English text that goes to the top of the README, after the line of languages, once
both clients have run exactly these commands and this prompt on the candidate of the release that
carries it. The last paragraph is written from the record of those runs and is empty until then.
The translations follow after the English text is accepted. The steps of the prompt run as a test
through MCP over standard input, MCP over HTTP and the HTTP API
(`the_steps_of_the_section_for_assistants_run_through_every_way` in `tests/acceptance.rs`).

Why these commands: they start the client with Rusterpret as its MCP server for this one session
and change no configuration of the client, so trying it leaves nothing behind. `codex mcp add` and
`claude mcp add` write the server into the configuration of the client instead (the section "MCP
for an assistant" of the README has `claude mcp add`, marked as not run). The port is fixed to 8787 so that the section can link the address. The
prompt asks the assistant for the address as well, which `about` returns.

----------------------------------------------------------------------------------------------------

## Use with Codex or Claude Code

An assistant can write a Rust page with Rusterpret, read what the compiler says about it, correct
it and run it, while you watch the result in your browser. [Install Rusterpret](#install) first.
Then open a terminal in an empty folder and start one of the two clients with Rusterpret as its
MCP server for this folder:

```console
$ codex -c 'mcp_servers.rusterpret={command="rusterpret",args=["mcp",".","--port","8787"]}'
```

```console
$ claude --mcp-config '{"mcpServers":{"rusterpret":{"command":"rusterpret","args":["mcp",".","--port","8787"]}}}'
```

Neither command changes the configuration of the client. The server lives as long as the session,
and it serves the folder to your browser at http://127.0.0.1:8787/ as well. Give the assistant
this prompt:

```text
Use the Rusterpret tools to create index.rs with this page:

pub fn run() -> String {
    let total: i32 = "42";
    format!("<h1>Rusterpret</h1><p>Total: {total}</p>")
}

Request / and show me what the compiler says. Then change line 2 to
let total: i32 = 6 * 7;
request / again, and tell me the address where I can see the page in my browser.
```

[What ran, from the record of the acceptance: the versions of both clients, the machine, what each
client asked before a call, the diagnostic `E0308` for `index.rs:2:22`, the browser with 500 and
then with "Total: 42", and how long the first start took with an empty cache.]
