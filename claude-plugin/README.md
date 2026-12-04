# Rusterpret

Write web pages in plain Rust from a conversation with Claude. Claude writes a `.rs` file, the real Rust compiler checks it, Rusterpret runs it at once, and you reload the page in your browser. Nothing is built in between and no server restarts.

## Before you install

This plugin starts the program `rusterpret` and does not contain it. Install it first, with the one command in the [README of Rusterpret](https://github.com/LEVOGNE/rusterpret#install). The plugin finds it on your `PATH`.

## Install

Add the repository as a marketplace and install the plugin from it:

```console
$ claude plugin marketplace add LEVOGNE/rusterpret
$ claude plugin install rusterpret@rusterpret
```

## Use it

Open Claude Code in the folder that holds your pages, or in an empty folder, and ask for a page: "Create a page that greets a visitor by the name in the address." Claude writes `index.rs`, asks the page as a browser would, reads the compiler's diagnostic when the file does not compile, corrects it and tells you the address to open. The skill `preview-rust-page` leads Claude through these steps.

## What it runs and what it sends

The plugin starts one local process for the session: `rusterpret mcp` over the project folder, speaking MCP over standard input and output. The same process serves the site to your browser on `127.0.0.1`, on a free port the system picks, and to no other address. While the session runs, every program on this computer can read the project folder through that port, apart from files and folders whose names start with a dot, and a request that names another host than `127.0.0.1` or `localhost` with that port is refused.

The tools of the server read, write, move and delete files inside the project folder, and they run the pages in it. They reach nothing outside that folder and no file whose name starts with a dot. Rusterpret opens no connection to another computer, and a page it runs cannot open one. File contents, compiler diagnostics and the answers of pages go to your Claude session as tool results, and nowhere else.

The first start prepares the Rust standard library for interpretation, once, which takes several seconds and needs no network.
