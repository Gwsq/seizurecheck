#!/bin/bash
# Reports of both programs on public clips with 1, 4 and 24 threads, then processor time in turn.
sudo apt-get install -yq linux-tools-common >/dev/null 2>&1 || true
R=https://raw.githubusercontent.com/martinfrancois/seizurecheck-reference-media/HEAD/clips
for c in $CLIPS; do curl -fsSL -o $c $R/$c || exit 2
 for t in 1 4 24; do for p in base new; do ./$p/$p --threads $t --memory 12GB --html $p.html --json $p.json $c >$p.txt 2>&1; echo $? > $p.exit; done
  if cmp base.html new.html && cmp base.json new.json && cmp base.txt new.txt && cmp base.exit new.exit; then echo "SAME $c $t threads exit $(cat new.exit) $(stat -c %s new.json)"; else echo "DIFFERENT $c $t"; fi; done
 for i in $(seq 0 ${PAIRS:-10}); do o="base new"; [ $((i%2)) = 1 ] && o="new base"; l="TIME $c $i"
  for p in $o; do s=$( { /usr/bin/time -f "%U %S" ./$p/$p --threads 4 --memory 12GB --html x.html --json x.json $c >/dev/null 2>/dev/null; } 2>&1 | tail -1); l="$l $p $s"; done; echo "$l"; done; rm $c; done
