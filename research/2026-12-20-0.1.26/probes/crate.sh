#!/bin/bash
set -u
program=${1:?program}
work=${2:?work folder with home/ and site/}
port=${3:?port}
shift 3
rm -rf "$work/cache"
cd "$work/site" || exit 1
CARGO_HOME=$work/home RUSTERPRET_CACHE=$work/cache RUSTERPRET_TOKEN=tok SECRET_PROBE=geheim-4711 "$program" serve . --port "$port" --api > "$work/log.txt" 2>&1 &
pid=$!
for _ in $(seq 1 600); do
    grep -q '^http://' "$work/log.txt" && break
    kill -0 "$pid" 2>/dev/null || break
    sleep 0.2
done
for x in "$@"; do
    echo "x=$x: $(curl -s -m 120 -H 'Authorization: Bearer tok' -H 'Content-Type: application/json' -d "{\"page\":\"/\",\"arguments\":{\"x\":$x}}" "http://127.0.0.1:$port/.rusterpret/api/run" | cut -c1-500)"
done
kill "$pid"
wait "$pid" 2>/dev/null
echo "listeners left: $(ss -ltn | grep -c ":$port ")"
cat "$work"/cache/*/crates/*/message-of-* 2>/dev/null | grep -v '^$' | cut -c1-300 | head -30
