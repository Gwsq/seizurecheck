#!/bin/bash
# fix.sh PART inside the container
export CARGO_BUILD_JOBS=4 SEIZURECHECK_TEST_MEMORY_MB=1800
C="cargo test --locked -p seizurecheck-core"
rc=0
for t in a_repeat_takes_over a_frame_over_a_limit_in_one_stage an_uncounted_pattern_is_the_same; do
  $C --lib -- $t; r=$?; echo "RES $t exit $r"
done
if [ "$1" = all ]; then
  cargo fmt --check; echo "RES fmt exit $?"
  cargo clippy --locked -p seizurecheck-core --all-targets -- -D warnings; echo "RES clippy exit $?"
  $C --lib; echo "RES lib exit $?"
  $C --test agreement; echo "RES agreement exit $?"
fi
