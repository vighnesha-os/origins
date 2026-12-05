//! The first touch of a page of a sealed image (ADR-0005 K5 and K6; ONBF §8.2, "pages are verified
//! when filled"; TASKS item 244). The rules are here and tested on the host; the framework's
//! `sealedpage` has those of what a touch can race with.
//!
//! - **A map of a sealed object enters no page.** So the first touch of each is a page fault. The
//!   kernel looks up whether the address is a page of a sealed image that the touch may use, compares
//!   the page with its hash in the list of the image's page hashes, enters it, and lets the thread go
//!   on. Any other fault from ring 3 is what it always was: the thread's end.
//! - **The comparison runs with interrupts on and no lock held,** on the thread's own stack, as a
//!   system call runs: it hashes 4096 bytes. [`masked`] counts each one that did not, and a boot in
//!   which any did fails its proof.
//! - **A page that is not what its hash says is not entered.** The kernel prints one line that names
//!   the image and the page, and the thread ends, with an ending of its own
//!   ([`crate::process::Ending::Damaged`]). This is the integrity fault of K6. Nothing repairs the
//!   page: that is the Package Service's, which is not built. So the kernel remembers it: each later touch
//!   of it ends its thread too, with no second comparison and no second line, however often a program is
//!   started again.
//! - **A system call that reads its caller's memory** finds pages that no touch has entered yet, so
//!   `syscall::copy_in` enters them as a touch would. The call itself never ends the thread: it fails
//!   on its ordinary path, with everything it holds given back, and `syscall::run` ends the thread on
//!   its way out to ring 3.
//! - **What this finds today** is a page changed between the boot loader's check and its first touch. A
//!   page that was found right is not compared at a later touch (`THREAT_MODEL_ADDRESS_SPACES.md` T44,
//!   open).
#![forbid(unsafe_code)]

use core::fmt;

#[cfg(target_os = "none")]
use core::fmt::Write as _;
#[cfg(target_os = "none")]
use core::sync::atomic::{AtomicU64, Ordering};

#[cfg(target_os = "none")]
use origin_frame::userspace::{Entered, UserSpace};

/// The vector of a page fault.
pub const PAGE_FAULT: u64 = 14;

/// How a program touched a page that is not in its page tables.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Touch {
    /// It read it.
    Read,
    /// It ran it.
    Execute,
}

impl Touch {
    /// What a page fault's error code says of a program's touch (Intel SDM Vol. 3A §4.7, AMD64 APM
    /// Vol. 2 §8.4.2): from ring 3, of a page that is not present, by a read or by an instruction
    /// fetch. `None` for anything else: a write, which no sealed page allows; a page that is there and
    /// refuses; a reserved bit; and whatever a later processor reports.
    pub const fn of(error: u64) -> Option<Self> {
        const USER: u64 = 1 << 2;
        const FETCH: u64 = 1 << 4;
        const USER_FETCH: u64 = USER | FETCH;
        match error {
            USER => Some(Self::Read),
            USER_FETCH => Some(Self::Execute),
            _ => None,
        }
    }

    /// Whether a page whose record says `execute` allows it.
    pub const fn is_allowed(self, execute: bool) -> bool {
        matches!(self, Self::Read) || execute
    }
}

/// A page of a sealed image that is not what its hash says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Damaged {
    /// The first eight bytes of the image's root, as the boot's line on the image shows them.
    pub root: [u8; 8],
    /// The page's number in the image.
    pub page: u32,
}

impl fmt::Display for Damaged {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "page {} of the image with root ", self.page)?;
        self.root.iter().try_for_each(|b| write!(f, "{b:02x}"))?;
        f.write_str(" is not what its hash says")
    }
}

/// What became of a touch.
#[cfg(target_os = "none")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Served {
    /// The page is there, or the address has something else by now: the program tries again.
    Again,
    /// It is the page of no sealed image, or of one that does not allow this touch.
    NotOurs,
    /// The page is not what its hash says, and was not entered.
    Damaged(Damaged),
}

/// The comparisons made at a touch. Each is counted before it is made, so that the boot proof can take a
/// page away from under one.
#[cfg(target_os = "none")]
static COMPARED: AtomicU64 = AtomicU64::new(0);

/// How many times a touch had a page compared with its hash since the kernel started: once for each page
/// touched, and once more for each other touch that found it uncompared at the same moment. What
/// [`cit`](crate::cit) compares when it takes an image into its table is not among them.
#[cfg(target_os = "none")]
pub(crate) fn compared() -> u64 {
    COMPARED.load(Ordering::Relaxed)
}

/// The comparisons made with interrupts off.
#[cfg(target_os = "none")]
static MASKED: AtomicU64 = AtomicU64::new(0);

/// How many of them were made with interrupts off, where a lock can be held and nothing preempts 4096
/// bytes of hashing: none, in a kernel that is right.
#[cfg(target_os = "none")]
pub(crate) fn masked() -> u64 {
    MASKED.load(Ordering::Relaxed)
}

/// The pages that were no longer mapped once they had been compared.
#[cfg(target_os = "none")]
static GONE: AtomicU64 = AtomicU64::new(0);

/// How many times a page was taken from its place, or another put there, while a touch of it was served:
/// it was then not entered.
#[cfg(target_os = "none")]
pub(crate) fn gone() -> u64 {
    GONE.load(Ordering::Relaxed)
}

/// Serves a program's `touch` of `addr` in `space`: enters the page, if it is one of a sealed image
/// and is what its hash says. With interrupts on and no lock held.
#[cfg(target_os = "none")]
pub(crate) fn serve(space: &UserSpace, addr: u64, touch: Touch) -> Served {
    let Some(seen) = space.sealed_at(addr) else {
        return Served::NotOurs;
    };
    if !touch.is_allowed(seen.execute) {
        return Served::NotOurs;
    }
    if seen.entered {
        // Another thread's touch of it was faster.
        return Served::Again;
    }
    let (image, page) = (seen.image, seen.page);
    if !image.is_right(page) {
        let [a, b, c, d, e, f, g, h, ..] = *image.root();
        let damaged = Damaged {
            root: [a, b, c, d, e, f, g, h],
            page,
        };
        if image.is_wrong(page) {
            return Served::Damaged(damaged);
        }
        COMPARED.fetch_add(1, Ordering::Relaxed);
        if !crate::cpu::interrupts_enabled() {
            MASKED.fetch_add(1, Ordering::Relaxed);
        }
        let right = image
            .page(page)
            .is_some_and(|bytes| crate::cit::page_is_right(image.page_hashes(), page, bytes));
        if !right {
            if image.mark_wrong(page) {
                let mut line = crate::console::Console::new();
                let _ = writeln!(
                    line,
                    "origin-kernel: code integrity: {damaged}: it is not mapped, and each thread that touches it ends"
                );
            }
            return Served::Damaged(damaged);
        }
        image.mark_right(page);
    }
    match space.enter_sealed(addr, &seen) {
        Entered::Here => Served::Again,
        Entered::Gone => {
            GONE.fetch_add(1, Ordering::Relaxed);
            Served::Again
        }
        // Not reached: the page has its bit, and the map made the tables.
        Entered::Unchecked | Entered::Broken => Served::NotOurs,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every error code up to SGX's bit 15, and some past it: only a read and a fetch, from ring 3, of
    /// a page that is not present.
    #[test]
    fn only_a_read_or_a_fetch_of_a_missing_page_is_a_first_touch() {
        let touches: std::vec::Vec<(u64, Touch)> = (0..1 << 16)
            .chain([1 << 31, 4 | 1 << 31, 4 | 1 << 63, u64::MAX])
            .filter_map(|error| Some((error, Touch::of(error)?)))
            .collect();
        // Bit 2: from ring 3. Bit 4: an instruction fetch. Bit 0, present, is clear in both.
        assert_eq!(touches, [(0b00100, Touch::Read), (0b10100, Touch::Execute)]);
    }

    #[test]
    fn a_page_that_may_not_run_is_still_read() {
        assert!(Touch::Read.is_allowed(false) && Touch::Read.is_allowed(true));
        assert!(Touch::Execute.is_allowed(true));
        assert!(!Touch::Execute.is_allowed(false));
    }

    #[test]
    fn a_damaged_page_is_named_with_its_image() {
        let damaged = Damaged {
            root: [0xA1, 0, 2, 3, 4, 5, 6, 0xFF],
            page: 17,
        };
        assert_eq!(
            std::format!("{damaged}"),
            "page 17 of the image with root a1000203040506ff is not what its hash says"
        );
    }
}
