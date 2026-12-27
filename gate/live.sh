#!/usr/bin/env bash
# live.sh CLIP: which large blocks are alive at the highest point of each phase
set -uo pipefail
u=https://media.xiph.org/mango/tears_of_steel_1080p.webm; s=setsar=1
case $1 in busy) at=650 ;; flash) at=44 ;; stripes) at=650; s="$s,drawgrid=w=20:h=4000:t=10:c=white:enable='lt(mod(t\,2)\,0.8)'" ;; esac
for try in 1 2 3 4; do ffmpeg -v error -y -ss $at -t 10 -i $u -map 0:v:0 -vf "scale=1920:1080,$s" -c:v libx264 -preset fast -crf 14 cut.mkv && break; sleep 20; done
SC_ALLOC_OUT=a /usr/bin/time -f 'TIME %e s user %U sys %S faults %R peak %M KiB' l/seizurecheck --threads 24 --memory 20GB --json r.json --html r.html cut.mkv >o 2>e; echo "exit $?"; tail -3 e; wc -c r.json r.html
for f in a.?*; do grep PEAK $f; python3 -I gate/places.py l/seizurecheck $f | sed '/^SMALL/,$d;s/^/LIVE /'; done
