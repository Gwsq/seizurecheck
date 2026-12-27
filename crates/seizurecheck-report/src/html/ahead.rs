//! Reads and encodes the pictures of a report on other threads before the template reaches them.
//!
//! The report of a two-hour film holds gigabytes of pictures, which wait in a file. The thread that
//! writes the report spent much of its time waiting for them. Why the helpers may only be a few
//! pictures ahead:
//! `docs/adr/0672-the-pictures-of-the-html-report-are-encoded-ahead-of-the-writer.md`.

use std::fmt;
use std::io;
use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;

use askama::Template as _;
use base64::Engine as _;

use super::view::Page;
use super::{DATA_URI_PREFIX, StillData};

/// The most threads that help the one that writes.
const MOST_HELPERS: usize = 4;
/// How many encoded pictures wait for the writer at most, which bounds their memory.
const MOST_WAITING: usize = 8;

/// A picture of the page, which a helper may encode before the template prints it.
#[derive(Debug)]
pub(super) struct Picture {
    data: StillData,
    text: Mutex<Text>,
    changed: Condvar,
}

/// How far the base64 text of a picture is.
#[derive(Debug)]
enum Text {
    /// No thread has begun with it.
    Missing,
    /// A helper is encoding it.
    InWork,
    /// It waits for the writer, in a buffer of this room.
    Ready(String, Arc<Room>),
    /// The writer has been here, so no helper begins with it any more.
    Passed,
}

/// The empty buffers for encoded pictures. A helper takes one for each picture and the writer gives
/// it back, so the helpers wait while the writer is [`MOST_WAITING`] pictures behind.
#[derive(Debug)]
struct Room {
    /// `None` once the report is written.
    buffers: Mutex<Option<Vec<String>>>,
    freed: Condvar,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Room {
    /// Waits for an empty buffer. `None` once the report is written.
    fn take(&self) -> Option<String> {
        self.freed
            .wait_while(lock(&self.buffers), |buffers| {
                buffers.as_ref().is_some_and(Vec::is_empty)
            })
            .unwrap_or_else(PoisonError::into_inner)
            .as_mut()?
            .pop()
    }

    fn give_back(&self, mut buffer: String) {
        buffer.clear();
        if let Some(buffers) = lock(&self.buffers).as_mut() {
            buffers.push(buffer);
        }
        self.freed.notify_one();
    }
}

impl Picture {
    pub(super) fn new(data: StillData) -> Self {
        Self {
            data,
            text: Mutex::new(Text::Missing),
            changed: Condvar::new(),
        }
    }

    /// Encodes the picture into `buffer` for the writer. Returns the buffer when the writer was here
    /// first or the picture can't be read. The writer then reads it itself and reports the error.
    fn encode_ahead(
        &self,
        raw: &mut Vec<u8>,
        mut buffer: String,
        room: &Arc<Room>,
    ) -> Result<(), String> {
        let Some(png) = self.data.png_source() else {
            return Err(buffer);
        };
        match &mut *lock(&self.text) {
            text @ Text::Missing => *text = Text::InWork,
            _ => return Err(buffer),
        }
        let _work = Work(self);
        raw.resize(png.length(), 0);
        if png.read_at(0, raw).is_err() {
            return Err(buffer);
        }
        // Growing by itself, the buffer would end up to twice as large.
        buffer.reserve_exact(base64::encoded_len(raw.len(), true).unwrap_or(0));
        base64::engine::general_purpose::STANDARD.encode_string(&*raw, &mut buffer);
        *lock(&self.text) = Text::Ready(buffer, Arc::clone(room));
        Ok(())
    }
}

/// The work of a helper on a picture. However it ends, the writer does not wait for it any longer.
struct Work<'a>(&'a Picture);

impl Drop for Work<'_> {
    fn drop(&mut self) {
        let mut text = lock(&self.0.text);
        if matches!(*text, Text::InWork) {
            *text = Text::Missing;
        }
        drop(text);
        self.0.changed.notify_all();
    }
}

impl fmt::Display for Picture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut waits = self
            .changed
            .wait_while(lock(&self.text), |text| matches!(text, Text::InWork))
            .unwrap_or_else(PoisonError::into_inner);
        let text = std::mem::replace(&mut *waits, Text::Passed);
        drop(waits);
        let Text::Ready(base64, room) = text else {
            return self.data.fmt(f);
        };
        f.write_str(DATA_URI_PREFIX)?;
        f.write_str(&base64)?;
        room.give_back(base64);
        Ok(())
    }
}

/// Lets the helpers end once the report is written or can't be.
struct Written<'a>(&'a Room);

impl Drop for Written<'_> {
    fn drop(&mut self) {
        *lock(&self.0.buffers) = None;
        self.0.freed.notify_all();
    }
}

/// Writes `page` with the help of up to `threads` less one threads for its pictures. The bytes are
/// the same with any number, and when no thread can be started.
pub(super) fn write(
    page: &Page,
    threads: NonZeroUsize,
    writer: &mut dyn io::Write,
) -> io::Result<()> {
    let pictures: Vec<&Picture> = page.pictures().collect();
    let helpers = (threads.get() - 1).min(MOST_HELPERS).min(pictures.len());
    let room = Arc::new(Room {
        buffers: Mutex::new(Some(vec![String::new(); MOST_WAITING])),
        freed: Condvar::new(),
    });
    let next = AtomicUsize::new(0);
    let help = || {
        let mut raw = Vec::new();
        let mut unused = None;
        while let Some(picture) = pictures.get(next.fetch_add(1, Ordering::Relaxed)) {
            let Some(buffer) = unused.take().or_else(|| room.take()) else {
                return;
            };
            unused = picture.encode_ahead(&mut raw, buffer, &room).err();
        }
    };
    let written = thread::scope(|scope| {
        for _ in 0..helpers {
            // Without a thread the writer encodes the pictures itself.
            let _ = thread::Builder::new().spawn_scoped(scope, help);
        }
        let _written = Written(&room);
        page.write_into(writer)
    });
    // The page can be written again. Until then it keeps none of the texts.
    for picture in &pictures {
        let mut text = lock(&picture.text);
        let ours = match &*text {
            Text::Ready(_, of) => Arc::ptr_eq(of, &room),
            Text::Passed => true,
            Text::Missing | Text::InWork => false,
        };
        if ours {
            *text = Text::Missing;
        }
    }
    written
}

#[cfg(test)]
mod tests {
    use std::io::{self, Write};
    use std::num::{NonZeroU32, NonZeroUsize};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{Duration, Instant};

    use super::super::tests::{sample_report, time};
    use super::super::{PngSource, StillData};
    use super::{DATA_URI_PREFIX, MOST_HELPERS, MOST_WAITING};

    /// A picture of made-up bytes that counts how often it is read.
    struct Source {
        bytes: Vec<u8>,
        reads: Arc<AtomicUsize>,
        readable: bool,
    }

    impl PngSource for Source {
        fn length(&self) -> usize {
            self.bytes.len()
        }

        fn read_at(&self, offset: usize, buffer: &mut [u8]) -> io::Result<()> {
            self.reads.fetch_add(1, Ordering::SeqCst);
            if !self.readable {
                return Err(io::ErrorKind::NotFound.into());
            }
            buffer.copy_from_slice(&self.bytes[offset..offset + buffer.len()]);
            Ok(())
        }
    }

    fn pictures(count: usize, unreadable: Option<usize>) -> (Vec<StillData>, Arc<AtomicUsize>) {
        let reads = Arc::new(AtomicUsize::new(0));
        let pictures = (0..count)
            .map(|number| {
                StillData::from_png_source(Arc::new(Source {
                    bytes: (0..100 + number * 37)
                        .map(|at| (at * 31 + number * 7).to_le_bytes()[0])
                        .collect(),
                    reads: Arc::clone(&reads),
                    readable: unreadable != Some(number),
                }))
            })
            .collect();
        (pictures, reads)
    }

    type HtmlWriter = Box<dyn Fn(&mut dyn io::Write) -> io::Result<()> + Send + Sync>;

    /// The writer of a report whose failures share `pictures` out.
    fn writer(pictures: Vec<StillData>, threads: usize) -> HtmlWriter {
        let places = [
            ("rule-a", 0, 0),
            ("rule-a", 1, 48),
            ("rule-b", 0, 0),
            ("rule-b", 1, 72),
        ];
        let side = NonZeroU32::new(8).expect("non-zero");
        let stills = pictures.into_iter().enumerate().map(|(number, picture)| {
            let (rule_set, failure, frame) = places[number % places.len()];
            (
                rule_set,
                failure,
                time(frame, 24),
                side,
                side,
                None,
                picture,
            )
        });
        let threads = NonZeroUsize::new(threads).expect("a test has a thread");
        sample_report()
            .html_writer_with_still_data(stills, &[], None, threads)
            .expect("the pictures fit the report")
    }

    fn written(pictures: Vec<StillData>, threads: usize) -> Vec<u8> {
        let mut html = Vec::new();
        writer(pictures, threads)(&mut html).expect("a vector takes every byte");
        html
    }

    #[test]
    fn helpers_do_not_change_a_byte() {
        let alone = written(pictures(90, None).0, 1);
        for threads in [2, 3, 5, 24] {
            let (pictures, reads) = pictures(90, None);
            assert_eq!(written(pictures, threads), alone, "{threads} threads");
            assert_eq!(
                reads.load(Ordering::SeqCst),
                90,
                "each picture is read once"
            );
        }
    }

    #[test]
    fn a_picture_that_cannot_be_read_ends_the_report_with_an_error() {
        for threads in [1, 5] {
            let write = writer(pictures(90, Some(40)).0, threads);
            assert!(write(&mut Vec::new()).is_err(), "{threads} threads");
        }
    }

    /// Takes no more than `room` bytes, like a full disk.
    struct Disk {
        room: usize,
        holds: Vec<u8>,
    }

    impl Write for Disk {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if self.holds.len() + bytes.len() > self.room {
                return Err(io::ErrorKind::StorageFull.into());
            }
            self.holds.extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_report_is_whole_when_it_is_written_again_after_a_full_disk() {
        let alone = written(pictures(90, None).0, 1);
        let write = writer(pictures(90, None).0, 5);
        for part in [0, 10, 2, 1] {
            let room = part * alone.len() / 10;
            let holds = Vec::new();
            let full = write(&mut Disk { room, holds }).is_err();
            assert_eq!(full, part < 10, "room for {part} tenths of the report");
        }
        let mut html = Vec::new();
        write(&mut html).expect("a vector takes every byte");
        assert_eq!(html, alone);
    }

    /// Takes the beginning of the report and each picture only once the helpers stand still.
    struct Slow {
        reads: Arc<AtomicUsize>,
        /// How many pictures were read at the beginning and before each picture was taken.
        seen: Vec<usize>,
        last_wait: Instant,
    }

    impl Write for Slow {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if self.seen.is_empty() || bytes == DATA_URI_PREFIX.as_bytes() {
                let pictures_taken = self.seen.len().saturating_sub(1);
                let expected = (MOST_WAITING + pictures_taken).min(90);
                while self.reads.load(Ordering::SeqCst) < expected
                    && Instant::now() < self.last_wait
                {
                    std::thread::yield_now();
                }
                std::thread::sleep(Duration::from_millis(2));
                self.seen.push(self.reads.load(Ordering::SeqCst));
            }
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn helpers_stay_a_few_pictures_ahead_until_the_end() {
        let (pictures, reads) = pictures(90, None);
        let mut slow = Slow {
            reads,
            seen: Vec::new(),
            last_wait: Instant::now() + Duration::from_secs(30),
        };
        writer(pictures, 1 + MOST_HELPERS)(&mut slow).expect("every byte is taken");
        let expected: Vec<usize> = std::iter::once(MOST_WAITING)
            .chain((0..90).map(|taken| (MOST_WAITING + taken).min(90)))
            .collect();
        assert_eq!(slow.seen, expected);
    }
}
