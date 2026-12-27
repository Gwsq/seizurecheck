//! The settings of the allocator are in force in the Linux programs of a release.
//!
//! Only these programs use mimalloc, and they are built for musl. The test builds the program's own
//! module for that target. It stands here because this package links no FFmpeg, whose libraries for
//! musl only a release fetches. That the program calls `configure` needs no test: the compiler
//! refuses a function that nothing calls.

#![cfg(target_env = "musl")]

#[path = "../../crates/seizurecheck-cli/src/allocator.rs"]
mod allocator;

use std::fs;
use std::hint::black_box;
use std::process::Command;

/// Smaller than the 32 MiB from which mimalloc gives a block back at once by itself.
const BLOCK: usize = 8 << 20;

/// The memory that this process holds, in bytes.
fn resident() -> usize {
    let smaps = fs::read_to_string("/proc/self/smaps_rollup").expect("Linux says what is held");
    let line = smaps.lines().find(|line| line.starts_with("Rss:"));
    let kib = line
        .and_then(|line| line.split_whitespace().nth(1))
        .expect("a figure in KiB");
    kib.parse::<usize>().expect("a number") * 1024
}

/// How much less memory the process holds once a block of [`BLOCK`] bytes is freed, without another
/// allocation in between that could give it back late.
fn given_back() -> usize {
    let block = black_box(vec![1_u8; BLOCK]);
    let held = resident();
    drop(block);
    held.saturating_sub(resident())
}

/// The environment asks for 100 s, which would show if `configure` did not replace it.
const DELAY: [(&str, &str); 2] = [
    ("MIMALLOC_PURGE_DELAY", "100000"),
    ("MIMALLOC_ARENA_PURGE_MULT", "4"),
];
const NAME: &str = "freed_memory_goes_back_at_once_whatever_the_environment_says";

#[test]
fn freed_memory_goes_back_at_once_whatever_the_environment_says() {
    if std::env::var(DELAY[0].0).is_err() {
        // mimalloc reads its variables when a process starts.
        let program = std::env::current_exe().expect("this test has a path");
        let run = Command::new(program)
            .args(["--exact", NAME, "--nocapture"])
            .envs(DELAY)
            .output();
        let run = run.expect("this test starts again");
        let text = String::from_utf8_lossy(&run.stdout) + String::from_utf8_lossy(&run.stderr);
        assert!(run.status.success() && text.contains("1 passed"), "{text}");
        return;
    }
    let before = given_back();
    assert!(
        before < BLOCK / 2,
        "mimalloc no longer waits by itself: {before} bytes went back"
    );
    allocator::configure();
    let now = given_back();
    assert!(
        now > BLOCK / 10 * 9,
        "only {now} of {BLOCK} bytes went back at once"
    );
}
