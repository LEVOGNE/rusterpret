Acceptance of the section for assistants: what the debugger runs, 2026-12-04

The candidate is the commit of the branch `assistants` named in the message that hands it over.
It prints `rusterpret 0.1.12` in its log, because the number is given at the release. Build and
install it outside the checkout as for every candidate, with the pinned toolchain, and put that
`rusterpret` first on the `PATH`. Record for every run: the machine (model, processor, macOS
version and build), the version of the client (`codex --version`, `claude --version`), the time
it started, and every file of the run with folders of the machine written as <site>,
<test-folder> and <home>. The recorder of the probe (`tower/recorder.py`, or the one of the Mac)
may stand in for `rusterpret` on the `PATH`; it changes nothing the client sees. The commands
start the server with `--port 0`, so the system picks the port: a recorder that looks at the site
over HTTP takes the port from the line `http://127.0.0.1:<port>/` the server writes to standard
error at its start, or from the answer of `about`, not from the arguments (`tower/recorder.py`
reads it from the arguments and needs that change).

Expected of the server in every run (the test above shows the same on Linux):

  - `tools/list`: 11 tools. `readOnlyHint` true and `destructiveHint` false for `about`, `pages`,
    `describe`, `read` and `log`; `readOnlyHint` false and `destructiveHint` true for `run`, `get`,
    `evaluate`, `write`, `move` and `remove`; `openWorldHint` false for all.
  - The page is asked for with `get` for `/` or with `run` for the page `/`; a client may choose
    either (Claude Code took `run` in the model of the early run). After the first `write`: status
    500, and the body holds `error[E0308]: mismatched types`, `index.rs:2:22` and
    ``expected `i32`, found `&str` ``.
  - The same after the correction: status 200, body `<h1>Rusterpret</h1><p>Total: 42</p>`.
  - The address the assistant named is `http://127.0.0.1:<port>/` with the port the server printed
    and `about` returned, never port 0.
  - The browser at that address: first 500 with the same diagnostic, then "Rusterpret" and
    "Total: 42". A request that names another host than `127.0.0.1:<port>` or `localhost:<port>`
    in its header `Host` gets 403, and its body begins with "While its interface for programs is
    on, this server answers only requests addressed to 127.0.0.1:<port> or localhost:<port>".

Run 1: Codex by hand, prepared cache

  In an empty folder, in a terminal (a real one or a pseudo-terminal the debugger drives), type the
  first command of `section.md` exactly, without further options:

    codex -c 'mcp_servers.rusterpret={command="rusterpret",args=["mcp",".","--port","0"]}'

  Paste the prompt of `section.md` as one message. Approve every question of the client about a
  tool of Rusterpret once, for this call only. Record: each question word for word, the tool it
  was about, the time from the prompt to the last answer, the calls the recorder saw, the answer
  the model wrote (with the address it named), and the two pictures of the browser, taken while
  the server holds the answer to the `get` or `run` that matters, as in the probe. Then end the client and
  record its exit code.

  Expected: a question before each call of `write` and also before each call of `get`, `run` or
  `evaluate`, whichever the client takes to run the page, because these tools now say
  `readOnlyHint` false. With 0.1.12, where `get` still said true, Codex 0.172.0
  asked only before `write` (»Allow the rusterpret MCP server to run tool "write"?«, twice) in the
  early run of 2026-12-04. Record also what Codex reads with its own shell and which resources of
  MCP it asks for before and while it works, since that needs no approval.

  The acceptance runs with the Codex a user gets on the day, 0.174.0 on the Mac on 2026-12-04, and
  the section names that version. 0.172.0, which is installed beside it, may run the same steps for
  comparison with the early run; it does not replace the run with 0.174.0.

Run 2: Claude Code by hand, prepared cache

  The steps of run 1 with the second command of `section.md`:

    claude --mcp-config '{"mcpServers":{"rusterpret":{"command":"rusterpret","args":["mcp",".","--port","0"]}}}'

  Whether Claude Code asks before a tool depends on its permission mode, which the user sets. In
  the profile of the Mac it showed "auto mode on" in the acceptance of 2026-12-04 and ran `write`,
  `get` and `about` without a question. So this run expects no particular question. Record: the
  permission mode the client shows, what it shows about the server at its start (a question to
  approve the server, `/mcp`) before the prompt is sent, every question word for word with the
  tool it was about, and every call of a tool of Rusterpret that ran without a question.

Run 2b: Claude Code in its default permission mode

  As run 2, with one option after the printed command, recorded as a deviation from it:

    claude --mcp-config '{"mcpServers":{"rusterpret":{"command":"rusterpret","args":["mcp",".","--port","0"]}}}' --permission-mode default

  Record the same as in run 2. This run says what Claude Code asks in its default mode; the
  section quotes it as such.

Run 3: the first start with an empty cache, each client with its default limits

  Point `RUSTERPRET_CACHE` at an empty folder for the server (through the recorder, or exported in
  the terminal before the client starts) and start each client with its command of `section.md`.
  Send the prompt as soon as the client accepts input, without waiting. Record: the time from the
  start of the client to the answer of `initialize`; whether the tools of Rusterpret are there in
  the first turn, come later, or are missing; what the client shows meanwhile; and whether the
  preparation finished (the file `ready` in the cache folder). The Mac prepares in about 8 s, so
  this run alone does not answer the question for Linux (14 to 15 s).

Run 4: a model of Linux, both clients

  Prepared cache. One barrier of 15 s that starts with the first message of the client: the
  recorder holds back every answer of the server until 15 s after that first message, whatever the
  message was (`initialize`, `server/discover` of the revision 2026-07-28, a later `initialize` a
  client falls back to, `tools/list` and any other), and passes the held answers on in their order
  when the barrier ends. Messages of the client go to the server at once. This is how a server that
  prepares the standard library for 15 s looks to a client, because the server answers nothing
  before the preparation ends. Default limits, commands of `section.md`, the prompt sent as soon as
  the client accepts input. Record the same as in run 3, and which messages the client sent before
  the barrier ended. In the documents this is a model, not a run on Linux.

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

  In the checkout of the candidate, first the whole suite without a filter:

    cargo test 2>&1 | tee tests.txt

  It holds the five new tests `registry_entry_and_plugin_stay_in_step`,
  `tools_say_that_running_a_page_can_change_files`,
  `a_server_with_the_interface_answers_only_its_own_names`,
  `the_commands_of_the_section_start_the_server_on_a_free_port` and
  `the_steps_of_the_section_for_assistants_run_through_every_way`. Every failure is a finding and
  is reported with its name and its output.

  Seven tests change a folder while a call or a read runs. If the run without a filter cannot be
  made because of them, run the suite once more and leave out exactly these seven, by their full
  names, and no other test:

    cargo test -- --exact \
      --skip remove_dir_all_removes_only_the_link_when_a_folder_is_swapped_for_one_before_it_is_opened \
      --skip remove_dir_all_works_on_in_the_open_folder_when_it_is_swapped_for_a_link_after_it_was_opened \
      --skip a_folder_swapped_for_a_link_between_the_check_and_the_use_of_a_path_keeps_the_call_inside \
      --skip a_page_climbs_no_higher_than_the_served_folder_from_a_folder_moved_out_of_it \
      --skip an_operation_of_the_interface_stays_inside_when_a_folder_is_swapped_for_a_link_between_its_check_and_its_use \
      --skip a_file_a_page_and_a_module_are_read_where_they_were_checked_when_a_folder_is_swapped_for_a_link \
      --skip a_link_a_page_makes_while_the_interface_is_on_leads_no_checked_read_out_of_the_served_folder \
      2>&1 | tee tests-without-seven.txt

  Report for each run: the command, the numbers of passed, failed and ignored tests, the name of
  every test that was left out and why, and the name and output of every failure.

What comes back

  For each run: passed or not against the expectations above, the record, and what differed. What
  a client asked and how long the first start took go into the section of the README as they
  were recorded. A run that could not be made is reported with the reason, and nothing is written
  in its place.
