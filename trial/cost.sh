program="${CARGO_TARGET_DIR:-target}/release/seizurecheck"; ls -l "$program" || exit 8
find /footage -type f -size +1M | sort | while read -r clip; do
  from=$(date +%s%N)
  parted=$("$program" --json /dev/null "$clip" 2>&1 >/dev/null </dev/null | awk '/^PARTED/ {n++; t += $2} END {printf "%d partings, %.3f ms", n, t / 1e6}')
  echo "COST $parted, whole run $((($(date +%s%N) - from) / 1000000)) ms, $(basename "$clip")"
done
