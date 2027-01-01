#!/bin/bash
W="$(cd "$(dirname "$0")" && pwd)"; PORT="$1"; OLD="$W/../pub047/inst-line/bin/rusterpret"; NEW="$W/inst-line/bin/rusterpret"
F="$W/feature"; RUN="$W/feature-run"; mkdir -p "$RUN"
serve() {
  local log="$1"; shift
  ("$@") > "$log" 2>&1 &
  PID=$!
  for i in $(seq 1 9000); do grep -q '^http://' "$log" && return 0; kill -0 "$PID" 2>/dev/null || { sed "s#$W#<work>#g" "$log"; return 1; }; sleep 0.02; done
}
stop() { kill "$PID" 2>/dev/null; wait "$PID" 2>/dev/null; sleep 0.3; ss -ltn | grep -q ":$PORT " && echo "PORT STILL OPEN"; }
echo "== two threads that sleep 600 ms at once, a sleep of 11 s, available_parallelism, recv_timeout of 300 ms"
for page in sleep long cores timed; do
  (cd "$F" && rustup run nightly-2026-11-14 rustc --edition 2024 -o "$RUN/$page" "$page-main.rs") || exit 1
  start=$(date +%s.%N)
  echo "native $page: $(timeout 20 "$RUN/$page"; echo "exit $?") after $(echo "$(date +%s.%N) - $start" | bc) s" | tr '\n' ' '; echo
  for which in old new; do
    bin="$OLD"; [ "$which" = new ] && bin="$NEW"
    serve "$RUN/$page-$which.log" sh -c "cd '$F' && RUSTERPRET_CACHE='$W/cache-feature-$which' exec '$bin' serve $page.rs --port $PORT" || continue
    for turn in 1 2; do
      echo "$("$bin" --version) $page, request $turn: $(curl -sS -m 120 -D "$RUN/head" -o "$RUN/body" -w '%{http_code} in %{time_total} s ' "http://127.0.0.1:$PORT/"; grep -i '^x-rusterpret-error' "$RUN/head" | tr -d '\r' | tr '\n' ' '; head -c 300 "$RUN/body" | sed "s#$W#<work>#g" | head -3)"
    done
    stop
  done
done
