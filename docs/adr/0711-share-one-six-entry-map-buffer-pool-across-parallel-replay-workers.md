---
status: accepted
date: 2026-12-28
decision-makers: [implementing coding agent]
consulted: []
informed: [martinfrancois, Future maintainers and coding agents working on this repository]
---

# Share one six-entry MapBufferPool across parallel replay workers

## Context and Problem Statement

[ADR 0685](0685-bound-pass1-pattern-workers-and-replay-concurrency-for-second-memory-halving.md)
capped post-Pass-1 parallel pattern replay at three workers on 18 or more threads and left each
worker with its own `MapBufferPool` (`MAX_POOLED = 8` full-frame and `8` compact map buffers). At
1080p each full `MapPixel` buffer occupies `16.6` MiB (`2,073,600 x 8` bytes), so three separate
worker pools can retain up to `24` idle full-frame maps (`398` MiB) on top of the maps in active
use across concurrent stretches.

An earlier trial documented in
[Performance](../performance.md#pattern-replay-and-parallel-orchestration) shared one `MapBufferPool`
across workers while `Analyzer::trim_replay_spares` still called `self.map_pool.trim(max_spares)` at
every batch end. That mid-batch trim allowed one worker finishing a batch to evict warm `16.6` MiB
maps while sibling workers still needed them, adding `+1.68 M` (`+5.02%`) minor page faults and
regressing user time.

How should parallel pattern replay bound pooled `MapPixel` buffers across concurrent workers so
replay peak resident memory drops toward the `4.13` GiB full-film goal without mid-batch eviction
churn?

## Decision Drivers

* Lower parallel replay peak RSS on 1080p all-six feature-film workloads without raising peak RSS
  in the small parallel pass (`--memory 4.1GB`).
* Preserve bit-exact JSON, HTML and text reports and identical exit codes across all rule sets and
  thread counts.
* Keep minor page-fault growth small so replay elapsed time stays within budget.
* Remain effective whether replay workers measure 4-frame batches (as in
  [ADR 0685](0685-bound-pass1-pattern-workers-and-replay-concurrency-for-second-memory-halving.md))
  or smaller 2-frame batches.

## Considered Options

* Share one 6-entry MapBufferPool across parallel replay workers without mid-batch trimming
* Share one 8-entry MapBufferPool across parallel replay workers with mid-batch trim to 4
* Keep one private 8-entry MapBufferPool per replay worker

## Decision Outcome

Chosen option: "Share one 6-entry MapBufferPool across parallel replay workers without mid-batch trimming",
because it cut 1080p peak RSS on the 580-second *Dominion* passage (all six rule sets, 24 threads,
3 workers with 4-frame batches) by `194` MiB on the mean (`278` MiB on the highest of three rounds)
while adding only `+1.23%` minor page faults and lowering peak RSS in the small parallel pass
(`4.1GB`, 2 workers with 4-frame batches) as well.

This narrows
[ADR 0685](0685-bound-pass1-pattern-workers-and-replay-concurrency-for-second-memory-halving.md),
which previously gave each parallel replay worker its own 8-entry `MapBufferPool`.

1. `replay_stretches_parallel` in `crates/seizurecheck-core/src/analysis/replay.rs` allocates one
   `Arc<MapBufferPool>` constructed with `MapBufferPool::with_cap(SHARED_REPLAY_MAP_POOL_CAP)`
   where `SHARED_REPLAY_MAP_POOL_CAP = 6`, and binds every worker's fresh replay `Analyzer` and its
   `PatternDetector`s to that shared pool (dropping `map_pool` from `RecycledReplayScratch`).
2. `Analyzer::trim_replay_spares` in `crates/seizurecheck-core/src/analysis.rs` trims only
   per-photometry luminance spares (`luminance.spares` and `lum_q_spares`) and leaves `map_pool`
   governed by its own capacity bound so one worker's batch end cannot evict warm maps that sibling
   workers are about to reuse. Sequential window replay (`replay.rs`) continues to call
   `run.analyzer.map_pool.trim(2)` explicitly.
3. Six idle full-frame maps (`99.5` MiB at 1080p) plus six compact maps remain well sized for both
   4-frame batches (three workers x two photometric models = six active map consumers per batch
   wave) and 2-frame batches (the same three workers x two photometric models sharing warm buffers
   across shorter batches without per-worker hoarding).

### Consequences

* Good, because in three warmed alternating pairs on the 580-second *Dominion* passage (all six
  rule sets, 24 threads on 16 reserved processors, musl + mimalloc 3.7.2,
  `MIMALLOC_ARENA_PURGE_MULT=0`, `--memory 20GB`, 3 replay workers with 4-frame batches, equal
  8+8+8 replay pools), peak RSS (`VmHWM`) fell from `4,731.2` MiB mean (`4,860.3` MiB max) to
  `4,537.1` MiB mean (`4,582.1` MiB max), a reduction of `194.1 +/- 64.8` MiB mean (`-278.2` MiB
  max). One candidate run swapped out `88.5` MiB under concurrent machine load; conservatively
  adding 100% of that swap back still gives `-164.6` MiB mean and `-278.2` MiB max, with `0` KiB
  swap on the other five runs. Sampled replay peak fell by `168.0 +/- 44.2` MiB mean (`-204.0` MiB
  max), and Pass-1 peak was unchanged (`3,855.3` vs `3,841.0` MiB).
* Good, because in two alternating pairs on the same passage with `--memory 4.1GB` (small parallel
  pass, 2 replay workers with 4-frame batches), peak RSS fell from `3,440.2` MiB mean (`3,467.5`
  MiB max) to `3,397.3` MiB mean (`3,447.6` MiB max, `0` KiB swap on both candidate runs), a
  reduction of `42.9 +/- 23.0` MiB mean (`-19.9` MiB max).
* Good, because removing mid-batch `map_pool.trim` kept minor page-fault growth to `+0.43 M`
  (`+1.23%`), compared to `+1.68 M` (`+5.02%`) with an 8-entry shared pool trimmed mid-batch to 4.
* Good, because all paired passage runs and hosted parity checks across 1,028 test videos and 17
  public clips produced byte-identical JSON, HTML and text output and identical exit codes.
* Neutral, because the passage pairs ran beside other background work on the machine so elapsed
  wall-time measurements were not isolated; CPU work and minor page faults were recorded instead,
  and quiet full-film timing runs separately.
* Neutral, because the paired comparison above used 4-frame replay batches; with 2-frame batches in
  a combined trial build on the same 580-second passage (and on a full-film trial run), the shared
  6-entry pool remained enabled while replay peak fell to `4,124` MiB on the passage and `4,217`
  MiB on the full film.

### Confirmation

* `cargo test -p seizurecheck-core --lib -- pattern::detector::tests::map_buffer_pool_respects_cap analysis::tests::trim_replay_spares_preserves_shared_map_pool_entries`
  verifies that `MapBufferPool::with_cap(6)` bounds both full and compact maps to 6 entries and
  that `Analyzer::trim_replay_spares` does not evict shared map-pool entries (the latter fails
  without this change).
* Hosted report parity across all 1,028 test videos and 17 public clips on 1, 4 and 24 threads
  confirms zero report or exit-code differences against `exp/join-round-21`.

## Pros and Cons of the Options

### Share one 6-entry MapBufferPool across parallel replay workers without mid-batch trimming

Shares one `MapBufferPool::with_cap(6)` across all parallel replay workers and stops calling
`self.map_pool.trim(max_spares)` inside `Analyzer::trim_replay_spares`.

* Good, because it cuts 1080p 3-worker replay peak RSS by `194` MiB mean (`278` MiB max) and also
  lowers peak RSS in the 2-worker small parallel pass (`-43` MiB mean).
* Good, because sibling workers no longer evict each other's warm `16.6` MiB maps at batch
  boundaries, keeping minor page-fault growth to `+1.23%`.
* Bad, because concurrent workers contend briefly on the shared `Mutex` when checking out and
  returning maps, though each map covers a full 2M-pixel frame scan so lock frequency is low.

### Share one 8-entry MapBufferPool across parallel replay workers with mid-batch trim to 4

Shares one `MapBufferPool::with_cap(8)` while leaving `self.map_pool.trim(max_spares)` active
inside `Analyzer::trim_replay_spares`.

* Good, because it also lowers replay peak RSS (`-290` to `-410` MiB in earlier 3-worker tests).
* Bad, because mid-batch trimming from one worker's batch end evicts warm `16.6` MiB maps while
  sibling workers are mid-batch, adding `+1.68 M` (`+5.02%`) minor page faults and wider replay
  time variance.

### Keep one private 8-entry MapBufferPool per replay worker

Retains the per-worker `MapBufferPool` from
[ADR 0685](0685-bound-pass1-pattern-workers-and-replay-concurrency-for-second-memory-halving.md).

* Good, because workers never share a map-pool mutex.
* Bad, because three workers can hoard up to `24` idle `16.6` MiB full maps (`398` MiB) across
  their private pools, pushing the 24-thread all-six film replay above the `4.13` GiB target.

## More Information

* Paired measurements and rejected replay map-pool experiments (`shmap8-trim` and per-frame
  `spare_map` eviction) are recorded in [Performance](../performance.md).
* Related records:
  [ADR 0404](0404-parallel-pattern-replay-with-shared-grey-planes-and-lpt-scheduling.md),
  [ADR 0642](0642-bound-feature-film-memory-with-disk-spilled-stills-bitsliced-maps-and-allocator-tuning.md),
  [ADR 0678](0678-replay-workers-get-equal-pools-when-smaller-ones-cannot-measure-two-models-at-once.md),
  [ADR 0685](0685-bound-pass1-pattern-workers-and-replay-concurrency-for-second-memory-halving.md).
