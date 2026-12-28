---
status: accepted
date: 2026-12-28
decision-makers: [implementing coding agent]
consulted: []
informed: [Future maintainers of the pattern and flash detectors]
---

# Undo lists and search chains give their memory back

## Context and Problem Statement

During the first pass, the memory of a check of a whole film climbs for minutes and falls only when
the pass ends. A count of the live blocks by the place that asked for them shows buffers that grow
with the busiest scene and never get smaller. Two of them are:

* The undo lists of the relaxed tier. They hold what a batch of frames overwrote, one list for each
  band and tier. On *Sintel* in 1080p under all six rule sets they went from 11 to 61 MiB.
* The chains of the exact pattern search. Few frames need this search, but its chains take about
  70 MiB for each of the two sets that search at once, and they stayed from the first such frame to
  the end of the pass.

When should these buffers give their memory back?

## Decision Drivers

* The verdicts and both reports stay the same, whatever the number of threads.
* A busy scene must not keep its memory for the rest of the film.
* A check must not take longer.

## Considered Options

* Give the memory back once it was not needed for a while
* Give it back after every use
* Keep it to the end of the pass

## Decision Outcome

Chosen option: "Give the memory back once it was not needed for a while", because a busy scene lasts
longer than one batch or one search.

An undo list keeps room for twice the entries of the batch before, and always for 128. Room beyond
that halves with each batch. The chains go after 120 frames in a row without an exact search, and
another thread drops them.

### Consequences

* Good, because the memory of both follows the scene.
* Bad, because the first exact search after 120 other frames has to ask for its chains again.
* Neutral, because 120 frames and 128 entries are choices. No measurement makes them the only right
  ones.

### Confirmation

`the_room_of_a_busy_batch_goes_with_the_calm_ones_after_it` checks the undo lists.
`the_chains_go_after_enough_frames_without_an_exact_scan` and
`the_analysis_drops_both_sets_of_chains_after_enough_calm_frames` check the chains.

## Pros and Cons of the Options

### Give the memory back once it was not needed for a while

Each buffer has its own measure of what is needed: the last batch, or the frames since a search.

* Good, because a busy scene keeps its buffers from one frame to the next.
* Good, because an empty buffer is the state in which every check starts, so that no search or batch
  can meet a state it did not meet before.
* Bad, because each buffer needs a count of its own.

### Give it back after every use

The undo lists would go with every batch, and the chains with every search.

* Good, because nothing outlives its use.
* Bad, because a busy scene would ask for the same memory again and again.

### Keep it to the end of the pass

This is what the program did before.

* Good, because no memory is asked for twice.
* Bad, because one busy scene decides how much a whole film holds.

## More Information

FIGURES

The edge lists of the pattern workers grow in the same way and are larger, 206 to 302 MiB together
on *Sintel*. They stay as they are, because LISTS

The sizes come from the live blocks of a build with glibc's allocator on a hosted runner with four
processors, `--threads 24 --memory 17GB`. Blocks from 16 KiB were counted one by one, of the smaller
ones those at one address in 64. The count was a one-off and isn't in the repository.
