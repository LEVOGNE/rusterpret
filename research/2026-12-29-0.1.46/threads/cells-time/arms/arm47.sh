#!/bin/bash
set -e
name="$1"; cd "$TMPDIR/arms47"
rustup run nightly-2026-11-14 cargo install --locked --path . --root "$TMPDIR/arms47-inst/$name" --target-dir "$TMPDIR/arms47-target" 2>&1 | grep -E 'Finished|error' 
stat -c '%s bytes' "$TMPDIR/arms47-inst/$name/bin/rusterpret"
