#!/bin/bash
# abroad.sh [RUNS] [HARD..] : how the automatic pilot fares in the missions laid out for the real places in out/worlds (see tools/world.mjs)
cd "$(dirname "$0")/.."; mkdir -p out/abroad; rm -f out/abroad/*.txt; n=${1:-2}; shift; hard=${*:-1}
for w in $(ls out/worlds | sed 's/\.bin//'); do for m in 21 22 23 24 25; do for h in $hard; do for v in $(seq 0 $((n - 1))); do echo $w $m $h $v; done; done; done; done | xargs -P 14 -L 1 bash -c 'WORLD=$0 VARY=$3 timeout 100 node tools/bot.mjs $1 $2 900 > out/abroad/$0_$1_$2_$3.txt 2>&1'
for m in 21 22 23 24 25; do for h in $hard; do f="out/abroad/*_${m}_${h}_*.txt"; echo "mission $m hard $h: won $(cat $f | grep -c WON) of $(cat $f | grep -c '^mission'), into the ground $(cat $f | grep -c 'into the ground'), out of time $(cat $f | grep -c 'ran out'), seconds $(cat $f | sed -n 's/.*after \([0-9]*\) s.*/\1/p' | paste -sd' ')"; done; done
