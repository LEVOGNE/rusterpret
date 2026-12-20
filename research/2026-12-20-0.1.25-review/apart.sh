#!/bin/bash
bin=$TMPDIR/bin/cand; port=28966; W=$TMPDIR/ap
rm -rf "${W:?}/start" "${W:?}/cache"; mkdir -p $W/start/site $W/cache
printf 'pub fn run() -> u8 {\n    1\n}\n' > $W/start/site/index.rs
cd $W/start
RUSTERPRET_TOKEN=tok RUSTERPRET_CACHE=$W/cache $bin serve site --port $port --api > $W/log 2>&1 &
pid=$!
until curl -s -o /dev/null http://127.0.0.1:$port/; do sleep 0.3; kill -0 $pid || exit 1; done
n=0
ev() { n=$((n+1)); curl -s -m 30 -H "Authorization: Bearer tok" -H "Content-Type: application/json" -d "{\"source\":\"$1\\n// $n\\n\"}" http://127.0.0.1:$port/.rusterpret/api/evaluate | python3 -c 'import json,sys; d=json.load(sys.stdin); print("   evaluate",d["status"],d["headers"],"|",d["body"][:420].replace("\n"," / "))' | sed "s#$W#<W>#g"; }
page() { n=$((n+1)); printf 'pub fn run() -> u8 {\n    1\n}\n// %s\n' $n > $W/start/site/index.rs; curl -s -m 30 -o $W/body -w "   GET %{http_code} " http://127.0.0.1:$port/; head -c 400 $W/body | tr '\n' '/' | sed "s#$W#<W>#g"; echo; }
apart=$(ls -d $W/cache/*/apart); echo "apart: ${apart#$W}"; ls -la $apart | wc -l
echo "1 usual"; ev 'pub fn run() -> u8 { 1 }'; page
echo "2 ICE attempt"; ev '#![feature(rustc_attrs)]\n#[rustc_error(delayed_bug_from_inside_query)]\npub fn run() -> u8 { 1 }'; ev 'pub fn run() -> u8 { 2 }'; echo "   in apart: $(ls -A $apart | wc -l) entries; in start folder: $(ls -A $W/start | tr '\n' ' ')"
echo "3 apart without rights"; chmod 000 $apart; ev 'pub fn run() -> u8 { 3 }'; page; chmod 755 $apart
echo "4 recovered"; ev 'pub fn run() -> u8 { 4 }'; page
echo "5 a file in apart"; touch $apart/x; ev 'pub fn run() -> u8 { 5 }'; page; rm $apart/x; ev 'pub fn run() -> u8 { 6 }'
echo "6 apart is a file"; rmdir $apart; touch $apart; ev 'pub fn run() -> u8 { 7 }'; rm $apart
echo "7 apart is a link to a folder with files"; ln -s $W/start/site $apart; ev 'pub fn run() -> u8 { 8 }'; ev 'pub fn run() -> u8 {\n    include!(\"index.rs\");\n    1\n}'; rm $apart
echo "8 apart is a dangling link"; ln -s $W/nowhere $apart; ev 'pub fn run() -> u8 { 9 }'; ls -d $W/nowhere 2>&1 | sed "s#$W#<W>#g"; rm $apart; rmdir $W/nowhere 2>/dev/null
echo "9 apart is a link to an empty folder outside"; mkdir $W/empty; ln -s $W/empty $apart; ev 'pub fn run() -> u8 { 10 }'; rm $apart; rmdir $W/empty
echo "10 gone again, recreated"; ev 'pub fn run() -> u8 { 11 }'; ls -d $apart | sed "s#$W#<W>#g"
echo "11 version folder without rights for new entries"; rmdir $apart; chmod 555 $(dirname $apart); ev 'pub fn run() -> u8 { 12 }'; page; chmod 755 $(dirname $apart)
echo "12 second server on the same cache, without --api, while a file lies in apart"; mkdir -p $apart; touch $apart/x
(cd $W/start && RUSTERPRET_CACHE=$W/cache $bin serve site --port 28967 > $W/log2 2>&1 & echo $! > $W/pid2); until curl -s -o /dev/null http://127.0.0.1:28967/; do sleep 0.3; done
printf 'pub fn run() -> u8 {\n    hidden::x()\n}\n' > $W/start/site/index.rs; touch $W/start/hidden.rs; curl -s -m 30 -w "   plain GET %{http_code}\n" http://127.0.0.1:28967/ | tr '\n' '/' | cut -c1-500; echo; rm $apart/x $W/start/hidden.rs
echo "13 second api server on the same cache"; kill $(cat $W/pid2); sleep 1
(cd $W/start && RUSTERPRET_TOKEN=tok RUSTERPRET_CACHE=$W/cache $bin serve site --port 28967 --api > $W/log2 2>&1 & echo $! > $W/pid2); until curl -s -o /dev/null http://127.0.0.1:28967/; do sleep 0.3; done
page; curl -s -m 30 -w "   second GET %{http_code}\n" -o /dev/null http://127.0.0.1:28967/
echo "log holds the work folder in a 503 line: $(grep -c "apart" $W/log)"; grep -n "apart\|That folder" $W/log | sed "s#$W#<W>#g" | head -5
for p in $pid $(cat $W/pid2); do c=$(ps -o pid= --ppid $p); kill $p; sleep 1; [ -n "$c" ] && kill $c 2>/dev/null; done
sleep 1; ss -ltn | grep -c "2896[67]"
