#!/bin/bash
T=<tmp>
burners="$1"; pairs="$2"; round="$3"
pids=()
for i in $(seq 1 "$burners"); do
  timeout 40 sh -c 'while :; do :; done' &
  pids+=($!)
done
sleep 2
"$T/tools/lifetime-stress.sh" "$pairs" "$round"
for pid in "${pids[@]}"; do kill "$pid" 2>/dev/null; done
wait
echo "burners stopped at $(date '+%H:%M:%S')"
