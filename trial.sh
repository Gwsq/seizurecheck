#!/usr/bin/env bash
# The parts of the trial. Runs on the runner, and the tests in the container.
set -uo pipefail
base=2d9880769
c() { ci/run bash -c "git config --global --add safe.directory '*' 2>/dev/null; $1"; }
lines() { grep -E "^error|^test |test result|DIFFERS|panicked|assertion|clips fail|clips differ" | cut -c1-500; }
plant() {
  git apply "trial/$1.patch" || exit 9
  echo "=== planted: $1"
  c "$2" 2>&1 | lines
  git apply -R "trial/$1.patch"
}
t="cargo test --locked -p seizurecheck-core --release --test agreement --no-fail-fast --"
case $1 in
  clippy) c "cargo fmt --all --check && RUSTFLAGS='-D warnings' cargo clippy --locked -p seizurecheck-core --all-targets" ;;
  text) c "openspec validate --all --strict --no-interactive | tail -3; test \${PIPESTATUS[0]} = 0 && cargo xtask check-adr && cargo xtask check-wording" ;;
  wide) c "$t soft_edges" ;;
  new) c "$t --nocapture step_down light_rows wide_stripes_that_pulse" ;;
  test) c "cargo test --locked -p seizurecheck-core ${*:2}" ;;
  many) c "SEIZURECHECK_SEEDS=$3 $t --ignored --nocapture $2" ;;
  clips) c "cargo xtask fetch-ffmpeg && cargo xtask real-footage $2"; status=$?
    if [ "$2" = check ]; then c "cargo xtask real-footage --shared-pattern-scan" || status=1; fi
    exit $status ;;
  footage) c "cargo xtask fetch-ffmpeg && cargo xtask real-footage && cargo xtask real-footage --offline --shared-pattern-scan" ;;
  red-1176)
    git checkout -q $base -- crates/seizurecheck-core/src
    c "$t --nocapture step_down light_rows wide_stripes_that_pulse" 2>&1 | lines ;;
  plants-1176)
    for name in no-marks peer-marks-stay no-reading; do plant $name "$t step_down light_rows wide_stripes_that_pulse"; done
    plant classes "$t stripes" ;;
  plants-1177)
    for name in first-loop second-loop; do plant $name "cargo test --locked -p seizurecheck-core --lib each_of_two_rules"; done
    git checkout -q $base -- crates/seizurecheck-core/src/pattern
    sed -i '/(16_400, bt709, /d' crates/seizurecheck-core/tests/agreement.rs
    echo "=== round 20, without the wide picture"
    c "$t soft_edges" 2>&1 | lines ;;
  cost)
    git apply trial/cost.patch || exit 9
    c "cargo xtask fetch-ffmpeg && cargo xtask real-footage check | tail -3; bash trial/cost.sh" ;;
esac
