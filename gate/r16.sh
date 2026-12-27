#!/usr/bin/env bash
# r16.sh CLIP ROUND: peak and time of the join before and after round sixteen with musl's allocator, and after it with
# mimalloc 3.7.2 under three settings, with room for the full parallel pass and with room for the small one alone.
set -uo pipefail
mkdir -p p x
for v in base plain 3.7.2; do mkdir -p x/$v; tar xzf dl/$v/*.tar.gz -C x/$v --strip-components 1; cp x/$v/seizurecheck p/$v; done
gate/clip.sh "$1"; free -m | sed -n 2p; nproc
clip=$1 round=$2
run() { # NAME MEMORY PROGRAM [SETTING...]
  local n=$1 m=$2 p=$3 e; shift 3
  env "$@" /usr/bin/time -o t -f '%M %R %e %U %S' p/$p --threads 24 --memory $m --json r.json --html r.html cut.mp4 >out 2>err; e=$?
  echo "SET $clip $round $n $m exit $e $(tail -1 t | awk '{printf "peak %.0f MiB faults %d wall %.1f user %.1f sys %.1f", $1/1024, $2, $3, $4, $5}') json $(sha256sum <r.json | cut -c1-8) html $(sha256sum <r.html | cut -c1-8)"
}
p/plain --version >/dev/null
for s in 4M 4G; do MIMALLOC_VERBOSE=1 MIMALLOC_ARENA_PURGE_IMMEDIATE_SIZE=$s p/3.7.2 --version 2>&1 | grep -iE 'purge_(delay|imm|mult)|immediate|purge_mult' | sed "s/^/OPTION $s /"; done
for n in $(printf '%s\n' {base,plain,d0,i4M,i4G}:{20GB,4.1GB} | shuf); do
  m=${n#*:} n=${n%:*}
  case $n in
    base|plain) run $n $m $n ;;
    d0) run $n $m 3.7.2 MIMALLOC_ARENA_PURGE_MULT=0 ;;
    i*) run $n $m 3.7.2 MIMALLOC_ARENA_PURGE_IMMEDIATE_SIZE=${n#i} ;;
  esac
done
