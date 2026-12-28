#!/usr/bin/env bash
# The parts of the trial that change the code first. Runs in the container.
set -uo pipefail
git config --global --add safe.directory '*'
base=2d9880769
t() { cargo test --locked -p seizurecheck-core "$@"; }
plant() {
  local name=$1; shift
  git apply "trial/$name.patch" || exit 9
  echo "=== planted: $name"
  "$@" 2>&1 | grep -E "^error|^test |test result|DIFFERS|panicked" | cut -c1-300
  echo "=== exit of planted $name: ${PIPESTATUS[0]}"
  git apply -R "trial/$name.patch"
}
case $1 in
  plants-1176)
    plant no-marks t --release --test agreement -- wide_stripes_that_pulse step_down
    plant no-reading t --release --test agreement -- wide_stripes_that_pulse step_down
    plant classes t --release --test agreement -- stripes
    ;;
  plants-1177)
    plant first-loop t --lib each_of_two_rules
    plant second-loop t --lib each_of_two_rules
    git checkout -q $base -- crates/seizurecheck-core/src/pattern
    sed -i '/(16_400, bt709, /d' crates/seizurecheck-core/tests/agreement.rs
    echo "=== round 20, without the wide picture"
    t --release --test agreement -- soft_edges 2>&1 | cut -c1-700 | grep -E "^error|panicked|assertion|left|test result"
    ;;
  cost)
    git apply trial/cost.patch || exit 9
    cargo xtask fetch-ffmpeg && cargo xtask real-footage check >/tmp/footage.log 2>&1; tail -3 /tmp/footage.log | cut -c1-300
    program="${CARGO_TARGET_DIR:-target}/release/seizurecheck"; ls -l "$program" || exit 8
    find /footage -type f -size +1M | sort | while read -r clip; do
      from=$(date +%s%N)
      parted=$("$program" --json /dev/null "$clip" 2>&1 >/dev/null </dev/null | awk '/^PARTED/ {n++; t += $2} END {printf "%d partings, %.3f ms", n, t / 1e6}')
      echo "COST $parted, whole run $((($(date +%s%N) - from) / 1000000)) ms, $(basename "$clip")"
    done
    ;;
esac
