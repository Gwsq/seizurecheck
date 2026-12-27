#!/bin/bash
# try.sh GLOB [LEAN]: the tests without a fault, then with each planted fault of GLOB.
T="${ONLY:-readings_of_the_same_pixels} flash::extended a_warning_has_the_same_bounds two_warnings_with_other_bounds bounds_of_earlier_frames snapshots_of_earlier_frames"
cargo test --locked -p seizurecheck-core --lib -- $T || { echo "FAULT none: the tests fail"; exit 5; }
for f in .github/faults/$1*.patch; do n=$(basename $f .patch); git apply $f || exit 3
 cargo test --no-run --locked -p seizurecheck-core --lib || exit 4
 if cargo test --locked -p seizurecheck-core --lib -- $T > out.txt 2>&1; then echo "FAULT NOT FOUND $n"; else echo "FAULT FOUND $n"; fi
 grep "^test .*FAILED" out.txt || true; git apply -R $f; done
