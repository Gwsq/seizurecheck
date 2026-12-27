//! Checks files with the allocator of the released Linux programs and sees when it gives freed
//! memory back at once: only while the patterns are replayed.
#![cfg(target_env = "musl")]

mod support;

use std::ffi::c_long;
use std::num::NonZeroUsize;
use std::path::Path;
use std::sync::Mutex;

use mimalloc::sys::mi_option_arena_purge_immediate_size as FROM_KIB;
use seizurecheck::{CheckOptions, Progress, check_with};
use support::{BLACK, GREY, Picture, WHITE, scratch, write_apng};

#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// The value the program sets, so that every block waits for the delay.
const ALL_WAIT: c_long = 4 * 1024 * 1024;

/// Notes each step with the value of the option at that moment.
#[derive(Default)]
struct Steps(Mutex<Vec<(String, c_long)>>);

impl Steps {
    fn note(&self, stage: &str) {
        let mut steps = self.0.lock().expect("no panic while it is held");
        steps.push((stage.to_owned(), mimalloc::option_get(FROM_KIB)));
    }
}

impl Progress for Steps {
    fn pass(&self, stage: &str, _: Option<u64>, _: u64) {
        self.note(stage);
    }

    fn step(&self, stage: &str, _: u64) {
        self.note(stage);
    }
}

/// Checks `file` and gives the steps and the HTML report.
fn checked(file: &Path, threads: usize) -> (Vec<(String, c_long)>, String) {
    let mut options = CheckOptions::default();
    // With little free memory the check measures every frame in detail at once, and no replay follows.
    options.memory = Some(1_000_000_000);
    options.threads = NonZeroUsize::new(threads).expect("not 0");
    let steps = Steps::default();
    let html = check_with(file, &options, &steps, |checked| {
        let mut html = Vec::new();
        checked.html().expect("a report")(&mut html).expect("it is written");
        String::from_utf8(html).expect("text")
    })
    .expect("a verdict");
    (steps.0.into_inner().expect("no panic"), html)
}

/// The steps with memory given back at once.
fn at_once(steps: &[(String, c_long)]) -> Vec<&str> {
    let at_once = steps.iter().filter(|(_, from)| *from == 0);
    at_once.map(|(stage, _)| stage.as_str()).collect()
}

/// How often the value differs from the step before, from the value the program sets on.
fn changes(steps: &[(String, c_long)]) -> usize {
    let mut before = ALL_WAIT;
    steps
        .iter()
        .filter(|(_, from)| std::mem::replace(&mut before, *from) != *from)
        .count()
}

// One test, as the option is for the whole process.
#[test]
fn only_the_replay_gives_memory_back_at_once() {
    mimalloc::option_set(FROM_KIB, ALL_WAIT);
    let directory = scratch("only_the_replay_gives_memory_back_at_once");
    let grey = Picture::filled(128, 64, GREY);
    // Stripes that move, twice and far apart: the frames kept in memory do not cover them, so they
    // are read again from the file.
    let stripes: Vec<Picture> = (0..6)
        .map(|step| {
            (0..18).fold(Picture::filled(128, 64, WHITE), |picture, stripe| {
                let left = (stripe * 8_u32).saturating_sub(step * 2);
                let right = (stripe * 8 + 4).saturating_sub(step * 2).min(128);
                picture.with_rectangle((left.min(right), 0, right - left.min(right), 64), BLACK)
            })
        })
        .collect();
    let striped = directory.join("stripes-far-apart.apng");
    let pictures: Vec<&Picture> = (0..950)
        .map(|frame| match frame {
            300..355 | 875..930 => &stripes[frame % 6],
            _ => &grey,
        })
        .collect();
    write_apng(&striped, 24, pictures.into_iter());
    let plain = directory.join("grey.apng");
    write_apng(&plain, 20, [&grey; 40].into_iter());

    // Twice in one process: the second first pass finds the value of the program again. 8 threads
    // replay in parallel, 4 one stretch after the other.
    let mut reports = Vec::new();
    for (threads, replay) in [
        (8, "parallel replay including retries"),
        (8, "parallel replay including retries"),
        (4, "detailed replay"),
    ] {
        let (steps, html) = checked(&striped, threads);
        assert_eq!(at_once(&steps), [replay], "{threads} threads: {steps:?}");
        assert_eq!(changes(&steps), 2, "there and back: {steps:?}");
        assert_eq!(mimalloc::option_get(FROM_KIB), ALL_WAIT);
        reports.push(html);
    }

    // Neither one thread nor a video without stripes has a replay.
    let (steps, html) = checked(&striped, 1);
    assert_eq!(changes(&steps), 0, "no replay: {steps:?}");
    reports.push(html);
    assert!(
        reports.iter().all(|html| *html == reports[0]),
        "the reports are the same"
    );
    let (steps, _) = checked(&plain, 8);
    assert_eq!(changes(&steps), 0, "no replay: {steps:?}");
}
