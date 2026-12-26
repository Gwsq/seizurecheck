#!/usr/bin/env bash
# peaks.sh COMMIT...: film_speed as the speed check runs it, built at each commit: all six 5 times, Ofcom 3 times, and all six
# twice with a fixed mmap threshold, with which glibc gives each large block back when it is freed.
set -uo pipefail
root=$PWD; git clone -q --filter=blob:none https://github.com/martinfrancois/seizurecheck.git code; cd code
for c in "$@"; do
  git fetch -q origin "$c" 2>/dev/null; git checkout -q --detach "$c" || { echo "PEAK $c missing"; continue; }
  rustup toolchain install >/dev/null 2>&1
  CARGO_TARGET_DIR=$root/target cargo build -q --release --locked -p seizurecheck-core --example film_speed 2>$root/err || { echo "PEAK $c did not build"; tail -5 $root/err; continue; }
  f=$root/target/release/examples/film_speed
  one() { "$@" | sed -nE 's/.*: ([0-9.]+) ms per frame.*peak memory ([0-9]+) kB.*/\1 \2/p' | awk '{printf "%.1f/%.2f ", $2/1024, $1}'; }
  a=$(for i in 1 2 3 4 5; do one $f "all six" --threads 4 --frames 240 --repeat 1; done)
  o=$(for i in 1 2 3; do one $f Ofcom --threads 4 --frames 240 --repeat 1; done)
  m=$(for i in 1 2; do one env GLIBC_TUNABLES=glibc.malloc.mmap_threshold=131072 $f "all six" --threads 4 --frames 240 --repeat 1; done)
  echo "PEAK $(git log -1 --format='%h %s' | cut -c1-75) | six $a| ofcom $o| fixed $m"
done
