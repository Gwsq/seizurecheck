---
status: accepted
date: 2026-12-26
decision-makers: [implementing coding agent]
consulted: []
informed: [martinfrancois, Future maintainers and coding agents working on this repository]
---

# A frame analysed alone packs the runs again

## Context and Problem Statement

Under all six rule sets the frames of a video are analysed in groups where nothing forces a frame out of them.
A group keeps the runs of 64 pixels at a time in bit slices, and starts from the packed layout, in which the
runs of a pixel are bits of one word. A frame that is analysed alone needs an entry for each pixel. Until
now it unpacked the bit slices into one plane for each ring place. No group can start from there, and
nothing packed the runs again. So the first frame alone after a group ended the groups for the rest of the
file, and the frames alone used the slowest layout. Flashes near the limit lead to such a frame at some
frame rates, measured at 10, 12, 15, 20 and 26 frames per second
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

* `Counter::pack_from_bs_in` takes over every start in the counting window, the pause, and the last
  transition of each pixel. Starts before the window come along as far as the packed layout has room, which
  is up to 38 frames before the newest start of the pixel. No later window reaches those from more than 25
  frames before it. But the packed layout keeps the starts 24 and 25 frames before it in two places, and the
  next frame alone reads the second one. Without them there, the mark of a run after a pause moves to
  another run. The histograms of the window are counted again, because the bit slices keep only their totals.
* Two counters that share runs go on sharing them. Before, a frame alone ended that for the rest of the
  file too.
* Groups of the Ofcom rule set alone that went to bit slices at a higher frame rate are packed again too, once
  the rate has fallen and the window has at most 26 frames. ADR 0680 had left them without groups from
  there on.
* A window of more than 26 frames does not fit the packed layout. The runs are then unpacked as before, and
  no group starts again. Groups in bit slices count windows of up to 44 frames
  ([ADR 0680](0680-groups-of-frames-count-windows-of-up-to-44-frames-in-bit-slices.md)), so above about 26
  frames per second one frame alone still ends them
  ([issue 1106](https://github.com/martinfrancois/seizurecheck/issues/1106)).
* A group that keeps each count in one word for each pixel gives every counter runs of its own first, as
  before.
* A packed counter goes to bit slices whenever it holds its whole window. Before, it also had to hold the
  starts of the 39 frames before, which a frame alone at less than 24 frames per second does not keep. No
  frame of a group looks back further than the window of the first frame that the group counts, which can be
  one that waited.

### Consequences

* Good, because groups start again after flashes near the limit or any other reason for a frame alone.
* Good, because frames alone after a group are counted in the faster layout.
* Bad, because a frame alone between two groups turns the layout twice.

### Confirmation

`batches_start_again_after_a_flash_that_ended_them` in `analysis/batch_all6.rs` fails without the change.
`runs_come_back_from_bit_slices_as_the_packed_runs_they_were` in `flash/counting/pack.rs` compares the runs
of every pixel with a counter that never changed its layout, over 170 frames with groups and frames alone
in turn. `leaving_the_bit_slices_keeps_the_runs_of_every_counter` in `analysis/batch_all6.rs` holds the
runs of the counters against each other before and after, where two of them share only a part of theirs.
The comparison with a plain analysis in `analysis/plain.rs` and the random clips in
`analysis/batch_all6.rs` hold the results.

Processor time of the parallel pass with all six rule sets on 4 threads, five rounds before and after in
turn on one hosted machine for each clip, on 2026-12-26. The reports and exit codes were the same:

| Clip, 1920x1080 | Frames alone before | after | Before | After |
| --- | ---: | ---: | ---: | ---: |
| Big Buck Bunny, one second of flashes after 2 s, 242 frames, at 10 fps | 218 | 14 | 48.5 to 48.8 s | 29.9 to 30.1 s |
| the same at 12 fps | 214 | 17 | 60.4 to 60.7 s | 40.4 to 40.6 s |
| the same at 15 fps | 201 | 11 | 37.4 to 38.9 s | 22.6 to 22.8 s |
| the same at 20 fps | 197 | 28 | 50.8 to 51.3 s | 39.6 to 39.8 s |
| the same at 24 fps | 2 | 2 | 20.4 to 21.8 s | 20.5 to 21.8 s |
| the same at 25 fps | 2 | 2 | 22.3 to 23.3 s | 22.4 to 23.3 s |
| the same at 26 fps | 186 | 37 | 60.7 to 61.4 s | 48.7 to 49.0 s |
| red flicker at each frame, 24 fps, 45 frames | 2 | 2 | 54.4 to 55.0 s | 54.6 to 54.9 s |
| red flicker at each frame, 30 fps, 45 frames | 40 | 40 | 93.0 to 96.5 s | 54.8 to 55.8 s |

Each clip ran on another machine, so the rows can't be compared with each other. "Before" has the change of
ADR 0680. Between 23.976 and 25 frames per second the flashes don't end the groups, so nothing changes. At
30 frames per second the groups end as before, and the clip with one second of flashes gains nothing. Only a
picture that is over the limits all the time gains there, as the red flicker does. It gets no groups back
either, but its frames alone are counted in the packed layout until the window is longer than 26 frames.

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

This record narrows [ADR 0401](0401-all-six-band-persistent-batching-and-bit-sliced-counters.md) and
[ADR 0680](0680-groups-of-frames-count-windows-of-up-to-44-frames-in-bit-slices.md).
