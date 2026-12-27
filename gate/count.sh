#!/usr/bin/env bash
# count.sh CLIP: large and small allocations by place, before (b) and after (r) the change of the RAM thread
set -uo pipefail
gate/clip.sh "$1"
for v in b r; do
  SC_ALLOC_OUT=$v.alloc /usr/bin/time -f 'TIME %e s user %U sys %S faults %R peak %M KiB' $v/seizurecheck --threads 24 --memory 20GB --json r.json --html r.html cut.mp4 >o 2>e; echo "$v exit $?"; tail -1 e; sha256sum r.json r.html
  python3 -I gate/places.py $v/seizurecheck $v.alloc | sed "s/^/PLACES $v /"; python3 -I gate/a1.py $v/seizurecheck $v.alloc | sed "s/^/A1 $v /"
done
