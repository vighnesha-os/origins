//! QA's driver for the alpha's package (TASKS items 258 and 302).
//!
//! It runs the tests of `docs/engineering/QA.md` on a package that was already built, as a tester
//! meets it: it unpacks the ZIP file with the system's own tools, starts the package's own start
//! file, reads the machine's screen through QEMU's monitor, reads the record, times the start, and
//! writes each test's result as passed, failed, not run or for a person, with what was seen. It
//! names every file by its SHA-256, worked out with the system's own tool (A1).
//!
//! **What it never does** (TASKS item 302's contract and its conditions C1 to C9):
//!
//! - It builds nothing: the operator runs `cargo xtask package`, and xtask never calls this tool.
//! - It uses no crate but `std`, and no first-party one: QA never judges the package with the
//!   package's own code, and it opens no VNBF code.
//! - It writes only in the folder it is given, which must lie outside every Git worktree (C7),
//!   and in a temporary folder of its own.
//! - It changes no setting of the computer (C2), and it signals only the process groups it
//!   started (C4): its own starts, and those an earlier run of it left running, which it notes in
//!   the results' folder and ends at its next run only while each is still the one it started
//!   (`leftover`).
//! - QEMU's monitor is a Unix socket in its temporary folder, never a TCP port (H1).
//! - It wakes, unlocks, clicks and photographs nothing of the person's screen. A window's size is
//!   read where macOS gives it without rights, only while the screen is on (C3; `window`).
//!
//! The command, `alpha-qa`, parses its arguments and calls [`run`]. Run by the name
//! `qemu-system-x86_64`, the same program is the stand-in for QEMU that each start puts first in
//! the start file's `PATH` (`shim`).

#![forbid(unsafe_code)]

use std::fmt;

pub mod letters;
pub mod options;
pub mod plant;
pub mod ppm;
pub mod record;
pub mod report;
pub mod screens;

#[cfg(any(target_os = "macos", target_os = "linux"))]
pub mod groups;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub mod host_checks;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub mod leftover;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub mod monitor;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub mod shim;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub mod start;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub mod system;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub mod window;

/// The product's name, in full wherever it is printed (owner item 522).
pub const PRODUCT: &str = "Intuence Operating System";

/// What went wrong, in words for the operator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(pub String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error(e.to_string())
    }
}

/// This crate's result.
pub type Result<T> = std::result::Result<T, Error>;

/// An [`Error`] with these words.
pub fn error<T>(words: impl Into<String>) -> Result<T> {
    Err(Error(words.into()))
}

/// Runs what `options` asks for, writes the results to `out` as they come, and returns the exit
/// status: 0 when every test it ran passed or is for a person, 1 when one failed or did not run,
/// and an error when the run itself could not go on.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub fn run(options: &options::Options, out: &mut dyn std::io::Write) -> Result<u8> {
    groups::run(options, out)
}

/// Off macOS and Linux the tool does nothing, and says so (C8).
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub fn run(_options: &options::Options, _out: &mut dyn std::io::Write) -> Result<u8> {
    error("alpha-qa runs on macOS and Linux only.")
}
