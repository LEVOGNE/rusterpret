---
name: preview-rust-page
description: Create or change a Rust page that Rusterpret serves, and check what a browser gets. Use when the user wants a web page written in Rust, asks why a page of the project does not compile, or wants to see a change in the browser at once.
---

Work with the tools of the MCP server `rusterpret`. It serves the project folder: the page for `/` is `index.rs`, the page for `/name` is `name.rs`.

1. Call `about`. `serving` is the folder, and `address` is where a browser reaches the site. Tell the user that address.
2. Call `pages` to see which files exist. Read a file with `read` before you change it.
3. Write the page with `write`. A page is a Rust file with `pub fn run`. The parameters of `run` are the query parameters of the address, and `run` returns an integer or a `String` with HTML.
4. Call `get` with the address of the page. A page that does not compile answers with status 500, and `body` is the compiler's diagnostic. Quote its error code, the file with line and column, and the types it names.
5. Correct the source with `write` and call `get` again. Report the status and the body as they came back, not as you expect them.
6. Tell the user to reload the address in the browser. The server stays the same while you edit, and it ends with the session.
