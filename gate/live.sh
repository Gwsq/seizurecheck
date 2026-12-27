#!/usr/bin/env bash
# live.sh CLIP: which large blocks are alive at the highest point of each phase
set -uo pipefail
gate/clip.sh "$1"
SC_ALLOC_OUT=a /usr/bin/time -f 'TIME %e s user %U sys %S faults %R peak %M KiB' l/seizurecheck --threads 24 --memory 20GB --json r.json --html r.html cut.mp4 >o 2>e; echo "exit $?"; tail -3 e; wc -c r.json r.html
for f in a.?*; do grep PEAK $f; python3 -I gate/places.py l/seizurecheck $f | sed '/^SMALL/,$d;s/^/LIVE /'; done
