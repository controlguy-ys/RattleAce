#!/bin/bash
# Rattle source -> IR -> WebAssembly for the processor and WGSL for the graphics card
cd "$(dirname "$0")"; V=web/v24
bash run.sh rb.sh ace src/main.rs ${1:-60} || exit 1
node backend/ir2wasm.mjs out/ace.ir out/ace.wasm --lean > out/wasm.log 2>&1 & a=$!
node backend/ir2wgsl.mjs out/ace.ir out/kernels.json > out/wgsl.log 2>&1 & b=$!
wait $a || { cat out/wasm.log; exit 1; }; wait $b || { cat out/wgsl.log; exit 1; }
grep -v 'three divide' out/wasm.log | cut -c1-200 | head -12; cut -c1-200 out/wgsl.log | head -40
# What only the show needs is kept apart, so that nobody waits for it before.
node -e "const fs=require('fs'),k=JSON.parse(fs.readFileSync('out/kernels.json')),a={},b={};for(const n in k)(/^k_(fly|key|swap|lead|wrap|spot|plume|shadow|glance|deep|pile|peel)$/.test(n)?b:a)[n]=k[n];fs.writeFileSync('$V/kernels.json',JSON.stringify(a));fs.writeFileSync('$V/show.json',JSON.stringify(b))"
cp out/ace.wasm $V/ace.wasm
