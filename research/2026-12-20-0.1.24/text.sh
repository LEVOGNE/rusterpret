#!/bin/bash
BIN=${1:?program}; W=${2:?work folder}; PORT=${3:?port}
mkdir -p "$W/site"
printf 'pub fn run(x: i32) -> i32 {\n    let mut kept: Vec<i32> = Vec::new();\n    kept.push("a");\n    x\n}\n' > "$W/site/index.rs"
cd "$W/site"
RUSTERPRET_CACHE="$W/cache" RUSTERPRET_TOKEN=tok "$BIN" serve . --port "$PORT" --api > "$W/server.txt" 2>&1 &
PID=$!
for i in $(seq 1 3000); do grep -q '^http://' "$W/server.txt" && break; kill -0 $PID 2>/dev/null || break; sleep 0.1; done
ask() { curl -s -H 'Authorization: Bearer tok' -H 'Content-Type: application/json' -d "$2" "http://127.0.0.1:$PORT/.rusterpret/api/$1"; }
"$BIN" --version
for way in "describe {\"page\":\"/\"}" "run {\"page\":\"/\",\"arguments\":{\"x\":1}}"; do
  set -- $way
  ask "$1" "$2" | python3 -c '
import json, sys
answer = json.load(sys.stdin)
text = answer.get("report") or answer.get("body") or ""
lines = [line.strip() for line in text.splitlines() if "-->" in line]
print(sys.argv[1], "names in its text:", " | ".join(lines))' "$1"
done
kill $PID; while kill -0 $PID 2>/dev/null; do sleep 0.1; done
