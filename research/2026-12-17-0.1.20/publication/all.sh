#!/bin/bash
B=/srv/az5-runner/.az5-runner/tmp/b2aa38d08329476493a21fe83149f83f
export OLDER_ROOT=$B/v0119
for step in line update bare clone; do echo "== $(date +%H:%M:%S) load $(cut -d' ' -f1 /proc/loadavg) $step"; bash $B/tools020/publish-check.sh $step 0.1.20 0.1.19 $B/pub020 > $B/pub020/$step.txt 2>&1; echo "== exit $?"; done
echo "== $(date +%H:%M:%S) load $(cut -d' ' -f1 /proc/loadavg) feature"; bash $B/tools020/feature.sh $B/pub020 > $B/pub020/feature.txt 2>&1; echo "== exit $?"
echo "== done $(date +%H:%M:%S)"
