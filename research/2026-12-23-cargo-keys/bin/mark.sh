#!/bin/sh
K=$WORK/keys-036
role=$(basename "$0")
printf '%s|%s|PROBE=%s|%s\n' "${KEYS_RUN:-?}" "$role" "${PROBE_ENV:-}" "$*" >> "$K/out/marks.log"
case "$role" in
  wrap|mark-wrapper|mark-wswrapper) exec "$@" ;;
  mark-rustc) exec $HOME/.rustup/toolchains/nightly-2026-11-14-x86_64-unknown-linux-gnu/bin/rustc "$@" ;;
  *) exit 1 ;;
esac
