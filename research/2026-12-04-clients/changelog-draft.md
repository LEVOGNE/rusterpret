Draft of the changelog of the release that carries the section for assistants. It moves into
CHANGELOG.md, with the number the release gets and the sections "Measured" and "Verification",
when the release is prepared, and this file is removed then. Translated once, after that.

----------------------------------------------------------------------------------------------------

## 0.1.N (2026-12-04)

0.1.N puts a section for assistants at the top of the README: the commands that start Codex or
Claude Code with Rusterpret as their MCP server, a prompt that makes a page with a type error and
corrects it, and what the two clients did with exactly these commands and this prompt on a Mac. It
brings an entry for the official MCP Registry and a plugin for Claude Code, and it corrects two
errors of the interface for programs that the work on them found: since 0.1.2 MCP described the
tools that run a page as tools that only read, and a server with the interface on answered a
request for a page or a file under any name of a host. 0.1.N was developed and tested on Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04); the clients ran on the MacBook of the owner.

### A section for assistants

The README begins with "Use with Codex or Claude Code". It prints one command for each client,

```console
$ codex -c 'mcp_servers.rusterpret={command="rusterpret",args=["mcp",".","--port","0"]}'
$ claude --mcp-config '{"mcpServers":{"rusterpret":{"command":"rusterpret","args":["mcp",".","--port","0"]}}}'
```

which give the client the server for one session and write nothing into its configuration, and a
prompt: write `index.rs` with `let total: i32 = "42";` in line 2, ask for `/`, show the diagnostic,
change the line to `6 * 7`, ask again and name the address for the browser. The port is 0, so the
system picks a free one, and the assistant gets the address from the tool `about`. A fixed port can
be taken on the machine of a user, and then the server does not start.

A test, `the_steps_of_the_section_for_assistants_run_through_every_way`, runs the steps of the
prompt through MCP over standard input, MCP over HTTP and the HTTP API, with a request over HTTP
after each state, and compares the last answer with the page compiled natively. Another,
`the_commands_of_the_section_start_the_server_on_a_free_port`, holds both commands, starts the
server with their arguments and checks that the six READMEs print them alike.

### Codex and Claude Code on a Mac

The agent "Rusterpret Debugger" ran the commands and the prompt by hand on the MacBook (Mac17,6,
Apple M5 Max, macOS 27.0.1), in the interactive interface of Codex CLI 0.174.0 and of Claude Code
2.1.336, with a build of the candidate (`research/2026-12-04-clients/mac-acceptance.txt`). The
recorder that stood in for the program set the port to 29480, because the machine allowed that run
only a fixed range of ports. Each client wrote `index.rs`, got 500 with `error[E0308]: mismatched
types` at `index.rs:2:22`, changed line 2, got 200 and named the address, and Chromium showed the
diagnostic there and then "Total: 42".

What the clients asked differs, and the section says it for each one:

- Codex asked before each call of `write` and of `get`, »Allow the rusterpret MCP server to run tool
  "write"?«, and not before `about`. While the server started, it looked through the folder with its
  own shell, without a question.
- Claude Code asks according to the permission mode its user set. In its automatic mode it asked
  nothing. With `--permission-mode default`, added to the printed command for this run, it asked
  »Do you want to proceed?« before each of the five calls, `about` included.

With an empty cache folder the tools reached Codex 14.9 s and Claude Code 12.1 s after the start of
the client, and both waited for them. Both clients open with `server/discover` and send
`initialize` as well when no answer has come. Codex 0.174.0 then ended the first process of the
server and started a second one, which found the library the first had prepared. In a model that
held back every answer of the server for 15 s, as long as the preparation takes on Linux, both
clients waited, and Codex got the tools from its second process. No client has run on Linux.

An early run with the published 0.1.12, Codex 0.172.0 and Claude Code 2.1.336 had shown the same
waiting with an empty cache (`research/2026-12-04-clients/mac-0.1.12-start.txt`). So the start of
the server stays as it was: it answers nothing before the standard library is prepared.

The plugin, installed from a checkout with `--scope local`, gave Claude Code the 11 tools. To "Create
a page that greets a visitor by the name in the address" Claude Code wrote
`pub fn run(name: Option<String>) -> String`, got 501 with the finding that names the types a
parameter may have, changed it to `Option<&str>` and named the address, where Chromium showed
"Hallo, Lena!". Afterwards the profile listed the same plugins and marketplaces as before.

The tests of the candidate on the Mac: 87 passed, none failed, 2 ignored, and 11 left out: the seven
that change a folder while a call or a read runs, the two in which a page tries to get round the
border of the served folder while the interface is on, and the two that start the server on a port
the system picks, which that machine did not allow.

### Tools that run a page can change files

A page is ordinary Rust and can write, move and delete files in the served folder. From 0.1.2 to
0.1.12 MCP marked `run`, `get` and `evaluate`, which run a page, with `readOnlyHint` true and
`destructiveHint` false, because the hints came from whether the operation itself changes files.
A client decides by these hints whether it asks a person: with 0.1.12 Codex ran `get` without a
question. These three tools now say `readOnlyHint` false and `destructiveHint` true, and
`GET /.rusterpret/api` lists them with `runs_pages`. Whether an operation of the HTTP API takes `GET`
still depends on what it does itself (`changes_files`), so this changes nothing for a script.
Every tool says `openWorldHint` false, because a page reaches no other computer: `TcpStream`,
`UdpSocket` and the lookup of a name end the request with 501. `tools_say_that_running_a_page_can_change_files`
shows a page that writes and deletes a file through `get`, the 501 of the three calls of the
network, and the hints over both ways of MCP and in the list of the HTTP API.

### A server with the interface answers only its own names

Until 0.1.12 only the interface and forms checked the name a request was addressed to. A `GET` for a
page or for any file whose name does not start with a dot was answered under any name in the header
`Host` (`research/2026-12-04-clients/tower/expose/result.txt`). A server that an assistant or a
plugin starts with a port serves a folder nobody chose to publish, and a web page whose own name
was made to lead to `127.0.0.1` sends that name. Now a server with the interface on, with `--api` or
`rusterpret mcp --port`, answers a request from the network only when its header `Host` is
`127.0.0.1` or `localhost` with the port of the server, or a name given with `--host`, compared with
the whole header as the playground compares it. Any other request gets 403 with the name it asked
for and the option that would allow it. No browser was run against it. `rusterpret serve` without
the interface answers every name as before, because there a developer serves their own site, also
through a tunnel. The interface itself still answers `127.0.0.1` and `localhost` only, also with
`--host`. The operations reach pages without the network and are not touched.
`a_server_with_the_interface_answers_only_its_own_names` shows this for a file and a page, with and
without `--host`, over `rusterpret mcp --port` and with `--api`, and that `serve` is unchanged.

### An entry for the MCP Registry

`server.json` in the root is the entry of Rusterpret for the official MCP Registry,
`io.github.LEVOGNE/rusterpret`, a package of the type `cargo` on crates.io that starts
`rusterpret mcp <folder> --port 0`. The registry ties the entry to the crate by the line
`mcp-name: io.github.LEVOGNE/rusterpret` in the README that crates.io renders, which the README now
carries in six languages. Its check, read in the source of the registry at commit `0a04a16`, wants
no letter, digit, `.`, `_`, `/` or `-` right after the name, so the line stands as code of its own.
The port is two positional arguments, because the schema describes a named argument as
`--flag={value}` and `rusterpret` does not take `--port=8787`. `server.json` was checked against the
schema it names, 2025-12-11, with `jsonschema` 4.25.1, and with `mcp-publisher validate` 1.8.21 of
the registry: no error. `registry_entry_and_plugin_stay_in_step`
keeps its name, both versions, the package, the repository and the line of the six READMEs in step
with `Cargo.toml`, and starts the server with exactly its arguments. Nothing was submitted: an
entry describes a published version, and the owner logs in to the registry.

### A plugin for Claude Code

`claude-plugin/` holds a plugin for Claude Code and for Anthropic's directory, and
`.claude-plugin/marketplace.json` makes the repository a marketplace for it. It starts
`rusterpret mcp` over the folder Claude Code works in, with `--port 0`, asks nothing, and has a
skill that leads an assistant through `about`, `pages`, `write` and `get`. It holds no program, so
`rusterpret` has to be on the `PATH`. Anthropic's directory takes a local server only inside such a
plugin, read from a folder of a GitHub repository. `claude plugin validate` passed for the plugin and
for the marketplace with Claude Code 2.1.332 on Linux and 2.1.336 on the Mac. The same test keeps its
name, version, repository and licence in step with `Cargo.toml` and starts the server with its
arguments. For OpenAI nothing was built: a plugin for the desktop needs the program inside the
package, and a program of Rusterpret that can be moved does not exist.

### Tests

98 tests, five more than in 0.1.12: the five named above. `command_line_rejects_bad_invocations`
also checks `--host` without the interface, without a value, empty and with a space. The page of the
section is `tests/programs/total.rs`, compiled natively into the test program.

### Not supported yet in 0.1.N

Everything listed for 0.1.12 still applies. In addition:

- **An agent learns which types a parameter may have only from a 501.** The instructions of MCP, the
  prompt `new-page` and the descriptions of the tools do not name them.
- **A start that waits for the preparation of another process waits without a limit** and writes
  nothing to its log until it has the lock.
- **No client has run on Linux,** where the preparation takes about 15 s and Codex 0.174.0 ended its
  first process 2.7 s after its `initialize` on the Mac.
- **The plugin was not installed from GitHub or in Cowork,** and nothing was submitted to a directory.
- **On a Mac,** the eleven tests above did not run, and a port picked by macOS was not tried.

### Mistakes and what they taught in 0.1.N

- **A hint described the operation, not what it leads to.** From 0.1.2 on, `readOnlyHint` was true
  for every operation that writes no file itself, also for `run`, `get` and `evaluate`, which run a
  page that can write. Nothing showed it until a client decided by the hint and ran `get` without
  asking a person. Rule: a hint for a client says what a call can cause, the code it runs included,
  and it is checked with a real client.
- **A check of the name guarded the interface and forms, and not the rest.** Ordinary requests were
  answered under any name since the first version. It came out when a default port for the registry
  and the plugin was considered: a default would have opened the folder to whoever reaches the port.
  Rule: before a default opens something nobody chose, who can reach it, under which name and over
  every way in, is checked.
- **A sentence about a client written before the client ran.** The first draft of the section told
  the reader to approve the writes when asked. Claude Code in its automatic mode asked nothing.
  Rule: what a client does is written only from a recorded run of that client, in the mode it ran
  in, and for each client apart.
- **A fixed port in a command printed for others.** The draft used 8787, which can be taken, and
  which the machine of the acceptance did not allow. Rule: a command printed for others takes no
  fixed resource of the machine.
- **A model of a slow start that held back one message.** The first model delayed the answer to
  `initialize` only, and Claude Code opens with `server/discover`, so it saw no delay. Rule: a model
  of a slow server holds back every answer from the first message of the client, over every process
  the client starts.
- **Records from a profile in use carry that profile.** Files of the acceptance came from the
  profile of Claude Code of the owner, and its own instructions showed in the answer of the
  assistant, in the source and the HTML of the page and in its picture. A search for names and paths
  did not find that. Rule: a record from a profile in use is read for what it shows, not only
  searched for names, before it goes into the repository.
