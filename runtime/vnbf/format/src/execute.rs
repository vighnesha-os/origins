//! Which pages of a program's file may be mapped executable (ADR-0002 Amendment 8, F4).
//!
//! The Code Integrity Table names pages of a file, so the pages it lists must hold code and nothing
//! else. That is a rule of the boot loader for the images it reads, and not one of the format: an
//! EXE that breaks it is still an EXE, and [`Image::parse`] says nothing of it.

use crate::image::{Image, Section};
use crate::section::{Flags, Kind, PAGE_SIZE};

/// Why an image's pages cannot be listed: it is "not supported", for now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExecutableError {
    /// The image does not have exactly one executable SEGMENT; the value is how many.
    Segments(usize),
    /// The pages of the file that hold the executable SEGMENT hold something else too, do not
    /// begin with it, or are not all in the file.
    Shared,
    /// The SEGMENT takes more memory than its pages of the file are: the rest would be executable
    /// pages of no file, which could never be mapped.
    Memory {
        /// What the SEGMENT takes in memory, in bytes.
        memory: u64,
        /// How many bytes its pages of the file are.
        pages: u64,
    },
}

/// The pages of `image`'s file that hold its one executable SEGMENT, as an offset and a length:
/// whole pages, at least one, all inside the file, holding a byte of no other section and none of
/// the signature block.
///
/// # Errors
///
/// [`ExecutableError`], if there are no such pages.
pub fn executable_pages(image: &Image<'_>) -> Result<(u64, u64), ExecutableError> {
    let code =
        |s: &Section<'_>| s.entry.kind() == Kind::Segment && s.entry.flags.has(Flags::EXECUTE);
    // Counted by a fold rather than by `count`, which a release build checks for overflow (TASKS
    // item 22). The section table never holds `usize::MAX` entries, so the count never clamps.
    let count = image
        .sections()
        .filter(code)
        .fold(0usize, |n, _| n.saturating_add(1));
    let (Some(segment), 1) = (image.sections().find(code), count) else {
        return Err(ExecutableError::Segments(count));
    };
    let shared = ExecutableError::Shared;
    let start = segment.entry.file_offset;
    let length = segment
        .entry
        .stored_size
        .checked_next_multiple_of(PAGE_SIZE)
        .filter(|length| *length != 0)
        .ok_or(shared)?;
    let end = start.checked_add(length).ok_or(shared)?;
    let alone = |from: u64, size: u64| from >= end || from.saturating_add(size) <= start;
    let header = image.header();
    let mut others = image
        .sections()
        .filter(|s| s.index != segment.index)
        .map(|s| (s.entry.file_offset, s.entry.stored_size))
        .chain([(header.signature_block_offset, header.signature_block_size)]);
    let inside = u64::try_from(image.file_len()).is_ok_and(|file| end <= file);
    if !start.is_multiple_of(PAGE_SIZE) || !inside || others.any(|(from, size)| !alone(from, size))
    {
        return Err(shared);
    }
    if segment.entry.mem_size != length {
        return Err(ExecutableError::Memory {
            memory: segment.entry.mem_size,
            pages: length,
        });
    }
    Ok((start, length))
}
