#!/usr/bin/env bash
# threads.sh CLIP MEMORY: the reports before (a) and after (b) on 1, 4 and 24 threads
set -uo pipefail
gate/clip.sh "$1"; bad=0
# Three seconds are enough here, one thread is slow.
ffmpeg -v error -y -i cut.mp4 -t 3 -c copy s.mp4; mv s.mp4 cut.mp4
for t in 24 4 1; do for n in a b; do
  rm -rf o$n; mkdir o$n; (cd o$n && ln -s ../cut.mp4 . && ../$n/seizurecheck --threads $t --memory "$2" --json r.json --html r.html cut.mp4 >out 2>err; echo "exit $?" >code)
  echo "TH $1 $2 $t $n $(cat o$n/code) $(sha256sum <o$n/r.json | cut -c1-12) $(sha256sum <o$n/r.html | cut -c1-12)"
done; for f in r.json r.html out code; do cmp oa/$f ob/$f || bad=1; done; done; exit $bad
