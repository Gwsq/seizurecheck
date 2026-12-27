#!/usr/bin/env bash
# faults.sh CLIP: where the program with musl's allocator touches fresh memory, and what the processor time goes to
set -uo pipefail
u=https://media.xiph.org/mango/tears_of_steel_1080p.webm; s=setsar=1
case $1 in busy) at=650 ;; flash) at=44 ;; church) at=488 ;; stripes) at=650; s="$s,drawgrid=w=20:h=4000:t=10:c=white:enable='lt(mod(t\,2)\,0.8)'" ;; esac
for try in 1 2 3 4; do ffmpeg -v error -y -ss $at -t 10 -i $u -map 0:v:0 -vf "scale=1920:1080,$s" -c:v libx264 -preset fast -crf 14 cut.mkv && break; sleep 20; done
P=$PWD/p/seizurecheck; a=(--threads 24 --memory 14GB --json r.json --html r.html cut.mkv)
perf=$(ls /usr/lib/linux-tools*/perf /usr/lib/linux-tools/*/perf 2>/dev/null | head -1); perf=${perf:-perf}; $perf --version
sudo sysctl -q kernel.perf_event_paranoid=-1 kernel.kptr_restrict=0 kernel.perf_event_mlock_kb=65536
echo "== plain counts"; /usr/bin/time -f 'TIME %e s user %U sys %S faults %R peak %M KiB vol %w invol %c' $P "${a[@]}" >/dev/null 2>t; grep TIME t
sudo $perf stat -e page-faults,syscalls:sys_enter_mmap,syscalls:sys_enter_munmap,syscalls:sys_enter_madvise,syscalls:sys_enter_futex,context-switches $P "${a[@]}" 2>&1 >/dev/null | grep -E '[0-9] +(page|sysc|cont)' | sed 's/^/STAT/'
sudo chown -R "$USER" .
echo "== sizes of the mappings"; sudo $perf record -q -o m.data -e syscalls:sys_enter_mmap $P "${a[@]}" >/dev/null 2>&1; sudo chown "$USER" m.data
$perf script -i m.data -F trace 2>/dev/null | grep -oE 'len: 0x[0-9a-f]+' | awk '{print strtonum($2)}' | sort -n | uniq -c | awk '{printf "MMAP %7d x %9d = %.1f GB\n",$1,$2,$1*$2/1e9}' | sort -t= -k2 -gr | head -40
echo "== faults"; $perf record -q -m 1024 -o f.data -e page-faults:u -c 31 -g $P "${a[@]}" >/dev/null 2>e; tail -2 e; $perf script -i f.data -F ip,event --show-mmap-events --no-inline >f.txt 2>/dev/null; python3 -I gate/faults.py $P f.txt 31 FAULT
echo "== processor time"; sudo $perf record -q -m 1024 -o c.data -e cpu-clock -F 499 $P "${a[@]}" >/dev/null 2>e; sudo chown "$USER" c.data; $perf report -i c.data --stdio --no-children -s dso 2>/dev/null | grep -E '^ +[0-9]' | head -5 | sed 's/^/CPU dso/'
sudo $perf report -i c.data --stdio --no-children -s dso,sym 2>/dev/null | grep -E '^ +[0-9]' | grep -E 'kernel|malloc|free|alloc|lock|wait|futex|mem(cpy|set|move)|clear' | head -50 | cut -c1-130 | sed 's/^/CPU /'
