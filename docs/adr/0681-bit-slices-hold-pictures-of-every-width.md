---
status: accepted
date: 2026-12-26
decision-makers: ["implementing coding agent, under martinfrancois's instruction to implement the issues of the milestones up to 1.0.0"]
consulted: []
informed: [martinfrancois, Future maintainers and coding agents working on this repository]
---

# Bit slices hold pictures of every width

## Context and Problem Statement

[ADR 0680](0680-groups-of-frames-count-windows-of-up-to-44-frames-in-bit-slices.md) lets groups of
frames count the window of a video at 30 frames per second in bit slices, but only where the width of
the picture is a multiple of 64. Upright phone video is 1,080 or 720 pixels wide, so its frames were
still analysed alone from the second second on
([issue 1100](https://github.com/martinfrancois/seizurecheck/issues/1100)). How can groups count such
a picture too?

## Decision Drivers

* Every report stays the same byte for byte.
* Video at 24 and 25 frames per second must not get slower.
* The change stays small enough to check every place that reads the counts.

## Considered Options

* Let the blocks of 64 pixels run on from one row into the next
* Fill up each row to a whole block
* Keep the packed runs and read the starts they have spilled too
* Keep single frames for such widths

## Decision Outcome

Chosen option: "Let the blocks of 64 pixels run on from one row into the next", because the packed
runs already number the pixels of a band of 16 rows that way, and so do the transitions the detectors
hand over. So the counting itself did not change. A band whose pixels are no multiple of 64 has one
block that is partly empty, and it is the last one. That is so at 406 and 1,078 pixels. At 1,080 and
720 all blocks are full.

This replaces the rule of ADR 0680 that bit slices need a width that is a multiple of 64. The other
rules there stay. Those that follow from this record:

- A reader that needs the pixels of a row takes them with `row_lanes`, or splits the blocks where a
  row ends. No reader may take a row for a number of whole blocks.
- At such a width, packed runs hold the count while every window of the group has at most 26 frames.
  The first longer window changes to bit slices. So nothing changes at 24 and 25 frames per second.
- The stages for WCAG 2.3.1 and Trace that run inside a group of all six rule sets still need a
  width that is a multiple of 64. At other widths these two are counted after the group, as before.

### Consequences

* Good, because a video 1,080 pixels wide at 30 frames per second takes about 38% less processor time
  with all six rule sets and 4 threads. With the Ofcom rule set alone it takes about 3% less there and
  7% less with 24 threads.
* Good, because the peak memory of that video falls by 26% with all six rule sets and by 12% with the
  Ofcom rule set alone, on 4 threads.
* Neutral, because groups are only formed with several threads. With `--threads 1` this decision
  changes nothing.
* Bad, because the fastest loop for the Ofcom rule set alone, which takes changes as bits, still needs a
  width that is a multiple of 64. That is why it gains less than all six rule sets do.
* Bad, because with the Ofcom rule set alone such a video still takes more processor time than at
  6643b6bf, the baseline of [issue 1019](https://github.com/martinfrancois/seizurecheck/issues/1019).
* Bad, because a reader of the counts that forgets the rows is right at 1,920 pixels and wrong at
  1,080. Early versions of this change dropped the rest of each row when they read the bounds, and
  stopped the check with an error where the starts for ISO 9241-391 were taken over from bit slices.

### Confirmation

`flashes_and_stripes_at_the_right_edge_count_the_same_in_batches_at_widths_of_phone_video` compares
the results of groups and of single frames at 1,080, 720, 406 and 1,078 pixels, where flashes, a red
flash and stripes reach the right edge. It fails when no group is formed at 30 frames per second. In
some of its clips a flash over an area limit ends the groups, and the starts for ISO 9241-391 are taken
over from bit slices.
`small_flashes_at_random_give_the_result_of_single_frames_at_each_length_of_the_window` does the same
for the Ofcom rule set alone, and `row_lanes_reads_each_row_across_the_blocks` checks the reading of a
row. `snapshots_of_earlier_frames_match_a_fresh_reading` reads the counts of an earlier frame of a
group at a width of 400 pixels, from packed runs and from bit slices.

Open fault: `Counter::materialize_from_bs_in` keeps the flash areas remembered per band
(`band_area_caches`) from before the bit slices. At a width that is no multiple of 64, the first
frames fill them, and frames analysed alone after the groups read old areas. Clear them there, with
a test that fails without it, before this change is merged.

Second open fault: where a band is no whole number of 64 pixel blocks, groups of several rule sets
miss or shift failures of NHK/JBA for strong flashes. Seeds and the suspected place are in
[issue 1100](https://github.com/martinfrancois/seizurecheck/issues/1100).

## Pros and Cons of the Options

### Let the blocks of 64 pixels run on from one row into the next

* Good, because recording runs, taking them off and counting them need no change.
* Good, because packed runs change to bit slices pixel by pixel in the same order.
* Bad, because a row can begin and end inside a block, so whoever reads rows has to put two blocks
  together.

### Fill up each row to a whole block

Each row begins with a block of its own, and the pixels past the right edge never count.

* Good, because a reader could go on taking a row for whole blocks.
* Bad, because the counts would number the pixels in another way than the packed runs, the
  transitions and the strengths of the relaxed tier do, and each of them would need a conversion.
* Bad, because a picture 1,080 pixels wide would hold 1,088 pixels per row.

### Keep the packed runs and read the starts they have spilled too

Beside its 26 starts, a pixel has a second word with those of 24 to 38 frames back, so both together
would hold a window of 30 frames.

* Good, because it needs no more memory than the packed runs take.
* Bad, because each count would read two words per pixel, also at 24 and 25 frames per second unless
  it had a second form.
* Bad, because the 38 frames have to hold the window and the group together. At 30 frames per second
  that leaves groups of about 9 frames, where bit slices leave about 19.

This way was not built, so its speed is not known.

### Keep single frames for such widths

* Good, because nothing can go wrong.
* Bad, because one of the most common kinds of video stays slower than it was at the baseline of
  issue 1019.

## More Information

The measurements are in
[Video at 30 frames per second](../performance.md#video-at-30-frames-per-second).
