#!/bin/bash
set -u
base="$1"; binary="$2"; port="$3"
site="$base/site"; cache="$base/cache"
mkdir -p "$site/left/src" "$cache"
printf '[package]\nname = "page"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\nleft = { path = "left" }\n' > "$site/Cargo.toml"
printf 'pub fn run() -> i32 {\n    left::seven()\n}\n' > "$site/index.rs"
printf '[package]\nname = "left"\nversion = "0.1.0"\nedition = "2024"\n' > "$site/left/Cargo.toml"
printf 'pub fn seven() -> i32 {\n    7\n}\n' > "$site/left/src/lib.rs"
cd "$site"
for round in 1 2 3 4 5 6; do
  RUSTERPRET_CACHE="$cache" "$binary" serve . --port "$port" > "$base/server-$round.log" 2>&1 &
  server=$!
  for wait in $(seq 1 600); do curl -s -o /dev/null "http://127.0.0.1:$port/" && break; sleep 0.5; done
  echo "round $round server $server first: $(curl -s -w ' %{http_code}' "http://127.0.0.1:$port/") $(date '+%T')"
  printf '\n[features]\nround%s = []\n' "$round" >> Cargo.toml
  curl -s -o /dev/null "http://127.0.0.1:$port/" &
  asked=$!
  seen=""
  for spin in $(seq 1 200000); do
    seen=$(find "$cache" -maxdepth 5 -name "*-$server-*-paths" -print -quit 2>/dev/null)
    [ -n "$seen" ] && break
    kill -0 $asked 2>/dev/null || break
  done
  kill -9 $server; wait $server 2>/dev/null; wait $asked 2>/dev/null
  echo "round $round seen while running: ${seen:-nothing}"
  echo "round $round left after the kill:"; find "$cache" -maxdepth 5 \( -path "*/manifests/*" -o -path "*/calls/*" \) -name "*$server*" -print
done
