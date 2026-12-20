#!/bin/bash
# usage: feature.sh <installed program> <work folder>   what is new in 0.1.24, with the installed command, on port 23615
BIN="$1"; W="$2"; PORT=23615
ask() { curl -sS -m 60 -H 'Authorization: Bearer tok' -H 'Content-Type: application/json' -d "$2" "http://127.0.0.1:$PORT/.rusterpret/api/$1"; }
served() {
  (cd "$1" || exit 1; RUSTERPRET_CACHE="$W/cache" RUSTERPRET_TOKEN=tok exec "$BIN" serve . --port "$PORT" $2) > "$W/feature.log" 2>&1 &
  pid=$!
  for i in $(seq 1 3000); do grep -q '^http://' "$W/feature.log" && break; kill -0 "$pid" 2>/dev/null || { cat "$W/feature.log"; exit 1; }; sleep 0.02; done
}
places() { python3 -c 'import json, sys; text = json.load(sys.stdin).get(sys.argv[1]) or ""; print(" | ".join(line.strip() for line in text.splitlines() if "-->" in line))' "$1"; }
echo "== $("$BIN" --version)"
mkdir -p "$W/single" "$W/project/src"
printf 'pub fn run(x: i32) -> i32 {\n    let mut kept: Vec<i32> = Vec::new();\n    kept.push("a");\n    x\n}\n' > "$W/single/index.rs"
echo "== a type error whose note points into the standard library, with --api"
served "$W/single" --api
echo "describe.report names: $(ask describe '{"page":"/"}' | places report)"
echo "run.body names: $(ask run '{"page":"/","arguments":{"x":1}}' | places body)"
echo "GET names: $(curl -sS -m 60 "http://127.0.0.1:$PORT/?x=1" | grep -- '-->' | tr -s ' ' | tr '\n' '|')"
kill "$pid"; wait "$pid" 2>/dev/null
echo "== the same page without --api"
served "$W/single" ""
echo "GET names: $(curl -sS -m 60 "http://127.0.0.1:$PORT/?x=1" | grep -- '-->' | tr -s ' ' | tr '\n' '|' | sed "s#$HOME#<home>#g")"
kill "$pid"; wait "$pid" 2>/dev/null
echo "== a project with adler2 2.0.1 from the registry folder of the cargo home, with --api"
printf '[package]\nname = "registry-page"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\nadler2 = { version = "=2.0.1", default-features = false }\n' > "$W/project/Cargo.toml"
printf 'fn main() {}\n' > "$W/project/src/main.rs"
printf 'pub fn run() -> u32 {\n    adler2::adler32_slice(1)\n}\n' > "$W/project/index.rs"
(cd "$W/project" && cargo generate-lockfile --offline 2>&1 | tail -1)
served "$W/project" --api
echo "describe.report names: $(ask describe '{"page":"/"}' | places report)"
printf 'pub fn run() -> u32 {\n    adler2::adler32_slice(b"abc")\n}\n' > "$W/project/index.rs"
echo "after the correction, run: $(ask run '{"page":"/"}' | python3 -c 'import json, sys; answer = json.load(sys.stdin); print(answer["status"], answer["body"])')"
echo "lines of the log with the real cargo home: $(ask log '{}' | grep -c "$HOME/.cargo")"
kill "$pid"; wait "$pid" 2>/dev/null
ss -ltn | grep -c ":$PORT "
