---
status: accepted
date: 2026-12-28
decision-makers: [implementing coding agent]
consulted: []
informed: [martinfrancois, Future maintainers and coding agents working on this repository]
---

# The replay measures two frames at a time

## Context and Problem Statement

After the full parallel pass, up to three workers read the open stretches of a video again. Each measures its frames
in batches of 4 ([ADR 0685](0685-bound-pass1-pattern-workers-and-replay-concurrency-for-second-memory-halving.md)). A
worker holds two batches at once: while the detectors take over one, the next is already being measured. With three
workers that is up to 24 frames in work.

The replay sets the peak memory of a whole film under all six rule sets, about 5 GiB. A recording of every allocation
by place, on two made-up videos of 1080p with four open stretches, showed what is live at the highest moment of the
replay. The largest group belongs to the frames in work: their brightness for the two photometric models (380 and
396 MiB of 2,167 and 2,557 MiB), their pattern maps (364 and 206 MiB), the direction planes measured from them (190 and
253 MiB) and their grey codes (89 and 111 MiB). How many frames should a batch have?

## Decision Drivers

* The peak memory of a film falls.
* The reports stay the same byte for byte.
* The replay takes about as long as before.

## Considered Options

* Batches of 2 frames
* Batches of 3 frames
* Batches of 4 frames, as before
* Fewer decoded frames waiting for a worker

## Decision Outcome

Chosen option: "Batches of 2 frames", because it is the only one that lowered the peak clearly on both videos.

`REPLAY_BATCH_FRAMES` in `crates/seizurecheck-core/src/analysis/replay.rs` is 2. It holds for every number of threads
and workers. Videos whose frames are measured one at a time, those with more than 8 bits per sample or more than
2,100,000 pixels, are not affected. The conditions for equal pools
([ADR 0678](0678-replay-workers-get-equal-pools-when-smaller-ones-cannot-measure-two-models-at-once.md)) don't depend
on the size of a batch and stay.

### Consequences

* Good, because the peak of the replay fell by 235 MiB (11%) and by 378 MiB (23%) on the two videos.
* Bad, because the replay took 1 to 2 s longer there, 3 to 5%. A batch of 2 gives the threads of a worker fewer
  frames to share, and the two halves of a step wait for each other twice as often.
* Neutral, because after the small parallel pass the replay uses the same batches, and it wasn't measured there.

### Confirmation

`a_replay_worker_measures_a_frame_as_soon_as_the_next_one_arrives` in the tests of `analysis/replay.rs` counts the
frames that a worker keeps for the next one, and compares the results with an analysis in one pass. It fails with batches
of 3 or 4.

## Pros and Cons of the Options

### Batches of 2 frames

A worker measures as soon as it has two frames and holds up to 4.

* Good, because the peak falls most.
* Bad, because the replay takes a little longer.

### Batches of 3 frames

A worker holds up to 6 frames.

* Bad, because the peak stayed within 33 MiB of that of batches of 4 on both videos, and the replay took 2 to 3 s
  longer. Why 3 saves so little is not known.

### Batches of 4 frames, as before

* Good, because the replay is fastest.
* Bad, because up to 24 frames are in work at once.

### Fewer decoded frames waiting for a worker

At most 4 decoded frames wait for each worker instead of 8.

* Neutral, because time and peak didn't change on the two videos: 2,233 and 1,641 MiB against 2,235 and 1,635 MiB.

## More Information

Measured on 2026-12-28 on GitHub's runners with 4 processors: 24 program threads, all six rule sets, both reports, a
trial build (musl, mimalloc 3.7.2) that reads the size of a batch from the environment and also holds other changes
planned for 1.0.0. The videos last 106 seconds. One has a still background of blocks with stripes, the other a moving
test picture, and stripes move over both in four stretches. Peak memory was read five times a second. All checks of
a video gave the same reports. The order was not alternated.

| Video | Batch | Highest peak of the replay | Replay |
| --- | ---: | ---: | ---: |
| Moving test picture | 4 | 2,238 / 2,235 MiB | 43.2 / 43.2 s |
| | 3 | 2,225 / 2,202 MiB | 45.0 / 46.0 s |
| | **2** | 2,002 MiB | 45.2 s |
| Still background | 4 | 1,618 / 1,640 MiB | 29.4 / 29.2 s |
| | 3 | 1,623 / 1,625 MiB | 31.6 / 32.0 s |
| | **2** | 1,251 MiB | 30.4 s |

Look at it again when the number of workers changes or when the memory a frame takes in the replay changes much.
