#!/bin/sh
cd "$TMPDIR/probes"
mkdir -p "$TMPDIR/r3/mut"
for name in reset-off map-not-in-seed blocking-open no-type-check-plain no-type-check-handle local-library-unnamed told-ignored feature-unnamed; do
  T=$(python3 -I mutate28.py "$TMPDIR/mut3" "$TMPDIR/main3.orig" "$name") || { echo "$name: build failed $T"; continue; }
  cp "$TMPDIR/mut3/target/debug/rusterpret" "$TMPDIR/bin/m28-$name"
  timeout 900 "$T" --test-threads 4 a_page_asked_once_more_prints a_file_swapped_for_a_named_pipe a_page_that_takes_in_a_named_pipe a_local_library_or_member_that_takes_in behind_the_interface_a_crate_that_takes_in a_crate_with_an_unstable_feature a_crate_compiled_again seed_of_an_analysis_process_is_kept > "$TMPDIR/r3/mut/$name.txt" 2>&1
  echo "$name: exit $? red: $(grep -E '^test .* FAILED$' "$TMPDIR/r3/mut/$name.txt" | sed -E 's/^test ([a-z_0-9]+) .*/\1/' | tr '\n' ' ') | $(grep 'test result' "$TMPDIR/r3/mut/$name.txt")"
done
python3 -I mutate28.py "$TMPDIR/mut3" "$TMPDIR/main3.orig" restore
echo DONE
