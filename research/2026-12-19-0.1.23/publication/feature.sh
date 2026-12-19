#!/bin/bash
# usage: feature.sh <work folder with inst-line>   what is new in 0.1.23, with the installed command
W="$1"; bin="$W/inst-line/bin/rusterpret"; site="$W/feature"; mkdir -p "$site"
printf 'fn double(x: i32) -> i32 {\n    x * 2\n}\n\npub fn run(x: i32) -> i32 {\n    if x < 0 { 0 } else { double(x) }\n}\n' > "$site/hello.rs"
printf 'fn down(x: u64) -> u64 {\n    if x == 0 {\n        return 0;\n    }\n    1 + down(x + 1)\n}\n\npub fn run(x: u64) -> u64 {\n    down(x)\n}\n' > "$site/deep.rs"
printf 'pub fn run(x: i32) -> i32 {\n    let wrong: i32 = "text";\n    x + wrong\n}\n' > "$site/broken.rs"
(cd "$site" && RUSTERPRET_CACHE="$W/cache" RUSTERPRET_TOKEN=feature-token exec "$bin" serve . --port 25434 --api) > "$W/feature.log" 2>&1 &
pid=$!
for i in $(seq 1 3000); do grep -q '^http://' "$W/feature.log" && break; sleep 0.02; done
"$bin" --version
call() { curl -sS -m 60 -H 'Authorization: Bearer feature-token' -H 'Content-Type: application/json' -d "$2" "http://127.0.0.1:25434/.rusterpret/api/$1"; }
show() { python3 -c "import json,sys; d=json.load(sys.stdin); e=d.get('error'); print(d.get('status', d.get('state')), json.dumps(e)[:int(sys.argv[1])])" "$1"; }
echo "browser, /hello?x=2000000000:"; curl -sS -m 60 -i 'http://127.0.0.1:25434/hello?x=2000000000' | tr -d '\r' | grep -iE '^HTTP|x-rusterpret-error|^rusterpret|^attempt'
echo "run /hello x=2000000000: $(call run '{"page":"/hello","arguments":{"x":2000000000}}' | show 600)"
echo "run /hello x=7: $(call run '{"page":"/hello","arguments":{"x":7}}' | show 60)"
echo "run /deep x=1: $(call run '{"page":"/deep","arguments":{"x":1}}' | python3 -c "import json,sys; e=json.load(sys.stdin)['error']; print(e['kind'], e['message'], len(e['trace']), e['truncated'], e['omitted'], e['trace'][0], e['trace'][-1])")"
echo "describe /broken: $(call describe '{"page":"/broken"}' | show 400)"
echo "log, the lines with an error: $(call log '{}' | python3 -c "import json,sys; print([(l['text'][:40], l['error']['kind']) for l in json.load(sys.stdin)['lines'] if 'error' in l])")"
kill $pid; wait $pid 2>/dev/null
