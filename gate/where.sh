#!/usr/bin/env bash
# where.sh COMMIT: what film_speed holds at its peak, by size of the block, beside the resident memory.
set -uo pipefail
root=$PWD; git clone -q --filter=blob:none https://github.com/martinfrancois/seizurecheck.git code; cd code
for c in "$@"; do
  git checkout -q --force --detach "$c"; python3 $root/gate/patch.py $root/gate/heap.rs || exit 1
  CARGO_TARGET_DIR=$root/target cargo build -q --release --locked -p seizurecheck-core --example film_speed 2>$root/err || { tail -30 $root/err; exit 1; }
  f=$root/target/release/examples/film_speed
  for s in "all six" Ofcom; do for t in 0 131072; do
    echo "HEAP ===== $c $s, $([ $t = 0 ] && echo 'as it is' || echo 'fixed mmap threshold')"
    env $([ $t = 0 ] || echo GLIBC_TUNABLES=glibc.malloc.mmap_threshold=$t) $f "$s" --threads 4 --frames 240 --repeat 1 | sed -E 's/input .*//;s/^1080/HEAP 1080/'
  done; done
done
