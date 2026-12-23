#!/bin/sh
T=/srv/az5-runner/.az5-runner/tmp/7f3d8fcf01094c4fa22854356ba4fa8a
cd $T/probes; mkdir -p $T/r22/mut $T/mut22/target/tmp; cp -a $T/wt/target/tmp/cache $T/mut22/target/tmp/ 2>/dev/null
for name in shim-any-compiler outward-allowed not-pinned advanced-env-left second-name-allowed flags-not-passed predicate-never stock-key-without-checks differing-package-allowed include-inside-allowed; do
  X=$(python3 -I mutate36.py $T/mut22 $T/main22.orig "$name") || { echo "$name: build failed: $(echo "$X" | tail -2)"; continue; }
  timeout 1500 "$X" --test-threads 4 --exact $(cat $T/r22/newtests.txt) > $T/r22/mut/$name.txt 2>&1
  echo "$name: red $(grep -cE '^test .* FAILED$' $T/r22/mut/$name.txt): $(grep -E '^test .* FAILED$' $T/r22/mut/$name.txt | sed -E 's/^test ([a-z_0-9]{44}).*/\1/' | head -3 | tr '\n' ' ') | $(grep 'test result' $T/r22/mut/$name.txt | cut -c14-60)"
done
python3 -I mutate36.py $T/mut22 $T/main22.orig restore
cd $T/mut22 && git diff --stat -- src
echo DONE
