# Rusterpret

Read [`CONTRIBUTING.md`](CONTRIBUTING.md) first. In this project it is the single working document:
it replaces `PROJEKT.md`, `TESTPLAN.md`, `tasks/todo.md` and `tasks/lessons.md` of the general process.
The owner decided this on 2026-11-28: one English file, and the repository and the working folder stay
identical. Open work is the last section of `CONTRIBUTING.md`. Lessons go to the section "Mistakes and
what they taught" of `CHANGELOG.md`.

The general laws apply. What is specific to this project:

- The test plan is the section "Test plan" of [`CONTRIBUTING.md`](CONTRIBUTING.md#test-plan). After
  every change: `uv run --no-project testctl.py quick`.
- Public documents (`README.md`, `CHANGELOG.md`, `BENCHMARKS.md`) exist in six languages: English in
  the root, German, Spanish, French, Turkish and Arabic under `docs/<language>/`. Every change is made
  in all six in the same step.
- Compiler interfaces (`rustc_private`) are read from the source of the pinned commit, never written
  from memory.
- `cargo package` and `cargo publish` only with `--target-dir target/verify`.
- After a real browser session, read the server log. Browsers behave differently from `curl`.
- Since 2026-11-28 the owner no longer approves each version. A version is committed, tagged, pushed
  and published as soon as the release procedure in `CONTRIBUTING.md` is complete, and never before.
- Do not leave files in the project folder that are not in the repository, apart from what
  `.gitignore` lists.
- With every release the `version` in `server.json` moves along, at the top and in the package; the
  test `registry_entry_and_plugin_stay_in_step` enforces it. After `cargo publish` always comes
  `mcp-publisher publish`, so that the MCP Registry knows the new version, and then the check that
  https://registry.modelcontextprotocol.io/v0/servers?search=io.github.LEVOGNE/rusterpret shows it.
  The line `mcp-name: io.github.LEVOGNE/rusterpret` in the README stays visible and unchanged.
