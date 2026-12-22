#!/bin/sh
T=/srv/az5-runner/.az5-runner/tmp/7f3d8fcf01094c4fa22854356ba4fa8a
cd $T/probes; mkdir -p $T/r14/mut
for name in lock-blocking attempt-per-request wait-without-limit no-notify stays-running drop-no-reset old-failure-taken; do
  X=$(python3 -I mutate32.py $T/mut13 $T/main13.orig "$name") || { echo "$name: build failed $X"; continue; }
  cp $T/mut13/target/debug/rusterpret $T/bin/m32-$name
  timeout 900 "$X" --test-threads 3 cold_start_of_two_servers a_standard_library_that_another_process a_standard_library_prepared_after a_preparation_of_the_standard_library_that_dies > $T/r14/mut/$name.txt 2>&1
  echo "$name: exit $? red $(grep -cE '^test .* FAILED$' $T/r14/mut/$name.txt): $(grep -E '^test .* FAILED$' $T/r14/mut/$name.txt | sed -E 's/^test ([a-z_0-9]{44}).*/\1/' | tr '\n' ' ') | $(grep 'test result' $T/r14/mut/$name.txt)"
done
python3 -I mutate32.py $T/mut13 $T/main13.orig restore
cd $T/mut13 && git diff --stat -- src
echo DONE
