# land.sh : makes the land with the native compiler
. "$(dirname "$0")/env.sh"; H=$(cd "$(dirname "$0")/.." && pwd); mkdir -p /tmp/ace "$H/out"; rm -rf /tmp/ace/lsrc; cp -r "$H/src" /tmp/ace/lsrc; cd /tmp/ace
$UP/build/rattle build --unproved -O3 --crate-name land --output /tmp/ace/land --library-crates $LC $RTI land=lsrc/make_land.rs,core,alloc,std 2>&1 | grep -v "no theorem\|^note" | head -40
time /tmp/ace/land && cp /tmp/ace/land.raw "$H/out/land.raw"
