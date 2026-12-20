#!/bin/bash
R=$TMPDIR/wt/research/2026-12-20-0.1.25-review
for mode in dot absolute link; do
  mkdir -p $TMPDIR/mm-$mode
  uv run --no-project python $R/probe.py $TMPDIR/bin/cand $TMPDIR/mm-$mode 28960 $mode api $TMPDIR/mm-$mode/out.json include-expression,include_str,include_bytes,path-module,path-nested,visualizer-gdb,macro-makes-include,doc-include_str missing,valid,secret,folder,link,unreadable > $TMPDIR/mm-$mode/run.txt 2>&1
  uv run --no-project python $R/probe2.py $TMPDIR/bin/cand $TMPDIR/mm-$mode 28960 $mode api $TMPDIR/mm-$mode/out2.json > $TMPDIR/mm-$mode/run2.txt 2>&1
done
echo done > $TMPDIR/mm-done
