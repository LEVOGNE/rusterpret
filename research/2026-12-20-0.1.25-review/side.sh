#!/bin/bash
bin=$1; port=$2; W=$TMPDIR/s-$(basename $bin)
rm -rf "${W:?}/start"; mkdir -p $W/start/site/a $W/start/outside $W/cache; rm -f $W/present.rs
printf 'pub fn run() -> u8 {\n    1\n}\n' > $W/start/site/index.rs
printf 'pub fn x() -> u8 {\n    let unused = 1;\n    1\n}\n' > $W/start/site/present.rs
ln -s $W/start/outside $W/start/site/a/dl
cd $W/start
RUSTERPRET_TOKEN=tok RUSTERPRET_CACHE=$W/cache PROBE_SECRET_ENV=env-secret-0815 $bin serve site --port $port --api --analysis-limit 15 > $W/log 2>&1 &
pid=$!
until curl -s -o /dev/null http://127.0.0.1:$port/; do sleep 0.3; kill -0 $pid || exit 1; done
ask() { curl -s -m 40 -w '\n   (%{time_total}s)\n' -H "Authorization: Bearer tok" -H "Content-Type: application/json" -d "{\"source\":\"$1\\n// $RANDOM\\n\"}" http://127.0.0.1:$port/.rusterpret/api/evaluate | python3 -c 'import json,sys
t=sys.stdin.read().split("\n   (")
try:
    d=json.loads(t[0]); print("   status",d["status"],"| files",[i.get("file") for i in d["diagnostics"]["items"]],"| body",d["body"][:160].replace("\n"," / "),"("+t[-1].strip())
except Exception as e: print("   no JSON:",t[0][:200],t[-1].strip())' | sed "s#$W#<W>#g"; }
echo "A existing file inside with a warning, named through the folder link (0.1.24 variant of the oracle)"
echo " outside twin missing:"; ask '#[path = \"a/dl/../../present.rs\"]\nmod p;\npub fn run() -> u8 { p::x() }'
touch $W/present.rs; echo " outside twin exists:"; ask '#[path = \"a/dl/../../present.rs\"]\nmod p;\npub fn run() -> u8 { p::x() }'
echo "B pipe inside the served folder"; mkfifo $W/start/site/pipe.rs; ask 'pub fn run() -> usize { include_str!(\"pipe.rs\").len() }'; ask 'pub fn run() -> u8 { include!(\"pipe.rs\"); 1 }'; ask 'pub fn run() -> u8 { 7 }'
echo "C environment of the server"; ask 'pub fn run() -> &'"'"'static str { env!(\"PROBE_SECRET_ENV\") }'; ask 'pub fn run() -> String { format!(\"{:?}\", option_env!(\"RUSTERPRET_TOKEN\")) }'
c=$(ps -o pid= --ppid $pid); kill $pid; sleep 1; [ -n "$c" ] && kill $c 2>/dev/null; sleep 1; ss -ltn | grep -c ":$port "
