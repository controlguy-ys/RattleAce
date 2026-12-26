# rb.sh NAME ROOT LINES : builds natively at O3 inside WSL and writes the IR dump
. "$(dirname "$0")/env.sh"; H=$(cd "$(dirname "$0")/.." && pwd); mkdir -p /tmp/ace "$H/out"
rm -rf /tmp/ace/src; cp -r "$H/src" /tmp/ace/src; cd /tmp/ace; t0=$(date +%s%N)
$RW build --unproved -O3 --crate-name $1 --output /tmp/ace/$1 --library-crates $LC $RTI $1=$2,core,alloc,std > /tmp/ace/$1.ir 2> /tmp/ace/$1.err; rc=$?
grep -v "no theorem covers" /tmp/ace/$1.err | grep -v '^note' | head -${3:-60}
echo "rc $rc $((($(date +%s%N)-t0)/1000000)) ms; ir $(wc -c < /tmp/ace/$1.ir) bytes"
[ $rc = 0 ] && cp /tmp/ace/$1.ir "$H/out/$1.ir"; exit $rc
