#!/bin/bash
T=<tmp>
pairs="$1"; round="$2"
cd "$T/docs" || exit 1
new=$(ls -t target/debug/build/rusterpret/*/out/acceptance-* | head -1)
old="$T/lifetime/acceptance-506b90e"
out="$T/lifetime/stress-$round"
mkdir -p "$out"
echo "round $round: $pairs pairs at $(date '+%H:%M:%S'), $(uptime | sed 's/.*load/load/')"
echo "old: $old"
echo "new: $new ($(git log --oneline -1))"
for i in $(seq 1 "$pairs"); do
  "$old" a_session_ends_at_its_longest_lifetime --exact > "$out/old-$i.txt" 2>&1 &
  "$new" a_session_ends_at_its_longest_lifetime --exact > "$out/new-$i.txt" 2>&1 &
done
wait
echo "ended at $(date '+%H:%M:%S')"
for kind in old new; do
  echo "$kind: $(grep -l '^test result: ok' "$out"/$kind-*.txt | wc -l) passed, $(grep -l '^test result: FAILED' "$out"/$kind-*.txt | wc -l) failed of $pairs"
done
grep -h -A1 'the first preview' "$out"/old-*.txt "$out"/new-*.txt | grep -vE '^--$' | cut -c1-220 | sort | uniq -c | sort -rn | head -20
grep -h -E 'ended after|did not start|-> [0-9]{3}' "$out"/old-*.txt "$out"/new-*.txt | sed -E 's/session [0-9a-f]{4}…/session …/; s#/preview/[0-9a-f]{4}…/#/preview/…/#' | sort | uniq -c | sort -rn | head -20
