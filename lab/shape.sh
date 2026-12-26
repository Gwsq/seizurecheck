#!/usr/bin/env bash
# shape.sh <encoding> <shape> <index> <fps>: both complete programs on one clip, one line of JSON
cd "$(dirname "$0")"; n=$1-$2-$3; raw=(ffmpeg -v error -y -f rawvideo -pix_fmt rgb24 -s 1920x1080 -r $4 -i -)
if [ $1 = none ]; then e=(-c:v libx264rgb -qp 0 -preset ultrafast -color_primaries bt709 -color_trc iec61966-2-1 -colorspace rgb); else e=(-vf scale=out_color_matrix=bt709:out_range=tv,format=yuv420p -c:v libx264 -crf ${1#x264-} -color_range tv -colorspace bt709 -color_primaries bt709 -color_trc bt709); fi
python3 shapes.py $2 $3 | "${raw[@]}" "${e[@]}" $n.mkv
for v in base new; do ./program-$v --no-html --json $n.$v.json $n.mkv >/dev/null 2>$n.$v.err; echo $? > $n.$v.code; done
python3 - $n "$(python3 shapes.py $2 $3 text)" $4 <<'P'
import json,sys
n=sys.argv[1]; o={'clip':n,'fps':int(sys.argv[3]),'text':sys.argv[2]}
for v in('base','new'):
    o[v+'_exit']=int(open(f'{n}.{v}.code').read())
    try: o[v]={r['id']:[r['verdict'],sorted({x['kind'] for x in r['failures']}),max([x['area']['share'] for x in r['failures'] if x['kind']=='changing_pattern'] or [0])] for r in json.load(open(f'{n}.{v}.json'))['rule_sets']}
    except Exception as e: o[v]=repr(e)+open(f'{n}.{v}.err').read()[-200:]
print('RESULT '+json.dumps(o))
P
rm -f $n.*
