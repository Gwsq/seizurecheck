---
status: accepted
date: 2026-12-27
decision-makers: [implementing coding agent]
consulted: []
informed: [martinfrancois, Future maintainers and coding agents working on this repository]
---

# Replay workers share the threads equally while that keeps two pattern steps apart

## Context and Problem Statement

After the first pass, up to three workers read the open stretches of a video again
([ADR 0404](0404-parallel-pattern-replay-with-shared-grey-planes-and-lpt-scheduling.md),
[ADR 0685](0685-bound-pass1-pattern-workers-and-replay-concurrency-for-second-memory-halving.md)). When one stretch
looked much longer than the others, its worker got half of the threads and the others shared the rest: 12 + 6 + 6 on
24 threads instead of 8 + 8 + 8.

A worker measures the two pattern steps of a frame side by side only on 8 threads or more while three workers are
active. With 6 threads it measures them one after the other. The division was chosen for four workers, where the
smaller pools have fewer than 8 threads either way. ADR 0685 later went down to three workers.

On a passage of 580 seconds of a feature film, the same program took about 28 s for the replay in some checks and
about 34 s in others. The replay log showed that the division was the difference. The first pass left 55 or 67
frames open in one stretch, depending on which thread was first, and that number tipped the choice.

How should the workers share the threads?

## Decision Drivers

* The time of the whole check on 24 threads.
* The peak memory must not grow.
* No verdict and no byte of a report may change.
* A video should take the same time in every check.

## Considered Options

* Equal pools when only they reach 8 threads
* Unequal pools, and the two pattern steps always side by side
* Unequal pools as before

## Decision Outcome

Chosen option: "Equal pools when only they reach 8 threads", because it is faster and needs less memory on the
measured passage, and it takes one condition.

On the command line this changes checks on 24 to 30 threads:

| Threads | Workers | Division when one stretch looks much longer |
| --- | ---: | --- |
| 8 to 17 | 2 | equal, as before |
| 18 to 23 | 3 | unequal, as before: equal pools have fewer than 8 threads too |
| 24 to 30 | 3 | equal, unequal before |
| 31 and more | 3 | unequal, as before: the smaller pools have at least 8 threads |

A caller of the library that asks for four workers gets equal pools on 32 to 35 threads.

What happens at the end of the replay stays. Two workers that are left get half of the threads each, and the last one
gets all of them. A long stretch therefore runs on 8 threads instead of 12 only while three workers are busy.

### Consequences

* Good, because the replay of the passage takes 5.7 s less time than with unequal pools, 28.0 s instead of 33.7 s.
* Good, because the peak memory of the passage is lower: at most 5,091 MiB instead of 5,659 MiB.
* Good, because the choice no longer flips between two checks of the same video on 24 to 30 threads.
* Bad, because the check of the passage takes 2.0% more processor time.
* Bad, because a stretch that really is much longer than all others together gets fewer threads at first. A video with
  one such stretch and two short ones may take a little longer.
* Neutral, because the results never depended on the division. A worker applies its frames in order.

### Confirmation

* `wave197_weighted_priority_pool_lpt_presence_density_and_motion_skip_match_direct` in
  `crates/seizurecheck-core/src/analysis/replay.rs` states the division at both ends of each range in the table.
* Two made-up videos with four open stretches, one of them much longer, gave the same JSON and HTML reports with equal
  and with unequal pools on 24 threads.

## Pros and Cons of the Options

### Equal pools when only they reach 8 threads

* Good, because every worker measures the two pattern steps side by side.
* Bad, because the longest stretch gets a third of the threads and not half.

### Unequal pools, and the two pattern steps always side by side

The longest stretch keeps its 12 threads, and the pools of 6 split their work as well.

* Good, because one check with it, together with threads of its own for the detectors, took 28.6 s for the replay,
  about as long as equal pools.
* Bad, because it brought nothing beyond equal pools. It was not measured without the threads for the detectors.
* Bad, because two divisions stay, and the choice between them still flips.

### Unequal pools as before

* Good, because the longest stretch ends sooner: after 18 s instead of 21 s on the passage.
* Bad, because everything after it ends later: the replay took 33.7 s instead of 28.0 s.

## More Information

Measured on 2026-12-27 on a passage of 580 seconds of a feature film (1080p, 25 frames per second, all six rule sets,
both reports, 24 threads on a Core Ultra 9 285), with a trial build that could force either division. Six rounds,
alternating which division came first. All 12 checks gave the same reports and exit code:

| Division | Whole check | Replay | Processor time | Highest peak memory |
| --- | ---: | ---: | ---: | ---: |
| 12 + 6 + 6 | 126.9 s | 33.7 s | 2,152 s | 5,659 MiB |
| 8 + 8 + 8 | 121.6 s | 28.0 s | 2,194 s | 5,091 MiB |

The whole check was faster by 4.2% with a standard error of 0.2%. Without a forced division, 8 of 14 checks of the
passage had chosen the unequal one. The other thread counts in the table were not measured.

Look at it again when the number of workers changes, when the pattern steps are split in another way, or when a video
turns up whose replay is mostly one stretch.
