#!/bin/bash
tree="$1"; out="$2"; port="$3"
program="$tree/target/release/rusterpret"
mkdir -p "$out"
project="$(mktemp -d "$out/project-XXXXXX")"
cp -R "$tree/research/2026-12-05-local-library/project/." "$project/"
library="$project/mylib/src/lib.rs"
wait_for() { for i in $(seq 1 3000); do grep -q '^http://' "$1" && return 0; kill -0 "$2" 2>/dev/null || return 1; sleep 0.02; done; return 1; }
echo "=== rusterpret serve in research/2026-12-05-local-library/project"
(cd "$project" || exit 1; RUSTERPRET_CACHE="$tree/target/tmp/cache" exec "$program" serve --port "$port") > "$out/serve.log" 2>&1 &
pid=$!; wait_for "$out/serve.log" "$pid"; head -3 "$out/serve.log" | sed "s#$project#<project>#g"
echo "GET /: $(curl -sS -m 30 "http://127.0.0.1:$port/")"
bash "$(dirname "$0")/edit.sh" "$library" "self.start + 1" "self.start + 2" && echo "edit mylib/src/lib.rs: self.start + 1 -> self.start + 2"
echo "GET / after the change of the library: $(curl -sS -m 30 "http://127.0.0.1:$port/")"
echo "page unchanged: $(cmp -s "$project/index.rs" "$tree/research/2026-12-05-local-library/project/index.rs" && echo yes || echo no)"
kill "$pid"; wait "$pid" 2>/dev/null
grep -E 'prepared|library|GET' "$out/serve.log" | sed "s#$project#<project>#g" | tail -6
echo "=== cargo run in the same project"
bash "$(dirname "$0")/edit.sh" "$library" "self.start + 2" "self.start + 1"
echo "with self.start + 1: $(cargo run --offline -q --manifest-path "$project/Cargo.toml" --target-dir "$out/native" 2>&1 | tail -1)"
bash "$(dirname "$0")/edit.sh" "$library" "self.start + 1" "self.start + 2"
echo "with self.start + 2: $(cargo run --offline -q --manifest-path "$project/Cargo.toml" --target-dir "$out/native" 2>&1 | tail -1)"
ss -ltn | grep ":$port " && echo "STILL LISTENING"
echo "=== done"
