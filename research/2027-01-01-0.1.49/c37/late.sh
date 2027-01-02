#!/bin/bash
old="$1"; new="$2"; oldlib="$3"; newlib="$4"; runs="$5"
echo "start $(date '+%F %T'), loadavg $(cat /proc/loadavg), $(head -1 /proc/pressure/io)"
echo "unit: seconds from the start of an analysis process to its end, standard input at its end from the start; less is better"
measure() {
  label="$1"; shift
  for run in $(seq 1 "$runs"); do
    began=$(date +%s.%N)
    "$@" </dev/null >/dev/null 2>&1
    code=$?
    ended=$(date +%s.%N)
    echo "$label run $run exit $code $(awk -v a="$began" -v b="$ended" 'BEGIN{printf "%.3f", b-a}')"
  done
}
measure "old program, ends at its first read" "$old" --worker "$oldlib"
measure "new program, server alive, ends at its first read" "$new" --worker "$newlib" $$
measure "new program, server gone, ends before its seed" "$new" --worker "$newlib" 1
echo "end $(date '+%F %T'), loadavg $(cat /proc/loadavg)"
