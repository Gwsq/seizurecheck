#!/usr/bin/env bash
# replay-memory.sh SETTING: the made up clip and public footage, the film program of the joint code against this one with SETTING.
set -euo pipefail
setting=$1; export STILL=1 BG="color=gray:s=2400x1080:r=25,format=gray,geq=lum='if(lt(mod(X,240),160)*lt(mod(X,40),20),200,60)'"
eval "$(sed -n '/^ffmpeg/p;/^in=/p' .github/trial/clip.sh)"; ls -la c.mkv
git init -q footage; git -C footage fetch -q --depth 1 https://github.com/martinfrancois/seizurecheck-reference-media 8f5c995de318c056ac6cce935b03034dd3fdb193; git -C footage checkout -q FETCH_HEAD
bad=0
one() { # NAME PROGRAM CLIP
  local s=0; rm -f r.json r.html
  SEIZURECHECK_REPLAY_LOG=$PWD/$1.log MIMALLOC_SHOW_STATS=1 /usr/bin/time -f "RESULT $1 %e s, %M KiB, %R page faults, system %S s" "programs/$2" --threads 24 --memory 20GB --json r.json --html r.html "$3" >"$1.txt" 2>"$1.err" || s=$?
  grep -a '^TRIAL' "$1.err" | sed "s/^/RESULT $1 /" || true; grep -a '^RESULT' "$1.err"; grep -a -i 'purge' "$1.err" | tr -s ' ' | sed "s/^/RESULT $1 stats /" || true
  echo "RESULT $1 exit $s"; mv r.json "$1.json"; mv r.html "$1.html"; echo "$s" > "$1.exit"
}
i=0
for c in c.mkv $(find footage/clips -type f | grep -E 'tears-of-steel-(dark|street)|big-buck-bunny-fast' | sort); do
  i=$((i+1)); echo "RESULT clip $i $(basename "$c")"
  MIMALLOC_ARENA_PURGE_IMMEDIATE_SIZE=4G one "old$i" OLD "$c"; SEIZURECHECK_TRIAL_REPLAY=$setting one "new$i" NEW "$c"
  for e in json html exit; do if cmp "old$i.$e" "new$i.$e"; then echo "RESULT $i $e same"; else echo "RESULT $i $e DIFFERENT"; bad=1; fi; done
done
echo "RESULT log of clip 1: $(cut -c1 new1.log | sort | uniq -c | tr -s ' \n' ' ')"
s=0; SEIZURECHECK_TRIAL_REPLAY=nonsense programs/NEW --threads 24 --memory 20GB c.mkv >/dev/null 2>e.txt || s=$?; echo "RESULT a wrong value ends with $s"; [ $s = 9 ]
exit $bad
