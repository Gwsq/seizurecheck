# flash-analysis Specification Delta

## RENAMED Requirements

- FROM: `### Requirement: Frame numbers stop at 2^30 - 1`
- TO: `### Requirement: Frame numbers stop at 2^29 - 1`

## MODIFIED Requirements

### Requirement: Frame numbers stop at 2^29 - 1

The analysis SHALL number frames up to 2^29 - 1 and SHALL end with an error and no verdict at a
later frame, so that no frame number wraps.

#### Scenario: The last frame number

- **WHEN** a run is stored at frame 2^29 - 1
- **THEN** it keeps its frame, its direction and its mark

#### Scenario: A frame after the last frame number

- **WHEN** a frame comes after frame 2^29 - 1
- **THEN** the analysis ends with an error
