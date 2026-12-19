#!/bin/bash
# usage: pinned.sh <checkout with a release build> <older program> <results folder>
# The benchmark with the test, the server and its analysis process bound to chosen processors:
# away from the processor another user's process keeps busy, and on the thread beside it.
tree="$1"; older="$2"; out="$3"
mkdir -p "$out"
busy="$(ps -eo psr,pcpu --sort=-pcpu | awk 'NR==2 {print $1}')"
half=$(( $(nproc) / 2 ))
beside=$(( (busy + half) % (2 * half) ))
echo "the busiest process runs on processor $busy, the thread beside it is $beside" | tee "$out/placement.txt"
for round in 1 2; do
  for place in "away:2,3,$((2 + half)),$((3 + half))" "beside:$beside"; do
    name="${place%%:*}"; cores="${place#*:}"
    for program in "older:$older" "newer:"; do
      label="${program%%:*}"; binary="${program#*:}"
      if [ -n "$binary" ]; then export RUSTERPRET_BINARY="$binary"; else unset RUSTERPRET_BINARY; fi
      (cd "$tree" && taskset -c "$cores" cargo test --release --test acceptance benchmark -- --ignored --nocapture) > "$out/$name-$label-$round.txt" 2>&1
      echo "$name ($cores) $label round $round: $(grep 'after an edit, 7-line' "$out/$name-$label-$round.txt" | cut -d'|' -f5 | tr -d ' ') ms median after an edit of 7 lines, $(grep 'type error' "$out/$name-$label-$round.txt" | cut -d'|' -f5 | tr -d ' ') ms for the diagnostic" | tee -a "$out/placement.txt"
    done
  done
done
