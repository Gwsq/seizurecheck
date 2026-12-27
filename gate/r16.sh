#!/usr/bin/env bash
# r16.sh CLIP ROUND: peak and time with musl's allocator and with mimalloc as the program sets it, with room for the full
# parallel pass (20GB), for the small one alone (4.1GB) and for one pass (3.3GB).
set -uo pipefail
for v in plain rule; do mkdir -p x/$v; tar xzf dl/$v/*.tar.gz -C x/$v --strip-components 1; done
gate/clip.sh "$1"; free -m | sed -n 2p; nproc
for i in 1 2; do for s in $(printf '%s\n' {plain,rule}:{20GB,4.1GB,3.3GB} | shuf); do
  n=${s%:*} m=${s#*:}
  /usr/bin/time -o t -f '%M %R %e %U %S' x/$n/seizurecheck --threads 24 --memory $m --json r.json --html r.html cut.mp4 >out 2>err; e=$?
  echo "SET $1 $2 $n $m exit $e $(tail -1 t | awk '{printf "peak %.0f MiB faults %d wall %.1f user %.1f sys %.1f", $1/1024, $2, $3, $4, $5}') json $(sha256sum <r.json | cut -c1-8) html $(sha256sum <r.html | cut -c1-8)"
done; done
