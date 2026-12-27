#!/usr/bin/env bash
# estimates.sh GROUP [SETTING...]: the clips behind the estimates, by program and setting
set -uo pipefail
for v in plain 3.7.2; do mkdir -p x/$v; tar xzf dl/$v/*.tar.gz -C x/$v --strip-components 1; done
group=$1; shift; [ $# -gt 0 ] || set -- plain d0 i4M i4G
for n; do
  p=x/3.7.2 s=A=1
  case $n in plain) p=x/plain ;; d0) s=MIMALLOC_ARENA_PURGE_MULT=0 ;; i*) s=MIMALLOC_ARENA_PURGE_IMMEDIATE_SIZE=${n#i} ;; esac
  env $s ci/measure-memory.sh $p/seizurecheck m "$group" | sed -u "s/^/EST $group $n /"; echo "EXIT $group $n ${PIPESTATUS[0]}"
done
