#!/bin/bash
# each clip many times: RUNS seed differing-runs of runs
export CARGO_BUILD_JOBS=4 SEIZURECHECK_TEST_MEMORY_MB=1800
cargo test -p seizurecheck-core --test agreement --no-run || exit 7
for seed in 2673 1420; do
  n=60; [ $seed = 2673 ] && n=3; bad=0; ran=0
  for i in $(seq $n); do
    SEIZURECHECK_SEEDS=$seed..$((seed + 1)) cargo test -q -p seizurecheck-core --test agreement -- --ignored --nocapture at_many_random_widths > one.log 2>&1
    grep -q "of 1 clips fail" one.log && ran=$((ran + 1))
    grep -q "^DIFFERS" one.log && { bad=$((bad + 1)); [ $bad -le 2 ] && grep -A9 "^DIFFERS" one.log; grep "threads, \|in parts\|in groups" one.log | cut -c1-40 | sort | uniq -c; }
  done
  echo "RUNS $seed differ $bad of $ran compared, $n started"
done
