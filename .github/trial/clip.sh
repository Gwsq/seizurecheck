#!/usr/bin/env bash
# A made up clip with four stretches for the replay, one of them dominant, and late starts.
set -euo pipefail
ffmpeg -v error -y -f lavfi -i "color=black:s=2000x1080:r=25:d=1,format=gray,geq=lum='if(mod(floor(X/20),2),235,16)'" -frames:v 1 s.png
in=(-f lavfi -i "$BG"); [ "$STILL" = 0 ] || { ffmpeg -v error -y -f lavfi -i "$BG" -frames:v 1 bg.png; in=(-loop 1 -framerate 25 -i bg.png); }
ffmpeg -v error -y -f lavfi -i "color=gray:s=1920x1080:r=25:d=106,eq=brightness='0.004*mod(n,12)':eval=frame" "${in[@]}" -loop 1 -framerate 25 -i s.png -filter_complex "[0][1]overlay=x='-mod(n*3,360)':y=0:shortest=1:enable='between(mod(t,24),2,22.56)*lt(t,96)+between(t,96,104)'[a];[a][2]overlay=x='-mod(n,40)':y=0:shortest=1:enable='between(mod(t,24),21,22.56)*lt(t,93)+between(t,93,104)'" -t 106 -pix_fmt yuv420p -c:v libx264 -preset veryfast -qp 16 -g 50 c.mkv
export MIMALLOC_ARENA_PURGE_IMMEDIATE_SIZE=4G
one() {
  local s=0
  SEIZURECHECK_REPLAY_LOG=$PWD/$1.log /usr/bin/time -f "RESULT $1 %e s, %M KiB" "programs/$2" --threads "$3" --memory 12GB --json r.json --html r.html c.mkv >"$1.txt" 2>e.txt || s=$?
  tail -1 e.txt; echo "RESULT $1 exit $s; log: $(cut -c1 "$1.log" | sort | uniq -c | tr -s ' \n' ' ')"
  mv r.json "$1.json"; mv r.html "$1.html"; echo "$s" > "$1.exit"
}
one old24 OLD 24; one new24 NEW 24; one new4 NEW 4
bad=0
for n in new24 new4; do for e in json html txt exit; do
  if cmp "old24.$e" "$n.$e"; then echo "RESULT $n $e same"; else echo "RESULT $n $e DIFFERENT"; bad=1; fi
done; done
exit $bad
