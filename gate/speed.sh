#!/usr/bin/env bash
# speed.sh: processor time of the two programs on a real 10 s clip at 1080p, in turns
set -uo pipefail
gate/clip.sh busy
for i in $(seq 1 14); do
  order='OLD NEW NEW OLD'; [ $((i % 2)) = 0 ] && order='NEW OLD OLD NEW'
  for n in $order; do
    /usr/bin/time -o t -f '%U %S %e %M' programs/$n --threads 4 --memory 14GB --json r.json --no-html cut.mp4 >/dev/null 2>&1
    echo "SPEED $i $n $(tail -1 t) $(sha256sum <r.json | cut -c1-8)"
  done
done
