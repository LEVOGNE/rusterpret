---
name: preview-rust-page
description: Create or edit a Rust web page with Rusterpret and check the response seen by a browser.
---

Use Rusterpret's about tool to report the active folder and preview address. Read an existing page before changing it. For a new page in an empty project use the write tool to create index.rs with a public run function.

Use get with address / to request the page. If the compiler reports an error, quote the source location and the type or borrow mismatch that matters to the user. After an authorized correction, request the same page again and report its observed HTTP status and body. Give the user the loopback preview address while the client is running.
