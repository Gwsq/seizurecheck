#!/usr/bin/env bash
# run.sh count|time THREADS CLIP: all six with both reports and --memory 5.8GB, for 1920x800 the same way of working as 8 GB for 1920x1080
set -uo pipefail
root=$PWD
one() { # NAME PREFIX... : runs in a directory of its own
  local n=$1; shift; mkdir -p "$root/o/$n"; cd "$root/o/$n" || exit 2; ln -sf "$root/cut.mkv" cut.mkv
  "$@" "$root/p/$n" --threads "$T" --memory 5.8GB --json r.json cut.mkv >out 2>err; status=$?
  j=$(jq -cS 'del(.. | .tool_version?, .analysis_version?)' r.json 2>/dev/null | sha256sum | cut -c1-8)
}
T=$2
if [ "$1" = count ]; then
  for n in $(ls p); do ( one "$n" valgrind --tool=callgrind --callgrind-out-file=cg
    echo "COUNT $3 t$T $n exit $status $(grep -oE 'refs: *[0-9,]+' err) json $j" ) & done; wait
else
  for round in 1 2 3; do for n in $(ls p); do ( one "$n" env time -f '%e s %U user %S system %M KiB %R faults' -o t
    echo "TIME $3 t$T $n round $round exit $status $(tail -1 t) json $j" ); done; done
  # Which way of working: the threads it starts, by name, after three seconds.
  for n in $(ls p); do ( cd "o/$n"; "$root/p/$n" --threads "$T" --memory 5.8GB --json r.json cut.mkv >/dev/null 2>&1 & pid=$!; sleep 3
    echo "THREADS $3 t$T $n $(cat /proc/$pid/task/*/comm 2>/dev/null | sed 's/[0-9]*$//' | sort | uniq -c | awk '{printf "%s×%s ", $2, $1}')"; kill $pid ); done
fi
