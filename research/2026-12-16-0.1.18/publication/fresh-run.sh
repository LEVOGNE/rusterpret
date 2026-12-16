#!/bin/bash
found="$(command -v rusterpret)"; echo "a new bash finds: $found"; ls -l "$found" | awk '{print $5 " bytes"}'
log="$HOME/work/serve.log"; start=$(date +%s.%N)
(cd "$HOME/work" && exec rusterpret serve hello.rs --port 22076) > "$log" 2>&1 &
pid=$!
for i in $(seq 1 3000); do grep -q '^http://' "$log" && break; kill -0 "$pid" 2>/dev/null || { cat "$log"; exit 1; }; sleep 0.02; done
echo "until the address is printed: $(echo "$(date +%s.%N) - $start" | bc) s"; grep serving "$log"
echo "answer: $(curl -sS -m 30 http://127.0.0.1:22076/)"
sed 's/6 \* 7/6 * 8/' "$HOME/work/hello.rs" > "$HOME/work/hello.new" && mv "$HOME/work/hello.new" "$HOME/work/hello.rs"
echo "after the edit: $(curl -sS -m 30 http://127.0.0.1:22076/)"; kill "$pid"; wait "$pid" 2>/dev/null
