#!/bin/bash
W="$(cd "$(dirname "$0")" && pwd)"; PORT="$1"; OLD="$W/../pub046/inst-line/bin/rusterpret"; NEW="$W/inst-line/bin/rusterpret"
F="$W/feature"; RUN="$W/feature-run"; mkdir -p "$RUN"
serve() {
  local log="$1"; shift
  ("$@") > "$log" 2>&1 &
  PID=$!
  for i in $(seq 1 9000); do grep -q '^http://' "$log" && return 0; kill -0 "$PID" 2>/dev/null || { sed "s#$W#<work>#g" "$log"; return 1; }; sleep 0.02; done
}
stop() { kill "$PID" 2>/dev/null; wait "$PID" 2>/dev/null; sleep 0.3; ss -ltn | grep -q ":$PORT " && echo "PORT STILL OPEN"; }
echo "== a page with four threads and a mutex, and a page whose threads all wait"
for page in thread deadlock; do
  (cd "$F" && rustup run nightly-2026-11-14 rustc --edition 2024 -o "$RUN/$page" "$page-main.rs") || exit 1
  echo "native $page: $(timeout 5 "$RUN/$page"; echo "exit $?")" | tr '\n' ' '; echo
  for which in old new; do
    bin="$OLD"; [ "$which" = new ] && bin="$NEW"
    serve "$RUN/$page-$which.log" sh -c "cd '$F' && RUSTERPRET_CACHE='$W/cache-feature-$which' exec '$bin' serve $page.rs --port $PORT" || continue
    for turn in 1 2; do
      echo "$("$bin" --version) $page, request $turn: $(curl -sS -m 120 -D "$RUN/head" -o "$RUN/body" -w '%{http_code} ' "http://127.0.0.1:$PORT/"; grep -i '^x-rusterpret-error' "$RUN/head" | tr -d '\r' | tr '\n' ' '; head -c 300 "$RUN/body" | sed "s#$W#<work>#g" | head -3)"
    done
    stop
  done
done
echo "== MALLOC_ARENA_MAX in the environment of the analysis process, read from /proc"
for which in old new; do
  bin="$OLD"; [ "$which" = new ] && bin="$NEW"
  serve "$RUN/arenas-$which.log" sh -c "cd '$F' && RUSTERPRET_CACHE='$W/cache-feature-$which' exec '$bin' serve hello.rs --port $PORT" || continue
  echo "$("$bin" --version) answers $(curl -sS -m 120 "http://127.0.0.1:$PORT/")"
  for child in $(ps -o pid= --ppid "$PID"); do
    echo "  child $(tr '\0' ' ' < /proc/$child/cmdline | sed "s#$W#<work>#g" | cut -c1-60): $(tr '\0' '\n' < /proc/$child/environ | grep '^MALLOC_ARENA_MAX=' || echo 'MALLOC_ARENA_MAX is not set')"
  done
  stop
done
