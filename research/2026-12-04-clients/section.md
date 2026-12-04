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
for an assistant" of the README has `claude mcp add`, marked as not run). The port is 0, so that
the system picks a free one: a fixed port such as 8787 can be taken on the machine of a user, and
then the server does not start, and the debugger may only use the ports 29480 to 29499 on the Mac,
so a fixed port would keep its run from being the printed command. The tool `about` returns the
address, and the prompt asks the assistant for it. The entry in the registry and the plugin use
the same 0. The test `the_commands_of_the_section_start_the_server_on_a_free_port` holds both
commands, starts the server with their arguments, and checks that every README prints them alike.

----------------------------------------------------------------------------------------------------

## Use with Codex or Claude Code

An assistant can write a Rust page with Rusterpret, read what the compiler says about it, correct
it and run it, while you watch the result in your browser. [Install Rusterpret](#install) first.
Then open a terminal in an empty folder and start one of the two clients with Rusterpret as its
MCP server for this folder:

```console
$ codex -c 'mcp_servers.rusterpret={command="rusterpret",args=["mcp",".","--port","0"]}'
```

```console
$ claude --mcp-config '{"mcpServers":{"rusterpret":{"command":"rusterpret","args":["mcp",".","--port","0"]}}}'
```

Neither command changes the configuration of the client. The server lives as long as the session,
and it serves the folder to your browser as well, on a free port of `127.0.0.1` that the system
picks. The assistant gets the address from Rusterpret and tells you. Give it this prompt:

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
then with "Total: 42", and how long the first start took with an empty cache. The sentence about
approvals says only what was recorded, for each client apart, without a rule for both: Codex
0.174.0 asked before every tool of Rusterpret that changes files or runs a page, twice before
`write` and twice before `get`, and not before `about`, which only reads (run 1); Claude Code 2.1.336 asks according to
the permission mode its user set: in the default mode ("manual mode on", run 2b) it asked
"Do you want to proceed?" before every call of a tool of Rusterpret, `about` included, which only
reads, and in its automatic mode (run 2) it asked nothing. No sentence tells the reader to
approve writes as if a question were sure to come. It claims nothing about what a client reads
otherwise: Codex looks through the folder with its own shell while the server starts, without
asking.]
