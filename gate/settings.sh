#!/usr/bin/env bash
# settings.sh CLIP ROUND: peak, faults and time of round eleven's code with musl's allocator and with mimalloc 3.7.2 under several settings.
# The program sets purge_delay=25; the real delay is that times arena_purge_mult (default 4, so 100 ms).
set -uo pipefail
mkdir -p p x
for v in plain 3.7.2; do mkdir -p x/$v; tar xzf dl/film-program-$v/*.tar.gz -C x/$v --strip-components 1; cp x/$v/seizurecheck p/$v; done
u=https://media.xiph.org/mango/tears_of_steel_1080p.webm; s=setsar=1
case $1 in busy) at=650 ;; flash) at=44 ;; church) at=488 ;; stripes) at=650; s="$s,drawgrid=w=20:h=4000:t=10:c=white:enable='lt(mod(t\,2)\,0.8)'" ;; esac
for try in 1 2 3 4; do ffmpeg -v error -y -ss $at -t 10 -i $u -map 0:v:0 -vf "scale=1920:1080,$s" -c:v libx264 -preset fast -crf 14 cut.mkv && break; sleep 20; done
ffprobe -v error -count_packets -show_entries stream=width,height,r_frame_rate,nb_read_packets -of csv=p=0 cut.mkv; free -m | sed -n 2p; nproc
run() { # NAME PROGRAM [SETTING...]
  local n=$1 p=$2; shift 2
  env "$@" /usr/bin/time -o t -f '%M %R %e %U %S' p/$p --threads 24 --memory 14GB --json r.json --html r.html cut.mkv >out 2>err; e=$?
  echo "SET $clip $round $n exit $e $(tail -1 t | awk '{printf "peak %.0f MiB faults %d wall %.1f user %.1f sys %.1f", $1/1024, $2, $3, $4, $5}') json $(sha256sum <r.json | cut -c1-8) html $(sha256sum <r.html | cut -c1-8) $(grep -ci mimalloc err)"
}
clip=$1 round=$2
[ "$round" = 1 ] && MIMALLOC_VERBOSE=1 MIMALLOC_ARENA_PURGE_MULT=0 MIMALLOC_ARENA_PURGE_IMMEDIATE_SIZE=512 MIMALLOC_PAGE_FULL_RETAIN=0 p/3.7.2 --version 2>&1 | grep -iE 'purge|retain|thp|mimalloc' | sed 's/^/OPTION /' | head -20
for n in $(printf '%s\n' plain d100 d25 d0 i2048 i512 d25r0 | shuf); do
  case $n in
    plain) run $n plain ;;
    d100) run $n 3.7.2 ;;
    d25) run $n 3.7.2 MIMALLOC_ARENA_PURGE_MULT=1 ;;
    d0) run $n 3.7.2 MIMALLOC_ARENA_PURGE_MULT=0 ;;
    i2048) run $n 3.7.2 MIMALLOC_ARENA_PURGE_IMMEDIATE_SIZE=2048 ;;
    i512) run $n 3.7.2 MIMALLOC_ARENA_PURGE_IMMEDIATE_SIZE=512 ;;
    d25r0) run $n 3.7.2 MIMALLOC_ARENA_PURGE_MULT=1 MIMALLOC_PAGE_FULL_RETAIN=0 ;;
  esac
done
