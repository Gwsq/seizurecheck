#!/usr/bin/env bash
# clip.sh START NAME: the peak of the release programs on 12 s of Tears of Steel (CC BY, Blender Foundation), scaled to 1920x1080, 4 threads.
set -uo pipefail
mkdir -p p
for a in dl/*/*.tar.gz; do n=$(basename "$(dirname "$a")"); mkdir -p "x/$n"; tar xzf "$a" -C "x/$n"; cp "$(find "x/$n" -name seizurecheck -type f -perm -u+x | head -1)" "p/$n"; done
u=https://media.xiph.org/mango/tears_of_steel_1080p.webm
for try in 1 2 3 4; do ffmpeg -v error -y -ss "$1" -t 12 -i $u -map 0:v:0 -vf scale=1920:1080,setsar=1 -c:v libx264 -preset fast -crf 14 cut.mkv && break; sleep 20; done
ffprobe -v error -count_packets -show_entries stream=width,height,r_frame_rate,nb_read_packets -of csv=p=0 cut.mkv; free -m | sed -n 2p
for s in six ofcom; do for round in 1 2 3; do for n in $(ls p); do
  a=(); [ $s = ofcom ] && a=(--rule-set ofcom)
  env time -f '%M %e' -o t "p/$n" --threads 4 "${a[@]}" --json r.json cut.mkv >out 2>err; e=$?
  echo "CLIP $2 $s $n round $round exit $e $(tail -1 t | awk '{printf "%.0f MiB %s s", $1/1024, $2}') json $(jq -cS 'del(.. | .tool_version?, .analysis_version?)' r.json | sha256sum | cut -c1-8) $(head -c 200 err | tr '\n' ' ')"
done; done; done
