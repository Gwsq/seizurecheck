#!/usr/bin/env bash
# The parts of the trial. Runs in the container, on the checkout of one of the two changes.
set -uo pipefail
git config --global --add safe.directory '*'
core=crates/seizurecheck-core/src
base=2d9880769
agreement() { cargo test --locked -p seizurecheck-core "$@"; }
plant() { # name, file, python expression on s, tests...
  local name=$1 file=$2 change=$3; shift 3
  python3 - "$file" "$change" <<'P' || exit 9
import sys
p, change = sys.argv[1:]
s = open(p).read()
t = eval(change)
assert t != s
open(p, 'w').write(t)
P
  echo "=== planted: $name"; git diff --stat
  "$@" 2>&1 | grep -E "^error|^test |test result|DIFFERS|panicked" | cut -c1-300
  echo "=== exit of planted $name: ${PIPESTATUS[0]}"
  git checkout -q -- "$file"
}
case $1 in
  text)
    bad=0
    cargo fmt --all --check || bad=1
    openspec validate --all --strict --no-interactive | tail -5; [ "${PIPESTATUS[0]}" = 0 ] || bad=1
    cargo xtask check-adr || bad=1
    cargo xtask check-wording || bad=1
    exit $bad
    ;;
  clippy) cargo fmt --all --check && RUSTFLAGS="-D warnings" cargo clippy --locked -p seizurecheck-core --all-targets ;;
  lib) cargo test --locked -p seizurecheck-core --lib ;;
  pattern) cargo test --locked -p seizurecheck-core --test pattern ;;
  agreement) agreement --test agreement ;;
  red-random)
    git checkout $base -- $core
    agreement --release --test agreement -- --nocapture wide_stripes_that_pulse 2>&1 | grep -E "DIFFERS|clips fail|clips differ|test result|^error"
    SEIZURECHECK_SEEDS=1000..1600 agreement --release --test agreement -- --ignored --nocapture many_wide_stripes 2>&1 | grep -E "clips fail|clips differ|test result|^error"
    ;;
  many) set -e
    export SEIZURECHECK_SEEDS=761000..762500
    agreement --release --test agreement -- --ignored --nocapture $2
    ;;
  plants-1176)
    plant "no marks" $core/pattern/motion.rs "s.replace('''        for tile in 0..self.tiles.count() {
            self.mark_pulse(tile, number);
        }
        if read_marks {''', '        if read_marks {')" agreement --release --test agreement -- wide_stripes_that_pulse step_down
    plant "no reading" $core/pattern/motion.rs "'if read_marks && number == u32::MAX {'.join(s.rsplit('if read_marks {', 1))" agreement --release --test agreement -- wide_stripes_that_pulse step_down
    plant "classes never changed" $core/pattern/detector.rs "s.replace('if pending.classes_changed {', 'if pending.classes_changed && self.history_only {')" agreement --release --test agreement -- stripes
    ;;
  plants-1177)
    mark="(PAIR && !lane.synced) || "
    plant "first loop" $core/pattern/scan_fast.rs "s.replace('$mark', '', 1)" cargo test --locked -p seizurecheck-core --lib each_of_two_rules
    plant "second loop" $core/pattern/scan_fast.rs "''.join(s.rsplit('$mark', 1))" cargo test --locked -p seizurecheck-core --lib each_of_two_rules
    git checkout $base -- $core/pattern/scan_fast.rs
    sed -i '/(16_400, bt709, /d' crates/seizurecheck-core/tests/agreement.rs
    git reset -q
    agreement --release --test agreement -- soft_edges 2>&1 | cut -c1-700 | grep -E "^error|panicked|assertion|left|test result"
    ;;
  footage) set -e
    cargo xtask fetch-ffmpeg
    cargo xtask real-footage
    cargo xtask real-footage --offline --shared-pattern-scan
    ;;
  cost)
    python3 - <<'P' || exit 9
p = 'crates/seizurecheck-core/src/pattern/detector.rs'
s = open(p).read()
a = s.index('            motion.mark_recomputed_pulses(')
b = s.index('            );\n', a) + len('            );\n')
s = s[:a] + '            let begun = std::time::Instant::now();\n' + s[a:b] + '            eprintln!("PARTED {}", begun.elapsed().as_nanos());\n' + s[b:]
open(p, 'w').write(s)
P
    cargo xtask fetch-ffmpeg && cargo xtask real-footage check >/dev/null 2>&1
    program=$(find / -type f -name seizurecheck -path '*release*' 2>/dev/null | head -1)
    echo "program $program"
    find /footage -type f -size +1M | sort | while read -r clip; do
      from=$(date +%s%N)
      parted=$("$program" --json /dev/null "$clip" 2>&1 >/dev/null </dev/null | awk '/^PARTED/ {n++; t += $2} END {printf "%d partings, %.3f ms", n, t / 1e6}')
      echo "COST $parted, whole run $((($(date +%s%N) - from) / 1000000)) ms, $(basename "$clip")"
    done
    ;;
  speed) cargo xtask benchmark --suite command --base $base ;;
esac
