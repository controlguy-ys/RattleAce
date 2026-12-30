#!/bin/bash
# check.sh [WHAT..] : runs the checks of the real page side by side
cd "$(dirname "$0")/.."; n=9341; mkdir -p out/v3; list=${*:-win half keys arms mouse pad padmap rudder touch thumbs city world hangar isle weather stall earth cities sortie crew lesson giants besides sounds noises show}
for w in $list; do timeout 100 node tools/check.mjs $n $w > out/v3/check_$w.txt 2>&1 & n=$((n + 1)); done; wait; for w in $list; do cat out/v3/check_$w.txt; done
