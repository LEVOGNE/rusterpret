#!/bin/sh
T=/srv/az5-runner/.az5-runner/tmp/7f3d8fcf01094c4fa22854356ba4fa8a
mkdir -p $T/r14
cd $T/mut13 && cargo test -j 8 --test acceptance --no-run > $T/r14/b.log 2>&1
A=$(grep -o "(target/[^)]*)" $T/r14/b.log | tr -d '()'); cp target/debug/rusterpret $T/bin/r32d; cp $A $T/bin/acc32d
RUSTERPRET_BINARY=$T/bin/r32d $T/bin/acc32d --test-threads 6 > $T/r14/full.txt 2>&1
echo "suite: $(grep 'test result' $T/r14/full.txt) $(grep -c 'FAILED$' $T/r14/full.txt)"
cd $T/probes
timeout 900 python3 -I larder32.py $T/r14/larder $T/bin/r32d 29021 shared limited killed > $T/r14/larder.txt 2>&1; echo "larder $?"
for m in plain api; do timeout 900 python3 -I probe27.py compare $T/r14/cmp-$m 29023 $m $T/bin/r31p $T/bin/r32d > $T/r14/cmp-$m.txt 2>&1; echo "compare $m: $(tail -2 $T/r14/cmp-$m.txt | tr '\n' ' ')"; done
sed -i "s#r13/mut#r14/mut#g" mutants13.sh
./mutants13.sh
echo ALLDONE $(date +%H:%M)
