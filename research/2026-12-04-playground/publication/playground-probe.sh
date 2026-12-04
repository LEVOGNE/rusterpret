#!/bin/bash
bin="$1"; cache="$2"; home="$3"; port=20015; door=20016
log="$home.log"; mkdir -p "$home"
base="http://127.0.0.1:$port"
start=$(date +%s.%N)
RUSTERPRET_CACHE="$cache" TMPDIR="$home" "$bin" playground --port "$port" --preview-port "$door" > "$log" 2>&1 &
pid=$!
for i in $(seq 1 3000); do grep -q 'isolation:' "$log" && break; kill -0 "$pid" 2>/dev/null || { cat "$log"; exit 1; }; sleep 0.02; done
echo "until the playground is ready: $(echo "$(date +%s.%N) - $start" | bc) s"
sed -n '1,8p' "$log"
echo "page: $(curl -sS -o /dev/null -w '%{http_code} %{content_type}' "$base/")"
post() { curl -sS -m 120 -X POST -H 'Content-Type: application/json' ${2:+-H "Authorization: Bearer $2"} --data-binary "${3:-}" "$base$1"; }
field() { python3 -I -c 'import json,sys; print(json.loads(sys.argv[1])[sys.argv[2]])' "$1" "$2"; }
opened=$(post /.rusterpret/playground/session)
token=$(field "$opened" session); preview=$(field "$opened" preview)
echo "session opened, preview at ${preview%/*/}/<key>/"
show() { curl -sS -m 120 -o "$home/shown.html" -D "$home/shown.head" -w '%{http_code}' "$preview$1"; }
echo "first preview: $(show '') in $(curl -sS -m 120 -o /dev/null -w '%{time_total}' "$preview") s (second request)"
grep -i '^content-security-policy' "$home/shown.head" | tr -d '\r'
grep -oE '<button[^>]*>[^<]*</button>' "$home/shown.html" | head -2
source=$(post /.rusterpret/api/read "$token" '{"file":"index.rs"}')
text=$(field "$source" content)
renamed=$(python3 -I -c 'import json,sys; print(json.dumps({"file":"index.rs","content":sys.argv[1].replace("\"Erledigt\";","\"Abhaken\";",1)}))' "$text")
echo "save renamed: $(post /.rusterpret/api/write "$token" "$renamed" | head -c 120)"
echo "preview after the save: $(show '')"; grep -oE '<button[^>]*>[^<]*</button>' "$home/shown.html" | head -2
broken=$(python3 -I -c 'import json,sys; print(json.dumps({"file":"index.rs","content":sys.argv[1].replace("\"Erledigt\";","5;",1)}))' "$text")
echo "save a type error: $(post /.rusterpret/api/write "$token" "$broken" | head -c 120)"
echo "preview with the error: $(show '')"; grep -oE 'error\[E[0-9]+\][^<]*' "$home/shown.html" | head -2
echo "save the fix: $(post /.rusterpret/api/write "$token" "$renamed" | head -c 120)"
echo "preview after the fix: $(show '')"; grep -oE '<button[^>]*>[^<]*</button>' "$home/shown.html" | head -1
second=$(post /.rusterpret/playground/session)
other=$(field "$second" preview)
echo "second session: $(curl -sS -m 120 -o "$home/other.html" -w '%{http_code}' "$other")"; grep -oE '<button[^>]*>[^<]*</button>' "$home/other.html" | head -1
reset=$(post /.rusterpret/playground/reset "$token")
echo "reset: new token differs: $([ "$(field "$reset" session)" != "$token" ] && echo yes || echo no); old preview now: $(curl -sS -m 30 -o /dev/null -w '%{http_code}' "$preview")"
kill "$pid"; wait "$pid" 2>/dev/null
echo "log:"; sed -n '9,$p' "$log" | sed -E 's#/preview/[A-Za-z0-9_-]+#/preview/<key>#g' | cut -c1-160
