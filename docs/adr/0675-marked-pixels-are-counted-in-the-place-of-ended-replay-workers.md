---
status: accepted
date: 2026-12-28
decision-makers: [implementing coding agent]
consulted: []
informed: [martinfrancois, Future maintainers and coding agents working on this repository]
---

# Marked pixels are counted in the place of ended replay workers

## Context and Problem Statement

The HTML report marks the pixels over the limit from a second count of the frames before a failure
([ADR 0511](0511-the-report-marks-the-pixels-over-the-limit-from-a-second-count.md)). Failures whose frames overlap
are counted together, in one stretch. The stretches were counted one after the other, when the analysis was over.

A single stretch does not keep many threads busy. In a two-hour film in 1080p with all six rule sets on 24 threads
the count took about 6 s, and about 10 threads were busy. Right before it, parts of the film are read again for their
stripes, the replay. Up to three workers do that on 18 threads or more, and two on 8 to 17. They don't end at the
same time: in that film the first one was done 3.1 s before the last.

When does the second count start, and how many stretches run at the same time?

## Decision Drivers

* The marks and every other part of the reports stay the same.
* The highest memory of a check does not rise.
* A count that began too early must not reach a report.
* The time of the whole check.

## Considered Options

* One stretch for each worker of the replay that has ended
* As many stretches as workers, after the analysis
* One count beside the whole replay
* One stretch after the other, after the analysis

## Decision Outcome

Chosen option: "One stretch for each worker of the replay that has ended", because it saves the most time without a
higher peak. It needs no new number for the memory: a count has a decoder and an analysis without patterns, which is
less than the worker had whose place it takes.

**When a stretch starts.** Each worker of the replay leaves room for one stretch when it has ended and given back its
memory. After the last one all stretches may start, up to the number of workers the replay can have. The longest
stretch goes first, or the others would wait for it at the end. Each gets the share of the threads that a worker has.

**Which failures.** The command asks for the failures for flashes that the first pass found and counts the first three
of each rule set, as before. After the analysis it compares them with the failures to mark, by all that the count
reads of a failure. Only when they are the same, in the same order, their pixels are used. Two things can still change
them: the last frames, which wait for later ones, and the areas of saturated red that the replay works out exactly.
Then the pixels are counted after the analysis, also as many stretches at once as the replay can have workers. The
same happens when an error left a failure without a result: beside the replay there can be too few free file handles,
for example. When the second count is only too far from the analysis
([ADR 0676](0676-pixels-are-marked-when-the-second-count-is-within-2-percent.md)), that is a result, and another count
would give the same.

**When nothing is counted early.** The video has to be read the same way both times. So the count waits for the end of
the analysis when there is a second reading for other colours, picture sizes or displays, and for interlaced frames. It
also does when no parallel replay runs: with fewer than 8 threads, and in a video without stripes to read again. The
stretches are then counted one after the other, because no worker has left room for a second one.

### Consequences

* Good, because a check with a replay ends sooner. The table below has the figures.
* Good, because the peak memory stays about the same.
* Bad, because for up to a few seconds more threads are at work than the processor has. The other workers of the replay
  take over the threads of the one that has ended, and the count uses as many again.
* Bad, because the whole count runs twice when one failure changes after the first pass. No failure to mark changed in
  the passages of a feature film and in the made-up videos that were looked at.
* Bad, because the order of the failures is worked out in two places, `Analyzer::flash_failures_so_far` and the end
  of the analysis. When they differ, the count runs twice and the report stays right.
* Bad, because a single stretch gets only the threads of one worker, also when the replay is over.

### Confirmation

* `marked_pixels_counted_when_a_replay_worker_has_ended_give_the_same_report` in
  `crates/seizurecheck-cli/tests/library.rs` compares both reports on 1, 8 and 24 threads, with failures in several
  stretches, and sees that no frame is counted after the analysis on 8 and 24.
* In `crates/seizurecheck-cli/src/marks.rs`: `a_wait_ends_when_enough_workers_have_ended_or_the_replay_is_over`,
  `as_many_stretches_are_counted_at_once_as_asked_for`, `a_panic_beside_other_stretches_reaches_the_caller`,
  `a_count_ahead_is_used_only_for_the_failures_it_is_of`, `a_count_ahead_that_failed_gives_nothing`,
  `a_count_ahead_that_differs_is_not_repeated` and `a_count_that_an_error_ends_is_not_one_that_differs`.
* `crates/seizurecheck-core/tests/agreement` compares the failures known before the replay with the result on random
  clips, and `crates/seizurecheck-core/tests/flash/marking.rs` on clips for each case that orders them.

## Pros and Cons of the Options

### One stretch for each worker of the replay that has ended

A stretch starts beside the workers that are left.

* Good, because the end of the replay, where threads wait, is used.
* Bad, because the count can turn out to be of the wrong failures.

### As many stretches as workers, after the analysis

The stretches run side by side when all else is done.

* Good, because it needs no comparison of failures.
* Bad, because the longest stretch alone then decides how much longer the check takes.

### One count beside the whole replay

The count starts together with the replay, on a thread of its own.

* Good, because in a long film it is over long before the replay.
* Bad, because it comes on top of the memory of all workers. It was built and measured, and raised the peak of whole
  checks by up to 26%. The [rejected attempts](../performance.md#unsuccessful-and-rejected-optimizations) have the
  figures.

### One stretch after the other, after the analysis

Each stretch gets all threads and starts when the one before it has ended.

* Good, because it holds the least memory.
* Bad, because more than half of 24 threads wait, and nothing else is left to run beside it.

## More Information

Measured on 2026-12-28 against the same program with the count after the analysis, one stretch after the other. Six
made-up videos of 54 s in 1080p with flashes at the start and stripes at two places, four of them with clips of the
[reference media](https://github.com/martinfrancois/seizurecheck-reference-media) as background. All six rule sets, both
reports, on 4 processors, 8 pairs of checks each. The limits for 8 threads were fixed before the measurement:

| | 8 threads | Limit | 24 threads |
| --- | ---: | ---: | ---: |
| Time, mean of the six | -0.62% | +0.5% | -0.52% |
| Peak memory, mean of the six | -0.27% | +1% | +0.63% |
| Peak memory, highest of the six | +0.44% | +5% | +2.6% |

The standard error of each mean is between 0.1 and 0.4 points, and that of the highest peak on 24 threads 1.1. The
reports were the same.

Look at this again when the replay gets another number of workers, or when a count holds more than a replay worker.
