#!/bin/sh
T=/srv/az5-runner/.az5-runner/tmp/7f3d8fcf01094c4fa22854356ba4fa8a
cd $T/probes; mkdir -p $T/r10/mut
for name in placed-raw argued-as-given argued-as-given-library api-placed-absolute above-named no-cargo-home no-copy; do
  X=$(python3 -I mutate31.py $T/mut10 $T/main10.orig "$name") || { echo "$name: build failed $X"; continue; }
  timeout 1500 "$X" --test-threads 3 guess placeholder a_cache_folder_below path_in_a_message hides names_the outside > $T/r10/mut/$name.txt 2>&1
  echo "$name: red $(grep -cE '^test .* FAILED$' $T/r10/mut/$name.txt): $(grep -E '^test .* FAILED$' $T/r10/mut/$name.txt | sed -E 's/^test ([a-z_0-9]{46}).*/\1/' | head -3 | tr '\n' ' ') | $(grep 'test result' $T/r10/mut/$name.txt)"
done
python3 -I mutate31.py $T/mut10 $T/main10.orig restore
cd $T/mut10 && git diff --stat -- src
echo DONE
