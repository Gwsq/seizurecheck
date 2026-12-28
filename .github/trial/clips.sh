# e4clips.sh NAME OUT.mkv: made-up 1080p videos with flashes in the first seconds and stripes later that are read again
set -euo pipefail
n=$1; o=$2; B=https://raw.githubusercontent.com/martinfrancois/seizurecheck-reference-media/8f5c995de318c056ac6cce935b03034dd3fdb193/clips
ffmpeg -v error -y -f lavfi -i "color=black:s=2000x1080:r=25:d=1,format=gray,geq=lum='if(mod(floor(X/20),2),235,16)'" -frames:v 1 s.png
case $n in
  groups) ffmpeg -v error -y -f lavfi -i "color=gray:s=2400x1080:r=25,format=gray,geq=lum='if(lt(mod(X,240),160)*lt(mod(X,40),20),200,60)'" -frames:v 1 bg.png; in=(-loop 1 -framerate 25 -i bg.png);;
  testsrc) in=(-f lavfi -i "testsrc2=s=2400x1080:r=25");;
  footage*) l="big-buck-bunny-fast-cuts-1080p30.mp4 bird-720p.webm fence-line-prairie.webm"; [ $n != footage2 ] || l="sintel-cave-dark.mkv tears-of-steel-bridge-daylight.mov arctic-ice-graphics-50fps.webm"; [ $n != footage3 ] || l="tears-of-steel-dark-interior.mov tears-of-steel-street-pan.mov sea-waves-pier.webm"; [ $n != footage4 ] || l="big-buck-bunny-meadow-1080p60.mp4 lucy-spacecraft-portrait.mp4 sintel-credits-slow-fade.mkv"; for c in $l; do curl -sSfL --retry 5 -O "$B/$c"
      ffmpeg -v error -y -i $c -an -vf "scale=2400:1080,fps=25,format=yuv420p,setsar=1" -c:v libx264 -qp 12 -g 25 "n-$c.mkv"; echo "file 'n-$c.mkv'"; done >l1; for i in 1 2 3 4 5 6 7 8; do cat l1; done >l2; in=(-f concat -i l2);;
esac
# 6 s flat with a flash of a large area, then two times 24 s: the background moving, stripes over the whole picture for the last 1.5 s of it, flat
ffmpeg -v error -y -f lavfi -i "color=gray:s=1920x1080:r=25:d=54,eq=brightness='0.004*mod(n,12)':eval=frame" "${in[@]}" -loop 1 -framerate 25 -i s.png -filter_complex "[0]drawbox=x=400:y=200:w=1100:h=700:t=fill:color=white:enable='(between(t,1,2.5)+between(t,8,9.5)+between(t,16,17.5)+between(t,32,33.5))*lt(mod(n,6),3)'[z];[z][1]overlay=x='-mod(n*3,360)':y=0:shortest=0:eof_action=pass:enable='gte(t,6)*between(mod(t-6,24),2,22.56)'[a];[a][2]overlay=x='-mod(n,40)':y=0:shortest=1:enable='gte(t,6)*between(mod(t-6,24),21,22.56)'" -t 54 -pix_fmt yuv420p -c:v libx264 -preset veryfast -qp 16 -g 50 "$o"
