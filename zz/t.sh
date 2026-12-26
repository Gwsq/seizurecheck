#!/bin/bash
export CARGO_BUILD_JOBS=4 SEIZURECHECK_TEST_MEMORY_MB=1800; T="cargo test --locked -p seizurecheck-core"
F=a_few_rule_sets_together_give_the_result_of_single_frames
case $1 in
 lint) cargo fmt --all --check; a=$?; cargo clippy --locked -p seizurecheck-core -p seizurecheck-cli --all-targets -- -D warnings; b=$?; cargo xtask check-wording; c=$?; cargo xtask check-adr; d=$?; echo "RES fmt $a clippy $b wording $c adr $d"; [ $a$b$c$d = 0000 ];;
 few) $T --lib -- --nocapture $F; r=$?; echo "RES few $r"; exit $r;;
 few-without) sed -i 's/^            self\.materialize_all_twins();$/            self.leave_bit_slices();/' crates/seizurecheck-core/src/analysis/batch.rs; git diff --quiet && { echo "RES nothing changed"; exit 1; }
  git diff; $T --lib -- --nocapture $F 2>&1 | cut -c1-900 | tail -50; r=${PIPESTATUS[0]}; echo "RES few-without $r"; [ $r != 0 ];;
 lib-*) case $1 in lib-batch) A="analysis::batch::";; lib-all6) A="analysis::batch_all6::";; lib-analysis) A="analysis:: --skip analysis::batch:: --skip analysis::batch_all6::";; lib-flash) A="flash::";; lib-rest) A="--skip analysis:: --skip flash::";; esac
  $T --lib --no-fail-fast -- $A; r=$?; echo "RES $1 $r"; exit $r;;
 agreement) $T --test agreement; r=$?; echo "RES agreement $r"; exit $r;;
 flash) $T --test flash; r=$?; echo "RES flash $r"; exit $r;;
esac
