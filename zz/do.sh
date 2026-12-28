#!/bin/bash
# do.sh WHAT, inside the CI container, in the checkout of the revision under test.
export CARGO_BUILD_JOBS=4 SEIZURECHECK_TEST_MEMORY_MB=1800; T="cargo test -p seizurecheck-core"; bad=0
res() { echo "RES $1 $2"; [ "$2" = 0 ] || bad=1; }
lint() { cargo fmt --all --check; res fmt $?; cargo xtask check-wording; res wording $?; cargo xtask check-adr; res adr $?; cargo clippy -p seizurecheck-core --all-targets -- -D warnings; res clippy $?; }
C=crates/seizurecheck-core/src/flash/counting.rs; I=crates/seizurecheck-core/src/flash/counting/iso.rs
mut() { cp "$1" /tmp/o; sed -i "$2" "$1"; if cmp -s "$1" /tmp/o; then echo "RES fault changed nothing"; exit 1; fi; $T --lib --no-run || { echo "RES fault does not compile"; exit 1; }; $T --lib -- flash::tier flash::counting::iso > /tmp/m.txt 2>&1; r=$?; grep -E '^test .*FAILED|^test result' /tmp/m.txt; echo "RES fault $W: tests exit $r"; [ $r != 0 ] || exit 1; }
W=$1; case $W in
 lint) lint;;
 diag) sed -i -E 's,^    fn zz_(flicker|late)\(,    #[allow(dead_code)] &,' crates/seizurecheck-core/src/analysis/lazy_red_share.rs; grep -c 'allow(dead_code). *fn zz' crates/seizurecheck-core/src/analysis/lazy_red_share.rs; $T --lib -- --nocapture zz_ 2>&1 | tee /tmp/d.txt; grep -q "test result: ok" /tmp/d.txt; res diag $?;;
 texts) cargo xtask check-wording; res wording $?;;
 lint-map) lint; $T --lib -- flash::map; res map $?;;
 lib) $T --lib -- flash::; res lib $?;;
 red-share) $T --lib -- analysis::lazy_red_share; res red-share $?;;
 apart) $T --lib -- bands pattern_async; res apart $?;;
 core-lib) $T --lib; res core-lib $?;;
 core-analysis) $T --lib -- analysis::; res core-analysis $?;;
 core-pattern) $T --lib -- pattern::; res core-pattern $?;;
 core-rest) $T --lib -- --skip analysis:: --skip pattern::; res core-rest $?;;
 flash) $T --test flash; res flash $?;;
 scans) $T --lib -- analysis:: pattern::detector pattern::scan > /tmp/s.txt 2>&1; r=$?; grep -E 'FAILED|panicked|^test result|random_patterns|every_line_at_once|error' /tmp/s.txt | head -40; res scans $r;;
 fault-scans) $T --lib -- whichever random_patterns lines_that_a_scan stripes_that_stay > /tmp/s.txt 2>&1; r=$?; grep -E '^test |^test result|^error' /tmp/s.txt | head -20; [ $r != 0 ]; res "fault found" $?;;
 fault-job) $T --lib -- a_job_reads_as > /tmp/s.txt 2>&1; r=$?; grep -E '^test |^test result|^error' /tmp/s.txt | head -20; [ $r != 0 ]; res "fault found" $?;;
 narrow) $T --lib -- whichever random_patterns lines_that_a_scan stripes_that_stay a_job_reads every_line_at_once now_and_then; res narrow $?;;
 real-steps) cargo xtask fetch-ffmpeg && cargo xtask real-footage --shared-pattern-scan; res real-steps $?;;
 scan-counts) $T --lib -- the_shared_pattern_scan; res scan-counts $?;;
 step-clips) cargo xtask fetch-ffmpeg && cargo build --release --locked -p seizurecheck-cli; res build $?; printf '#!/bin/sh\nexit 0\n' > /tmp/none; chmod +x /tmp/none; cargo xtask real-footage --program /tmp/none > /dev/null 2>&1
  for f in $SEIZURECHECK_FOOTAGE/*; do [ $(stat -c %s "$f") -lt 60000000 ] || continue; n=$(timeout 100 $CARGO_TARGET_DIR/release/seizurecheck --memory 14GB --threads 4 --count-shared-pattern-scans --no-html --json /tmp/j "$f" 2>&1 >/dev/null | grep '^shared pattern scan'); echo "STEP $(basename "$f") exit $(python3 -c 1 2>/dev/null; grep -c . /tmp/j) $n"; done;;
 settings,*) CLIP=${W#settings,}; cargo xtask fetch-ffmpeg && cargo build --release --locked -p seizurecheck-cli; res build $?; cc -shared -fPIC -O1 -o /tmp/set.so target/zz/set.c; res shim $?
  (apt-get update && apt-get install -y time) >/dev/null 2>&1; printf '#!/bin/sh\nexit 0\n' > /tmp/none; chmod +x /tmp/none; cargo xtask real-footage --program /tmp/none $CLIP > /dev/null 2>&1; nproc
  P=$CARGO_TARGET_DIR/release/seizurecheck; for n in 0 1 2 3 4 5 6 7; do case $((n % 2)) in 0) O="old new";; *) O="new old";; esac; for k in $O; do case $k in old) V="MAP=262144";; new) V="MAP=131072";; esac
   env LD_PRELOAD=/tmp/set.so $V /usr/bin/time -o /tmp/t -f '%U %S %e %M %R' $P --threads 4 --memory 17GB --no-html --json /tmp/r.json $SEIZURECHECK_FOOTAGE/$CLIP > /tmp/o 2>&1; e=$?; echo "RES $n $k exit $e user/sys/wall/kB/faults $(tail -1 /tmp/t) json $(sha256sum < /tmp/r.json | cut -c1-12)"; done; done;;
 pairs,*) CLIP=${W#pairs,}; (apt-get update && apt-get install -y time) >/dev/null 2>&1; cargo xtask fetch-ffmpeg
  for r in before after; do D=.; [ $r = after ] || D=target/zz/$r; (cd $D && find . -name '*.rs' -not -path './target/*' -exec touch {} + && cargo xtask fetch-ffmpeg && cargo build --release --locked -p seizurecheck-cli) && cp $CARGO_TARGET_DIR/release/seizurecheck /tmp/$r; res "build $r" $?; done
  printf '#!/bin/sh\nexit 0\n' > /tmp/none; chmod +x /tmp/none; cargo xtask real-footage --program /tmp/none $CLIP > /dev/null 2>&1; cmp /tmp/before /tmp/after && exit 1; nproc
  one() { /usr/bin/time -o /tmp/t -f '%U %S %e %M' /tmp/$1 --threads 4 --memory $2 --json /tmp/r.json --html /tmp/r.html $SEIZURECHECK_FOOTAGE/$CLIP > /tmp/o 2>&1; e=$?; echo "$1 $2 exit $e $(tail -1 /tmp/t) $(sha256sum < /tmp/r.json | cut -c1-12) $(sha256sum < /tmp/r.html | cut -c1-12)"; }
  for r in before after; do L=10GB; case $CLIP in *.mov) L=3GB;; esac; a=$(one $r $L); b=$(one $r 17GB); echo "RES pass $a / $b"; pa=$(echo $a | cut -d' ' -f8); pb=$(echo $b | cut -d' ' -f8); [ $((pb * 10)) -gt $((pa * 11)) ] || { echo "RES not clearly the full pass"; exit 1; }; done
  for n in $(seq 24); do if [ $((n % 2)) = 1 ]; then x=$(one before 17GB); y=$(one after 17GB); else y=$(one after 17GB); x=$(one before 17GB); fi; echo "PAIR $n $x / $y"; done;;
 cross-faults,*) cargo test -p seizurecheck-core --lib --no-run || exit 1; for n in $(echo ${W#cross-faults,} | tr , ' '); do f=$(ls target/zz/cf/$n-*.patch); git apply $f || { echo "RES $f does not apply"; exit 1; }; $T --lib -- pattern::scan_q > /tmp/s.txt 2>&1; r=$?; if grep -q '^error' /tmp/s.txt && ! grep -q '^test result' /tmp/s.txt; then grep -m3 -A5 '^error' /tmp/s.txt; echo "RES $f does not compile"; bad=1; elif [ $r = 0 ]; then echo "RES $f NOT FOUND"; bad=1; else echo "RES $f found by" $(grep -E '^test .*FAILED' /tmp/s.txt | sed 's/.*:://; s/ .*//'); fi; git apply -R $f; done;;
 mem-faults,*) cargo test -p seizurecheck-core --lib --no-run || exit 1; for n in $(echo ${W#mem-faults,} | tr , ' '); do f=$(ls target/zz/cf/$n-*.patch); git apply $f || { echo "RES $f does not apply"; exit 1; }; $T --lib -- a_worker_ all_sets_of a_caller_ the_analysis_drops_both all_buffers_that most_workers_without helpers_and_the_calling a_search_finds the_room_of the_chains_go random_patterns > /tmp/s.txt 2>&1; r=$?; if grep -q '^error' /tmp/s.txt && ! grep -q '^test result' /tmp/s.txt; then grep -m3 -A5 '^error' /tmp/s.txt; echo "RES $f does not compile"; bad=1; elif [ $r = 0 ]; then echo "RES $f NOT FOUND"; bad=1; else echo "RES $f found by" $(grep -E '^test .*FAILED' /tmp/s.txt | sed 's/.*:://; s/ .*//'); fi; git apply -R $f; done;;
 cli-unit) cargo xtask fetch-ffmpeg && cargo clippy -p seizurecheck-cli --all-targets -- -D warnings; res clippy-cli $?; cargo test -p seizurecheck-cli --lib > /tmp/s.txt 2>&1; r=$?; grep -E "FAILED|panicked|^test result|^error" /tmp/s.txt | head -20; res cli-unit $r;;
 allocator) cargo xtask fetch-ffmpeg && cargo test -p seizurecheck-cli --test allocator > /tmp/s.txt 2>&1; r=$?; grep -E "^test |^test result|^error|panicked|left|right|attempt" /tmp/s.txt | head -30; res allocator $r;;
 cli-steps) cargo xtask fetch-ffmpeg && cargo test -p seizurecheck-cli --test cli -- shared_pattern_scan twelve_threads; res cli-steps $?;;
 agreement) $T --test agreement; res agreement $?;;
 fault-both-started) mut $C 's/(started, started & without & !head.started_after_a_pause())/(started, started \& (without | true))/';;
 fault-start-without) mut $C 's/(started, started & without & !head.started_after_a_pause())/(started, started \& (without | true) \& !head.started_after_a_pause())/';;
 fault-date-late) mut $I 's/let offset = (date - first) as usize;/let offset = (date - first) as usize + 1;/';;
 fault-next-word) mut $I 's/mask\[word + 1\] |= next;/mask[word + 1] |= next << 1;/';;
 program*) export CARGO_PROFILE_RELEASE_DEBUG=line-tables-only; cargo xtask fetch-ffmpeg && cargo build --release --locked -p seizurecheck-cli && cp $CARGO_TARGET_DIR/release/seizurecheck target/zz/out/; res program $?
  case $W in *pair*) cp target/zz/out/seizurecheck target/zz/out/after; (cd target/zz/before && find . -name '*.rs' -not -path './target/*' -exec touch {} + && cargo xtask fetch-ffmpeg && cargo build --release --locked -p seizurecheck-cli) && cp $CARGO_TARGET_DIR/release/seizurecheck target/zz/out/before; res before $?;; esac
  case $W in *pairstripes) mkdir -p target/zz/out/keep; cp target/zz/out/before target/zz/out/after target/zz/out/keep/;; esac
  case $W in *pair*combo) for v in m:green n:new1084code; do (cd target/zz/before && git init -q . 2>/dev/null; git apply ../${v#*:}.patch && find . -name '*.rs' -not -path './target/*' -exec touch {} + && cargo build --release --locked -p seizurecheck-cli) && cp $CARGO_TARGET_DIR/release/seizurecheck target/zz/out/${v#*:}; res "${v#*:}" $?; (cd target/zz/before && git apply -R ../${v#*:}.patch); done; (cd target/zz/before && git apply ../new1084code.patch && git apply ../green.patch && find . -name '*.rs' -not -path './target/*' -exec touch {} + && cargo build --release --locked -p seizurecheck-cli) && cp $CARGO_TARGET_DIR/release/seizurecheck target/zz/out/both; res both $?;; esac
  case $W in *pairclear) (cd target/zz/before && F=crates/seizurecheck-core/src/analysis/lazy_red_share.rs && awk '/^impl Level2Runner/{e=1} /^impl.*Level1Certifier/{p=1} {print} /fn push_frame\(/{f=1} f&&/^    \) \{$/{ if(e) print "        eprintln!(\"ZZ exact {number}\");"; else if(p) print "        eprintln!(\"ZZ proof {number}\");"; f=0 }' $F > /tmp/l.rs && diff $F /tmp/l.rs; cp /tmp/l.rs $F && find . -name '*.rs' -not -path './target/*' -exec touch {} + && cargo build --release --locked -p seizurecheck-cli) && cp $CARGO_TARGET_DIR/release/seizurecheck target/zz/out/probe; res probe $?;; esac
  printf '#!/bin/sh\nexit 0\n' > /tmp/none; chmod +x /tmp/none; case $W in *reachclips|*pairsmall|*pairlarge) cargo xtask real-footage --program /tmp/none 2>&1 | tail -5;; *reach*|*pairtos|*pairclear|*pairmem|*pair24*|*paircount*) cargo xtask real-footage --program /tmp/none tears_of_steel_720p.mov 2>&1 | tail -5;; esac; ls -la $SEIZURECHECK_FOOTAGE;;
 film-*) IFS=- read -r _ CLIP FROM TO <<< "$W"; (apt-get update && apt-get install -y valgrind python3) >/dev/null 2>&1; valgrind --version
  export CARGO_PROFILE_RELEASE_DEBUG=line-tables-only; cargo xtask fetch-ffmpeg
  for r in before mid after; do D=.; [ $r = after ] || D=target/zz/$r; (cd $D && find . -name '*.rs' -not -path './target/*' -exec touch {} + && cargo xtask fetch-ffmpeg && cargo build --release --locked -p seizurecheck-cli) && cp $CARGO_TARGET_DIR/release/seizurecheck /tmp/$r; res "build $r" $?; done
  printf '#!/bin/sh\nexit 0\n' > /tmp/none; chmod +x /tmp/none; cargo xtask real-footage --program /tmp/none $CLIP > /dev/null 2>&1; ls -la $SEIZURECHECK_FOOTAGE
  for r in before mid after; do mkdir -p /tmp/w-$r; (cd /tmp/w-$r; valgrind --tool=cachegrind --cache-sim=no --cachegrind-out-file=/tmp/$r.cg /tmp/$r --threads 1 --memory 3300MB --from $FROM --to $TO --no-html --json r.json $SEIZURECHECK_FOOTAGE/$CLIP > /tmp/$r.log 2>&1) & done; wait
  for r in before mid after; do echo "RES $CLIP $FROM $r $(grep refs /tmp/$r.log)"; sha256sum /tmp/w-$r/r.json; cg_annotate --threshold=0.4 /tmp/$r.cg 2>&1 | grep -E 'seizurecheck_core|scan_q|pattern' | cut -c1-190 | head -45; done
  cmp /tmp/w-before/r.json /tmp/w-after/r.json; res "same report" $?;;
 xtask) cargo test -p xtask; res xtask $?; cargo clippy -p xtask -p seizurecheck-testgen --all-targets -- -D warnings; res clippy $?;;
 drift) cargo fmt --all --check; res fmt $?; $T --lib -- rows_with_stripes_of_drifting > /tmp/s.txt 2>&1; r=$?; grep -E '^test |^test result|^error|panicked|-->|left|right|pixels|the rows|no row' /tmp/s.txt | cut -c1-300 | head -40; res drift $r;;
 lines,*) CLIP=${W#lines,}; (apt-get update && apt-get install -y valgrind python3) >/dev/null 2>&1; export CARGO_PROFILE_RELEASE_DEBUG=line-tables-only; cargo xtask fetch-ffmpeg && cargo build --release --locked -p seizurecheck-cli; res build $?
  printf '#!/bin/sh\nexit 0\n' > /tmp/none; chmod +x /tmp/none; cargo xtask real-footage --program /tmp/none $CLIP > /dev/null 2>&1
  valgrind --fair-sched=yes --tool=cachegrind --cache-sim=no --cachegrind-out-file=/tmp/l.cg $CARGO_TARGET_DIR/release/seizurecheck --threads 4 --memory 14GB --no-html --json /tmp/r.json $SEIZURECHECK_FOOTAGE/$CLIP > /tmp/l.log 2>&1; grep refs /tmp/l.log
  python3 - <<'PY'
import collections,re
fl=fn='';F=collections.Counter();L=collections.Counter();T=0
for l in open('/tmp/l.cg'):
    if l.startswith('fl='): fl=l[3:].strip()
    elif l.startswith('fn='): fn=l[3:].strip()
    elif l[:1].isdigit():
        a,b=l.split()[:2]; b=int(b); T+=b; F[fn]+=b
        if 'pattern/scan' in fl or 'num' in fl or 'cmp' in fl: L[fn,fl.split('/')[-1],int(a)]+=b
print('CG total',T)
for k,v in F.most_common(60): print('CG fn',f'{v/T:.4%}',k[-150:])
for (f,s,a),v in L.most_common(1500): print('CG line',f'{v/T:.4%}',s+':'+str(a),f[-70:])
PY
  ;;
 refused,*) CLIP=${W#refused,}; (apt-get update && apt-get install -y valgrind) >/dev/null 2>&1; export CARGO_PROFILE_RELEASE_DEBUG=line-tables-only RUST_BACKTRACE=1; cargo xtask fetch-ffmpeg
  (cd target/zz/before && find . -name '*.rs' -not -path './target/*' -exec touch {} + && cargo xtask fetch-ffmpeg && cargo build --release --locked -p seizurecheck-cli) && cp $CARGO_TARGET_DIR/release/seizurecheck /tmp/before; res build $?
  printf '#!/bin/sh\nexit 0\n' > /tmp/none; chmod +x /tmp/none; cargo xtask real-footage --program /tmp/none $CLIP > /dev/null 2>&1
  CC=$(command -v cc || command -v clang || command -v gcc || ls /usr/bin/clang-* | head -1); echo "CC $CC"; $CC -shared -fPIC -O1 -o /tmp/watch.so target/zz/watch.c; res watch $?; [ -f /tmp/watch.so ] || exit 1; ldd --version | head -1; valgrind --version; M=$(cat target/zz/mode); if [ "$M" = musl ]; then (cd target/zz/before && export SOURCE_DATE_EPOCH=1798300000 && cargo xtask dist --target x86_64-unknown-linux-musl --out /tmp/dist); res dist $?; mkdir -p /tmp/mu; tar -xzf $(ls /tmp/dist/*musl*.tar.gz | head -1) -C /tmp/mu; cp $(find /tmp/mu -type f -name seizurecheck | head -1) /tmp/before; res musl $?; file /tmp/before 2>/dev/null | cut -c1-200; fi; echo "MODE $M"; ulimit -a | grep -E 'virtual|memory|processes'; cat /proc/sys/vm/max_map_count /proc/sys/vm/overcommit_memory /sys/fs/cgroup/memory.max; ldd /tmp/before | head -5
  one() { D=/tmp/a$1; mkdir -p $D; cd $D; A="/tmp/before --threads 4 --memory 14GB --no-html --json r.json $SEIZURECHECK_FOOTAGE/$CLIP"
    V="valgrind --fair-sched=yes --trace-children=yes --tool=none"; W="env LD_PRELOAD=/tmp/watch.so"
    case $M in noall) V="$V -v"; W="$W LEAVE_OUT=-1,-3,";; nothreshold) W="$W LEAVE_OUT=-3,";; notrim) W="$W LEAVE_OUT=-1,";; loud) V="$V -v -v";; musl) W="";; onecpu) V="taskset -c $(($1 % 2))";; esac
    case $M in plain) LD_PRELOAD=/tmp/watch.so $A > log 2>&1;; none) timeout -s KILL 40 valgrind --fair-sched=yes --trace-children=yes --tool=none env LD_PRELOAD=/tmp/watch.so $A > log 2>&1;; noall|nothreshold|notrim|loud|musl|onecpu|fixed) timeout -s KILL ${CUT:-16} $V $W $A > log 2>&1;; calls) timeout -s KILL 90 valgrind --fair-sched=yes --trace-children=yes --tool=none --trace-syscalls=yes --log-file=trace.%p env LD_PRELOAD=/tmp/watch.so $A > log 2>&1;; esac
    echo $? > code; cat code >> /tmp/codes; cp log /tmp/last.log; if grep -aq 'allocation of' log; then echo "RES caught $1 exit $(cat code)"; touch /tmp/caught; grep -aiE "REFUSED|brk segment|overflow|SETTING" log | sed "s/^/NOTE /"; sed -n "/<malloc version/,/<.malloc>/p" log | head -400 | sed "s/^/INFO /"; grep -av '^==' log | tail -n 90 | cut -c1-400 | sed "s/^/LOG $1 /"; [ -f refused-maps.txt ] && awk '{print $2}' refused-maps.txt | sort | uniq -c | sed "s/^/MAPS /"; [ -f refused-maps.txt ] && head -c 60000 refused-maps.txt | sed "s/^/MAP /"; for f in trace.*; do [ -f $f ] || continue; grep -a "Failure" $f | grep -av "(202)" | tail -n 60 | cut -c1-200 | sed "s/^/FAIL /"; tail -n 6000 $f | grep -avE "\\((202|24|1|0|17)\\)" | tail -n 500 | cut -c1-220 | sed "s/^/CALL /"; done; fi; cd /; rm -rf $D; }
  E=$((SECONDS + 3900)); n=0; while [ $SECONDS -lt $E ]; do one $((n+1)) & one $((n+2)) & wait; n=$((n+2)); [ -f /tmp/caught ] && break; done; echo "RES runs $n"; grep -a SETTING /tmp/last.log; ls -la /tmp/last.log; echo "RES exits $(sort /tmp/codes | uniq -c | tr "\n" ";")"; tail -n 3 /tmp/last.log | cut -c1-200;;
 again,*) CLIP=${W#again,}; (apt-get update && apt-get install -y valgrind) >/dev/null 2>&1; export CARGO_PROFILE_RELEASE_DEBUG=line-tables-only; cargo xtask fetch-ffmpeg
  (cd target/zz/before && find . -name '*.rs' -not -path './target/*' -exec touch {} + && cargo xtask fetch-ffmpeg && cargo build --release --locked -p seizurecheck-cli) && cp $CARGO_TARGET_DIR/release/seizurecheck /tmp/before; res build $?
  printf '#!/bin/sh\nexit 0\n' > /tmp/none; chmod +x /tmp/none; cargo xtask real-footage --program /tmp/none $CLIP > /dev/null 2>&1
  one() { mkdir -p /tmp/a$1; (cd /tmp/a$1; "${@:2}" /tmp/before --threads 4 --memory 14GB --no-html --json r.json $SEIZURECHECK_FOOTAGE/$CLIP > log 2>&1; echo $? > code); echo "RES run $1 exit $(cat /tmp/a$1/code) $(md5sum < /tmp/a$1/r.json 2>/dev/null | cut -c1-8) $(grep refs /tmp/a$1/log)"; [ -s /tmp/a$1/r.json ] || grep -v '^==' /tmp/a$1/log | tail -n 40 | cut -c1-400 | sed "s/^/LOG $1 /"; free -m | sed -n 2p; }
  if [ -f target/zz/tool ]; then TOOL=$(cat target/zz/tool); E=$((SECONDS + 4200)); n=100
    while [ $SECONDS -lt $E ]; do for j in 1 2; do n=$((n+1)); one $n valgrind --fair-sched=yes $TOOL & done; wait; done; exit 0; fi
  for i in $(seq 30); do one $i; done
  for i in 41 42; do one $i valgrind --fair-sched=yes --tool=cachegrind --cache-sim=no --cachegrind-out-file=/tmp/$i.cg & done; wait;;
 par,*) CLIP=${W#par,}; (apt-get update && apt-get install -y valgrind python3) >/dev/null 2>&1
  export CARGO_PROFILE_RELEASE_DEBUG=line-tables-only; cargo xtask fetch-ffmpeg
  for r in before after; do D=.; [ $r = after ] || D=target/zz/$r; (cd $D && find . -name '*.rs' -not -path './target/*' -exec touch {} + && cargo xtask fetch-ffmpeg && cargo build --release --locked -p seizurecheck-cli) && cp $CARGO_TARGET_DIR/release/seizurecheck /tmp/$r; res "build $r" $?; done
  printf '#!/bin/sh\nexit 0\n' > /tmp/none; chmod +x /tmp/none; cargo xtask real-footage --program /tmp/none $CLIP > /dev/null 2>&1
  for r in before after; do mkdir -p /tmp/w-$r; (cd /tmp/w-$r; valgrind --fair-sched=yes --tool=cachegrind --cache-sim=no --cachegrind-out-file=/tmp/$r.cg /tmp/$r --threads 4 --memory 14GB --no-html --json r.json $SEIZURECHECK_FOOTAGE/$CLIP > /tmp/$r.log 2>&1) & done; wait
  for r in before after; do echo "RES $CLIP $r $(grep refs /tmp/$r.log)"; grep -v '^==' /tmp/$r.log | tail -n 25 | cut -c1-300 | sed "s/^/LOG $r /"; cg_annotate --show-percs=yes --threshold=0.5 /tmp/$r.cg 2>&1 | grep -E '^ *[0-9,]+ \(' | cut -c1-170 | sed "s/^/FN $r /" | head -70; done
  cmp /tmp/w-before/r.json /tmp/w-after/r.json; res "same report" $?;;
 record) cp docs/reference-set/real-footage-results.toml /tmp/r0; cargo xtask fetch-ffmpeg && cargo xtask real-footage --record tears-of-steel-robots-bridge-1080p.mov; res record $?; diff /tmp/r0 docs/reference-set/real-footage-results.toml | sed "s/^/DIFF /";;
 step-memory) cargo xtask fetch-ffmpeg && cargo build --release --locked -p seizurecheck-cli; res build $?; printf '#!/bin/sh\nexit 0\n' > /tmp/none; chmod +x /tmp/none; L="big-buck-bunny-fade-to-black-1080p30.mp4 bird-720p.webm sintel-credits-slow-fade.mkv"; cargo xtask real-footage --program /tmp/none $L > /dev/null 2>&1
  for f in $L; do for m in 1500MB 2500MB 3500MB 4500MB 6GB 9GB 14GB; do echo "STEP $f $m $(timeout 100 $CARGO_TARGET_DIR/release/seizurecheck --memory $m --threads 4 --count-shared-pattern-scans --no-html --json /tmp/j $SEIZURECHECK_FOOTAGE/$f 2>&1 >/dev/null | grep '^shared pattern scan')"; done; echo "STEP $f default $($CARGO_TARGET_DIR/release/seizurecheck --threads 4 --count-shared-pattern-scans --no-html --json /tmp/j $SEIZURECHECK_FOOTAGE/$f 2>&1 >/dev/null | grep '^shared pattern scan')"; done; free -m;;
 count-*) (apt-get update && apt-get install -y valgrind) >/dev/null 2>&1; valgrind --version
  export CARGO_PROFILE_RELEASE_DEBUG=line-tables-only; P=${W#count-}
  for r in before after; do D=.; [ $r = before ] && D=target/zz/before; (cd $D && find . -name '*.rs' -not -path './target/*' -exec touch {} + && cargo build --release --locked -p seizurecheck-core --example analysis_speed) && cp $CARGO_TARGET_DIR/release/examples/analysis_speed /tmp/$r; res "build $r" $?; done
  for r in before after; do valgrind --tool=cachegrind --cache-sim=no --cachegrind-out-file=/tmp/$r.cg /tmp/$r 'all six' --content sRGB --picture $P --threads 1 --frames 30 > /tmp/$r.log 2>&1 & done; wait
  for r in before after; do echo "RES $P $r $(grep refs /tmp/$r.log)"; done; [ $(grep -l refs /tmp/before.log /tmp/after.log | wc -l) = 2 ]; res counted $?;;
 seeds) SEIZURECHECK_SEEDS=858000..860000 cargo test --release -p seizurecheck-core --test agreement -- --ignored many_moving_flashes; res seeds $?;;
 footage) cargo xtask fetch-ffmpeg && cargo xtask real-footage --require-all; res footage $?;;
 same-*) case $W in
   same-a) L="luma-test_case_1.mp4 luma-test_case_2.mp4 luma-test_case_3.mp4 luma-test_case_4.mp4 luma-test_case_5.mp4 luma-test_case_6.mp4 luma-test_case_7.mp4 luma-test_case_8.mp4 luma-test_case_9.mp4 luma-test_case_10.mp4";;
   same-b) L="Lightningstorm01.webm bird-720p.webm DOD_100849516-720x406-800k.mp4 iss-lab-interlaced-sd.mpg car-park-portrait-25fps.mpg arctic-ice-graphics-50fps.webm lucy-spacecraft-portrait.mp4";;
   same-c) L="big-buck-bunny-meadow-1080p60.mp4 big-buck-bunny-fast-cuts-1080p30.mp4";; esac
  cargo xtask fetch-ffmpeg; 
  for r in before after; do D=.; [ $r = before ] && D=target/zz/before; (cd $D && find . -name '*.rs' -not -path './target/*' -exec touch {} + && cargo xtask fetch-ffmpeg && cargo build --release --locked -p seizurecheck-cli) && cp $CARGO_TARGET_DIR/release/seizurecheck target/zz/out/$r; res "build $r" $?; done
  sha256sum target/zz/out/*
  cargo xtask real-footage --require-all --program /work/target/zz/out/after $L; res "pinned results" $?
  (apt-get update && apt-get install -y python3) >/dev/null 2>&1; python3 --version; res python $?; cd target/zz/out && python3 ../samemap.py before after 8 1 $(for i in $L; do echo $SEIZURECHECK_FOOTAGE/$i; done) | cut -c1-900 | tee /tmp/same.txt; grep -q ' 0 differ' /tmp/same.txt; res same $?;;
esac; exit $bad
