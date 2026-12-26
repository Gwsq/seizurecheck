---
status: accepted
date: 2026-12-26
decision-makers: [implementing coding agent]
consulted: []
informed: [martinfrancois, Future maintainers and coding agents working on this repository]
---

# A frame analysed alone packs the runs again

## Context and Problem Statement

Under all six rule sets the frames of a video at up to about 25 frames per second are analysed in groups.
A group keeps the runs of 64 pixels at a time in bit slices, and starts from the packed layout, in which the
runs of a pixel are bits of one word. A frame that is analysed alone needs an entry for each pixel. Until
now it unpacked the bit slices into one plane for each ring place. No group can start from there, and
nothing packed the runs again. So the first frame alone after a group ended the groups for the rest of the
file, and the frames alone used the slowest layout
([issue 1084](https://github.com/martinfrancois/seizurecheck/issues/1084)).

In which layout does a frame alone leave the runs?

## Decision Drivers

* Every result stays the same, and the runs of each pixel with it.
* Groups start again as soon as a frame can be in one.
* Clips that stay in groups lose no time.

## Considered Options

* Turn the bit slices back into the packed layout
* Pack the planes again later
* Let a frame alone work on the bit slices

## Decision Outcome

Chosen option: "Turn the bit slices back into the packed layout", because a frame alone already works on that
layout before the first group, so only the way back is new.

* `Counter::pack_from_bs_in` takes over every start of the last 39 frames, the pause, and the last
  transition of each pixel. It counts the histograms of the window again, because the bit slices keep only
  their totals.
* Two counters that share runs go on sharing them. Before, a frame alone ended that for the rest of the
  file too.
* A window of more than 26 frames does not fit the packed layout. The runs are then unpacked as before, and
  no group starts again. Groups in bit slices count windows of up to 44 frames
  ([ADR 0680](0680-groups-of-frames-count-windows-of-up-to-44-frames-in-bit-slices.md)), so above about 26
  frames per second one frame alone still ends them.
* A group that keeps each count in one word for each pixel gives every counter runs of its own first, as
  before.
* A packed counter goes to bit slices whenever it holds its whole window. Before, it also had to hold the
  starts of the 39 frames before, which a frame alone at less than 24 frames per second does not keep. No
  frame of a group looks back further than the window of its first one.

### Consequences

* Good, because groups start again after a flash, a cut or any other reason for a frame alone.
* Good, because frames alone after a group are counted in the faster layout.
* Bad, because a frame alone between two groups turns the layout twice.

### Confirmation

`batches_start_again_after_a_flash_that_ended_them` in `analysis/batch_all6.rs` fails without the change.
`runs_come_back_from_bit_slices_as_the_packed_runs_they_were` in `flash/counting/pack.rs` compares the runs
of every pixel with a counter that never changed its layout, over 170 frames with groups and frames alone
in turn. The comparison with a plain analysis in `analysis/plain.rs` and the random clips in
`analysis/batch_all6.rs` hold the results.

## Pros and Cons of the Options

### Turn the bit slices back into the packed layout

The frame alone reads the runs out of the bit slices and writes them as the bits of one word for each pixel.

* Good, because the packed layout is smaller than the planes.
* Bad, because it is one more conversion to keep right.

### Pack the planes again later

The frame alone unpacks the runs into planes as before, and a later step packs them when they fit again.

* Good, because it would also help after a window of more than 26 frames.
* Bad, because the planes hold only as many runs as the ring has places. The older ones would have to come
  from another list.
* Bad, because the frames until then use the slowest layout.

### Let a frame alone work on the bit slices

The runs stay in bit slices, and each step of a frame alone reads and writes them there.

* Good, because nothing would be converted.
* Bad, because every step that reads one pixel at a time would need a second way to read.

## More Information

This record narrows [ADR 0401](0401-all-six-band-persistent-batching-and-bit-sliced-counters.md).
