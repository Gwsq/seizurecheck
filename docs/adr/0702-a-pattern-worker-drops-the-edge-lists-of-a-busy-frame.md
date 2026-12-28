---
status: accepted
date: 2026-12-28
decision-makers: [implementing coding agent]
consulted: []
informed: [Future maintainers of the pattern detector]
---

# A pattern worker drops the edge lists of a busy frame

## Context and Problem Statement

During the first pass, the memory of a check of a whole film climbs for minutes and falls only when
the pass ends. A count of the live blocks by the place that asked for them shows where it goes. The
search for patterns keeps a list of edges for each row, column and diagonal of the picture, about
9,000 at 1080p, and once more for the lines that two rule sets read differently. Every worker has
its own set, and [ADR 0386](0386-reuse-pattern-worker-buffers-across-frames.md) keeps it from one
frame to the next. A list never gets smaller, so that each stays as long as the busiest frame ever
made it. On *Sintel* in 1080p under all six rule sets, all lists together took 1 MiB in the first
half minute and between 206 and 302 MiB from the second minute to the end of the pass.

The undo lists of the relaxed tier behave the same way. They hold what a batch of frames overwrote,
one list for each band and tier, and went from 11 to 61 MiB.

The exact search is a third case. Few frames need it, but its chains take about 70 MiB for each of
the two sets that search at once, and they stayed from the first such frame to the end of the pass.

When should these buffers give their memory back?

## Decision Drivers

* The verdicts and both reports stay the same, whatever the number of threads.
* A busy scene must not keep its memory for the rest of the film.
* Filling new lists for every frame would cost time in the scenes that already take longest.

## Considered Options

* Drop lists above 8 MiB every 16 frames and when a worker runs out of work
* The same above 2 MiB
* Drop them every 16 frames, whether the worker searches or waits
* Let the workers that waited least keep their lists
* Drop the lists after every frame
* Keep all edges of a direction in one buffer

## Decision Outcome

Chosen option: "Drop lists above 8 MiB every 16 frames and when a worker runs out of work", because
it ends the growth, costs the least time of the ways that do and leaves the search itself as it is.
A worker looks at the size of its lists after every 16th frame. If they have room for more than 8
MiB, it drops them, and the next frame starts with empty ones, as the first frame of every worker
does. A worker without work does the same at once. The worker that ran out of work last is the first
to work again, so that others can wait for the rest of the film.

An undo list keeps room for twice the entries of the batch before, and always for 128. Room beyond
that halves with each batch. The chains of the exact search go after 120 frames in a row without
one.

### Consequences

* Good, because the memory of the lists follows the scene.
* Bad, because in a busy scene a worker fills new lists every 16 frames, and more often if it runs
  out of work in between. TIMES
* Bad, because each worker can keep 8 MiB for the rest of the film. With 24 threads up to 17 sets of
  lists exist, so that is at most 136 MiB.
* Neutral, because during a busy scene each worker still holds the lists of its last frames. The
  thread that hands out the frames searches only when the workers fall behind. It drops its lists
  when it waited for the last frame handed out, so one set can stay longer than its scene.
* Neutral, because 16 frames, 120 frames and 128 entries are choices. No measurement makes them the
  only right ones. For the 8 MiB, only 2 and 4 MiB were tried besides.

### Confirmation

`a_worker_drops_the_edge_lists_of_a_busy_frame` and `a_worker_without_work_drops_its_edge_lists`
check when they are dropped.
`random_patterns_are_the_same_however_each_scan_reads_them` compares whole checks under all six rule
sets, half of the drawn ones with lists dropped after every frame.
`a_search_finds_the_same_after_the_edge_lists_were_dropped` searches 60 drawn frames with a worker
that keeps its lists and with one that drops them after each frame, and compares what they find.
`the_room_of_a_busy_batch_goes_with_the_calm_ones_after_it` checks the undo lists, and
`the_chains_go_after_enough_frames_without_an_exact_scan` and
`the_analysis_drops_both_sets_of_chains_after_enough_calm_frames` the chains of the exact search.

## Pros and Cons of the Options

### Drop lists above 8 MiB every 16 frames and when a worker runs out of work

A worker replaces its whole set of lists by an empty one, between two frames.

* Good, because an empty set is the state in which every worker starts, so that no search can meet
  a state it did not meet before.
* Good, because a calm scene doesn't pay: in the first half minute of *Sintel* the lists of all
  workers together took 1 MiB.
* Good, because scenes with lists of medium size keep them.

### The same above 2 MiB

Most scenes with stripes or fine detail then give their lists back.

* Good, because less memory stays with the workers.
* Bad, because workers that keep up with the video run out of work after almost every frame. The
  memory goes back to the system each time and has to be fetched again. TWO

### Drop them every 16 frames, whether the worker searches or waits

A worker that waits keeps its lists until 16 frames have come, and then another thread drops them.

* Good, because a worker that waits only for a moment fills no new lists.
* Bad, because every submitted frame has to look at the workers that wait.
* Bad, because WAIT

### Let the workers that waited least keep their lists

One, two or four workers keep them, and those that waited longer drop them at once.

* Good, because the workers that kept their lists are the first to work again.
* Bad, because KEEP

### Drop the lists after every frame

The worker gives everything back as soon as a frame is searched.

* Good, because no list outlives its frame.
* Bad, because every frame of a busy scene would ask for thousands of blocks again, also in a worker
  that has the next frame waiting.

### Keep all edges of a direction in one buffer

The lines of a direction share one buffer, each with its own stretch of it.

* Good, because a few large blocks take the place of thousands of small ones.
* Bad, because the search adds edges to many lines in turn and doesn't know how many a line will
  have. The stretches would have to move while it runs, in its innermost loop.

## More Information

FIGURES

The sizes under Context and Problem Statement come from the live blocks of a build with glibc's
allocator on a hosted runner with four processors, `--threads 24 --memory 17GB`. Blocks from 16 KiB
were counted one by one, of the smaller ones those at one address in 64. The count was a one-off and
isn't in the repository.
