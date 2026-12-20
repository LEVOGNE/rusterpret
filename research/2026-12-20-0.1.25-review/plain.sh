#!/bin/bash
R=$TMPDIR/wt/research/2026-12-20-0.1.25-review
for b in base cand; do
  rm -rf "${TMPDIR:?}/np/start" "${TMPDIR:?}/np/cache"; mkdir -p $TMPDIR/np
  uv run --no-project python $R/probe.py $TMPDIR/bin/$b $TMPDIR/np 28964 above plain $TMPDIR/np-$b.json "" missing,valid,secret,folder,link,unreadable,binary,empty > $TMPDIR/np-$b.txt 2>&1
  rm -rf "${TMPDIR:?}/np/start" "${TMPDIR:?}/np/cache"
  uv run --no-project python $R/probe2.py $TMPDIR/bin/$b $TMPDIR/np 28964 above plain $TMPDIR/np2-$b.json > $TMPDIR/np2-$b.txt 2>&1
done
echo done > $TMPDIR/np-done
