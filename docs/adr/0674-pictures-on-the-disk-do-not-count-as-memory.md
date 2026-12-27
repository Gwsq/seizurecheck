---
status: accepted
date: 2026-12-27
decision-makers: [implementing coding agent]
consulted: []
informed: [martinfrancois, Future maintainers and coding agents working on this repository]
---

# Pictures on the disk do not count as memory

## Context and Problem Statement

The parallel analysis keeps the pictures for the HTML report while it reads the video, so that nothing
is decoded twice for them. [ADR 0393](0393-keep-thumbnails-for-the-html-report.md) lets them take the
memory that is left after reserving space for the analysis, at most 4 GiB, and drops the oldest beyond
that. A dropped picture is decoded again after the analysis.

Since [ADR 0642](0642-bound-feature-film-memory-with-disk-spilled-stills-bitsliced-maps-and-allocator-tuning.md)
the pictures wait on the disk, but the limit stayed. With all six rule sets at 1080p on 24 threads, the
analysis reserves 16.8 GB. On a computer with 20 to 21 GB free, 3 to 4 GB are left for the pictures. Those
of a two-hour film took an estimated 3.9 GB, by what the check wrote to the disk, and some were decoded
again, which took 2.5 s. With less free memory it is more. What limits the pictures on the disk?

## Decision Drivers

* No part of a video is decoded twice while its pictures have room.
* The memory stays within `--memory` and what the system can give, also when the disk fills up
  ([ADR 0605](0605-the-pictures-of-the-report-leave-a-full-disk.md)).
* A disk that fills up costs no still frame that the report had before.

## Considered Options

* No limit while they wait on the disk
* A higher limit
* The limit as it is

## Decision Outcome

Chosen option: "No limit while they wait on the disk", because the room on the disk limits them there
already: a write that fails is noticed and handled.

* Pictures count against the memory set aside for them only while they are in memory, because no folder
  took a file or because the disk filled up.
* When the disk fills up during the analysis, the oldest pictures are dropped until the others fit in
  that memory, and only then the others move there. The dropped ones are decoded again after the
  analysis, as before.
* With no memory left beside the analysis, no picture is kept while the video is read. A frame that
  waits to be scaled takes memory wherever its picture goes.

### Consequences

* Good, because the pictures of a long video are decoded once, also with little memory to spare.
* Bad, because more pictures wait on the disk, also those that no failure needs in the end. The file
  never shrinks. A disk that is nearly full fills up earlier, and other programs notice it.

### Confirmation

`pictures_on_the_disk_are_all_kept_whatever_memory_is_set_aside`,
`a_disk_that_fills_up_costs_only_the_oldest_pictures` and
`pictures_in_memory_keep_to_the_memory_set_aside` in `crates/seizurecheck-cli/src/stills.rs`, and
`pictures_dropped_on_a_full_disk_make_room_in_memory_before_the_others_move` in
`crates/seizurecheck-cli/src/waiting.rs`.

## Pros and Cons of the Options

### No limit while they wait on the disk

The store asks where the pictures are before it drops one.

* Good, because it needs no number that a longer video or a larger picture can outgrow.
* Bad, because a video with failures throughout can fill a disk. Its report, a third larger than the
  pictures in it, would do the same.

### A higher limit

The same limit with 8 GiB in place of 4.

* Good, because one number changes.
* Bad, because the memory to spare still limits it, though the pictures take none.

### The limit as it is

Pictures on the disk count against the memory that is left, at most 4 GiB.

* Good, because the file of the pictures stays below 4 GiB.
* Bad, because the film above decodes a part a second time.
