#!/bin/sh
count="$1"; shift
pids=""
i=0
while [ "$i" -lt "$count" ]; do
  sh -c 'while :; do :; done' &
  pids="$pids $!"
  i=$((i+1))
done
sleep 20
echo "loops $count, $(date '+%H:%M:%S') tower clock, load $(cut -d' ' -f1-3 /proc/loadavg), $(head -1 /proc/pressure/io)"
"$@"
status=$?
echo "after: $(date '+%H:%M:%S'), load $(cut -d' ' -f1-3 /proc/loadavg), exit $status"
kill $pids 2>/dev/null
wait 2>/dev/null
exit $status
