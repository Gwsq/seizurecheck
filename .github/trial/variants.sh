#!/usr/bin/env bash
# One check of c.mkv for each NAME:PROGRAM:BATCH:AHEAD:SETS, its time, its peak in the first pass and in the replay.
set -u
bad=0; first=
for v in "$@"; do
  IFS=: read -r name program batch ahead sets <<<"$v"; if [ -n "$sets" ]; then export SEIZURECHECK_TRIAL_SETS=$sets; else unset SEIZURECHECK_TRIAL_SETS; fi
  rm -f samples r.json r.html
  SEIZURECHECK_TRIAL_BATCH=$batch SEIZURECHECK_TRIAL_AHEAD=$ahead MIMALLOC_ARENA_PURGE_MULT=0 /usr/bin/time -f "%e s, %U user, %M KiB, %R faults" "programs/$program" --threads 24 --memory 12GB --json r.json --html r.html c.mkv > "$name.txt" 2> e.txt &
  t=$!
  while kill -0 $t 2>/dev/null; do
    p=$(pgrep -x "$program" | head -1); [ -z "$p" ] || awk '/VmRSS/{r=$2}/Threads/{t=$2}END{if(r)print int(r/1024),t}' "/proc/$p/status" >> samples 2>/dev/null; sleep 0.2
  done
  wait $t; echo $? > "$name.exit"; mv r.json "$name.json"; mv r.html "$name.html"
  echo "RESULT $name $(tail -1 e.txt); $(awk '{if($2>=50&&!s)s=NR; if(s){n++;x+=$1;if($1>m)m=$1}else if($1>f)f=$1}END{print "first pass",f,"MiB, replay",m,"MiB peak,",int(x/(n?n:1)),"mean,",n/5,"s"}' samples)"
  [ -n "$first" ] || first=$name
  for e in json html txt exit; do cmp "$first.$e" "$name.$e" || { echo "RESULT $name $e DIFFERENT"; bad=1; }; done
done
[ $bad = 0 ] && echo "RESULT all reports same"; exit $bad
