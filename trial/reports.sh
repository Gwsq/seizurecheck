# Runs both programs on every line of runs.txt, in the container.
n=0
while read -r clip options; do
  n=$((n + 1))
  for program in base head; do
    out=trial/out/$program/$n; mkdir -p "trial/out/$program"; from=$(date +%s%N)
    # shellcheck disable=SC2086
    "trial/bin/$program" $options --json - "/footage/$clip" </dev/null >"$out.json" 2>"$out.err"
    echo "$?" >"$out.code"
    echo "RAN $program $(($(date +%s%N) / 1000000 - from / 1000000)) ms, exit $(cat "$out.code"), $clip $options"
  done
done <trial/runs.txt
chmod -R a+rwX trial/out
