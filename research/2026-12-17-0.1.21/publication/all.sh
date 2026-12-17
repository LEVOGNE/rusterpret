#!/bin/bash
B=/srv/az5-runner/.az5-runner/tmp/b2aa38d08329476493a21fe83149f83f
export OLDER_ROOT=$B/v0120
for step in line update bare clone; do echo "== $(date +%H:%M:%S) load $(cut -d' ' -f1 /proc/loadavg) $step"; bash $B/tools021/publish-check.sh $step 0.1.21 0.1.20 $B/pub021 > $B/pub021/$step.txt 2>&1; echo "== exit $?"; done
echo "== $(date +%H:%M:%S) load $(cut -d' ' -f1 /proc/loadavg) feature"; bash $B/tools021/feature.sh $B/pub021 > $B/pub021/feature.txt 2>&1; echo "== exit $?"
echo "== done $(date +%H:%M:%S)"
