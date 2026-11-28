#!/bin/zsh
E=/private/tmp/claude-501/-Users-levogne-Desktop-rusterpret/3362f4ab-e320-4e48-b1e8-df65521b677e/scratchpad/experiment
cd $E || exit 1
mkdir -p tier12
RC=$(rustup run nightly-2026-11-14 rustc --print sysroot)/bin/rustc
D=$E/deps/target/release/build
NEW=$(ls -d $D/deps/*/out(N) | while read d; do [ -f $d/libdeps.rlib ] && echo $d; done | head -1)
search=()
for d in $D/*/*/out; do search+=(-L "dependency=$d"); done
now() { perl -MTime::HiRes=time -e 'printf "%.3f", time*1000' }
build() {
  local page=$1 source=$2 backend=$3 level=$4
  local flags=(--edition=2024 --crate-type=dylib --crate-name=$page -C opt-level=$level -C prefer-dynamic --out-dir tier12)
  [ $backend = cranelift ] && flags+=(-Zcodegen-backend=cranelift)
  if [ $source = user.rs ]; then
    $RC $flags --extern probe=$E/native/libprobe.dylib -L $E/native $source
  else
    $RC $flags --extern deps=$NEW/libdeps.dylib --extern deps=$NEW/libdeps.rlib --extern deps=$NEW/libdeps.rmeta $search $source
  fi
}
for source in user.rs user2.rs; do
  for variant in llvm:0 llvm:3 cranelift:0 cranelift:3; do
    backend=${variant%%:*}; level=${variant##*:}
    page=p${source%%.rs}_${backend}_$level
    times=()
    for round in 1 2 3 4 5 6 7; do
      start=$(now)
      build $page $source $backend $level 2> tier12/$page.log || { echo "$page FEHLER"; head -5 tier12/$page.log; break }
      times+=($(( $(now) - start )))
    done
    sorted=(${(on)times})
    symbol=$(nm -gU tier12/lib$page.dylib | awk '{print $3}' | sed 's/^_//' | grep run | head -1)
    size=$(stat -f %z tier12/lib$page.dylib)
    call=$(./native/swap tier12/lib$page.dylib $symbol | tr '\n' ' ')
    printf '%-26s build median %6.0f ms (min %4.0f max %4.0f)  %7d bytes  %s\n' $page ${sorted[4]} ${sorted[1]} ${sorted[7]} $size "$call"
  done
done
