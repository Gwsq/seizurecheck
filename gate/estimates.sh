#!/usr/bin/env bash
# estimates.sh GROUP [PROGRAM...]: the clips behind the estimates, by program. measure-memory.sh states the least memory
# that is enough, so each check takes one pass.
set -uo pipefail
for v in plain rule; do mkdir -p x/$v; tar xzf dl/$v/*.tar.gz -C x/$v --strip-components 1; done
group=$1; shift; [ $# -gt 0 ] || set -- plain rule
for n; do
  ci/measure-memory.sh x/$n/seizurecheck m "$group" | sed -u "s/^/EST $group $n /"; echo "EXIT $group $n ${PIPESTATUS[0]}"
done
