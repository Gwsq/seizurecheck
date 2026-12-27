## ADDED Requirements

### Requirement: Frames offered after the first pass ends are refused

Once a caller ends the first pass through a Pass-1 buffer release or a post-feed replay entry
point, the analysis core SHALL refuse any frame offered afterwards with
`Pass1BuffersReleased`, classified as not about the video's content. Empty feeds and continued
replay and finishing SHALL remain allowed.

#### Scenario: Frame offered after the first pass ends or its buffers are released

- **WHEN** a caller ends the first pass through a buffer release or a post-feed replay entry point
  and then offers another frame
- **THEN** the offer and feed return `Pass1BuffersReleased`, classified as not about the video's
  content, instead of continuing with emptied flash or deferred red-share state

#### Scenario: Empty feed after the first pass ends

- **WHEN** a caller invokes `feed` with a source that offers no frames after the first pass ended
- **THEN** the empty feed succeeds and changes nothing

#### Scenario: Empty feed with end-of-feed release armed

- **WHEN** a caller arms `release_flash_on_feed_end` and invokes `feed` with a source that offers
  no frames
- **THEN** the armed flag is cleared without releasing Pass-1 buffers, and a subsequent feed still
  analyses frames normally

#### Scenario: Replay and finishing continue after release

- **WHEN** a caller releases Pass-1 buffers or starts replay, and then completes replay and calls
  `finish`
- **THEN** replay and `finish` succeed and produce the same analysis as without early release
