---
status: accepted
date: 2026-12-27
decision-makers: [implementing coding agent]
consulted: []
informed: [martinfrancois, Future maintainers and coding agents working on this repository]
---

# The red of a batch is worked out beside its counts

## Context and Problem Statement

A check under all six rule sets takes frames in batches. The counts of a batch run on all threads, beside
the first steps of the next batch. Then one thread commits the batch, frame by frame, and most others
have nothing to do.

Part of the commit was the red share that is settled later
([ADR 0403](0403-lazy-red-share-certification-for-whole-frame-cohorts.md)). For each frame it put the
red pixels of the bands together into one mask and counted the pixels that are red in some but not all
frames of the counting window. On ten one-minute passages of a feature film in HD this took 0.53 s of
the 2.59 s in which only that thread worked. After every frame, the online certification reads what was
recorded up to that frame. How can this work leave the commit without changing what the certification
sees?

## Decision Drivers

* The certification decides the same at every frame, and every report stays the same.
* No more than a few masks of memory on top.
* A batch can end early, or stop collecting frames in its middle.

## Considered Options

* Work out ahead what depends only on the red of the frames, and record in the commit
* Record the whole batch ahead
* Leave it in the commit

## Decision Outcome

Chosen option: "Work out ahead what depends only on the red of the frames, and record in the commit",
because it moves nearly all of the time and none of the decisions.

* `LazyRedShare::prepare_batch` runs beside the counts of its batch. For each frame it makes the mask,
  the bound on the pixels that can change, and for rule sets with a window where these pixels are. Today
  no rule set with a window settles its red share later.
* The union of the masks in the window, `RedUnion`, runs ahead with it. Only the recording of frames
  reads it.
* `record_frame` still runs in the commit, in the order of the frames. It takes the values of its frame.
  Only then do the mask, the bounds and the candidates become visible to the certification.
* If the values belong to another frame, or frames are no longer collected, they are thrown away. The
  union starts again from the recorded masks, and the frame is worked out in the commit.
* Nothing is prepared when the buffers for masks could reach their limit within the batch. There the
  order in which frames take and give back buffers decides which masks are left out. At 1080p the limit
  is 258 buffers and in 4K it is 64, so in 4K the commit does the work as before. A counting window also
  holds more frames at a higher frame rate, so at 1080p and 60 frames per second many batches are not
  prepared either.

### Consequences

* Good, because the thread that commits has less to do while the others wait.
* Good, because a buffer is now cleared when it is used again, which is mostly beside the counts too.
* Bad, because a batch of 20 frames holds up to 20 masks more for each red share that is settled later,
  5 MB at 1080p. A check has at most two of them.
* Bad, because the same frame can be worked out in two places. Both call the same functions.

### Confirmation

`prepared_batches_record_what_single_frames_record` records random frames with and without prepared
batches and compares after every frame all that the certification can read. It covers values that are
thrown away in the middle of a batch, frames that are not collected, few buffers, and windows.
`a_check_gives_the_same_with_prepared_red_and_without` compares whole checks with 4, 7 and 24 threads.
Below 4 threads no red share is settled later.

## Pros and Cons of the Options

### Record the whole batch ahead

The whole of `record_frame` runs beside the counts, for all frames of the batch.

* Good, because nothing has to be handed over.
* Bad, because the certification would see candidates of later frames and miss masks that these have
  pushed out. It could then settle other frames than before.
* Bad, because recording also needs the red failure of the frame and the time from which flashes merge,
  and both exist only in the commit.

### Leave it in the commit

The commit works out the red of each frame when it records it, as before.

* Good, because there is one order of events.
* Bad, because the other threads wait for it.

## More Information

Look at this again when the counts of a batch no longer keep all threads busy, or when the certification
moves out of the commit.
