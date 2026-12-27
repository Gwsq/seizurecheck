//! Checks files with the allocator of the released Linux programs and sees when it gives freed
//! memory back at once: always, except in the full parallel pass and its replay of the patterns, and
//! in the first pass of the small one.
//! `release.yml` runs it, because only a release builds for musl.
#![cfg(target_env = "musl")]

#[path = "../src/allocator.rs"]
mod allocator;
mod support;

use std::ffi::c_long;
use std::sync::Mutex;

use mimalloc::sys::mi_option_arena_purge_immediate_size;
use seizurecheck::{CheckOptions, Progress, check_with};
use support::{scratch, write_two_bursts_of_stripes};

/// The size in KiB from which on mimalloc gives a block back at once.
fn at_once_from() -> c_long {
    mimalloc::option_get(mi_option_arena_purge_immediate_size)
}

/// Notes each pass over the frames and whether every block goes back at once when it starts.
#[derive(Default)]
struct Passes(Mutex<Vec<(String, bool)>>);

impl Progress for Passes {
    fn pass(&self, stage: &str, _: Option<u64>, _: u64) {
        let mut passes = self.0.lock().expect("no panic while it is held");
        passes.push((stage.to_owned(), at_once_from() == 0));
    }
}

// One test, as the option is for the whole process.
#[test]
fn freed_memory_waits_in_the_replay_only_after_the_full_parallel_pass() {
    allocator::configure();
    let waits = at_once_from();
    assert!(waits > 1024 * 1024, "even a block of 1 GiB waits: {waits}");
    let path = scratch("release-allocator").join("stripes.apng");
    write_two_bursts_of_stripes(&path);

    let mut reports = Vec::new();
    // What chooses the pass by the memory: `the_memory_chooses_the_pass_over_a_small_clip` in run.rs.
    // 8 threads replay in parallel, 4 one stretch after the other, and one thread measures every frame
    // in detail at once.
    for (case, threads, memory, replay, waits_in_the_replay) in [
        (
            "full parallel pass",
            8,
            1_000_000_000,
            Some("parallel replay including retries"),
            true,
        ),
        (
            "the same on 4 threads",
            4,
            1_000_000_000,
            Some("detailed replay"),
            true,
        ),
        (
            "small parallel pass",
            8,
            250_000_000,
            Some("parallel replay including retries"),
            false,
        ),
        ("one pass", 1, 1_000_000_000, None, false),
    ] {
        let mut options = CheckOptions::default();
        options.memory = Some(memory);
        options.threads = threads.try_into().expect("not 0");
        options.give_back_at_once = Some(allocator::give_back_at_once);
        let passes = Passes::default();
        let html = check_with(&path, &options, &passes, |checked| {
            let mut html = Vec::new();
            checked.html().expect("a report")(&mut html).expect("it is written");
            html
        });

        let passes = passes.0.into_inner().expect("no panic");
        let (first, after) = passes.split_first().expect("a first pass");
        assert_eq!(*first, ("analysing".to_owned(), replay.is_none()), "{case}");
        assert!(
            after.iter().all(|(stage, at_once)| {
                *at_once != (waits_in_the_replay && stage.contains("replay"))
            }),
            "{case}: {after:?}"
        );
        let replayed = after.iter().find(|(stage, _)| stage.contains("replay"));
        assert_eq!(replayed.map(|(stage, _)| &**stage), replay, "{case}");
        assert_eq!(at_once_from(), waits, "{case}: at the end");
        reports.push(html.expect("a verdict"));
    }
    assert!(
        reports.iter().all(|html| *html == reports[0]),
        "the reports are the same"
    );
}
