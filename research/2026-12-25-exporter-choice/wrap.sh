#!/bin/sh
real="$1"; shift
case " $* " in
  *" --crate-name ___ "*|*" -vV "*|*" --print"*) exec "$real" "$@" ;;
esac
name=""; meta=""; kind="?"; prev=""
for a in "$@"; do
  [ "$prev" = "--crate-name" ] && name="$a"
  [ "$prev" = "--crate-type" ] && kind="$a"
  case "$a" in metadata=*) meta="${a#metadata=}" ;; esac
  prev="$a"
done
echo "$name $kind $meta" >> "$WRAP_LOG"
exit 0
