. "$(dirname "$0")/env.sh"; H=$(cd "$(dirname "$0")/.." && pwd); mkdir -p /tmp/ace; rm -rf /tmp/ace/fsrc; cp -r "$H/src" /tmp/ace/fsrc; cd /tmp/ace
$UP/build/rattle build --unproved -O3 --crate-name tfly --output /tmp/ace/tfly --library-crates $LC $RTI tfly=fsrc/test_fly.rs,core,alloc,std 2>&1 | grep -v "no theorem\|^note" | head -40
timeout 50 /tmp/ace/tfly
