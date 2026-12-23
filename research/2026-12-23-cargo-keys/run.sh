#!/bin/bash
# run.sh <case> [wsw=empty|unset]  : faehrt die fuenf cargo-Aufrufe wie Rusterpret (--api) im Projekt cases/<case>/proj
K=$WORK/keys-036
T=$HOME/.rustup/toolchains/nightly-2026-11-14-x86_64-unknown-linux-gnu
case=$1; wsw=${2:-empty}; only=${3:-}
root=$K/cases/$case/proj
H=x86_64-unknown-linux-gnu
SW=()
for s in codegen-backend profile-rustflags host-config target-applies-to-host bindeps dual-proc-macros json-target-spec panic-immediate-abort public-dependency section-timings hint-min-opt-level profile-hint-mostly-unused unstable-options; do SW+=(--config "unstable.$s=false"); done
EXTRA=()
[ -f "$K/cases/$case/extra-args" ] && mapfile -t EXTRA < "$K/cases/$case/extra-args"
one() {
  name=$1; shift
  [ -n "$only" ] && [ "$only" != "$name" ] && return
  place=$K/out/$case-$wsw/$name; rm -rf "$place"; mkdir -p "$place/no-target-specifications"
  copy=$K/out/$case-$wsw/$name-copy; rm -rf "$copy"; mkdir -p "$copy"
  cp -r "$root/Cargo.toml" "$root/src" "$copy/"
  [ "$name" != C-relock ] && cp "$root/Cargo.lock" "$copy/"
  args=(); X=(); for a in "${EXTRA[@]}"; do a=${a//@COPYDIR@/$copy}; a=${a//@PLACE@/$place}; X+=("$a"); done
  XE=(); [ -f "$K/cases/$case/extra-env" ] && mapfile -t XE < "$K/cases/$case/extra-env"
  for a in "$@"; do a=${a//@COPY@/$copy/Cargo.toml}; a=${a//@PLACE@/$place}; args+=("$a"); done
  envs=(PATH="$PATH" HOME="$HOME" TMPDIR="$TMPDIR" CARGO_HOME="$K/cases/$case/home" KEYS_RUN="$case/$wsw/$name"
        RUSTC_WRAPPER="$K/bin/wrap" CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=/nonexistent/rusterpret-links-no-native-code
        RUSTC="$T/bin/rustc" RUST_TARGET_PATH="$place/no-target-specifications" CARGO_TARGET_DIR="$place")
  [ "$wsw" = empty ] && envs+=(RUSTC_WORKSPACE_WRAPPER=)
  ( cd "$root" && timeout 120 env -i "${envs[@]}" "${XE[@]}" strace -f -qq -e trace=execve,connect -o "$place.strace" \
      "$T/bin/cargo" "${FLAGS[@]}" "${SW[@]}" "${X[@]}" "${args[@]}" </dev/null >"$place.stdout" 2>"$place.stderr" )
  code=$?
  execs=$(grep -a 'execve(' "$place.strace" | grep -av ENOENT | sed -E 's/^[0-9]+ +execve\("([^"]+)".*/\1/' | grep -av 'bin/cargo$' | grep -av 'keys-036/bin/wrap$' | grep -av 'x86_64-unknown-linux-gnu/bin/rustc$' | grep -av '/usr/bin/basename$' | sed 's#.*/keys-036/#K/#' | sort | uniq -c | sed -E 's/^ +//' | tr '\n' ',' )
  conns=$(grep -a 'connect(' "$place.strace" | grep -a 'AF_INET' | grep -ao 'sin6\?_port=htons([0-9]*)' | sort -u | tr '\n' ',')
  nwrap=$(grep -ac 'keys-036/bin/wrap"' "$place.strace")
  printf '%-16s %-5s %-10s exit=%-3s rustc-starts=%-2s inet=[%s] fremd=[%s]\n      %s\n' "$case" "$wsw" "$name" "$code" "$nwrap" "$conns" "$execs" "$(grep -av '^ *$' "$place.stderr" | grep -av '^note: The following\|^CARGO_\|^RUSTC\|^RUST_' | head -3 | sed 's#$WORK/keys-036#K#g' | cut -c1-240 | tr '\n' '~')"
}
FLAGS=(-Zallow-features=unstable-options -Zunstable-options)
one A-config config get --format json
FLAGS=(-Zallow-features=)
one C-relock metadata --format-version 1 --offline --filter-platform $H --manifest-path @COPY@
one B-metadata metadata --format-version 1 --frozen --filter-platform $H --manifest-path @COPY@
FLAGS=(-Zallow-features=unstable-options -Zunstable-options)
one D-units check --frozen --unit-graph --lib --target $H --manifest-path @COPY@ -p probe
FLAGS=(-Zallow-features=)
one E-check check --frozen --message-format=json --lib --target $H --target-dir @PLACE@ --manifest-path @COPY@ -p probe
