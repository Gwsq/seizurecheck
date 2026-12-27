#!/bin/bash
# The library tests, then planted faults that the masks' test has to find.
F=crates/seizurecheck-core/src/flash/detection/masks.rs; bad=0
t() { cargo test --locked -p seizurecheck-core --lib -- "$@"; }
t; r=$?; echo "RESULT all tests, exit $r"; [ $r = 0 ] || bad=1
cp $F /tmp/keep
fault() { cp /tmp/keep $F; sed -i "$2" $F; if cmp -s /tmp/keep $F; then echo "RESULT $1 changed nothing"; bad=1; return; fi
 t named_instructions_give_the_turn > /tmp/log 2>&1; r=$?; grep -E '^error|test result|FAILED$' /tmp/log | head; if [ $r != 0 ] && grep -q 'test result: FAILED' /tmp/log; then echo "RESULT $1 found"; else echo "RESULT $1 NOT found, exit $r"; bad=1; fi; }
fault change-one-unit-higher 's/splat(CHANGE_Q - 1)/splat(CHANGE_Q)/'
fault cutoff-for-falling-too 's/!(self.rising & self.now/!(self.now/'
fault cutoff-one-unit-lower 's/splat(BRIGHTEST_DARKER_Q)/splat(BRIGHTEST_DARKER_Q - 1)/'
fault no-turn-at-the-extreme 's/far | self.back.simd_eq(i16x8::ZERO)/far/'
fault upper-end-belongs-to-the-range 's/!other.simd_gt(eight.now)/eight.now.simd_gt(other)/'
fault fall-without-a-direction 's/eight.fall() & (other >> 15_u32)/eight.fall()/'
cp /tmp/keep $F; exit $bad
