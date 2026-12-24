#!/bin/sh
set -u
here=$(cd "$(dirname "$0")" && pwd)
for opt in 0 3; do
for page in true false; do
for lib in true false; do
cat > "$here/Cargo.toml" <<TOML
[package]
name = "p"
version = "0.1.0"
edition = "2024"

[dependencies]
l = { path = "l" }

[profile.dev]
opt-level = $opt
overflow-checks = $page

[profile.dev.package.l]
overflow-checks = $lib
TOML
echo "== opt-level $opt, page overflow-checks $page, library overflow-checks $lib"
(cd "$here" && cargo run --offline --quiet 2>&1)
done
done
done
