#!/usr/bin/env bash
# count.sh PROGRAM CLIPS: user instructions under Callgrind, all six, one pass, two public clips on 24 and on 4 threads, side by side
P=$(realpath "$1") C=$(realpath "$2"); mkdir -p out; cd out
for clip in big-buck-bunny-fast-cuts-1080p30.mp4 lightning.webm; do for t in 24 4; do (
  least=$({ "$P" --no-html --memory 1MB "$C/$clip" 2>&1 || true; } | sed -n 's/.*needs about \([0-9.]*\) GB.*/\1/p')
  n=$clip-$t; status=0
  valgrind --tool=callgrind --callgrind-out-file=$n.cg "$P" --threads $t --memory "$(awk -v l="$least" 'BEGIN{printf "%.1fGB",l+0.1}')" --no-html --json $n.json "$C/$clip" >$n.log 2>&1 || status=$?
  echo "COUNT $clip threads $t exit $status $(grep -o 'refs:.*' $n.log) report $(sha256sum <$n.json | cut -c1-10)"
) & done; done; wait
# The largest consumers, to tell the allocator's own share.
for f in big-buck*-24.cg; do callgrind_annotate "$f" | grep -E "mi_|malloc|free|memcpy|memset|PROGRAM TOTALS" | head -15; done
