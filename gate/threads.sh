#!/usr/bin/env bash
# threads.sh CLIP MEMORY: the reports before (a) and after (b) on 1, 4 and 24 threads
set -uo pipefail
gate/clip.sh "$1"; bad=0
# Three seconds are enough here, one thread is slow.
ffmpeg -v error -y -i cut.mp4 -t 3 -c copy s.mp4; mv s.mp4 cut.mp4
for t in 24 4 1; do for n in a b; do
  $n/seizurecheck --threads $t --memory "$2" --json $n.json --html $n.html cut.mp4 >$n.out 2>$n.err; echo "TH $1 $2 $t $n exit $? $(sha256sum <$n.json | cut -c1-12) $(sha256sum <$n.html | cut -c1-12)"
done; cmp a.json b.json && cmp a.html b.html && cmp a.out b.out || bad=1; done; exit $bad
