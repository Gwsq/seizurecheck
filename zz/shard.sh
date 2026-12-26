#!/bin/bash
# shard.sh PART SEEDS inside the container
export CARGO_BUILD_JOBS=4 SEIZURECHECK_TEST_MEMORY_MB=1800
T="cargo test -p seizurecheck-core --test agreement"
case $1 in
 small) $T -- --nocapture at_random_widths; r=$?;;
 many) export SEIZURECHECK_SEEDS=$2; $T -- --ignored --nocapture at_many_random_widths; r=$?;;
 rests) export SEIZURECHECK_SEEDS=$2; $T -- --ignored --nocapture many_rests; r=$?;;
 unit) cargo test -p seizurecheck-core --lib runs_come_back_from_bit_slices; r=$?;;
 paces) export SEIZURECHECK_SEEDS=$2; $T -- --ignored --nocapture many_changing_rates; r=$?;;
 dump) $T -- --ignored dump_random_widths; r=$?;;
 checks) r=0; git diff --name-only 261b267e1 -- '*.rs' | grep -v /tests/ | xargs rustfmt --edition 2024 --check; echo "RES fmt $?"
  cargo clippy --locked -p seizurecheck-core --lib --bins -- -D warnings; echo "RES clippy $?"
  cargo test --locked -p seizurecheck-core --lib; r=$?; echo "RES lib $r"; cargo test --locked -p seizurecheck-core --lib -- --list | grep -c ': test$';;
 build) cargo xtask fetch-ffmpeg && cargo build --release --locked -p seizurecheck-cli && mkdir -p target/zz && cp $CARGO_TARGET_DIR/release/seizurecheck target/zz/; r=$?;;
esac
echo "RES $1 $2 exit $r"; exit $r
