#!/usr/bin/env bash
# variant.sh plain|3.7.2: the code of round eleven with musl's allocator, or with mimalloc 3.7.2 in place of 3.3.2
set -euo pipefail
if [ "${2:-}" = zero ]; then python3 -I gate/zero.py; fi
# base: the join of round 15 without the change of the RAM thread
if [ "${2:-}" = base ]; then git apply -R gate/ram.patch; fi
case $1 in
  plain) sed -i 's/^#\[global_allocator\]$/#[allow(dead_code)]/' crates/seizurecheck-cli/src/allocator.rs; ! grep -q global_allocator crates/seizurecheck-cli/src/allocator.rs ;;
  count) cp gate/allocator.rs crates/seizurecheck-cli/src/allocator.rs; sed -i 's/^unsafe_code = .*/unsafe_code = "allow"/' Cargo.toml ;;
  live) python3 -I gate/live.py; cp gate/live.rs crates/seizurecheck-cli/src/allocator.rs; sed -i 's/^unsafe_code = .*/unsafe_code = "allow"/' Cargo.toml ;;
  3.7.2) git apply gate/372.patch; grep -q '^exclude' Cargo.toml || sed -i 's/^\[workspace\]$/&\nexclude = ["gate"]/' Cargo.toml; grep -q '^exclude = \["gate"\]' Cargo.toml ;;
esac
git diff --stat
