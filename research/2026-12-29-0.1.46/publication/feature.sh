#!/bin/bash
W="$(cd "$(dirname "$0")" && pwd)"; PORT="$1"; OLD="$W/../pub045/inst-line/bin/rusterpret"; NEW="$W/inst-line/bin/rusterpret"
F="$W/feature"; RUN="$W/feature-run"; mkdir -p "$RUN"
serve() {
  local log="$1"; shift
  ("$@") > "$log" 2>&1 &
  PID=$!
  for i in $(seq 1 9000); do grep -q '^http://' "$log" && return 0; kill -0 "$PID" 2>/dev/null || { sed "s#$W#<work>#g" "$log"; return 1; }; sleep 0.02; done
}
stop() { kill "$PID" 2>/dev/null; wait "$PID" 2>/dev/null; sleep 0.3; ss -ltn | grep -q ":$PORT " && echo "PORT STILL OPEN"; }
echo "== open files, soft limit 256 and 4096"
(cd "$F" && rustup run nightly-2026-11-14 rustc --edition 2024 -o "$RUN/native" main.rs) || exit 1
for soft in 256 4096; do
  echo "native under $soft: $(cd "$F" && sh -c "ulimit -S -n $soft && exec \"\$0\"" "$RUN/native")"
  for which in old new; do
    bin="$OLD"; [ "$which" = new ] && bin="$NEW"
    serve "$RUN/files-$which-$soft.log" sh -c "cd '$F' && ulimit -S -n $soft && RUSTERPRET_CACHE='$W/cache-feature-$which' exec '$bin' serve live.rs --port $PORT" || exit 1
    echo "$("$bin" --version) under $soft: $(curl -sS -m 60 -o "$RUN/body" -w '%{http_code} ' "http://127.0.0.1:$PORT/?x=0"; cat "$RUN/body")"
    stop
  done
done
echo "== --analysis-memory 1024 with an empty cache folder, then 4096 on the same folder"
for which in old new; do
  bin="$OLD"; [ "$which" = new ] && bin="$NEW"
  for mib in 1024 4096; do
    serve "$RUN/memory-$which-$mib.log" sh -c "cd '$F' && RUSTERPRET_CACHE='$W/cache-memory-$which' exec '$bin' serve hello.rs --port $PORT --analysis-memory $mib" || { echo "$("$bin" --version) with $mib: no address"; continue; }
    echo "$("$bin" --version) with $mib: $(curl -sS -m 300 -o "$RUN/body" -w '%{http_code}' "http://127.0.0.1:$PORT/")"
    head -c 1200 "$RUN/body" | sed "s#$W#<work>#g"; echo
    grep -i 'analysis-memory\|may fail' "$RUN/memory-$which-$mib.log" | sed "s#$W#<work>#g" | head -5
    stop
  done
done
