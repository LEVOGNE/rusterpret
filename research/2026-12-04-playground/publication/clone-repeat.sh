#!/bin/bash
T=<tmp>
cd "$T/clone-0.1.13" || exit 1
for i in 4 5 6; do
  echo "run $i at $(date '+%H:%M:%S'), $(uptime | sed 's/.*load/load/')" >> "$T/publish-0.1.13/clone-repeat.txt"
  RUSTERPRET_CACHE="$T/cache-0.1.13" cargo test > "$T/publish-0.1.13/clone-cargo-test-$i.txt" 2>&1
  grep -E '^test result: .* [1-9][0-9]* passed|FAILED|panicked|left:|right:' "$T/publish-0.1.13/clone-cargo-test-$i.txt" >> "$T/publish-0.1.13/clone-repeat.txt"
done
echo "done at $(date '+%H:%M:%S')" >> "$T/publish-0.1.13/clone-repeat.txt"
