#!/bin/sh
# usage: ran.sh <program>   runs the playground lines of the README table "What was actually run" on ports 21117/21118
base=/srv/az5-runner/.az5-runner/tmp/b2aa38d08329476493a21fe83149f83f/run-readme020b/play
program="$1"
app=http://127.0.0.1:21117
start() {
  RUSTERPRET_CACHE="${RAN_CACHE:-$base/cache}" nohup "$program" playground --port 21117 --preview-port 21118 "$@" > "$base/ran.log" 2>&1 &
  echo $! > "$base/ran.pid"
  for i in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20; do grep -q 'isolation:' "$base/ran.log" && break; python3 -c "import time; time.sleep(0.25)"; done
  head -4 "$base/ran.log"
}
stop() {
  kill "$(cat "$base/ran.pid")"; python3 -c "import time; time.sleep(1)"
  ss -ltn | grep -E ':2111[78]\b' && echo "STILL LISTENING"
  kill -0 "$(cat "$base/ran.pid")" 2>/dev/null && echo "STILL RUNNING"
  echo "-- stopped"
}
field() { python3 -c "import json,sys; print(json.loads(sys.argv[1])[sys.argv[2]])" "$1" "$2"; }
echo "== program: $program, $("$program" --version 2>&1 | head -1)"
echo "== 1 default playground"
start
one=$(curl -s -X POST $app/.rusterpret/playground/session); s1=$(field "$one" session); p1=$(field "$one" preview)
echo "session answer keys: $(python3 -c "import json,sys; d=json.loads(sys.argv[1]); print(sorted(d), len(d['session']), d['isolation'], d['idle_seconds'])" "$one")"
echo "describe: $(curl -s -H "Authorization: Bearer $s1" "$app/.rusterpret/api/describe?page=/")"
echo "form: $(curl -s -o /dev/null -w '%{http_code} %{redirect_url}' -d id=A-102 "$p1" | sed 's#preview/[0-9a-f]*#preview/<key>#')"
echo "after form: $(curl -s "$p1" | grep -c '>Erledigt<') buttons Erledigt; $(curl -s "$p1" | grep 'A-102')"
python3 - "$s1" "$app" <<'PY'
import json, sys, urllib.request
session, app = sys.argv[1], sys.argv[2]
def call(operation, given):
    request = urllib.request.Request(f"{app}/.rusterpret/api/{operation}", json.dumps(given).encode(), {"Authorization": f"Bearer {session}", "Content-Type": "application/json"})
    return json.loads(urllib.request.urlopen(request).read())
source = call("read", {"file": "index.rs"})["content"]
print("write:", call("write", {"file": "index.rs", "content": source.replace('"Erledigt"', '"Abhaken"')}))
PY
echo "after write: $(curl -s "$p1" | grep -c '>Abhaken<') buttons Abhaken, $(curl -s "$p1" | grep -c '>Erledigt<') buttons Erledigt; $(curl -s "$p1" | grep 'A-102')"
two=$(curl -s -X POST $app/.rusterpret/playground/session); s2=$(field "$two" session); p2=$(field "$two" preview)
echo "second session: $(curl -s "$p2" | grep -c '>Erledigt<') buttons Erledigt, $(curl -s "$p2" | grep -c ': erledigt') cases done"
new=$(curl -s -X POST -H "Authorization: Bearer $s1" $app/.rusterpret/playground/reset); s3=$(field "$new" session); p3=$(field "$new" preview)
echo "reset: old preview $(curl -s -o /dev/null -w '%{http_code}' "$p1"), old session $(curl -s -o /dev/null -w '%{http_code}' -H "Authorization: Bearer $s1" $app/.rusterpret/api/about), new preview $(curl -s "$p3" | grep -c '>Erledigt<') buttons Erledigt, $(curl -s "$p3" | grep -c ': erledigt') cases done"
echo "broken page: $(python3 - "$s3" "$app" <<'PY'
import json, sys, urllib.request
session, app = sys.argv[1], sys.argv[2]
request = urllib.request.Request(f"{app}/.rusterpret/api/write", json.dumps({"file": "index.rs", "content": "pub fn run() -> i32 {\n    \"text\"\n}\n"}).encode(), {"Authorization": f"Bearer {session}", "Content-Type": "application/json"})
print(json.loads(urllib.request.urlopen(request).read()))
PY
)"
curl -s -i "$p3" | grep -iE '^HTTP|x-rusterpret-error|^error' | tr -d '\r'
echo "root of the preview port: $(curl -s -o /dev/null -w '%{http_code}' http://127.0.0.1:21118/) and /about there: $(curl -s -o /dev/null -w '%{http_code}' http://127.0.0.1:21118/about); a preview at the port of the editor: $(curl -s -o /dev/null -w '%{http_code}' "$(echo "$p3" | sed 's/:21118/:21117/')")"
echo "foreign origin: $(curl -s -o /dev/null -w '%{http_code}' -X POST -H 'Origin: http://example.com' $app/.rusterpret/playground/session); foreign host: $(curl -s -o /dev/null -w '%{http_code}' -X POST -H 'Host: example.com' $app/.rusterpret/playground/session)"
echo "editor page: $(curl -s -o /dev/null -w '%{http_code} %{content_type}' $app/), script $(curl -s -o /dev/null -w '%{http_code} %{content_type}' $app/app.js)"
stop
echo "== 2 one session at most"
start --sessions 1
curl -s -o /dev/null -w 'first %{http_code}\n' -X POST $app/.rusterpret/playground/session
curl -s -w '\nsecond %{http_code}\n' -X POST $app/.rusterpret/playground/session
stop
echo "== 3 idle 2 s"
start --idle 2
one=$(curl -s -X POST $app/.rusterpret/playground/session); p1=$(field "$one" preview)
echo "at once: $(curl -s -o /dev/null -w '%{http_code}' "$p1")"
python3 -c "import time; time.sleep(3.5)"
echo "after 3.5 s: $(curl -s -o /dev/null -w '%{http_code}' "$p1")"
grep -c 'without use' "$base/ran.log"
stop
echo "== 4 one address"
RUSTERPRET_CACHE="${RAN_CACHE:-$base/cache}" nohup "$program" playground --port 21117 --one-address > "$base/ran.log" 2>&1 &
echo $! > "$base/ran.pid"
for i in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20; do grep -q 'isolation:' "$base/ran.log" && break; python3 -c "import time; time.sleep(0.25)"; done
head -4 "$base/ran.log"
one=$(curl -s -X POST $app/.rusterpret/playground/session); echo "preview: $(field "$one" preview | sed 's#preview/[0-9a-f]*#preview/<key>#')"
curl -s -i "$app/$(field "$one" preview)" | grep -iE '^HTTP|content-security-policy' | tr -d '\r'
stop
