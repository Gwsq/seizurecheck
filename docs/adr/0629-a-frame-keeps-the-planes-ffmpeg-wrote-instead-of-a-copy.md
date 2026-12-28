---
status: accepted
date: 2026-12-27
decision-makers: [implementing coding agent]
consulted: []
informed: [martinfrancois, Future maintainers and coding agents working on this repository]
---

# A frame keeps the planes FFmpeg wrote instead of a copy

## Context and Problem Statement

[ADR 0396](0396-native-8-bit-planar-ycbcr-frame-storage.md) stores 8-bit planar Y'CbCr in bytes, and
the decoder crate copied each picture out of FFmpeg's buffers into planes of the frame. For 1080p H.264
video the bytes on both sides are the same: FFmpeg writes rows of 1920 and 960 bytes with nothing between
them. The copy still cost about 0.6 ms of processor time per picture. A film of two hours has more than
170,000 pictures. Can a frame keep FFmpeg's picture itself, without `unsafe` code in `seizurecheck-core`
and without a risk that the samples of a frame change later?

## Decision Drivers

* The samples of a frame never change once the decoder has handed it out.
* `seizurecheck-core` stays free of `unsafe` code.
* The peak memory does not rise.

## Considered Options

* The frame holds a reference to FFmpeg's buffers where that is proven to be the same
* FFmpeg decodes into memory that seizurecheck gives it (`get_buffer2`)
* Every picture is copied

## Decision Outcome

Chosen option: "The frame holds a reference to FFmpeg's buffers where that is proven to be the same",
because it needs no code that FFmpeg calls back into, and every other picture keeps the way it had.

The planes of `Pixels::PlanarYCbCr8` are of the type `BytePlane`. It holds bytes of its own or bytes
shared with whoever wrote them, and reads like a slice in both cases. `Picture::whole_plane` in
`seizurecheck-decode` takes a further reference to FFmpeg's frame and hands out a plane only if all of
this holds:

* The plane is 8 bits deep, its samples lie side by side, and the picture has no opacity.
* A row takes exactly as many bytes as the plane is wide, so nothing lies between two rows. A picture
  that the stream crops on the left or on the right never fits.
* The stream is H.264, and every sequence parameter set that FFmpeg can hold allows whole frames only.

FFmpeg counts the references to a buffer and gives it to a new picture only when nobody holds it. The one
H.264 picture that its decoder can still write to after it returned it is a field picture whose other
field comes later (`missing_fields` in `h264_field_start` in `libavcodec/h264_slice.c`). seizurecheck
refuses such a stream before FFmpeg returns the picture
([ADR 0560](0560-an-h264-field-picture-without-the-other-field-of-its-frame-is-refused.md)). The
condition on the parameter sets is a second safeguard, which does not depend on that refusal. It counts a
set that no picture uses. It takes for granted that a set allows fields where a unit with a length holds a
start code, where a configuration record is cut short, and where seizurecheck cannot read the set. Where
FFmpeg reads a set in yet another way, it has refused the set first and logged an error, which ends the
decoding ([ADR 0080](0080-an-error-in-ffmpegs-log-ends-the-decoding.md)).

After a seek, as in the detailed replay, every picture is copied, because seizurecheck has not read every
unit before it. Other codecs keep the copy until somebody has looked at their decoders in the same way.

### Consequences

* Good, because decoding a passage of 1080p film and reading every sample takes 8 to 9% less processor
  time.
* Good, because a picture that waits for the analysis exists once and not twice while other pictures
  refer to it.
* Bad, because the memory of these frames belongs to one decoder. The next decoder of the same file
  starts with new buffers, where the pool of
  [ADR 0660](0660-a-dropped-frame-gives-its-planes-back-to-the-decoders-of-its-file.md) kept them.
* Bad, because FFmpeg frees the unused buffers of a closed decoder only when the last frame of that decoder
  is dropped. The pool of ADR 0660 keeps at most 48 planes. The parallel analysis reaches a peak of memory
  right after the last frame, while it still keeps recent frames for patterns: up to 64 at 1080p, and the
  last one of a pattern failure that is still open. It copies those first, so that the buffers of the
  decoder are freed before that peak.
* Bad, because programs that use the library and build 8-bit frames have to turn their `Vec<u8>` into a
  `BytePlane`.

### Confirmation

`a_plane_stays_where_ffmpeg_wrote_it_only_when_nothing_can_change_it_or_lie_between_its_rows` in
`crates/seizurecheck-decode/src/ffi/mod.rs` checks the length of the rows, their number and the fields.
`pictures_are_whole_frames_only_while_every_set_that_ffmpeg_can_hold_says_so` in
`crates/seizurecheck-decode/src/h264.rs` checks the condition on the parameter sets.
`frames_keep_their_samples_while_and_after_the_decoder_goes_on` in
`crates/seizurecheck-decode/tests/decode/lossless.rs` holds every frame of a video until the decoder is
gone and compares it with a copy made at once, with one and with four decoder threads. No two of them may
share memory. `no_frame_keeps_the_memory_of_the_decoder_once_every_frame_was_offered` in
`crates/seizurecheck-core/src/analysis/parallel.rs` checks that the parallel analysis lets go of it.

## Pros and Cons of the Options

### The frame holds a reference to FFmpeg's buffers where that is proven to be the same

`av_frame_ref` for each plane, dropped with the plane.

* Good, because FFmpeg keeps its own layout and its own pool.
* Bad, because the `unsafe` part rests on what FFmpeg's decoder does with a returned picture, so an
  update of FFmpeg has to be read for it.

### FFmpeg decodes into memory that seizurecheck gives it (`get_buffer2`)

A function that FFmpeg calls from its decoder threads for each picture, with planes from the pool.

* Good, because all decoders of a file could share the planes.
* Bad, because the function has to follow FFmpeg's rules for alignment and padding of each codec.
* Bad, because it is more `unsafe` code for the same saving.

### Every picture is copied

The way before.

* Good, because a frame depends on nothing outside of it.
* Bad, because the copy reads and writes 3 MB for each 1080p picture.
