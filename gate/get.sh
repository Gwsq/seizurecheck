#!/usr/bin/env bash
# get.sh START SECONDS: the four programs as p/NAME, and a cut of Tears of Steel (1080p, 24 fps, CC BY, Blender Foundation) as cut.mov
set -euo pipefail
mkdir -p p
for a in dl/*/*.tar.gz; do n=$(basename "$(dirname "$a")"); mkdir -p "x/$n"; tar xzf "$a" -C "x/$n"; cp "$(find "x/$n" -name seizurecheck -type f -perm -u+x | head -1)" "p/$n"; done
sha256sum p/*
u=https://ftp.halifax.rwth-aachen.de/blender/demo/movies/ToS/tears_of_steel_1080p.mov
for try in 1 2 3 4; do ffmpeg -v error -y -ss "$1" -t "$2" -i $u -map 0:v:0 -c copy cut.mov && break; sleep 20; done
ffprobe -v error -count_packets -show_entries stream=width,height,r_frame_rate,nb_read_packets -of csv=p=0 cut.mov; sha256sum cut.mov; nproc; lscpu | grep 'Model name'; free -m | sed -n 2p
