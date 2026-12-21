#!/bin/sh
cd $TMPDIR/arena-run
n=0
while [ "$(cut -d' ' -f1 /proc/loadavg | cut -d. -f1)" -ge 2 ] && [ $n -lt 90 ]; do sleep 10; n=$((n+1)); done
echo "start $(date +%H:%M:%S) load $(cut -d' ' -f1-3 /proc/loadavg)" > start.txt
C=cand=$TMPDIR/arena-run/bin/cand; A=arm=$TMPDIR/arena-run/bin/arm; O=r26=$TMPDIR/pub026/inst-line/bin/rusterpret
P=$TMPDIR/probe
RUSTERPRET_MEASURE_MARKS=/srv/az5-runner/projekte/.messmarken python3 -I $P/marked.py 2 sh -c "
 PROBE_RAW=$TMPDIR/arena-run/raw-0.txt python3 -I $TMPDIR/wt/research/2026-12-21-0.1.27/early/turn27.py $TMPDIR/arena-run/w-turn0 29722 6 300 $C $A > turn-0.txt 2>>err.txt;
 PROBE_PAUSE=0.2 PROBE_RAW=$TMPDIR/arena-run/raw-0.2.txt python3 -I $TMPDIR/wt/research/2026-12-21-0.1.27/early/turn27.py $TMPDIR/arena-run/w-turn2 29722 2 300 $C $A > turn-0.2.txt 2>>err.txt;
 python3 -I $TMPDIR/wt/research/2026-12-21-0.1.27/seed/first27.py $TMPDIR/arena-run/w-first 29722 4 60 $C $A > first.txt 2>>err.txt;
 for r in 1 2 3; do python3 -I $TMPDIR/wt/research/2026-12-21-0.1.27/memory/memory27.py $TMPDIR/arena-run/w-many-\$r 29722 many 1000 250 $C $A >> many.txt 2>>err.txt; python3 -I $TMPDIR/wt/research/2026-12-21-0.1.27/memory/memory27.py $TMPDIR/arena-run/w-many-b\$r 29722 many 1000 250 $A $C >> many.txt 2>>err.txt; done;
 python3 -I $TMPDIR/wt/research/2026-12-21-0.1.28/arena/starts28.py $TMPDIR/arena-run/w-starts 29722 2 15 200 $C $A > starts.txt 2>>err.txt;
 PROBE_PAGE=$TMPDIR/wt/tests/programs/abstractions.rs PROBE_ROUNDS=2 python3 -I $P/long27.py $TMPDIR/arena-run/w-long 29722 50000 10000 $O $C $A > long.txt 2>>err.txt
"
echo "end $(date +%H:%M:%S) exit $?" >> start.txt
