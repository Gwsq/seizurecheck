---
status: accepted
date: 2026-12-27
decision-makers: [implementing coding agent]
consulted: []
informed: [martinfrancois, Future maintainers and coding agents working on this repository]
---

# The marked pixels are counted beside the replay

## Context and Problem Statement

The HTML report marks the pixels over the limit from a second count of the frames before a failure
([ADR 0511](0511-the-report-marks-the-pixels-over-the-limit-from-a-second-count.md)). That count ran after the
analysis, when the program had nothing else to do. In a two-hour film in 1080p with all six rule sets on 24
threads it took 5.2 s. Before it, parts of the film are read again for their patterns, the replay, which took
80 s. Only the pixels of failures for flashes are marked, and the first pass finds nearly all of these. When
does the second count start?

## Decision Drivers

* The marks and every other part of the reports stay the same.
* The highest memory of a check does not rise.
* A count that began too early must not reach a report.

## Considered Options

* Beside the replay, and again after it when the failures differ
* Beside the replay, from the frames the replay reads
* After the analysis

## Decision Outcome

Chosen option: "Beside the replay, and again after it when the failures differ", because the failures to mark
are mostly known by then, and the start of the replay leaves threads idle.

* Once the first pass has given back its buffers, the command asks for the failures for flashes found so far
  and starts the count on a thread of its own. It counts the first three of each rule set, as before.
* After the analysis the command compares the failures counted with those to mark, by all that the count reads
  of a failure. Only when they are the same, in the same order, their pixels are used. Two things can still
  change them: the last frames, which wait for later ones, and the areas of saturated red that the first pass
  left for the replay to work out exactly. Then the pixels are counted as before.
* For some failures the second count does not come out the same as the analysis, and the report marks no pixels
  for them ([ADR 0511](0511-the-report-marks-the-pixels-over-the-limit-from-a-second-count.md)). That is a
  result, and another count would give the same, so the early count is used.
* The pixels are also counted as before when an error ended the early count. It can meet an error that a count at
  the end does not, such as too few free file handles beside the readers of the replay.
* It starts only when the video is read the same way both times: not with a second reading for other colours,
  picture sizes or displays, nor for interlaced frames.
* It starts only beside the replay of the full parallel pass. The memory estimate of the small one
  ([ADR 0651](0651-a-parallel-pass-with-few-frames-at-once-runs-with-little-more-memory.md)) has no room for
  another analysis.
* When the replay ends first, the command waits for the count before it measures the memory left for the still
  frames. What the count holds would be missing there.
* A check without a replay counts after the analysis, as before.

### Consequences

* Good, because a check with a replay ends sooner: 2.9 s in the measurement below, where the count alone takes
  5.7 s.
* Bad, because the replay is slower while the count takes a part of the threads.
* Bad, because the count holds about 0.5 GiB beside the replay in 1080p. In the measured film it is over before the
  replay holds the most, and the first pass holds more than both.
* Bad, because the whole count runs twice when one failure changes after the first pass. That is accepted, because
  no failure to mark changed in the three passages of a feature film with a replay that were looked at.
* Bad, because the order of the failures is worked out in two places, `Analyzer::flash_failures_so_far` and the
  end of the analysis. When they differ, the count runs twice and the report stays right.

### Confirmation

* `pixels_counted_beside_the_replay_give_the_same_report` in `crates/seizurecheck-cli/tests/library.rs` compares
  the reports of a count beside the replay, of one after the small parallel pass and of one on a single thread,
  and sees when the frames are counted.
* In `crates/seizurecheck-cli/src/marks.rs`: `a_count_ahead_is_used_only_for_the_failures_it_is_of`,
  `a_count_ahead_that_failed_gives_nothing`, `a_count_ahead_that_differs_is_not_repeated` and
  `a_count_that_an_error_ends_is_not_one_that_differs`.
* `crates/seizurecheck-core/tests/agreement` compares the failures known before the replay with the result on
  random clips, and `crates/seizurecheck-core/tests/flash/marking.rs` on clips for each case that orders them.

## Pros and Cons of the Options

### Beside the replay, and again after it when the failures differ

The count has its own decoder and its own analysis of a few hundred frames.

* Good, because the count itself does not change.
* Bad, because a video whose failures change after the first pass is counted twice.

### Beside the replay, from the frames the replay reads

The replay hands its frames to the count.

* Good, because no frame would be decoded twice.
* Bad, because the replay seldom has them. In the film the failures to mark start at frames 1,096 to 2,556, and
  the first frame read again is 7,900.

### After the analysis

The count runs when all else is done.

* Good, because it needs no comparison.
* Bad, because it does not keep all threads busy, and nothing else is left to run beside it.

## More Information

Measured on 2026-12-27 on the first 372 s of the film, 1080p, all six rule sets, both reports, on 16 reserved
processors, two runs each in turn:

| | Count beside the replay | Count after the analysis |
| --- | --- | --- |
| Whole check | 99.9 and 100.3 s | 103.1 and 102.9 s |
| Replay | 11.5 and 11.6 s | 8.9 and 9.0 s |
| The count | 9.3 and 9.8 s | 5.6 and 5.8 s |
| Most memory during the replay | 2.49 and 2.49 GiB | 1.96 and 1.99 GiB |
| Most memory of the whole check | 3.59 and 3.62 GiB | 3.61 and 3.62 GiB |

The reports were the same. In the whole film the replay takes 80 s, so the count is over long before it. That
film has not been checked with this change yet.

Look at this again when the replay gets shorter than the count, or when it holds more memory at its start.
