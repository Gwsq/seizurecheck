#!/usr/bin/env bash
# ab.sh CLIP ALLOCATOR: processor time before (a) and after (b) a change, in the order A B B A, five times
set -uo pipefail
gate/clip.sh "$1"; [ "$2" = 3.7.2 ] && export MIMALLOC_ARENA_PURGE_MULT=0
for n in a b a b b a a b b a a b b a a b b a a b b a; do
  /usr/bin/time -o t -f '%U %S %e %M %R' $n/seizurecheck --threads 24 --memory 20GB --json r.json --html r.html cut.mp4 >o 2>e
  i=$((${i:-0}+1)); echo "AB $1 $2 $i $n $(tail -1 t) $(cat r.json r.html | sha256sum | cut -c1-10)"
done
