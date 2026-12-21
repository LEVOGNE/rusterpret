#!/bin/sh
set -u
cd "$TMPDIR/probes"
mkdir -p "$TMPDIR/r4/mut"
"$TMPDIR/probes/waitmark.sh" || exit 3
uptime
cd "$TMPDIR/d3"
cp target/debug/build/rusterpret/5d43a4377cc7fc14/out/acceptance-5d43a4377cc7fc14 "$TMPDIR/bin/acc28d"
RUSTERPRET_BINARY="$TMPDIR/bin/r28d" "$TMPDIR/bin/acc28d" --test-threads 4 > "$TMPDIR/r4/full.txt" 2>&1
echo "suite: $(grep 'test result' "$TMPDIR/r4/full.txt")"
cd /srv/az5-runner/projekte/rusterpret
git worktree add -q --detach "$TMPDIR/mut4" d3e909d
cp "$TMPDIR/mut4/src/main.rs" "$TMPDIR/main4.orig"
cd "$TMPDIR/probes"
for name in opened-no-stat read-no-stat read-file-err kind-links-special; do
  T=$(python3 -I mutate28d.py "$TMPDIR/mut4" "$TMPDIR/main4.orig" "$name") || { echo "$name: build failed $T"; continue; }
  cp "$TMPDIR/mut4/target/debug/rusterpret" "$TMPDIR/bin/m28d-$name"
  if [ "$name" = read-file-err ]; then
    (ulimit -v 16777216; timeout 900 "$T" --test-threads 4 named_pipe socket_or_a_device > "$TMPDIR/r4/mut/$name.txt" 2>&1)
  else
    timeout 900 "$T" --test-threads 4 named_pipe socket_or_a_device > "$TMPDIR/r4/mut/$name.txt" 2>&1
  fi
  echo "$name: red: $(grep -E '^test .* FAILED$' "$TMPDIR/r4/mut/$name.txt" | sed -E 's/^test ([a-z_0-9]+) .*/\1/' | tr '\n' ' ') | $(grep 'test result' "$TMPDIR/r4/mut/$name.txt")"
  [ "$name" = read-file-err ] && continue
  timeout 300 python3 -I edge28.py "$TMPDIR/r4/edge-$name" "$TMPDIR/bin/m28d-$name" 29032 plain > "$TMPDIR/r4/edge-$name.txt" 2>&1
  echo "  edge28 plain: $(grep -c ': 501 ' "$TMPDIR/r4/edge-$name.txt") times 501, $(grep -c ': 503 ' "$TMPDIR/r4/edge-$name.txt") times 503, $(grep -c ': 500 ' "$TMPDIR/r4/edge-$name.txt") times 500"
done
python3 -I mutate28d.py "$TMPDIR/mut4" "$TMPDIR/main4.orig" restore
cd "$TMPDIR/mut4" && git diff --stat -- src
echo DONE $(date +%H:%M)
