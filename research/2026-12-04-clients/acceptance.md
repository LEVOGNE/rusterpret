Acceptance of the section for assistants: what the debugger runs, 2026-12-04

The candidate is the commit of the branch `assistants` named in the message that hands it over.
It prints `rusterpret 0.1.12` in its log, because the number is given at the release. Build and
install it outside the checkout as for every candidate, with the pinned toolchain, and put that
`rusterpret` first on the `PATH`. Record for every run: the machine (model, processor, macOS
version and build), the version of the client (`codex --version`, `claude --version`), the time
it started, and every file of the run with folders of the machine written as <site>,
<test-folder> and <home>. The recorder of the probe (`tower/recorder.py`, or the one of the Mac)
may stand in for `rusterpret` on the `PATH`; it changes nothing the client sees.

Expected of the server in every run (the test above shows the same on Linux):

  - `tools/list`: 11 tools. `readOnlyHint` true and `destructiveHint` false for `about`, `pages`,
    `describe`, `read` and `log`; `readOnlyHint` false and `destructiveHint` true for `run`, `get`,
    `evaluate`, `write`, `move` and `remove`; `openWorldHint` false for all.
  - `get` for `/` after the first `write`: status 500, and the body holds
    `error[E0308]: mismatched types`, `index.rs:2:22` and ``expected `i32`, found `&str` ``.
  - `get` for `/` after the correction: status 200, body
    `<h1>Rusterpret</h1><p>Total: 42</p>`.
  - The browser at http://127.0.0.1:8787/: first 500 with the same diagnostic, then "Rusterpret"
    and "Total: 42". A request that names another host than `127.0.0.1:8787` or `localhost:8787`
    gets 403.

Run 1: Codex by hand, prepared cache

  In an empty folder, in a terminal (a real one or a pseudo-terminal the debugger drives), type the
  first command of `section.md` exactly, without further options:

    codex -c 'mcp_servers.rusterpret={command="rusterpret",args=["mcp",".","--port","8787"]}'

  Paste the prompt of `section.md` as one message. Approve every question of the client about a
  tool of Rusterpret once, for this call only. Record: each question word for word, the tool it
  was about, the time from the prompt to the last answer, the calls the recorder saw, the answer
  the model wrote (with the address it named), and the two pictures of the browser, taken while
  the server holds the answer to the `get` that matters, as in the probe. Then end the client and
  record its exit code.

Run 2: Claude Code by hand, prepared cache

  The same with the second command of `section.md`:

    claude --mcp-config '{"mcpServers":{"rusterpret":{"command":"rusterpret","args":["mcp",".","--port","8787"]}}}'

  Record also what the client shows about the server at its start (a question to approve the
  server, `/mcp`), before the prompt is sent.

Run 3: the first start with an empty cache, each client with its default limits

  Point `RUSTERPRET_CACHE` at an empty folder for the server (through the recorder, or exported in
  the terminal before the client starts) and start each client with its command of `section.md`.
  Send the prompt as soon as the client accepts input, without waiting. Record: the time from the
  start of the client to the answer of `initialize`; whether the tools of Rusterpret are there in
  the first turn, come later, or are missing; what the client shows meanwhile; and whether the
  preparation finished (the file `ready` in the cache folder). The Mac prepares in about 8 s, so
  this run alone does not answer the question for Linux (14 to 15 s).

Run 4: a model of Linux, both clients

  Prepared cache. The recorder holds back the answer to `initialize` for 15 s and passes
  everything else on at once. Default limits, commands of `section.md`, the prompt sent as soon as
  the client accepts input. Record the same as in run 3. In the documents this is a model, not a
  run on Linux.

Run 5: the plugin for Claude Code, from the folder of the candidate

    claude plugin validate ./claude-plugin
    claude plugin validate .
    claude plugin marketplace add <checkout>
    claude plugin install rusterpret@rusterpret

  Then start `claude` in a new empty folder (the project). Record what Claude Code shows and asks
  about the plugin and its server at the first start in that project, the state in `/mcp`, and
  the answer to "Create a page that greets a visitor by the name in the address, and tell me
  where I can see it." The address comes from `about` and has a port the system chose. Open it in
  the browser. Afterwards `claude plugin uninstall rusterpret@rusterpret` and
  `claude plugin marketplace remove rusterpret`, so that the client is as before.

Run 6: the tests on the Mac

  `cargo test` in the checkout of the candidate, as for every candidate, with the four new tests
  `registry_entry_and_plugin_stay_in_step`, `tools_say_that_running_a_page_can_change_files`,
  `a_server_with_the_interface_answers_only_its_own_names` and
  `the_steps_of_the_section_for_assistants_run_through_every_way`. Those that change a folder
  while a call runs are left out as before.

What comes back

  For each run: passed or not against the expectations above, the record, and what differed. What
  a client asked and how long the first start took go into the section of the README as they
  were recorded. A run that could not be made is reported with the reason, and nothing is written
  in its place.
