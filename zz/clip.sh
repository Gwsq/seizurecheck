set -e
M=https://raw.githubusercontent.com/martinfrancois/pse-reference-media/8f5c995de318c056ac6cce935b03034dd3fdb193/clips
red() { ffmpeg -v error -y -f lavfi -i "color=black:s=1920x1080:r=$1:d=3,drawbox=c=red:t=fill:enable='mod(n,2)',format=yuv420p" -c:v libx264 -preset ultrafast -qp 4 -frames:v 45 clip.mkv; }
case $1 in
 plain) curl -sSfL --retry 8 --retry-all-errors -o clip.mkv $M/tears-of-steel-bridge-daylight.mov;;
 flash) curl -sSfL --retry 8 --retry-all-errors -o t.mov $M/tears-of-steel-bridge-daylight.mov
  ffmpeg -v error -y -i t.mov -map 0:v:0 -vf "drawbox=c=white:t=fill:enable='between(n,48,51)'" -c:v libx264 -preset ultrafast -qp 4 -pix_fmt yuv420p clip.mkv;;
 cuts24) curl -sSfL --retry 8 --retry-all-errors -o t.mp4 $M/big-buck-bunny-fast-cuts-1080p30.mp4
  ffmpeg -v error -y -r 24 -i t.mp4 -map 0:v:0 -frames:v 120 -c:v libx264 -preset ultrafast -qp 4 -pix_fmt yuv420p clip.mkv;;
 bbb30|bbb30flash) curl -sSfL --retry 8 --retry-all-errors -o t.mp4 $M/big-buck-bunny-fast-cuts-1080p30.mp4
  # Both clips are encoded alike. The second has four white frames after 2 s.
  f=null; [ $1 = bbb30flash ] && f="drawbox=c=white:t=fill:enable='between(n,60,63)'"
  ffmpeg -v error -y -i t.mp4 -map 0:v:0 -vf "$f" -c:v libx264 -preset ultrafast -qp 4 -pix_fmt yuv420p clip.mkv;;
 red24) red 24;; red30) red 30;;
esac
ffprobe -v error -count_packets -select_streams v:0 -show_entries stream=width,height,pix_fmt,r_frame_rate,nb_read_packets -of csv=p=0 clip.mkv
