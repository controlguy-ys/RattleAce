#!/bin/bash
# party_odds.sh PLAYERS [RUNS] : how so many automatic pilots together fare in the missions of the island, at each difficulty
cd "$(dirname "$0")/.."; d=out/podds; mkdir -p $d; rm -f $d/$1_*.txt
for h in ${HARD:-0 1 2}; do for m in ${MISSIONS:-1 2 3 4}; do for v in $(seq 1 ${2:-2}); do echo $m $h $1 $v; done; done; done | xargs -P ${JOBS:-5} -L 1 bash -c 'VARY=$3 timeout 280 node tools/party.mjs $0 $1 $2 > out/podds/$2_$1_$0_$3.txt 2>&1'
for h in ${HARD:-0 1 2}; do f="$d/$1_${h}_*.txt"; echo "$1 players, hard $h: won $(cat $f | grep -c WON) of $(ls $f | wc -l), aircraft lost in each $(cat $f | sed -n 's/.*lost aircraft \([0-9 ]*\),.*/\1/p' | awk '{s=0; for(i=1;i<=NF;i++) s+=$i; printf "%d ", s}'), seconds $(cat $f | sed -n 's/.*after \([0-9]*\) s.*/\1/p' | paste -sd' ')"; done
