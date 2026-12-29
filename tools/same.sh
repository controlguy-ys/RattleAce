#!/bin/bash
# same.sh WASM : flies the same missions with an older build and with the one in out/, and says whether every step of them is the same. What the older one did is kept
cd "$(dirname "$0")/.."; k=$(md5sum "$1" | cut -c1-8); d=out/same/$k; mkdir -p $d; rm -f $d/*.new
jobs() { for m in 1 2 3 4 10; do for h in 0 1 2; do echo $m $h 1 isle; done; done; for w in seoul busan newyork alps; do for m in 21 23 24 25; do echo $m 1 0 $w; done; done; }
{ jobs | while read m h v w; do [ -s $d/${m}_${h}_$w.old ] || echo $m $h $v $w $1 old; done; jobs | sed 's#$# out/ace.wasm new#'; } | D=$d xargs -P 24 -L 1 bash -c '[ $3 = isle ] || export WORLD=$3; WASM=$4 VARY=$2 HASH=1 timeout 200 node tools/bot.mjs $0 $1 900 > $D/$0_$1_$3.$5 2>&1'
n=0; bad=0; for f in $d/*.old; do n=$((n + 1)); cmp -s $f ${f%.old}.new || { bad=$((bad + 1)); echo "differs: $f"; tail -1 $f; tail -1 ${f%.old}.new; }; done; echo "$n flights, $bad differ"
