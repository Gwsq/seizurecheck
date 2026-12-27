#!/usr/bin/env bash
# zero.sh CLIP ROUND: peak, faults and time with and without the zero pages, with musl's allocator and with mimalloc 3.7.2 (large blocks back at once)
set -uo pipefail
mkdir -p p x
for v in plain 3.7.2 plain-zero 3.7.2-zero; do mkdir -p x/$v; tar xzf dl/film-program-$v/*.tar.gz -C x/$v --strip-components 1; cp x/$v/seizurecheck p/$v; done
u=https://media.xiph.org/mango/tears_of_steel_1080p.webm; at=650; g="drawgrid=w=20:h=4000:t=10:c=white:enable='lt(mod(t\,2)\,0.8)'"
case $1 in stripes) f="scale=1920:1080,setsar=1,$g" ;; busy) f="scale=1920:1080,setsar=1" ;;
  window) f="scale=1920:1080,setsar=1,split[a][b];[b]crop=960:432:480:324,$g[c];[a][c]overlay=480:324" ;; esac
for try in 1 2 3 4; do ffmpeg -v error -y -ss $at -t 10 -i $u -map 0:v:0 -vf "$f" -pix_fmt yuv420p -c:v libx264 -preset fast -crf 14 cut.mkv && break; sleep 20; done
clip=$1 round=$2
for n in $(printf '%s\n' plain plain-zero 3.7.2 3.7.2-zero | shuf); do
  env MIMALLOC_ARENA_PURGE_IMMEDIATE_SIZE=4M /usr/bin/time -o t -f '%M %R %e %U %S' p/$n --threads 24 --memory 20GB --json r.json --html r.html cut.mkv >out 2>err; e=$?
  echo "SET $clip $round $n exit $e $(tail -1 t | awk '{printf "peak %.0f MiB faults %d wall %.1f user %.1f sys %.1f", $1/1024, $2, $3, $4, $5}') json $(sha256sum <r.json | cut -c1-8) html $(sha256sum <r.html | cut -c1-8)"
done
