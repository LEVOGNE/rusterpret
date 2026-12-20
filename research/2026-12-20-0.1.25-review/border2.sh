#!/bin/bash
bin=$1; port=$2; W=$TMPDIR/b2-$(basename $bin)
rm -rf "${W:?}/start" "${W:?}/x"; mkdir -p $W/start/site/a $W/start/site/x $W/start/outside $W/cache $W/x
printf 'pub fn run() -> u8 {\n    1\n}\n' > $W/start/site/index.rs
printf 'pub fn y() -> u8 {\n    linked::x()\n}\n' > $W/start/site/x/part.rs
ln -s $W/start/outside $W/start/site/a/dl
cd $W/start
RUSTERPRET_TOKEN=tok RUSTERPRET_CACHE=$W/cache $bin serve site --port $port --api > $W/log 2>&1 &
pid=$!
until curl -s -o /dev/null http://127.0.0.1:$port/; do sleep 0.3; kill -0 $pid || exit 1; done
ask() { curl -s -m 30 -H "Authorization: Bearer tok" -H "Content-Type: application/json" -d "{\"source\":\"#[path = \\\"$W/start/site/a/dl/../../x/part.rs\\\"]\\nmod part;\\npub fn run() -> u8 { part::y() }\\n// $RANDOM\\n\"}" http://127.0.0.1:$port/.rusterpret/api/evaluate | python3 -c 'import json,sys; d=json.load(sys.stdin); print("   status",d["status"],"| hint:", "to make use of source file" in d["body"], "| files",[i.get("file") for i in d["diagnostics"]["items"]])'; }
echo " <work>/x/linked.rs missing (outside, two above the link target):"; ask
touch $W/x/linked.rs; echo " <work>/x/linked.rs exists:"; ask
c=$(ps -o pid= --ppid $pid); kill $pid; sleep 1; [ -n "$c" ] && kill $c 2>/dev/null; sleep 1; ss -ltn | grep -c ":$port "
