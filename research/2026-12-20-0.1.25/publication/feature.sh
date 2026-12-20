#!/bin/bash
# usage: feature.sh <installed program> <work folder>   what is new in 0.1.25, with the installed command, on port 29734
BIN="$1"; W="$2"; PORT=29734
served() {
  (cd "$W/base" || exit 1; RUSTERPRET_CACHE="$W/cache" RUSTERPRET_TOKEN=tok exec "$BIN" serve site --port "$PORT" $1) > "$W/feature.log" 2>&1 &
  pid=$!
  for i in $(seq 1 3000); do grep -q '^http://' "$W/feature.log" && break; kill -0 "$pid" 2>/dev/null || { cat "$W/feature.log"; exit 1; }; sleep 0.02; done
}
page() { printf '%s\n' "$1" > "$W/base/site/index.rs"; }
shown() { curl -sS -m 60 "http://127.0.0.1:$PORT/" | sed "s#$W#<work>#g" | grep -E '^error|^note|^1 \||help|not shown'; }
echo "== $("$BIN" --version)"
mkdir -p "$W/base/site" "$W/base/outside/names"
printf 'const A: u8 = 1; // a-line-nobody-showed \377 rest\n' > "$W/base/outside/bad.rs"
printf 'x' > "$W/base/outside/names/statement.rs"
printf 'pub fn x() -> u8 { 1 }\n' > "$W/base/hidden.rs"
page 'pub fn run() -> u8 { 1 }'
for mode in --api ""; do
  echo "== the server started in the folder above the served one, ${mode:-without --api}"
  served "$mode"
  page "pub fn run() -> u8 { include!(\"$W/base/outside/bad.rs\"); 1 }"
  echo "-- include! by the absolute path of a file outside that is no UTF-8"; shown
  page 'pub fn run() -> u8 { include!("outside/bad.rs"); 1 }'
  echo "-- include! by a path that exists from the folder the server was started in"; shown
  page 'pub fn run() -> u8 { include!("outside/names/statemenx.rs"); 1 }'
  echo "-- include! beside a file with a similar name there"; shown
  page 'pub fn run() -> u8 { hidden::x() }'
  echo "-- a module that is not declared and lies in the folder the server was started in"; shown
  page 'pub fn run() -> u8 { 1 }'
  echo "-- the page again: $(curl -sS -m 60 "http://127.0.0.1:$PORT/")"
  echo "lines of the output of the server with the line of the file outside: $(grep -c 'a-line-nobody-showed' "$W/feature.log")"
  kill "$pid"; wait "$pid" 2>/dev/null
done
ss -ltn | grep -c ":$PORT "
