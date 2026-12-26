#!/bin/bash
# shard.sh PART SEEDS inside the container
export CARGO_BUILD_JOBS=4 SEIZURECHECK_TEST_MEMORY_MB=1800
T="cargo test -p seizurecheck-core --test agreement"
case $1 in
 small) $T -- --nocapture at_random_widths; r=$?;;
 many) export SEIZURECHECK_SEEDS=$2; $T -- --ignored --nocapture at_many_random_widths; r=$?;;
 dump) $T -- --ignored dump_random_widths; r=$?;;
 build) cargo xtask fetch-ffmpeg && cargo build --release --locked -p seizurecheck-cli && mkdir -p target/zz && cp $CARGO_TARGET_DIR/release/seizurecheck target/zz/; r=$?;;
esac
echo "RES $1 $2 exit $r"; exit $r
