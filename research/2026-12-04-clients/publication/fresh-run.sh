#!/bin/bash
cd "$HOME/work" || exit 1
echo "found: $(command -v rusterpret)"
start=$(date +%s.%N)
rusterpret serve hello.rs --port 23034 > server.log 2>&1 &
pid=$!
trap 'kill $pid 2>/dev/null; wait $pid 2>/dev/null' EXIT
for i in $(seq 1 3000); do grep -q '^http://' server.log && break; kill -0 "$pid" 2>/dev/null || { cat server.log; exit 1; }; sleep 0.02; done
echo "first start: $(echo "$(date +%s.%N) - $start" | bc) s"
echo "answer: $(curl -sS -m 20 http://127.0.0.1:23034/)"
sed 's/6 \* 7/6 * 8/' hello.rs > hello.new && mv hello.new hello.rs
echo "after the edit: $(curl -sS -m 20 http://127.0.0.1:23034/)"
head -2 server.log
