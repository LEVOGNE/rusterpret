#!/bin/bash
W=$1; BIN=$2; NAME=$3; PORT=$4
stamps() { for c in envy homey plainy versy upper top over overtop; do printf '%s=%s ' $c "$(find $W/cache-$NAME -name "lib$c-*.rmeta" -printf '%T@\n' | sort | tr '\n' ',' )"; done | md5sum | cut -c1-6; find $W/cache-$NAME -name 'lib*.rmeta' -newer $W/mark-$NAME -printf '%f\n' 2>/dev/null | sed 's/^lib//;s/-[0-9a-f]*\.rmeta//' | sort | tr '\n' ' '; }
cd $W/site
for mode in api api; do
  OPT=""; [ "$mode" = api ] && OPT="--api"
  touch $W/mark-$NAME; sleep 0.05
  CARGO_HOME="$W/home" RUSTERPRET_CACHE="$W/cache-$NAME" RUSTERPRET_TOKEN=tok "$BIN" serve . --port "$PORT" $OPT > "$W/out/server-$NAME.txt" 2>&1 &
  PID=$!
  for i in $(seq 1 6000); do grep -q '^http://' "$W/out/server-$NAME.txt" && break; kill -0 $PID 2>/dev/null || break; sleep 0.1; done
  printf '%s\tstart\t%s\trecompiled: %s\n' "$mode" "$(grep -o 'prepared the dependencies of .* in [0-9]* ms' "$W/out/server-$NAME.txt" | grep -o '[0-9]* ms$')" "$(stamps)"
  for round in 1 2; do
    touch $W/mark-$NAME; sleep 0.05; echo "# $round $mode" >> $W/site/Cargo.toml
    if [ "$mode" = api ]; then curl -s -m 300 -H "Authorization: Bearer tok" -H 'Content-Type: application/json' -d '{"page":"/","arguments":{"x":1}}' http://127.0.0.1:$PORT/.rusterpret/api/run | cut -c1-20 > /dev/null; else curl -s -m 300 "http://127.0.0.1:$PORT/?x=1" > /dev/null; fi
    printf '%s\tedit %s\t%s\trecompiled: %s\n' "$mode" $round "$(grep -o 'prepared the dependencies of .* in [0-9]* ms' "$W/out/server-$NAME.txt" | tail -1 | grep -o '[0-9]* ms$')" "$(stamps)"
  done
  kill $PID; while kill -0 $PID 2>/dev/null; do sleep 0.1; done
done
