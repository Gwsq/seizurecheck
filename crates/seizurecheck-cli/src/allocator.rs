//! The memory allocator of the Linux programs of a release. They are built for musl, whose own
//! allocator has one lock for all threads and asks the system for every block of 128 KiB or more.
//! Only the program picks it: a program that uses the library keeps its own. Why this one and its
//! settings: `docs/adr/0661-the-musl-programs-allocate-with-mimalloc.md`.

use mimalloc::MiMalloc;

#[global_allocator]
static ALLOCATOR: MiMalloc = MiMalloc;

/// The settings that differ from mimalloc's own. Freed memory goes back to the system at once. A delay
/// saves page faults but raises the peak memory. A delay of 0 holds whatever the multiplier for large
/// areas is, `arena_purge_mult`.
const SETTINGS: [(mimalloc::sys::mi_option_t, std::ffi::c_long); 1] =
    [(mimalloc::sys::mi_option_purge_delay, 0)];

/// Puts [`SETTINGS`] in force for the rest of the run. It replaces what mimalloc read from
/// `MIMALLOC_PURGE_DELAY`, so a user need not set a variable and an old one changes nothing. Call it
/// before the first analysis: mimalloc reads the settings each time it frees memory.
pub fn configure() {
    for (option, value) in SETTINGS {
        mimalloc::option_set(option, value);
    }
}
