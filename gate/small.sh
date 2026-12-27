#!/usr/bin/env bash
# small.sh GROUP: the clips behind the estimates in the small parallel pass, with the least memory from which it runs
set -uo pipefail
for v in plain rule says; do mkdir -p x/$v; tar xzf dl/$v/*.tar.gz -C x/$v --strip-components 1; done
directory=m; mkdir -p $directory
eval "$(sed -n '/^stripes() {/,/^}/p' ci/measure-memory.sh)"
pass() { # MB CLIP ARGUMENTS...: one, SmallParallel, Parallel or refused
  local m=$1; shift
  { SAY=1 x/says/seizurecheck --threads $threads --no-html --json r.json --memory "${m}MB" "${@:2}" "$1" 2>&1 >/dev/null || true; } | sed -n 's/^PASS //p' | grep . || echo refused
}
peak() { # CLIP ARGUMENTS...
  local file=$1 low=1 high=16000 middle p n k e; shift
  for threads in 4 8 24; do
    low=1 high=16000
    while [ $((high - low)) -gt 1 ]; do
      middle=$(((low + high) / 2)); p=$(pass $middle "$file" "$@")
      case $p in SmallParallel|Parallel) high=$middle ;; *) low=$middle ;; esac
    done
    p=$(pass $high "$file" "$@"); k=$(pass $low "$file" "$@")
    for n in $(printf '%s\n' plain rule plain rule | shuf); do
      e=0
      /usr/bin/time -o t -f '%M %e' x/$n/seizurecheck --threads $threads --no-html --json r.json --memory ${high}MB "$@" "$file" >/dev/null 2>err || e=$?
      echo "SMALL $group|$(basename "$file" .mkv)|${*:-all six}|$threads|$high|$k>$p|$n|$(tail -1 t | awk '{printf "%.0f|%s", $1*1024/1e6, $2}')|$e|$(sha256sum <r.json | cut -c1-8)"
    done
  done
}
group=$1
case $group in
  together) for t in even uneven joints; do stripes 1920 1080 60 2 $t; peak "$clip"; done ;;
  eight-bit)
    # Marked and coded as most video is, so that the batched pass over all six rule sets runs.
    for t in even joints; do
      stripes 1920 1080 60 2 $t; eight=${clip%.mkv}-8bit.mkv
      ffmpeg -v error -y -i "$clip" -vf 'scale=out_color_matrix=bt709:out_range=tv,format=yuv420p,setparams=range=tv:color_primaries=bt709:color_trc=bt709:colorspace=bt709' \
        -fps_mode passthrough -enc_time_base 1/1000 -c:v ffv1 -g 1 "$eight"
      peak "$eight"
    done ;;
  alone) stripes 1920 1080 60 2 uneven; for r in itu-r-bt1702 ofcom iso-9241-391 trace nhk-jba; do peak "$clip" --rule-set $r; done ;;
  sizes) for s in '640 360' '1280 720' '1080 1920'; do stripes $s 60 2 uneven; peak "$clip"; done ;;
  large) stripes 2560 1440 60 2 uneven; peak "$clip"; stripes 3840 2160 60 2 uneven; peak "$clip" --rule-set nhk-jba ;;
  rates) stripes 1280 720 30 2 uneven; peak "$clip"; for r in 66 120 240; do stripes 1280 720 $r 2 even; peak "$clip"; done ;;
  lengths) for s in 6 15; do stripes 1280 720 60 $s uneven; peak "$clip"; done ;;
  screens) stripes 1280 720 60 2 uneven; for d in 711mm 500mm..711mm; do peak "$clip" --screen 509x286mm --distance $d; done ;;
esac
