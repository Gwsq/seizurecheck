#!/bin/bash
# the clip many times at several rates
export CARGO_BUILD_JOBS=4 SEIZURECHECK_TEST_MEMORY_MB=1800 SEIZURECHECK_SEEDS=1420..1421
cargo test -p seizurecheck-core --test agreement --no-run || exit 7
for rate in 12 24 25 26 30; do
  export ZZ_RATE=$rate; bad=0; ran=0
  for i in $(seq 60); do
    cargo test -q -p seizurecheck-core --test agreement -- --ignored --nocapture at_many_random_widths > one.log 2>&1
    grep -q "of 1 clips fail" one.log && ran=$((ran + 1))
    grep -q "^DIFFERS" one.log && { bad=$((bad + 1)); [ $bad = 1 ] && grep -A12 "^DIFFERS" one.log; }
  done
  echo "RUNS 1420 at $rate fps differ $bad of $ran compared"
  mkdir -p target/zz/$rate; SEIZURECHECK_CLIPS=/work/target/zz/$rate cargo test -q -p seizurecheck-core --test agreement -- --ignored dump_random_widths > /dev/null 2>&1; ls -la target/zz/$rate
done
