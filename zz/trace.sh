#!/bin/bash
export CARGO_BUILD_JOBS=4 SEIZURECHECK_TEST_MEMORY_MB=1800 SEIZURECHECK_SEEDS=1420..1421 RUSTFLAGS=""
mkdir -p target/zz
cargo test -p seizurecheck-core --test agreement --no-run 2>&1 | grep -E "^error|^  -->|Finished" ; [ ${PIPESTATUS[0]} = 0 ] || exit 7
one() { cargo test -q -p seizurecheck-core --test agreement -- --ignored --nocapture at_many_random_widths > "$1" 2>&1; }
for order in wait never free; do
  n=10; [ $order = free ] && n=80; bad=0; ran=0
  for i in $(seq $n); do
    ZZ_ORDER=$order one one.log
    grep -q "of 1 clips fail" one.log && ran=$((ran + 1))
    grep -q "^DIFFERS" one.log && { bad=$((bad + 1)); [ $bad = 1 ] && grep -A8 "^DIFFERS" one.log | cut -c1-700; }
  done
  echo "RUNS $order differ $bad of $ran"
done
for order in wait never; do ZZ_LOG=1 ZZ_ORDER=$order one target/zz/$order.log; done
bad=0; good=0
for i in $(seq 120); do
  ZZ_LOG=1 one one.log
  if grep -q "^DIFFERS" one.log; then bad=$((bad + 1)); [ $bad -le 3 ] && cp one.log target/zz/bad$bad.log; else good=$((good + 1)); [ $good = 1 ] && cp one.log target/zz/good.log; fi
  [ $bad -ge 3 ] && break
done
echo "RUNS logged differ $bad same $good"
grep -h "ZZ WRONG" target/zz/*.log | sort | uniq -c | head -20
true
