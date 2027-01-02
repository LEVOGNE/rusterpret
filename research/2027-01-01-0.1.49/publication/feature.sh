#!/bin/bash
W="$(cd "$(dirname "$0")" && pwd)"; PORT="$1"
probe() {
  local name="$1" bin="$2" R="$W/feature-$1"
  mkdir -p "$R/page" "$R/outside" "$R/cache"
  printf '[package]\nname = "linked-page"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n' > "$R/page/Cargo.toml"
  printf 'pub fn run() -> i32 {\n    7\n}\n' > "$R/page/index.rs"
  echo "== $name: $("$bin" --version)"
  start() { (cd "$R/page" && RUSTERPRET_CACHE="$R/cache" "$bin" serve . --port "$PORT") > "$R/server-$1.log" 2>&1 & PID=$!
    for i in $(seq 1 6000); do grep -q '^http://' "$R/server-$1.log" && break; kill -0 "$PID" 2>/dev/null || break; sleep 0.02; done; }
  stop() { kill "$PID"; wait "$PID" 2>/dev/null; sleep 0.3; ss -ltn | grep -q ":$PORT " && echo "PORT STILL OPEN"; }
  get() { curl -sS -m 90 -o "$R/body.txt" -w '%{http_code}' "http://127.0.0.1:$PORT/"; echo " $(head -c 400 "$R/body.txt" | sed "s#$W#<work>#g" | tr '\n' ' ')"; }
  start first; echo "first request: $(get)"; stop
  D=$(ls -d "$R/cache"/*/crates/*/ | while read d; do [ -d "$d/calls" ] && echo "$d"; done | tail -1)
  echo "the folder of the project in the cache: ${D#$W/}"
  mv "$D/calls" "$D/calls-away"; ln -s "$R/outside" "$D/calls"; printf '\n[features]\nseen = []\n' >> "$R/page/Cargo.toml"
  start linked; echo "with calls as a link to a folder outside, after a change of Cargo.toml: $(get)"
  echo "the folder outside holds $(ls -A "$R/outside" | wc -l) entries: $(ls -A "$R/outside" | tr '\n' ' ')"
  stop
}
echo "start $(date '+%F %T'), $(cat /proc/loadavg)"
probe 0.1.48 "$W/../pub048/inst-line/bin/rusterpret"
probe 0.1.49 "$W/inst-line/bin/rusterpret"
echo "end $(date '+%F %T')"
