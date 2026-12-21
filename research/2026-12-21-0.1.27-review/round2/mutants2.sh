#!/bin/sh
cd "$TMPDIR/probes"
mkdir -p "$TMPDIR/r2/mut"
for name in M1 M2 M3 M4 M5 M6 O1-prefix-left-out O2-kept-without-prefix O3-kept-nothing-beyond-seed O4-seed-of-another-seal-reused O5-cargo-keeps-hooks O6-empty-counts; do
  T=$(python3 -I mutate-seed27.py "$TMPDIR/mut2" "$TMPDIR/main2.orig" "$name") || { echo "$name: build failed $T"; continue; }
  timeout 900 "$T" --test-threads 3 seed analysis_process a_project_cannot a_stock_that_starts kept_library > "$TMPDIR/r2/mut/$name.txt" 2>&1
  echo "$name: exit $? red: $(grep -E '^test .* FAILED$' "$TMPDIR/r2/mut/$name.txt" | sed -E 's/^test ([a-z_0-9]+) .*/\1/' | tr '\n' ' ') | $(grep 'test result' "$TMPDIR/r2/mut/$name.txt")"
done
python3 -I mutate-seed27.py "$TMPDIR/mut2" "$TMPDIR/main2.orig" restore
echo DONE
