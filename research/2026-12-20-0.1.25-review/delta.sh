#!/bin/bash
R=$TMPDIR/wt/research/2026-12-20-0.1.25-review; B=$TMPDIR/bin/cand2
F=include-expression,include-item,include_str,include_bytes,path-module,path-nested,macro-makes-include,doc-include_str,visualizer-gdb
for mode in above dot absolute link; do
  rm -rf "${TMPDIR:?}/d-$mode"; mkdir -p $TMPDIR/d-$mode
  uv run --no-project python $R/probe.py $B $TMPDIR/d-$mode 28960 $mode api $TMPDIR/d-$mode/out.json $F missing,valid,secret,folder,link,unreadable > $TMPDIR/d-$mode/run.txt 2>&1
  uv run --no-project python $R/probe2.py $B $TMPDIR/d-$mode 28960 $mode api $TMPDIR/d-$mode/out2.json > $TMPDIR/d-$mode/run2.txt 2>&1
done
rm -rf "${TMPDIR:?}/d-lib"; mkdir -p $TMPDIR/d-lib
uv run --no-project python $R/probe3.py $B $TMPDIR/d-lib 28960 api $TMPDIR/d-lib/out.json > $TMPDIR/d-lib/run.txt 2>&1
rm -rf "${TMPDIR:?}/np"; mkdir -p $TMPDIR/np
uv run --no-project python $R/probe.py $B $TMPDIR/np 28960 above plain $TMPDIR/np-cand2.json "" missing,valid,secret,folder,link,unreadable,binary,empty > $TMPDIR/np-cand2.txt 2>&1
rm -rf "${TMPDIR:?}/np"; mkdir -p $TMPDIR/np
uv run --no-project python $R/probe2.py $B $TMPDIR/np 28960 above plain $TMPDIR/np2-cand2.json > $TMPDIR/np2-cand2.txt 2>&1
echo done > $TMPDIR/delta-done
