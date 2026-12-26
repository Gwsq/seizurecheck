export CARGO_BUILD_JOBS=4 SEIZURECHECK_TEST_MEMORY_MB=1800
cargo fmt --check; echo "RES fmt exit $?"
cargo clippy --locked -p seizurecheck-core --all-targets -- -D warnings; echo "RES clippy exit $?"
for t in a_repeat_takes_over a_frame_over_a_limit_in_one_stage an_uncounted_pattern_is_the_same; do
  cargo test --locked -p seizurecheck-core --lib -- $t; echo "RES $t exit $?"
done
