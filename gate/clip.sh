#!/usr/bin/env bash
# clip.sh CLIP: cut.mp4, 10 s at 1080p with even times and tagged as BT.709 as the film is, so that the batched first pass runs
set -uo pipefail
u=https://media.xiph.org/mango/tears_of_steel_1080p.webm; s=fps=25,setsar=1
case $1 in busy) at=650 ;; flash) at=44 ;; church) at=488 ;; stripes) at=650; s="$s,drawgrid=w=20:h=4000:t=10:c=white:enable='lt(mod(t\,2)\,0.8)'" ;; esac
for try in 1 2 3 4; do ffmpeg -v error -y -ss $at -t 10 -i $u -map 0:v:0 -vf "scale=1920:1080,$s,setparams=range=tv:color_primaries=bt709:color_trc=bt709:colorspace=bt709,format=yuv420p" \
  -c:v libx264 -preset fast -crf 14 -color_range tv -colorspace bt709 -color_primaries bt709 -color_trc bt709 cut.mp4 && break; sleep 20; done
ffprobe -v error -count_packets -show_entries stream=width,height,r_frame_rate,color_range,color_space,color_transfer,color_primaries,nb_read_packets -of csv=p=0 cut.mp4 | sed 's/^/CLIP /'
