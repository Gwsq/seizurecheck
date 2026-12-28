#!/usr/bin/env bash
# same.sh PROGRAM DIRECTORY THREADS CLIP: what the program says about the clip: JSON, HTML, text and exit code.
set -euo pipefail
s=0; mkdir -p "$2"
/usr/bin/time -f "%e s, %M KiB" "$1" --threads "$3" --memory 32GB --json "$2/json" --html "$2/html" "$4" > "$2/txt" 2> e.txt || s=$?
echo $s > "$2/exit"; echo "RESULT $1 $3 threads $4 exit $s, $(tail -1 e.txt), $(cd "$2" && sha256sum json html | cut -c1-8 | tr '\n' ' ')"
[ $s -le 1 ]
