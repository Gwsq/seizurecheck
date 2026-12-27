//! Checks files with the allocator of the released Linux programs and sees when it gives freed
//! memory back at once: only while the patterns are replayed. `release.yml` runs it, because only a
//! release builds for musl.
#![cfg(target_env = "musl")]

#[path = "../src/allocator.rs"]
mod allocator;
mod support;

use std::ffi::c_long;
use std::path::Path;
use std::sync::Mutex;

use mimalloc::sys::mi_option_arena_purge_immediate_size;
use seizurecheck::{CheckOptions, Progress, check_with};
use support::{GREY, Picture, scratch, write_apng, write_two_bursts_of_stripes};

/// The size in KiB from which on mimalloc gives a block back at once.
fn at_once_from() -> c_long {
    mimalloc::option_get(mi_option_arena_purge_immediate_size)
}

/// Notes each step and pass that starts while every block goes back at once.
#[derive(Default)]
struct AtOnce(Mutex<Vec<String>>);

impl Progress for AtOnce {
    fn step(&self, stage: &str, _: u64) {
        if at_once_from() == 0 {
            let mut stages = self.0.lock().expect("no panic while it is held");
            stages.push(stage.to_owned());
        }
    }

    fn pass(&self, stage: &str, _: Option<u64>, _: u64) {
        self.step(stage, 0);
    }
}

/// Checks `file` as the command does and gives what ran while memory went back at once, and the HTML
/// report.
fn checked(file: &Path, threads: usize) -> (Vec<String>, String) {
    let mut options = CheckOptions::default();
    options.memory = Some(1_000_000_000);
    options.threads = threads.try_into().expect("not 0");
    options.give_back_at_once = Some(allocator::give_back_at_once);
    let steps = AtOnce::default();
    let html = check_with(file, &options, &steps, |checked| {
        let mut html = Vec::new();
        checked.html().expect("a report")(&mut html).expect("it is written");
        String::from_utf8(html).expect("text")
    })
    .expect("a verdict");
    (steps.0.into_inner().expect("no panic"), html)
}

// One test, as the option is for the whole process.
#[test]
fn only_the_replay_gives_memory_back_at_once() {
    allocator::configure();
    let waits = at_once_from();
    assert!(waits > 1024 * 1024, "even a block of 1 GiB waits: {waits}");
    let directory = scratch("only_the_replay_gives_memory_back_at_once");
    let striped = directory.join("stripes.apng");
    write_two_bursts_of_stripes(&striped);
    let plain = directory.join("grey.apng");
    let grey = Picture::filled(128, 64, GREY);
    write_apng(&plain, 20, [&grey; 40].into_iter());

    let mut reports = Vec::new();
    // 8 threads replay in parallel, 4 one stretch after the other, and one thread measures every
    // frame in detail at once.
    for (threads, replays) in [
        (8, &["parallel replay including retries"][..]),
        (4, &["detailed replay"]),
        (1, &[]),
    ] {
        let (at_once, html) = checked(&striped, threads);
        assert_eq!(at_once, replays, "{threads} threads");
        assert_eq!(at_once_from(), waits, "{threads} threads");
        reports.push(html);
    }
    assert!(
        reports.iter().all(|html| *html == reports[0]),
        "the reports are the same"
    );
    let (at_once, _) = checked(&plain, 8);
    assert!(at_once.is_empty(), "no replay: {at_once:?}");
}
