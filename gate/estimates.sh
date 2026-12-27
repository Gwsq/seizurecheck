#!/usr/bin/env bash
# estimates.sh GROUP: the clips behind the estimates, by program and setting
set -uo pipefail
for v in plain 3.7.2; do mkdir -p x/$v; tar xzf dl/$v/*.tar.gz -C x/$v --strip-components 1; done
for n in plain d0 i4M; do
  p=x/3.7.2 s=A=1
  case $n in plain) p=x/plain ;; d0) s=MIMALLOC_ARENA_PURGE_MULT=0 ;; i4M) s=MIMALLOC_ARENA_PURGE_IMMEDIATE_SIZE=4M ;; esac
  env $s ci/measure-memory.sh $p/seizurecheck m "$1" | sed "s/^/EST $1 $n /"; echo "EXIT $1 $n ${PIPESTATUS[0]}"
done
