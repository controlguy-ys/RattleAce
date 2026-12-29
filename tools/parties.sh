#!/bin/bash
# parties.sh [PLAYERS..] : one flight of each mission that several can fly together, for each number of players; HARD=n, and what tools/party.mjs reads
cd "$(dirname "$0")/.."; d=out/party; mkdir -p $d; rm -f $d/*.txt
for n in ${*:-8 4 2}; do for q in ${MISSIONS:-1:isle 2:isle 3:isle 4:isle 21:busan 22:seoul 23:seoul 24:seoul 25:newyork}; do echo ${q%:*} ${HARD:-1} $n ${q#*:}; done; done | xargs -P ${JOBS:-5} -L 1 bash -c '[ $3 = isle ] || export WORLD=$3; timeout 280 node tools/party.mjs $0 $1 $2 > out/party/$2_$0_$1_$3.txt 2>&1'
for f in $d/*.txt; do echo "$(basename $f .txt | cut -d_ -f4) $(grep -v "^ *at \|^file\|mod ??=\|^$\|\^" $f | tail -2 | cut -c1-${WIDE:-420})"; done
