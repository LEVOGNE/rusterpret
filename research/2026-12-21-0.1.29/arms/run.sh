#!/bin/sh
cd $TMPDIR/m029
n=0
while [ "$(cut -d' ' -f1 /proc/loadavg | cut -d. -f1)" -ge 2 ] && [ $n -lt 90 ]; do sleep 10; n=$((n+1)); done
echo "start $(date +%H:%M:%S) load $(cut -d' ' -f1-3 /proc/loadavg)" > start.txt
RUSTERPRET_MEASURE_MARKS=/srv/az5-runner/projekte/.messmarken python3 -I $TMPDIR/probe/marked.py 2 sh -c "
 python3 -I $TMPDIR/m029/starts29.py $TMPDIR/m029/w-starts 29730 3 r28=$TMPDIR/pub028/inst-line/bin/rusterpret r29=$TMPDIR/m029/bin/r29 > starts.txt 2>>err.txt;
 PROBE_RAW=$TMPDIR/m029/raw-0.txt python3 -I $TMPDIR/wt/research/2026-12-21-0.1.27/early/turn27.py $TMPDIR/m029/w-turn 29730 6 300 r28=$TMPDIR/pub028/inst-line/bin/rusterpret r29=$TMPDIR/m029/bin/r29 > turn-0.txt 2>>err.txt;
 python3 -I $TMPDIR/m029/diag29.py $TMPDIR/m029/w-diag 29730 4 300 r28=$TMPDIR/pub028/inst-line/bin/rusterpret r29=$TMPDIR/m029/bin/r29 > diag.txt 2>>err.txt;
 for r in 1 2; do python3 -I $TMPDIR/wt/research/2026-12-21-0.1.27/memory/memory27.py $TMPDIR/m029/w-many-a\$r 29730 many 1000 250 r28=$TMPDIR/pub028/inst-line/bin/rusterpret r29=$TMPDIR/m029/bin/r29 >> many.txt 2>>err.txt; python3 -I $TMPDIR/wt/research/2026-12-21-0.1.27/memory/memory27.py $TMPDIR/m029/w-many-b\$r 29730 many 1000 250 r29=$TMPDIR/m029/bin/r29 r28=$TMPDIR/pub028/inst-line/bin/rusterpret >> many.txt 2>>err.txt; done
"
echo "probes $(date +%H:%M:%S) exit $?" >> start.txt
cd $TMPDIR/measure-wt29 && RUSTERPRET_MEASURE_MARKS=/srv/az5-runner/projekte/.messmarken uv run --no-project measure.py $TMPDIR/m029/measure $TMPDIR/pub028/inst-line/bin/rusterpret 29731 benchmarks written older_written reread starts pause endurance pages long interface playground crates report > $TMPDIR/m029/measure-stdout.txt 2>&1
echo "measure $(date +%H:%M:%S) exit $?" >> $TMPDIR/m029/start.txt
