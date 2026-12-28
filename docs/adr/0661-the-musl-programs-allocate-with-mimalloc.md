---
status: accepted
date: 2026-12-26
decision-makers: [implementing coding agent]
consulted: []
informed: [martinfrancois, Future maintainers and coding agents working on this repository]
---

# The musl programs allocate with mimalloc

## Context and Problem Statement

The Linux programs of a release are built for musl, so that one file runs on any distribution
([ADR 0136](0136-five-release-archives-with-musl-linux-and-a-static-windows-runtime.md)). musl's
own allocator has one lock for all threads. It asks the system for every block of 128 KiB or more
and returns it at once. On an idle machine with 24 threads, two minutes of a 1080p film under all
six rule sets took the musl program 29.0 s and the same code built for glibc 26.3 s.
[ADR 0660](0660-a-dropped-frame-gives-its-planes-back-to-the-decoders-of-its-file.md) uses the
largest buffers again and brings the musl program to 28.3 s. How does it get the rest?

## Decision Drivers

* Time on many threads, above all for a full film.
* The peak memory stays within the estimates of
  [ADR 0576](0576-an-estimate-falls-when-a-change-removes-the-memory-it-was-measured-for.md).
* One Linux file per architecture that runs on any distribution, built the same way twice.
* `seizurecheck-core` stays free of `unsafe` code, and a program that uses the library picks its
  own allocator.

## Considered Options

* mimalloc in the musl programs only
* musl's allocator, as before
* mimalloc in the programs of every platform
* A Linux program for glibc

## Decision Outcome

Chosen option: "mimalloc in the musl programs only", because it brings the musl program within 2%
of the glibc one, and no other platform showed the problem.

`crates/seizurecheck-cli/src/allocator.rs` names it as the global allocator where the target is
musl. Four things differ from mimalloc's own way. The program sets the first two itself and not with
mimalloc's variables, so that a user gets the measured peak without setting anything, and a variable set
for another program can't raise the memory above the estimate that seizurecheck gives before a check:

* Freed memory waits 25 ms before it goes back to the system, and 100 ms for the large areas that hold
  the pictures, not 1 s and 4 s. mimalloc 3.7 gives a block of 32 MiB or more back without a delay. The
  program raises that size to 4 GiB, which no block has, so all of them wait.
* That holds only for a first pass that a replay of the patterns follows. Everywhere else the program
  lowers that size to 0, so every freed block goes back at once.
  [Below](#freed-memory-waits-only-in-a-first-pass-that-a-replay-follows) is why.
* At each change of phase the program asks mimalloc to give back all it doesn't use, where the
  glibc program calls `malloc_trim`. The delay alone doesn't do that: it is only looked at when a
  thread allocates. After the main pass of ten minutes of 1080p film under all six rule sets the
  program held 4.7 GiB without the request and 2.7 GiB with it, 2.1 GiB with musl's allocator. The
  replay that follows needs that room.
* Huge pages are off, by the feature `no_thp`. With them the program spent three times as much time
  in the system as with musl's allocator, 35.2 s in place of 11.9 s.

FFmpeg stays on musl's allocator. Its archive is built elsewhere and calls `malloc` of the C
library, which mimalloc leaves alone here.

### Freed memory waits only in a first pass that a replay follows

A delay saves page faults, because a block that is needed again soon is still there. It raises the peak,
because what waits counts on top of what is in use. So the program lets freed memory wait only in one part
of a check:

* **The first pass of a check that replays the patterns afterwards.** It takes most of the time and frees
  the same large buffers for every group of frames. On 27 December 2026 three passages of the 1080p
  *Dominion*, all six rule sets on 24 threads, took 3.9% less time with a delay for every block than with
  none, in five rounds with 3.7.2. With mimalloc's own 32 MiB they took 2.2% less, and with a limit of
  4 MiB 1.6% less. Here every block waits, also in
  [the small parallel pass](0651-a-parallel-pass-with-few-frames-at-once-runs-with-little-more-memory.md). That one
  took at most 91.4% of the least memory it runs with (NHK/JBA alone, 4K, 24 threads), against 86.0% with
  musl's allocator.
* **The replay** holds the most memory of a long check, while many of its buffers come and go. Here nothing
  waits, after the full and after the small parallel pass. The film below is why.
* **An analysis in one pass** runs with little more memory than
  [its estimate](0572-the-memory-estimates-are-for-one-pass-and-spare-memory-buys-speed.md).
  With a delay for every block its peak was 103.7% of the estimate for Trace alone and 96.8% for Ofcom
  alone (1080p at 60 frames per second, one run each). With none it was at most 92.4% in all these
  measurements. Here nothing waits either, from the start to the end. The analysis of the fields and the one
  for another display are such passes, also after a first pass that let memory wait.

**The replay on the full film.** On 27 and 28 December 2026 the 1080p *Dominion* ran under all six rule sets
on 24 threads with both reports, each time with the same code of version 1.0.0 in development and with 3.7.2.
The reports were the same.

| Freed memory in the replay | Time of the whole check | Against musl's allocator | Peak memory | Against musl's allocator | Other work, processors |
| --- | ---: | ---: | ---: | ---: | ---: |
| musl's allocator | 17:09.64 | | 4,800,152 KiB | | 0.48 |
| Waits, first run | 15:52.90 | -7.5% | 5,298,108 KiB | +10.4% | 0.17 |
| Waits, second run | 15:55.97 | -7.2% | 5,273,092 KiB | +9.9% | 0.27 |
| Goes back at once, first run | 16:26.77 | -4.2% | 4,980,700 KiB | +3.8% | 0.91 |
| Goes back at once, second run | 16:11.26 | -5.7% | 4,965,480 KiB | +3.4% | 0.60 |

[The gate](#the-gate) asks for at least 3% less time and lets up to 5% more memory pass. Giving back at once keeps
both limits in both runs, although more other work ran beside them than beside the run with musl's allocator.
Waiting saves more time, but its peak is above 5% in both runs and above 10%, where a version is out, in
one of them. So freed memory goes back at once in the replay. That costs time: how much can't be read from this
table, because the other work differed. On a quiet machine, the film under all six rule sets then took
@FILM-TIME@ with this setting in the program as it ships, built with mimalloc @FILM-MIMALLOC@. The peak was
@FILM-PEAK@, with @FILM-OTHER@ processors of other work. The time is under the 16 minutes this choice had to
keep. That program also has later changes, so its time can't be compared with the table.

An earlier comparison, on older code, isn't used. There the run with musl's allocator had 0.18 processors of
other work beside it and the two with mimalloc 0.54 and 0.65, so mimalloc's saving came out too small (3.5% with
waiting and 2.7% without). That is why the film was compared again. The load differed in the second
comparison too, so the table names it for each run.

**Two middle ways in the replay change nothing.** On 28 December 2026 a one-minute passage of the 1080p *Dominion*
ran twice with each of four settings of the replay, all six rule sets on 24 threads, with 3.7.2. The
reports were the same.

| In the replay | Page faults in the replay | Memory in the replay, mean | Time of the whole check |
| --- | ---: | ---: | ---: |
| Every block waits 100 ms | 1.14 and 1.33 million | 2,462 and 2,421 MiB | 33.6 and 33.3 s |
| Every block waits 25 ms | 1.18 and 1.32 million | 2,417 and 2,435 MiB | 33.7 and 33.4 s |
| Blocks from 4 MiB go back at once | 3.59 and 3.55 million | 2,051 and 2,024 MiB | 34.2 and 34.5 s |
| Every block goes back at once | 3.63 and 3.62 million | 2,028 and 2,002 MiB | 34.3 and 34.2 s |

The shorter wait does the same as the longer one, and the limit of 4 MiB the same as giving back every block. So
there are only two settings to choose from: freed memory waits in the replay, or it goes back at once.

mimalloc reads the size anew for every freed block, and other threads may allocate and free while it
changes. The delay itself stays as it is. A delay of 0 would do the same for new blocks, but in 3.7.2
mimalloc then never gave back what was waiting already, not even when asked to. 3.7.3 does. After the
change the program asks mimalloc to give back everything unused, so nothing of the first pass still
waits.

**Only the command asks for this.** The library that checks a file knows which pass runs, and the
command knows its allocator. So the command passes a function in `CheckOptions::give_back_at_once`, which
is hidden from the documentation like its other options for the command alone. The check calls it at the
start of its first pass, after that pass and when it ends, also when it ends early. A program that uses
the library passes none, and the check then changes no setting of its allocator, even if that is
mimalloc too. A feature of the crate wouldn't keep that promise: Cargo turns a feature on for every user
of the crate in a build, as soon as one asks for it.

### Consequences

* Good, because the program is about 6% faster than with ADR 0660 alone, on 24 threads.
* Bad, because the peak memory rises by about 5%. @PEAKS@
* Bad, because the build of the Linux programs needs a C compiler that finds musl's headers.
  `ci/Containerfile` has Debian's `musl-dev` and `musl-clang`, a wrapper around clang.
* Bad, because the program now holds C code that has to be followed. Memory errors in an allocator
  can change a verdict without a sign. So this record starts at 3.7.3, see
  [below](#why-not-the-older-crates-with-mimalloc-332). `cargo deny` reports an advisory for the
  crates. Renovate proposes a new version, which goes through [the gate](#the-gate) again.
* Neutral, because the archive names mimalloc's licence, MIT, in `THIRD-PARTY.txt`, and the program
  grows by about 100 KB.

### Confirmation

`tests/library.rs` sees on every platform that memory may wait only in the first pass of the full and of
the small parallel pass, and never in one pass, on one thread or over a time range. It also sees that
nothing stays set after a panic, and that the report is the same without the function. `release.yml` runs
`tests/release_allocator.rs` for musl, with the program's own `allocator.rs`. It reads mimalloc's setting
at the start of every pass and expects the same.

`ci/check.sh` runs clippy on the program for the musl target, which compiles mimalloc with the
compiler of the image. So a header that goes missing, or a fault in the code that only this program
has, fails before a release. The smoke test of a release compares the report of the musl program
with the pinned digest. It also runs that program with a `MIMALLOC_PURGE_DELAY` that asks mimalloc
to keep all freed memory, and fails if mimalloc's own statistics then say that none went back. So the
setting is checked in the finished program, without a second build.

## Pros and Cons of the Options

### mimalloc in the musl programs only

The crates `mimalloc` and `libmimalloc-sys`, as dependencies for `target_env = "musl"`.

* Good, because each thread allocates from memory of its own, without a lock.
* Good, because the other platforms get no new code.
* Bad, because the Linux programs allocate in another way than the glibc builds that the tests run.

### musl's allocator, as before

The programs keep the allocator that Rust's musl target links.

* Good, because it needs nothing.
* Bad, because the program spends twice as much time in the system.

### mimalloc in the programs of every platform

The same two crates as dependencies on every target.

* Good, because all programs would allocate alike.
* Bad, because glibc took 26.3 s and mimalloc 26.7 s, so Linux builds from source would gain
  nothing. macOS and Windows were not measured.

[ADR 0642](0642-bound-feature-film-memory-with-disk-spilled-stills-bitsliced-maps-and-allocator-tuning.md)
refused this for the peak memory of the glibc program.

### A Linux program for glibc

A Linux archive built for glibc, in place of the musl one or beside it.

* Good, because it is as fast without a new crate.
* Bad, because it runs only where glibc is as new as on the machine that built it, and ADR 0136
  decided against two Linux files that do the same.

## Why not the older crates with mimalloc 3.3.2

Until 23 December 2026 the crates on crates.io held 3.3.2 of 29 April. The figures were first
measured with it. Two reports against that version come close to what seizurecheck does. Neither was
seen in seizurecheck.

[microsoft/mimalloc#1306](https://github.com/microsoft/mimalloc/issues/1306) is a crash on macOS on
Arm when one thread frees what others allocated. seizurecheck does that with every picture, and one
of its two Linux programs is for Arm. When a thread frees a block of a page that another thread gave
up because it was full, mimalloc makes the page available again. In 3.3.2 an empty pointer in the
page stood for the main heap, and the code then read the main heap without an order between the
threads. That matters on Arm and not on x86-64, and it fits the report, where the heap was empty.

mimalloc changed both before 3.4.4, the version its author names as the fix. The main heap is read
with acquire order since
[5b70b580](https://github.com/microsoft/mimalloc/commit/5b70b580e59fd5ee26222586d71a21731eb7e961),
and since
[10530c62](https://github.com/microsoft/mimalloc/commit/10530c62e99b060275cf4b83c087d1d2f657979e)
every page names its heap from the start, which is still so in 3.7.3. The reporter has not confirmed
the fix.

[microsoft/mimalloc#1430](https://github.com/microsoft/mimalloc/issues/1430) is a Rust program with
the same two crates as its global allocator. Under WSL 2 on x86-64 it crashed or gave wrong results
in 10 of 290 runs, and in none of 230 with the system's allocator. It mostly ran on one thread, so
this isn't the case above. The author asked for a test with a newer version, got no answer and
closed the report without a cause. No commit up to 3.7.3 names it. WSL 2 runs the same musl program
as any other Linux on x86-64, so its users would meet the fault if it is still there. Only runs can
tell, and the gate has some under WSL 2.

Their feature `no_thp` also no longer turned huge pages off where the system gives them to every
program
([purpleprotocol/mimalloc_rust#178](https://github.com/purpleprotocol/mimalloc_rust/pull/178)). The
crates with 3.7.3 come from mimalloc's own repository.

## The gate

A wrong verdict from a memory error weighs more than 6% of time. So mimalloc goes in only after
these runs on GitHub's machines. The other side of each comparison is a build of the same code with
musl's allocator.

* 1,200 checks on Linux x86-64 and 1,200 on Linux Arm, each under all six rule sets. The exit code,
  the summary, the messages, the JSON report and the HTML report are compared byte for byte. A fault
  as frequent as that of
  [microsoft/mimalloc#1430](https://github.com/microsoft/mimalloc/issues/1430) would show about 40
  times in 1,200 runs. None in 1,200 means, at 95%, that fewer than 1 run in 400 fails.
* 400 of the same checks under WSL 2.
* 64 checks on each architecture with mimalloc's `debug` build and 64 with its `secure` build, which
  look for writes past a block, double frees and damaged lists. First each of these builds must
  report an overflow and a double free that were put into it.

The checks take eight clips in a drawn order: lightning, flashing squares, a red flash, scrolling
credits and film cuts from the published lists, and drawn red and white stripes in 10 bit, once as
HDR. They run on 1, 4, 16 and all threads, with all the machine's memory and with just enough, three
at a time. One run that differs, crashes or brings a message from mimalloc keeps that version out.

A version counts only if it has the change for
[microsoft/mimalloc#1306](https://github.com/microsoft/mimalloc/issues/1306) and passes the gate. These
questions then decide, in this order:

1. **Time.** If the version saves less than 3% of the time of the full film compared with musl's
   allocator, mimalloc stays out, because a smaller gain isn't worth the risk.
2. **Memory.** This counts the most memory that the full film takes under all six rule sets on 24
   threads, with both reports, against the same code with musl's allocator. Up to 5% more passes.
   Above 10% the version is out, and so it is if the film no longer runs with 8 GB. Between the two
   the maintainer decides, because time then stands against memory. A single passage may rise more.
3. **The fastest wins.** Of two versions that are equally fast, the one with the lower peak wins.
   Large pages (`MI_ENABLE_LARGE_PAGES`) stay off unless they save at least 3% more time than the
   same version without them, because they raise the peak.

No peak may be above the program's own estimate, in the film, in a passage of it or in a public
clip. Where a peak reaches 95% of the estimate of ADR 0576, the estimate becomes the measured peak
and 10%, in the change that brings mimalloc in. The estimate for all six rule sets on even frame
times rises only if a peak goes above it. The least memory that the program states for 1080p and
for 4K stays as it is. The peak of a clip is the highest of at least three runs, because it depends
on how the threads happen to run.

On 26 December 2026 the gate ran with 3.3.2, to try the gate itself, and with 3.6.1, built from
mimalloc's own tag. With each version all 2,800 runs gave the same as musl's allocator, and so did
the 256 runs of the `debug` and `secure` builds. Both faults that were put in were reported each
time. WSL 2 ran on Linux 6.18.58.1, the kernel series of
[microsoft/mimalloc#1430](https://github.com/microsoft/mimalloc/issues/1430).

3.6.1 is out all the same. Only crates of other providers contain it, and one of them needs CMake
for the build. That leaves the official crate with 3.7.3. With 3.6.1 the peak of 1080p clips in
10 bit rose by 5.1 to 5.4% on 24 threads. These clips ran with the least memory the program accepts,
so in one pass, which says nothing about a film that has enough memory.

With enough memory the program takes the frames in batches, and its peak then depends on other
buffers. It does so only under all six rule sets, with 8-bit code values and with the detailed
pattern search running beside the first pass. It does not for the 625-line primaries of BT.601
(tagged bt470bg, or untagged at exactly 576 lines), for BT.2020 and for P3. *Dominion* takes the
batched pass, and so do its passages.

Twelve passages of 20 to 23 seconds from the 1080p *Dominion* were timed on 27 December 2026, all
six rule sets on 24 threads, two runs of each on an idle machine, built from 0.7.0 with ADR 0660.
Together they took 97.2 s with musl's allocator, 87.1 s with 3.6.1, 87.0 s with 3.7.2 and 86.8 s
with 3.7.2 and large pages. So large pages gain too little to turn on. The peak of a passage with
3.7.2 was between 1.7% lower and 7.4% higher, 4.8% higher in the median, and the highest of all
runs rose from 5.17 to 5.53 GB, by 7.0%. The reports were the same.

The full film ran on 27 December 2026 with 3.3.2 and with musl's allocator, once each, on the same
later code, with 24 threads and both reports. Under all six rule sets the time fell from 19:35 to
17:16, by 11.9%, and the peak rose from 7.80 to 8.85 GB, by 13.5%. With Ofcom alone the time fell
from 14:31 to 14:14 and the peak rose by 6.9%. The reports were the same. So 3.3.2 would fail the
second question too.

If 3.7.3 fails the gate, takes too much memory or saves too little time, the release keeps
musl's allocator. @GATE@

## More Information

The figures are in [Performance](../performance.md#the-allocator-of-the-linux-programs). Reconsider
when musl's allocator changes, or when an error in mimalloc has no fix.
