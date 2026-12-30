#!/bin/bash
set -e
name="$1"; setting="$2"; cd "$TMPDIR/arms47"
start=$(date +%s.%N)
env $setting rustup run nightly-2026-11-14 cargo install --locked --path . --root "$TMPDIR/arms47-inst/$name" --target-dir "$TMPDIR/arms47-target-$3" 2>&1 | grep -E 'Finished|error'
echo "$name ($setting): cargo install $(echo "$(date +%s.%N) - $start" | bc) s, $(stat -c '%s' "$TMPDIR/arms47-inst/$name/bin/rusterpret") bytes"
