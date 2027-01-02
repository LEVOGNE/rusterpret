#!/bin/bash
W="$(cd "$(dirname "$0")" && pwd)"; LABEL="$1"; CLONE="$2"
cd "$CLONE" || exit 2
echo "waiting for a load over 5 minutes below 30 and a pressure of the disk over 60 s below 5 percent, from $(date '+%F %T')"
for i in $(seq 1 600); do
  load=$(cut -d' ' -f2 /proc/loadavg); press=$(grep '^some' /proc/pressure/io | sed 's/.*avg60=\([0-9.]*\).*/\1/')
  if [ "$(echo "$load < 30 && $press < 5" | bc)" = 1 ]; then break; fi
  sleep 10
done
load=$(cut -d' ' -f2 /proc/loadavg); press=$(grep '^some' /proc/pressure/io | sed 's/.*avg60=\([0-9.]*\).*/\1/')
reached=$([ "$(echo "$load < 30 && $press < 5" | bc)" = 1 ] && echo reached || echo "NOT reached after 100 minutes, run anyway as a search run")
echo "start $(date '+%F %T'), $LABEL: start condition $reached: load over 5 minutes $load, pressure of the disk over 60 s $press percent; $(cat /proc/loadavg)"
echo "commit $(git rev-parse HEAD), $(git status --short | wc -l) changed files"
for c in target/tmp/cache/*/; do echo "before: $(basename $c): $(ls $c/crates 2>/dev/null | wc -l) folders of crates"; done
echo "before: $(ls target/tmp | grep -c '^rusterpret-') folders left by tests"
s=$(date +%s.%N)
( while sleep 60; do echo "[watch $(date '+%T')] load $(cut -d' ' -f1-3 /proc/loadavg), pressure $(grep '^some' /proc/pressure/io | cut -d' ' -f2-3)"; done ) & watch=$!
cargo test --test acceptance -- -Z unstable-options --report-time 2>&1; code=$?
kill $watch
echo "cargo test --test acceptance: $(echo "$(date +%s.%N) - $s" | bc) s, exit $code"
for c in target/tmp/cache/*/; do echo "after: $(basename $c): $(ls $c/crates 2>/dev/null | wc -l) folders of crates"; done
echo "after: $(ls target/tmp | grep -c '^rusterpret-') folders left by tests"
echo "end $(date '+%F %T'): $(cat /proc/loadavg); $(grep '^some' /proc/pressure/io)"
