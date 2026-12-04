# Rusterpret

Create a local Rust web page from Claude, inspect the compiler's diagnostic, and refresh the browser after the agent fixes the page. Install Rusterpret with the matching Rust toolchain first. The client must be able to find the rusterpret executable on its PATH. Enable this plugin, choose a folder for the pages, and select a free local preview port. Try an empty folder for the first run.

The plugin starts a local Rusterpret process over standard input and output. It enables the loopback browser preview on the port you choose. Its tools can read, create, change, move, remove, and execute files in the selected project, subject to Rusterpret's documented limits. Compiler diagnostics, requested file contents and tool results are returned to your Claude session. Rusterpret is for local development with trusted code.

Ask Claude to create a page with a deliberate Rust type mismatch, request it, explain the diagnostic, fix the line, and request it again. Keep the client open and visit the preview address shown by the server.
