Submissions after the release that carries the section for assistants, 2026-12-04

Nothing here is done before that release is published: an entry describes a published version.
<version> below is its number. What was submitted, what was accepted and what only the owner can
do are recorded apart, after each step, by whoever did it.

1. The official MCP Registry

   Read on 2026-12-04 in modelcontextprotocol/registry at commit 0a04a16
   (docs/modelcontextprotocol-io/quickstart.mdx, authentication.mdx, versioning.mdx,
   package-types.mdx, internal/validators/registries/cargo.go, internal/api/handlers/v0/auth/github_at.go)
   and run with mcp-publisher v1.8.21 (registry-validate.txt).

   Anyone, before the owner starts:

     curl -s -H 'Accept: application/json' https://crates.io/api/v1/crates/rusterpret/<version>/readme

   returns {"url": "https://static.crates.io/readmes/rusterpret/rusterpret-<version>.html"}, and that
   page holds `mcp-name: io.github.LEVOGNE/rusterpret` followed by `<`, a space or the end of a line.
   If it does not, the registry refuses the entry ("Registry validation failed for package"), and only
   a further version on crates.io can carry the line.

   The owner, on a machine with a browser, because the login is the owner's own:

     $ brew install mcp-publisher
     $ git clone --depth 1 --branch v<version> https://github.com/LEVOGNE/rusterpret
     $ cd rusterpret
     $ mcp-publisher validate
     $ mcp-publisher login github
     $ mcp-publisher publish
     $ mcp-publisher logout

   `brew install` may be replaced by the archive of the release for the machine, checked against
   the file of checksums of the same release. `login github` prints a code and the address
   https://github.com/login/device; the owner opens it, enters the code and authorizes it with the
   account LEVOGNE. The registry then allows names below `io.github.LEVOGNE/` (github_at.go), and
   the account is a personal one, so no organisation is involved. `publish` sends `server.json` of
   the tag; the registry fetches the README of the crate from crates.io and looks for the line.
   Expected output: "✓ Successfully published" and "✓ Server io.github.LEVOGNE/rusterpret version
   <version>". No token of the vault is sent there.

   Anyone, afterwards:

     curl "https://registry.modelcontextprotocol.io/v0.1/servers?search=io.github.LEVOGNE/rusterpret"

   lists the entry. A published version of an entry cannot be changed; a correction is a new
   version of the crate and of the entry. The registry is in preview, and its documentation says
   that data may be reset before it is generally available.

2. Anthropic's directory: the plugin

   Read on 2026-12-04 on claude.com/docs/plugins/build, /submit and /pre-submission-checklist.
   A local MCP server is submitted only inside a plugin, from a folder of a GitHub repository.

   The owner, on claude.ai, because the submission needs the owner's plan, role and GitHub account:

   - Connect the GitHub account LEVOGNE on claude.ai, in the organisation that submits.
   - Open https://claude.ai/directory/manage, "Submit new", "Plugin bundle".
   - Repository `LEVOGNE/rusterpret`, plugin path `claude-plugin`, branch or tag `v<version>` (a tag
     stays on its commit; `main` would be followed with every push).
   - "Validate". `claude plugin validate ./claude-plugin` passed with Claude Code 2.1.332 and 2.1.336
     with nothing to report. Expected from the checklist: the plugin starts `rusterpret`, a program
     on the `PATH` that is not a file of the plugin, so the portal may hold the version for a reviewer
     ("MCP server command wasn't read"). That is a hold, not a refusal.
   - "Data handling": the plugin reads, writes and runs files of the project folder only, sends
     nothing to another service, keeps nothing apart from what it writes into that folder, and
     serves the folder on `127.0.0.1` (its README says this). The answers are the owner's.
   - "Compliance": the contact address and the four acknowledgements are the owner's.
   - "Submit for review". The portal checks every version of the tracked tag again.

   Not tried yet, and to be tried before or right after the submission: the plugin installed from
   GitHub (`claude plugin marketplace add LEVOGNE/rusterpret`), and in a local session of Cowork.

3. OpenAI

   Nothing is built or submitted. Read by the debugger on 2026-12-04: a plugin for the desktop is
   submitted by an approved organisation, with the program inside the package. A program of
   Rusterpret that can be moved does not exist: build.rs binds it to the libraries of the toolchain
   it was built with, and the first start needs cargo and the sources of that toolchain.
