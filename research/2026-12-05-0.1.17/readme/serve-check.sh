#!/bin/bash
# usage: serve-check.sh <binary> <port> <target> <workdir> -- <curl-path>...
# starts the server alone in the background, waits for its address line, runs the requests, ends exactly that process
bin="$1"; port="$2"; target="$3"; shift 3
log="$(mktemp "$TMPDIR/serve-XXXXXX.log")"
RUSTERPRET_CACHE="${RUSTERPRET_CACHE:?cache}" "$bin" serve "$target" --port "$port" > "$log" 2>&1 &
pid=$!
for i in $(seq 1 600); do
  grep -q '^http://' "$log" && break
  kill -0 "$pid" 2>/dev/null || { echo "SERVER ENDED:"; cat "$log"; exit 1; }
  sleep 0.1
done
echo "log: $(head -1 "$log")"
for path in "$@"; do
  case "$path" in
    edit:*) spec="${path#edit:}"; file="${spec%%|*}"; rest="${spec#*|}"; from="${rest%%|*}"; to="${rest#*|}"
            "/srv/az5-runner/.az5-runner/tmp/b2aa38d08329476493a21fe83149f83f/tools/readme017/edit.sh" "$file" "$from" "$to" || { kill "$pid"; exit 1; }
            echo "edit $file: $from -> $to";;
    *) printf 'GET %s -> ' "$path"; curl -sS -m 30 -o "$log.body" -w '%{http_code} %{content_type}\n' "http://127.0.0.1:$port$path"; head -c 600 "$log.body"; echo;;
  esac
done
kill "$pid"; wait "$pid" 2>/dev/null
echo "--- server log:"; cat "$log"; rm -f "$log" "$log.body"
