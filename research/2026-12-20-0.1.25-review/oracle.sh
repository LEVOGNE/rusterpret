#!/bin/bash
bin=$1; port=$2; W=$TMPDIR/o-$(basename $bin)
rm -rf "${W:?}/start"; mkdir -p $W/start/site/a $W/start/outside $W/cache
printf 'pub fn run() -> u8 {\n    1\n}\n' > $W/start/site/index.rs
ln -s $W/start/outside $W/start/site/a/dl
ln -s $W/start/outside/t.rs $W/start/site/l.rs
cd $W/start
RUSTERPRET_TOKEN=tok RUSTERPRET_CACHE=$W/cache $bin serve site --port $port --api > $W/log 2>&1 &
pid=$!
until curl -s -o /dev/null http://127.0.0.1:$port/; do sleep 0.3; kill -0 $pid || exit 1; done
ask() { curl -s -m 30 -H "Authorization: Bearer tok" -H "Content-Type: application/json" -d "{\"source\":\"pub fn run() -> u8 {\\n    include!(\\\"$1\\\");\\n    1\\n}\\n// $RANDOM\\n\"}" http://127.0.0.1:$port/.rusterpret/api/evaluate | python3 -c 'import json,sys; d=json.load(sys.stdin); print("   status",d["status"],"| items.file",[i.get("file") for i in d["diagnostics"]["items"]],"| error.location",(d.get("error") or {}).get("location"),"| msg",(d.get("error") or {}).get("message","")[:90])'; }
echo "file link, target missing";  ask l.rs
touch $W/start/outside/t.rs; echo "file link, target exists"; ask l.rs
echo "folder link: a/dl/../../present (start/present missing)"; ask a/dl/../../present
touch $W/present; echo "folder link: a/dl/../../present ($W/present exists, two above the link target)"; ask a/dl/../../present
echo "folder link: a/dl/../../cache/absent"; ask a/dl/../../cache/absent
echo "folder link: a/dl/../../cache (a folder that exists)"; ask a/dl/../../cache
kill $pid; sleep 1; ps -o pid= --ppid $pid | xargs -r kill 2>/dev/null
grep -c . $W/log
