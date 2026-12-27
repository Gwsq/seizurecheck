#!/bin/bash
# fu1.sh WHAT: one part of the checks
F=crates/seizurecheck-core/src/flash/detection/sixteen.rs; bad=0
t() { cargo test --locked -p seizurecheck-core --lib -- "$@"; }
case $1 in
 lint) cargo fmt --all; git diff --stat; git diff; cargo clippy --locked -p seizurecheck-core --all-targets -- -D warnings; exit $?;;
 tests) t flash::; r=$?; echo "RESULT flash $r"; exit $r;;
 faults) cp $F /tmp/keep
  fault() { cp /tmp/keep $F; sed -i "$2" $F; if cmp -s /tmp/keep $F; then echo "RESULT $1 changed nothing"; bad=1; return; fi
   t flash::detection > /tmp/log 2>&1; r=$?; grep -E '^error|test result|FAILED$' /tmp/log | head; if [ $r != 0 ] && grep -q 'test result: FAILED' /tmp/log; then echo "RESULT $1 found"; else echo "RESULT $1 NOT found, exit $r"; bad=1; fi; }
  fault no-cutoff-at-a-turn 's/turned &= !rising | cutoff.simd_gt(now);/turned \&= !rising | !rising | rising;/'
  fault only-the-frame-before 's/let mut short = hit & (start - turn(now))/let mut short = hit \& (turned_before - turn(now))/'
  fault gradual-from-the-old-low 's/gradual |= hit & !(new_other & light)/gradual |= hit \& !(old_other \& light)/'
  exit $bad;;
esac
