#!/bin/bash
tree="$1"; out="$2"; port="$3"
program="$tree/target/release/rusterpret"
home="$out/cargo-home"
project="$out/project"
mkdir -p "$home" "$project/src"
printf '[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "%s"\n' "$tree/tests/crates" > "$home/config.toml"
for file in Cargo.toml Cargo.lock index.rs index-two.rs src/main.rs; do cp "$tree/research/2026-12-04-first-crate/project/$file" "$project/$file"; done
wait_for() { for i in $(seq 1 3000); do grep -q '^http://' "$1" && return 0; kill -0 "$2" 2>/dev/null || return 1; sleep 0.02; done; return 1; }
echo "=== rusterpret serve in the project, with strsim in the cargo home"
cd "$project" || exit 1
cp "$tree/research/2026-12-04-first-crate/project/index.rs" index.rs
CARGO_HOME="$home" RUSTERPRET_CACHE="$tree/target/tmp/cache" "$program" serve --port "$port" > "$out/serve.log" 2>&1 &
pid=$!; wait_for "$out/serve.log" "$pid"; cat "$out/serve.log"
echo "GET /: $(curl -sS -m 30 "http://127.0.0.1:$port/")"
cp index-two.rs index.rs
echo "GET / after index-two.rs was copied over index.rs: $(curl -sS -m 30 "http://127.0.0.1:$port/")"
kill "$pid"; wait "$pid" 2>/dev/null
echo "=== cargo run in the same project"
cp "$tree/research/2026-12-04-first-crate/project/index.rs" index.rs
echo "index.rs: $(CARGO_HOME="$home" cargo run --offline -q --target-dir "$out/native" 2>&1 | tail -1)"
cp index-two.rs index.rs
echo "index-two.rs: $(CARGO_HOME="$home" cargo run --offline -q --target-dir "$out/native" 2>&1 | tail -1)"
cp "$tree/research/2026-12-04-first-crate/project/index.rs" index.rs
echo "=== --api with the cache folder in cache/rusterpret of the project"
CARGO_HOME="$home" RUSTERPRET_TOKEN=readme-token RUSTERPRET_CACHE="$project/cache/rusterpret" "$program" serve --port "$port" --api > "$out/inside.log" 2>&1
echo "exit code $?"; cat "$out/inside.log"; echo "made: $(ls -d "$project/cache" 2>/dev/null || echo nothing)"
echo "=== --api with the cache folder in .cache/rusterpret of the project"
prepared="$(ls -d "$tree/target/tmp/cache/$(grep -m1 '^version' "$tree/Cargo.toml" | cut -d'"' -f2)-"* | head -1)"
mkdir -p "$project/.cache/rusterpret" && cp -al "$prepared" "$project/.cache/rusterpret/"
CARGO_HOME="$home" RUSTERPRET_TOKEN=readme-token RUSTERPRET_CACHE="$project/.cache/rusterpret" "$program" serve --port "$port" --api > "$out/dot.log" 2>&1 &
pid=$!; wait_for "$out/dot.log" "$pid"; head -4 "$out/dot.log"
echo "GET /: $(curl -sS -m 30 "http://127.0.0.1:$port/")"
ready="$(cd "$project" && ls .cache/rusterpret/*/ready | head -1)"
echo "read $ready: $(curl -sS -m 30 -o /dev/null -w '%{http_code}' -H 'Authorization: Bearer readme-token' -H 'Content-Type: application/json' -d "{\"file\":\"$ready\"}" "http://127.0.0.1:$port/.rusterpret/api/read")"
kill "$pid"; wait "$pid" 2>/dev/null
ss -ltn | grep ":$port " && echo "STILL LISTENING"
echo "=== done"
