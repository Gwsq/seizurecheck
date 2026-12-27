#!/usr/bin/env bash
# alloc_time.sh CLIP: time in mimalloc 3.7.2 (perf) and number of small allocations (counting program) on the same clip
set -uo pipefail
u=https://media.xiph.org/mango/tears_of_steel_1080p.webm; s=setsar=1
case $1 in busy) at=650 ;; flash) at=44 ;; church) at=488 ;; stripes) at=650; s="$s,drawgrid=w=20:h=4000:t=10:c=white:enable='lt(mod(t\,2)\,0.8)'" ;; esac
for try in 1 2 3 4; do ffmpeg -v error -y -ss $at -t 10 -i $u -map 0:v:0 -vf "scale=1920:1080,$s" -c:v libx264 -preset fast -crf 14 cut.mkv && break; sleep 20; done
perf=$(ls /usr/lib/linux-tools*/perf /usr/lib/linux-tools/*/perf 2>/dev/null | head -1); perf=${perf:-perf}; $perf --version
sudo sysctl -q kernel.perf_event_paranoid=-1 kernel.kptr_restrict=0 kernel.perf_event_mlock_kb=65536
export MIMALLOC_ARENA_PURGE_IMMEDIATE_SIZE=4M; a=(--threads 24 --memory 20GB --json r.json --html r.html cut.mkv)
/usr/bin/time -f 'TIME %e s user %U sys %S faults %R peak %M KiB' m/seizurecheck "${a[@]}" >/dev/null 2>t; tail -1 t; nm m/seizurecheck | grep -c ' mi_'
$perf record -q -m 1024 -o f.data -e cpu-clock -F 199 -g m/seizurecheck "${a[@]}" >/dev/null 2>e; tail -2 e
$perf script -i f.data -F ip,sym --show-mmap-events --no-inline >f.txt 2>/dev/null; ls -la f.data f.txt | awk '{print $5,$9}'; python3 -I gate/alloc_time.py m/seizurecheck f.txt
SC_ALLOC_OUT=a.out c/seizurecheck "${a[@]}" >/dev/null 2>&1; python3 -I gate/a1.py c/seizurecheck a.out | sed 's/^/COUNT /'
