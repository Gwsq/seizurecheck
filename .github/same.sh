#!/bin/bash
# Reports, output and exit code of both programs on public clips with 1, 4 and 24 threads, then processor time in turn.
: > peak.txt
R=https://raw.githubusercontent.com/martinfrancois/seizurecheck-reference-media/HEAD/clips; H=$PWD
for c in $CLIPS; do curl -fsSL --retry 5 --retry-all-errors --retry-delay 5 -o $c $R/$c || exit 2
 for t in 1 4 24; do for p in base new; do mkdir -p r/$p; cp $c r/$p/ 2>/dev/null; (cd r/$p; /usr/bin/time -a -o $H/peak.txt -f "PEAK $c $t threads $p %M kB" $H/$p/$p --threads $t --memory 12GB --html r.html --json r.json $c >out.txt 2>&1; echo $? > exit.txt; rm $c); done
  if diff -rq r/base r/new; then echo "SAME $c $t threads exit $(cat r/new/exit.txt) json $(stat -c %s r/new/r.json) html $(stat -c %s r/new/r.html) output $(wc -l < r/new/out.txt) lines"; else echo "DIFFERENT $c $t"; diff r/base/out.txt r/new/out.txt | head -5; fi; done
 for i in $(seq 0 ${PAIRS:-16}); do o="base new"; [ $((i%2)) = 1 ] && o="new base"; l="TIME $c $i"
  for p in $o; do /usr/bin/time -o t.txt -f "%U %S" ./$p/$p --threads 4 --memory 12GB --html x.html --json x.json $c >/dev/null 2>&1; l="$l $p $(tail -1 t.txt)"; done; echo "$l"; done; rm $c; done
grep PEAK peak.txt
