#!/bin/bash
file="$1"; from="$2"; to="$3"
s="$(cat "$file"; printf x)"; s="${s%x}"
case "$s" in *"$from"*) ;; *) echo "NOT FOUND: $from in $file"; exit 1;; esac
printf '%s' "${s/"$from"/"$to"}" > "$file"
