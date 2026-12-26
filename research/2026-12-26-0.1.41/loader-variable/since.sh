#!/bin/bash
W="$1"; shift
for pair in "$@"; do
  bin="${pair%%=*}"; cache="${pair#*=}"
  rm -f "$W/loaded.txt"
  (cd "$W/site" && RUSTERPRET_CACHE="$cache" exec "$bin" serve . --port 29739) > "$W/since.log" 2>&1 &
  pid=$!
  for i in $(seq 1 3000); do grep -q '^http://' "$W/since.log" && break; kill -0 "$pid" 2>/dev/null || break; sleep 0.02; done
  answer=$(curl -sS -m 120 -o "$W/since.body" -w '%{http_code}' http://127.0.0.1:29739/ 2>&1)
  kill "$pid" 2>/dev/null; wait "$pid" 2>/dev/null
  loaded=$(sed "s#.*/##" "$W/loaded.txt" 2>/dev/null | sort | uniq -c | tr -s ' ' | tr '\n' ';')
  echo "$("$bin" --version 2>/dev/null || echo "$bin"): status $answer, $(head -c 90 "$W/since.body" | tr '\n' ' ') | the witness was loaded into: ${loaded:-nothing}"
  rm -rf "$W/site/target" "$W/site/Cargo.lock"
done
