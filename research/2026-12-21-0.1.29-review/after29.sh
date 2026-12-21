#!/bin/sh
set -u
T=/srv/az5-runner/.az5-runner/tmp/7f3d8fcf01094c4fa22854356ba4fa8a
D=/srv/az5-runner/projekte/.messmarken
mkdir -p $T/r5/mut
while [ -n "$(ls -A $D 2>/dev/null)" ]; do sleep 30; done
echo "mark gone $(date +%H:%M)"; uptime
cd /srv/az5-runner/projekte/rusterpret
git worktree add -q --detach $T/base bbc9418
git worktree add -q --detach $T/mut5 ff1499e
cp $T/mut5/src/main.rs $T/main5.orig
cd $T/wt && cargo test -j 4 --test acceptance --no-run > $T/r5/build29.log 2>&1
A=$(grep -o "(target/[^)]*)" $T/r5/build29.log | tr -d '()')
cp $T/wt/target/debug/rusterpret $T/bin/r29; cp $T/wt/$A $T/bin/acc29
cd $T/base && cargo build -j 4 > $T/r5/build28.log 2>&1; cp $T/base/target/debug/rusterpret $T/bin/r28p
echo "built $(date +%H:%M) $($T/bin/r28p --version) $($T/bin/r29 --version)"
cd $T/probes && PROBE_TREE=$T/wt timeout 1800 python3 -I placed29.py $T/r5/placed 29021 0.1.28=$T/bin/r28p 0.1.29=$T/bin/r29 > $T/r5/placed.txt 2>&1
echo "placed probe done $(date +%H:%M) exit $?"
cd $T/wt && RUSTERPRET_BINARY=$T/bin/r29 $T/bin/acc29 --test-threads 4 > $T/r5/full.txt 2>&1
echo "suite: $(grep 'test result' $T/r5/full.txt)"
cd $T/probes
for name in plain-behind plain-folder real-path-read no-placeholder-read placed-plain remap-off mcp-plain-folder mcp-plain-prepared mcp-plain-folder+mcp-plain-prepared playground-plain; do
  rm -rf /srv/az5-runner/.az5-runner/tmp/7f3d8fcf01094c4fa22854356ba4fa8a/mut5/target/tmp/cache
  X=$(python3 -I mutate29.py $T/mut5 $T/main5.orig "$name") || { echo "$name: build failed $X"; continue; }
  timeout 1200 "$X" --test-threads 4 the_library_is_named_by_its_placeholder the_prepared_library_holds_no_path behind_the_interface_a_page_learns_nothing every_way_with_the_interface_names a_local_library_and_a_crate_name behind_the_interface_a_placeholder_in_a_path > $T/r5/mut/$name.txt 2>&1
  echo "$name: red: $(grep -E '^test .* FAILED$' $T/r5/mut/$name.txt | sed -E 's/^test ([a-z_0-9]{38}).*/\1/' | tr '\n' ' ') | $(grep 'test result' $T/r5/mut/$name.txt)"
done
python3 -I mutate29.py $T/mut5 $T/main5.orig restore
rm -rf /srv/az5-runner/.az5-runner/tmp/7f3d8fcf01094c4fa22854356ba4fa8a/mut5/target/tmp/cache
X=$(cd $T/mut5 && cargo test -j 4 --test acceptance --no-run 2>&1 | grep -o "(target/[^)]*)" | tr -d '()')
timeout 1200 $T/mut5/$X --test-threads 4 the_library_is_named_by_its_placeholder the_prepared_library_holds_no_path behind_the_interface_a_page_learns_nothing every_way_with_the_interface_names a_local_library_and_a_crate_name behind_the_interface_a_placeholder_in_a_path > $T/r5/mut/unchanged.txt 2>&1
echo "unchanged with a fresh cache: $(grep 'test result' $T/r5/mut/unchanged.txt)"
cd $T/mut5 && git diff --stat -- src
echo DONE $(date +%H:%M)
