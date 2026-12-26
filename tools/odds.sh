#!/bin/bash
# odds.sh [RUNS] : how often the automatic pilot wins each mission at each difficulty, and what ends it otherwise
cd "$(dirname "$0")/.."; mkdir -p out/odds; rm -f out/odds/*.txt
for m in ${MISSIONS:-1 2 3 4}; do for h in 0 1 2; do for v in $(seq 1 ${1:-12}); do echo $m $h $v; done; done; done | xargs -P 20 -L 1 bash -c 'VARY=$2 node tools/bot.mjs $0 $1 900 > out/odds/$0$1_$2.txt 2>&1'
for m in ${MISSIONS:-1 2 3 4}; do for h in 0 1 2; do f="out/odds/$m${h}_*.txt"; echo "mission $m hard $h: won $(cat $f | grep -c WON) of $(cat $f | grep -c mission), into the ground $(cat $f | grep -c 'into the ground'), out of time $(cat $f | grep -c 'ran out'), hits on me $(cat $f | sed -n 's/.*hits on me \([0-9]*\).*/\1/p' | paste -sd' '), seconds $(cat $f | sed -n 's/.*after \([0-9]*\) s.*/\1/p' | paste -sd' ')"; done; done
