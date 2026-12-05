//! The content of a RELOCS section, read against the section table alone (ONBF §6.1; errata A24,
//! P5 and P7).
//!
//! The reader needs no memory for the image, so it has no limit by the image's span. It is the one
//! that EXE images are read with. The boot loader places a KRN with code of its own
//! (`origin-boot-uefi`'s `place`), which relocates as it reads.

use crate::image::{Image, Section};
use crate::section::{Compression, Flags, Kind};

/// Bytes one bitmap word covers: 63 slots of 8.
const WINDOW: u64 = 63 * 8;

/// Why a RELOCS section's content is refused. Each RVA is the slot's or the address word's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelocsError {
    /// The section is not an uncompressed RELOCS.
    NotRelocs(u16),
    /// The content is not a whole number of words.
    Length(usize),
    /// The first word is a bitmap, which has no address to start from.
    BitmapFirst,
    /// A bitmap without a slot, which the greedy encoding never writes (P7).
    EmptyBitmap,
    /// An address word that is not a multiple of 8.
    Misaligned(u64),
    /// An address word below the running base, so the slots would not strictly ascend (P5).
    NotAscending(u64),
    /// An address word that the bitmap in its place would have covered (P7).
    NotGreedy(u64),
    /// An address past the last one.
    Overflow(u64),
    /// A slot whose eight bytes are not inside the content of one writable SEGMENT.
    Target(u64),
}

/// Reads `section`, a RELOCS section of `image`, and calls `slot` with each slot's RVA, in
/// ascending order. Returns how many there are.
///
/// Every rule is checked as the words are read, so `slot` has been called for the slots before an
/// error. A caller that writes reads once with a `slot` that does nothing first.
///
/// # Errors
///
/// [`RelocsError`], at the first rule the content breaks.
pub fn read_relocs(
    image: &Image<'_>,
    section: &Section<'_>,
    mut slot: impl FnMut(u64),
) -> Result<u64, RelocsError> {
    if section.entry.kind() != Kind::Relocs || section.entry.compression != Compression::None {
        return Err(RelocsError::NotRelocs(section.index));
    }
    let (words, rest) = section.stored.as_chunks::<8>();
    if !rest.is_empty() {
        return Err(RelocsError::Length(section.stored.len()));
    }
    // The content of the writable SEGMENT the last slot was in. Slots ascend, so most are there.
    let mut target = (0u64, 0u64);
    let mut count = 0u64;
    let mut take = |at: u64| -> Result<(), RelocsError> {
        let end = at.checked_add(8).ok_or(RelocsError::Overflow(at))?;
        if at < target.0 || end > target.1 {
            target = writable(image, at, end).ok_or(RelocsError::Target(at))?;
        }
        count = count.saturating_add(1);
        slot(at);
        Ok(())
    };
    // Where the next bitmap's window starts.
    let mut base: Option<u64> = None;
    for word in words {
        let word = u64::from_le_bytes(*word);
        if word & 1 == 0 {
            if !word.is_multiple_of(8) {
                return Err(RelocsError::Misaligned(word));
            }
            if let Some(base) = base {
                if word < base {
                    return Err(RelocsError::NotAscending(word));
                }
                if base.checked_add(WINDOW).is_some_and(|end| word < end) {
                    return Err(RelocsError::NotGreedy(word));
                }
            }
            take(word)?;
            base = Some(word.checked_add(8).ok_or(RelocsError::Overflow(word))?);
        } else {
            let start = base.ok_or(RelocsError::BitmapFirst)?;
            if word == 1 {
                return Err(RelocsError::EmptyBitmap);
            }
            let mut at = start;
            let mut bits = word >> 1;
            while bits != 0 {
                if bits & 1 == 1 {
                    take(at)?;
                }
                bits >>= 1;
                at = at.checked_add(8).ok_or(RelocsError::Overflow(at))?;
            }
            base = Some(
                start
                    .checked_add(WINDOW)
                    .ok_or(RelocsError::Overflow(start))?,
            );
        }
    }
    Ok(count)
}

/// The content, as `[start, end)` of RVAs, of the one SEGMENT with WRITE that holds `[at, end)`.
fn writable(image: &Image<'_>, at: u64, end: u64) -> Option<(u64, u64)> {
    image
        .sections()
        .filter(|s| s.entry.kind() == Kind::Segment && s.entry.flags.has(Flags::WRITE))
        .filter_map(|s| {
            let start = s.entry.mem_offset;
            Some((start, start.checked_add(s.entry.content_size)?))
        })
        .find(|(start, stop)| at >= *start && end <= *stop)
}
