#!/bin/bash
# try.sh GLOB: the tests without a fault, then with each planted fault of GLOB.
T="prepared_batches_record a_check_gives_the_same_with_prepared"
cargo test --locked -p seizurecheck-core --lib -- $T || { echo "FAULT none: the tests fail"; exit 5; }
for f in .github/faults/$1*.patch; do n=$(basename $f .patch); git apply $f || exit 3
 cargo test --no-run --locked -p seizurecheck-core --lib || exit 4
 if timeout 300 cargo test --locked -p seizurecheck-core --lib -- $T > out.txt 2>&1; then echo "FAULT NOT FOUND $n"; else echo "FAULT FOUND $n"; fi
 grep "^test .*FAILED" out.txt || true; git apply -R $f; done
