#!/bin/sh
T=/srv/az5-runner/.az5-runner/tmp/7f3d8fcf01094c4fa22854356ba4fa8a
cd $T/probes; mkdir -p $T/r8/mut
for name in outermost-frame place-when-resumed old-starts-gone old-ends-gone first-parameter place-never; do
  X=$(python3 -I mutate30.py $T/mut8 $T/main8.orig "$name") || { echo "$name: build failed $X"; continue; }
  cp $T/mut8/target/debug/rusterpret $T/bin/m30-$name
  timeout 1200 "$X" --test-threads 3 an_error_in_a_local_library_and_in_a_crate a_function_the_loader_runs panic payload resume > $T/r8/mut/$name.txt 2>&1
  echo "$name: red: $(grep -E '^test .* FAILED$' $T/r8/mut/$name.txt | sed -E 's/^test ([a-z_0-9]{44}).*/\1/' | tr '\n' ' ') | $(grep 'test result' $T/r8/mut/$name.txt)"
done
python3 -I mutate30.py $T/mut8 $T/main8.orig restore
cd $T/mut8 && git diff --stat -- src
echo DONE
