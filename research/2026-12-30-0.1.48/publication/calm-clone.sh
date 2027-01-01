#!/bin/bash
W="$(cd "$(dirname "$0")" && pwd)"
cd "$W/clone3" || exit 2
echo "waiting for a load over 5 minutes below 30 and a pressure of the disk over 60 s below 5 percent, from $(date '+%F %T')"
for i in $(seq 1 720); do
  load=$(cut -d' ' -f2 /proc/loadavg); press=$(grep '^some' /proc/pressure/io | sed 's/.*avg60=\([0-9.]*\).*/\1/')
  if [ "$(echo "$load < 30 && $press < 5" | bc)" = 1 ]; then break; fi
  sleep 10
done
load=$(cut -d' ' -f2 /proc/loadavg); press=$(grep '^some' /proc/pressure/io | sed 's/.*avg60=\([0-9.]*\).*/\1/')
if [ "$(echo "$load < 30 && $press < 5" | bc)" != 1 ]; then echo "the start condition was not reached in 2 hours: load $load, pressure $press"; exit 3; fi
echo "start $(date '+%F %T'): load over 5 minutes $load, pressure of the disk over 60 s $press percent; $(cat /proc/loadavg)"
echo "commit $(git rev-parse HEAD), $(git describe --tags), $(git status --short | wc -l) changed files, $(ls target 2>/dev/null | wc -l) entries in target"
s=$(date +%s.%N)
( while sleep 60; do echo "[watch $(date '+%T')] load $(cut -d' ' -f1-3 /proc/loadavg), pressure $(grep '^some' /proc/pressure/io | cut -d' ' -f2-3)"; done ) & watch=$!
cargo test 2>&1; code=$?
kill $watch
echo "cargo test: $(echo "$(date +%s.%N) - $s" | bc) s, exit $code"
echo "end $(date '+%F %T'): $(cat /proc/loadavg); $(grep '^some' /proc/pressure/io)"
