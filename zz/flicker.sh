#!/bin/bash
# flicker.sh times|cg PROGRAM : the clip of #1071 in the single and the parallel pass, on the runner itself.
P=$(realpath $2); O=$(realpath $(dirname $2)); cd $O; sudo apt-get update >/dev/null; sudo apt-get install -y ffmpeg valgrind time linux-tools-generic linux-tools-common >/dev/null 2>&1; nproc; free -m | sed -n 2p
clip() { ffmpeg -v error -y -f lavfi -i "color=black:s=1920x1080:r=30:d=6,drawbox=c=red:t=fill:enable='mod(n,2)',format=yuv420p" -c:v libx264 -preset ultrafast -qp 4 -frames:v $1 red$1.mkv; }
[[ $1 = reach* || $1 = again || $1 = direct* || $1 = pair* ]] || { clip 12; clip 45; clip 90; }; $P --version
run() { local n=$1 f=$2 t=$3 m=$4; shift 4; env ZZ=1 "$@" /usr/bin/time -f 'wall %e user %U sys %S peak %M KiB' $P --threads $t --memory $m --no-html --json $n.json red$f.mkv > $n.out 2> $n.err; echo "RUN $n exit $? $(tail -1 $n.err) json $(sha256sum < $n.json | cut -c1-12)"; }
tell() { grep -E '^ZZ (red|span red|mark (first|replay|end)|span (one|group|frames))' $1.err | sort -u; }
four() { local n=$1 f=$2; for r in 1 2; do for t in "4 14000MB" "24 40GB"; do set -- $t; run $n-single-$1-$r $f $1 3300MB; run $n-now-$1-$r $f $1 $2; run $n-direct-$1-$r $f $1 $2 ZZ_DIRECT=4; run $n-eager-$1-$r $f $1 $2 ZZ_EAGER=1; done; done; for v in now-4 direct-4 now-24 direct-24; do echo "== $n $v"; tell $n-$v-1; done; }
two() { local n=$1 f=$2 k; shift 2; for r in $(seq $R); do for t in "4 14000MB" "24 40GB" $SMALL; do t=${t/_/ }; set -- $t; for k in before after; do /usr/bin/time -f '%U %S %e %M' ./$k --threads $1 --memory $2 --html $n-$k.html --json $n-$k.json "$f" >/dev/null 2> $n.err; x=$?; echo "PAIR $n $1:$2 $r $k exit $x $(tail -1 $n.err) json $(sha256sum < $n-$k.json | cut -c1-12) html $(sha256sum < $n-$k.html | cut -c1-12)"; done; done; done; }
if [[ $1 = pair* ]]; then
  SMALL=4_5000MB; case $1 in pairsmall|pairlarge|pairtos) SMALL=;; esac; R=2; T=$SEIZURECHECK_FOOTAGE/tears_of_steel_720p.mov; sha256sum before after green new1084code both 2>/dev/null
  draw() { ffmpeg -v error -y -f lavfi -i "color=0x606060:s=1920x1080:r=30:d=20,drawbox=x=0:y=0:w=1920:h=$3:c=red:t=fill:enable='$4',format=yuv420p" -c:v libx264 -preset ultrafast -qp 4 -frames:v $2 red$1.mkv; }
  calm() { ffmpeg -v error -y -ss 60 -i $T -vf "scale=1920:1080,setsar=1,fps=24,drawbox=c=red:t=fill:enable='$2',format=yuv420p" -an -c:v libx264 -preset veryfast -crf 16 -frames:v 720 red$1.mkv; }
  drawpink() { local c="format=gbrp"; ffmpeg -v error -y -ss ${FROM:-60} -i $T -f lavfi -i color=0xF50505:s=1920x432:r=24 -f lavfi -i color=0xF58282:s=1920x432:r=24 -f lavfi -i color=0xFF0000:s=1920x1080:r=24 -filter_complex "[0:v]scale=1920:1080,setsar=1,fps=24,$c[a];[1:v]$c[r];[2:v]$c[p];[3:v]$c[f];[a][r]overlay=format=gbrp:enable='($2)*lt(mod(n,4),2)'[b];[b][p]overlay=format=gbrp:enable='($2)*gte(mod(n,4),2)'[d];[d][f]overlay=format=gbrp:enable='$3',scale=out_color_matrix=bt709:out_range=tv,format=yuv420p" -an -c:v libx264 -preset veryfast -crf 12 -colorspace bt709 -color_primaries bt709 -color_trc bt709 -frames:v $4 red$1.mkv; }
  make() { case $1 in flicker) clip 45; mv red45.mkv redflicker.mkv;; h285) draw h285 90 285 'mod(n,2)';; p4) draw p4 90 1080 'lt(mod(n,4),2)';; none) calm none 0;; early) calm early 'lt(n,24)*mod(n,2)';; middle) calm middle 'between(n,120,144)*mod(n,2)';; late) calm late 'gte(n,696)*mod(n,2)';;
    clearstart) drawpink clearstart 'lt(n,24)' 0 720;; clearmiddle) drawpink clearmiddle 'between(n,120,144)' 0 720;; clearafter) drawpink clearafter 'between(n,360,408)' 'lt(n,24)*mod(n,2)' 720;; clearlate) drawpink clearlate 'gte(n,672)' 0 720;; clearall) drawpink clearall 1 0 120;; esac; }
  case $1 in
   pairdrawn) clip 45; two flicker red45.mkv; draw h285 90 285 'mod(n,2)'; two h285 redh285.mkv; draw p4 90 1080 'lt(mod(n,4),2)'; two p4 redp4.mkv; draw h260 90 260 'mod(n,2)'; two h260 redh260.mkv; for t in "4 3300MB"; do set -- $t; for f in 45 h285 p4; do /usr/bin/time -f '%U %S %e %M' ./after --threads $1 --memory $2 --no-html --json s.json red$f.mkv >/dev/null 2>s.err; echo "SINGLE $f $(tail -1 s.err)"; done; done;;
   pairreach) calm none 0; two none rednone.mkv; calm early 'lt(n,24)*mod(n,2)'; two early redearly.mkv; calm middle 'between(n,120,144)*mod(n,2)'; two middle redmiddle.mkv; calm late 'gte(n,696)*mod(n,2)'; two late redlate.mkv;;
   paircombo) for f in 30 24; do ffmpeg -v error -y -f lavfi -i "color=black:s=1920x1080:r=$f:d=6,drawbox=c=red:t=fill:enable='mod(n,2)',format=yuv420p" -c:v libx264 -preset ultrafast -qp 4 -frames:v 45 redat$f.mkv; for t in 4 8 24; do for r in 1 2 3; do for k in single before green new1084code both; do m=40GB; p=$k; [ $k = single ] && { m=3300MB; p=before; }; [ $t = 4 ] && [ $k != single ] && m=14000MB; /usr/bin/time -f '%U %S %e %M' ./$p --threads $t --memory $m --no-html --json c.json redat$f.mkv >/dev/null 2>c.err; echo "COMBO $f $t $r $k exit $? $(tail -1 c.err) json $(sha256sum < c.json | cut -c1-12)"; done; done; done; done;;
   pairlongcombo) for f in 90 300; do ffmpeg -v error -y -f lavfi -i "color=black:s=1920x1080:r=30:d=12,drawbox=c=red:t=fill:enable='mod(n,2)',format=yuv420p" -c:v libx264 -preset ultrafast -qp 4 -frames:v $f redlong$f.mkv; for t in 4 24; do for r in 1 2; do for k in single before green new1084code both; do m=40GB; p=$k; [ $k = single ] && { m=3300MB; p=before; }; [ $t = 4 ] && [ $k != single ] && m=14000MB; /usr/bin/time -f '%U %S %e %M' ./$p --threads $t --memory $m --no-html --json c.json redlong$f.mkv >/dev/null 2>c.err; echo "COMBO $f $t $r $k exit $? $(tail -1 c.err) json $(sha256sum < c.json | cut -c1-12)"; done; done; done; done;;
   pairclear) K=/tmp/k.mkv; pink() { local c="format=gbrp"; ffmpeg -v error -y -ss ${FROM:-60} -i $T -f lavfi -i color=0xF50505:s=1920x432:r=24 -f lavfi -i color=0xF58282:s=1920x432:r=24 -f lavfi -i color=0xFF0000:s=1920x1080:r=24 -filter_complex "[0:v]scale=1920:1080,setsar=1,fps=24,$c[a];[1:v]$c[r];[2:v]$c[p];[3:v]$c[f];[a][r]overlay=format=gbrp:enable='($2)*lt(mod(n,4),2)'[b];[b][p]overlay=format=gbrp:enable='($2)*gte(mod(n,4),2)'[d];[d][f]overlay=format=gbrp:enable='$3',scale=out_color_matrix=bt709:out_range=tv,format=yuv420p" -an -c:v libx264 -preset veryfast -crf 12 -colorspace bt709 -color_primaries bt709 -color_trc bt709 -frames:v $4 red$1.mkv; for t in "4 14000MB" "24 40GB"; do set -- $1 "$2" "$3" $4 $t; ./probe --threads $5 --memory $6 --no-html --json q.json red$1.mkv 2>&1 >/dev/null | grep -o 'ZZ [a-z]*' | sort | uniq -c | sed "s/^/PROBE $1 $5 /"; echo "PROBE $1 $5 failures $(grep -o '"[a-z_]*red[a-z_]*"[^,]*' q.json | sort | uniq -c | tr '\n' ' ' | cut -c1-300)"; done; two $1 red$1.mkv; }
    pink clearstart 'lt(n,24)' 0 720; pink clearmiddle 'between(n,120,144)' 0 720; pink clearafter 'between(n,360,408)' 'lt(n,24)*mod(n,2)' 720; pink clearlate 'gte(n,672)' 0 720; pink clearall 1 0 120;;
   pair24*) for n in ${1#pair24-}; do n=${n//+/ }; for c in $n; do make $c; done; for r in 1 2 3; do for c in $n; do for k in before after; do /usr/bin/time -f '%U %S %e %M' ./$k --threads 24 --memory 40GB --html $c-$k.html --json $c-$k.json red$c.mkv >/dev/null 2> $c.err; x=$?; echo "PAIR $c 24:40GB $r $k exit $x $(tail -1 $c.err) json $(sha256sum < $c-$k.json | cut -c1-12) html $(sha256sum < $c-$k.html | cut -c1-12)"; done; done; done; done;;
   paircount-*) c=${1#paircount-}; make $c; for k in before after; do valgrind --fair-sched=yes --tool=cachegrind --cache-sim=no --cachegrind-out-file=$k.cg ./$k --threads 24 --memory 40GB --no-html --json n-$k.json red$c.mkv >/dev/null 2> $k.cglog & done; wait; for k in before after; do echo "COUNT $c 24 $k $(grep -h 'I refs' $k.cglog | tr -d ,) json $(sha256sum < n-$k.json | cut -c1-12)"; tail -2 $k.cglog; done;;
   pairtos) R=1; two tos $T;;
   pairlarge) R=1; for b in Arm-Stroboscope_RaumZeitPiraten.mp4 DOD_100849516-720x406-800k.mp4 Lightningstorm01.webm big-buck-bunny-forest-2160p60.mp4 cosmos-laundromat-4k-10bit.mp4; do two $b $SEIZURECHECK_FOOTAGE/$b; done;;
   pairsmall) for f in $SEIZURECHECK_FOOTAGE/*; do b=$(basename $f); case $b in *.json|tears_of_steel_*|Arm-*|DOD_*|Lightningstorm*|*2160p60*|cosmos*) continue;; esac; two $b $f; done;;
  esac
elif [ $1 = directdrawn ]; then
  draw() { ffmpeg -v error -y -f lavfi -i "color=0x606060:s=1920x1080:r=30:d=20,drawbox=x=0:y=0:w=1920:h=$3:c=red:t=fill:enable='$4',format=yuv420p" -c:v libx264 -preset ultrafast -qp 4 -frames:v $2 red$1.mkv; }
  clip 45; four flicker 45; draw h285 90 285 'mod(n,2)'; four h285 h285; draw p4 90 1080 'lt(mod(n,4),2)'; four p4 p4
elif [ $1 = directreach ]; then
  T=$SEIZURECHECK_FOOTAGE/tears_of_steel_720p.mov
  calm() { ffmpeg -v error -y -ss 60 -i $T -vf "scale=1920:1080,setsar=1,fps=24,drawbox=c=red:t=fill:enable='$2',format=yuv420p" -an -c:v libx264 -preset veryfast -crf 16 -frames:v 720 red$1.mkv; }
  calm early 'lt(n,24)*mod(n,2)'; four early early; calm late 'gte(n,696)*mod(n,2)'; four late late; calm middle 'between(n,120,144)*mod(n,2)'; four middle middle
elif [ $1 = again ]; then
  for fps in 24 30; do ffmpeg -v error -y -f lavfi -i "color=black:s=1920x1080:r=$fps:d=6,drawbox=c=red:t=fill:enable='mod(n,2)',format=yuv420p" -c:v libx264 -preset ultrafast -qp 4 -frames:v 45 redat$fps.mkv; done
  for r in 1 2; do for f in 24 30; do run single-$f-$r at$f 4 3300MB; run parallel-$f-$r at$f 4 14000MB; run nogroups-$f-$r at$f 4 14000MB ZZ_NOGROUPS=1; run eager-$f-$r at$f 4 14000MB ZZ_EAGER=1; done; done
  for f in 24 30; do for v in single parallel nogroups eager; do echo "== $v $f"; grep -E '^ZZ (mark|span)' $v-$f-1.err; done; echo "== course $f"; grep -E '^ZZ (frame|group)' parallel-$f-1.err; done
elif [ $1 = reachclips ] || [ $1 = reachtos ]; then
  for f in $SEIZURECHECK_FOOTAGE/*; do b=$(basename $f); case $1-$b in reachclips-tears_of_steel*) continue;; reachtos-tears*) ;; reachtos-*) continue;; esac
    ffprobe -v error -select_streams v:0 -show_entries stream=width,height,avg_frame_rate,nb_frames -of csv=p=0 "$f" > /dev/null 2>&1 || continue
    env ZZ=1 /usr/bin/time -f 'wall %e user %U sys %S peak %M KiB' $P --threads 4 --memory 14000MB --no-html --json "$b.json" "$f" > "$b.out" 2> "$b.err"; echo "CLIP $b exit $? $(ffprobe -v error -select_streams v:0 -show_entries stream=width,height,avg_frame_rate,nb_frames -of csv=p=0 "$f" | tr '\n' ' ') $(tail -1 "$b.err")"; tell "$b"; done
elif [ $1 = reachdrawn ]; then
  draw() { ffmpeg -v error -y -f lavfi -i "color=0x606060:s=1920x1080:r=30:d=20,drawbox=x=0:y=0:w=1920:h=$3:c=red:t=fill:enable='$4',format=yuv420p" -c:v libx264 -preset ultrafast -qp 4 -frames:v $2 red$1.mkv; }
  for h in 216 260 285 540; do draw h$h 90 $h 'mod(n,2)'; run h$h h$h 4 14000MB; tell h$h; done
  for p in 4 10 15 30; do draw p$p 90 1080 "lt(mod(n,$p),$p/2)"; run p$p p$p 4 14000MB; tell p$p; done
  T=$SEIZURECHECK_FOOTAGE/tears_of_steel_720p.mov
  calm() { ffmpeg -v error -y -ss 60 -i $T -vf "scale=1920:1080,setsar=1,fps=24,drawbox=c=red:t=fill:enable='$2',format=yuv420p" -an -c:v libx264 -preset veryfast -crf 16 -frames:v 720 red$1.mkv; }
  calm calm '0'; calm early 'lt(n,24)*mod(n,2)'; calm late 'gte(n,696)*mod(n,2)'
  for r in 1 2; do for n in calm early late; do run $n-single-$r $n 4 3300MB; run $n-parallel-$r $n 4 14000MB; run $n-eager-$r $n 4 14000MB ZZ_EAGER=1; done; done
  for n in calm early late; do for v in single parallel eager; do echo "== $n $v"; tell $n-$v-1; done; done
elif [ $1 = times ]; then
  for r in 1 2; do for t in 4 24; do run single-$t-$r 45 $t 3300MB; run parallel-$t-$r 45 $t 14000MB; run nogroups-$t-$r 45 $t 14000MB ZZ_NOGROUPS=1; run nowindow-$t-$r 45 $t 14000MB ZZ_NOWINDOW=1; done; done
  run single-90 90 4 3300MB; run parallel-90 90 4 14000MB; run parallel-17-45 45 4 17000MB
  for n in single-4-1 parallel-4-1 nogroups-4-1 nowindow-4-1 parallel-24-1 single-90 parallel-90; do echo "== $n"; grep '^ZZ' $n.err; done
  sudo sysctl -q kernel.perf_event_paranoid=-1 kernel.kptr_restrict=0; X=$(ls /usr/lib/linux-tools/*/perf /usr/lib/linux-tools-*/perf 2>/dev/null | head -1); echo "perf $X"
  for w in "single 3300MB" "parallel 14000MB"; do set -- $w; $X stat -e instructions:u $P --threads 4 --memory $2 --no-html red45.mkv 2>&1 >/dev/null | grep -i instr; $X record -q -e cpu-clock -F 400 -o $1.perf $P --threads 4 --memory $2 --no-html red45.mkv >/dev/null 2>$1.perf.err; echo "== perf $1"; $X report -i $1.perf --no-children --stdio -g none --percent-limit 0.6 2>/dev/null | grep -v '^#' | grep . | cut -c1-170 | head -45; done
elif [ $1 = parts ]; then
  for r in 1 2; do for t in 4 24; do M=40GB; run single-$t-$r 45 $t 3300MB; run parallel-$t-$r 45 $t $M; run eager-$t-$r 45 $t $M ZZ_EAGER=1; run nogroups-$t-$r 45 $t $M ZZ_NOGROUPS=1; run none-$t-$r 45 $t $M ZZ_NOGROUPS=1 ZZ_EAGER=1; done; done
  for n in single-4-1 parallel-4-1 eager-4-1 nogroups-4-1 none-4-1 parallel-24-1 eager-24-1; do echo "== $n"; grep '^ZZ [ms]' $n.err; done
  echo "== course parallel-4-1"; grep '^ZZ [fg]' parallel-4-1.err | grep -v mark; echo "== course eager-4-1"; grep '^ZZ [fg]' eager-4-1.err
else
  for w in "single 3300MB" "parallel 14000MB"; do set -- $w; valgrind --tool=callgrind --callgrind-out-file=$1.cg $P --threads 4 --memory $2 --no-html red12.mkv >/dev/null 2>$1.cg.err & done; wait
  for n in single parallel; do echo "== $n"; tail -3 $n.cg.err; callgrind_annotate $n.cg 2>/dev/null | cut -c1-190 | head -60; callgrind_annotate --inclusive=yes $n.cg 2>/dev/null | cut -c1-190 | head -110; done
fi
mkdir -p keep; mv *.err *.json *.cg keep/ 2>/dev/null; exit 0
