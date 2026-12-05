//! The state of one page of a sealed mapping (ADR-0005 K5 and K6; TASKS item 244), tested on the
//! host: which page of which image it is, whether it may be executed, and whether it has been
//! entered into the page tables.
//!
//! A map of a sealed image enters no page. The first touch of a page checks it, with no lock held
//! and interrupts on, and then asks the record again, under the space's lock, whether it is still
//! that page and not entered yet ([`SealedPage::enter`]). So the check can be raced by anything the
//! space's other threads do:
//!
//! - **Touches of one page at once** may each check it. One enters it, and the others find it there.
//!   Checking more than once changes nothing: the page cannot change.
//! - **An unmap** takes the record first, and the entry finds none.
//! - **A reduction** changes the record first, entered or not, and a page entered afterwards has
//!   what the record says then.
//! - **Another mapping at the same address** is another image or another page of it, and the entry
//!   finds that this is not the page it checked.
//!
//! A page that was entered leaves the tables only with its record.
#![forbid(unsafe_code)]

use core::sync::atomic::{AtomicU64, Ordering};

use origin_paging::Access;

/// One page of a mapping of a sealed image `I`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SealedPage<I> {
    /// The image.
    pub image: I,
    /// Which of its pages.
    pub page: u32,
    /// Whether the page may be executed. It is never writable.
    pub execute: bool,
    /// Whether the page is in the page tables.
    pub entered: bool,
}

/// What entering a page that was checked came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub enum Enter {
    /// The caller puts it into the tables, now, with this access.
    Now(Access),
    /// It is there: another touch of it was faster.
    There,
    /// The record is of something else by now.
    Gone,
}

impl<I: Copy + PartialEq> SealedPage<I> {
    /// Page `page` of `image`, not entered.
    pub const fn new(image: I, page: u32, execute: bool) -> Self {
        Self {
            image,
            page,
            execute,
            entered: false,
        }
    }

    /// What its entry in the tables allows.
    pub const fn access(&self) -> Access {
        if self.execute {
            Access::ReadExecute
        } else {
            Access::Read
        }
    }

    /// Records that page `page` of `image`, which the caller has checked, is entered, if this is
    /// still that page and it is not in yet.
    pub fn enter(&mut self, image: I, page: u32) -> Enter {
        if self.image != image || self.page != page {
            return Enter::Gone;
        }
        if core::mem::replace(&mut self.entered, true) {
            return Enter::There;
        }
        Enter::Now(self.access())
    }

    /// Whether a change of permissions to `access` only takes something away from this page. A
    /// sealed page is never made writable or executable afterwards, whoever asks (K6).
    pub const fn may_become(&self, access: Access) -> bool {
        match access {
            Access::Read => true,
            Access::ReadExecute => self.execute,
            Access::ReadWrite => false,
        }
    }
}

/// Some of an image's pages, one bit each: those that were found right, or those that were not. With
/// both, a page is hashed by the touches that find it in neither, which is one in a boot, whoever maps it
/// and however often, unless touches of it meet: then each of those hashes it.
#[derive(Debug)]
pub struct PageSet<const WORDS: usize>([AtomicU64; WORDS]);

impl<const WORDS: usize> PageSet<WORDS> {
    /// How many pages it has bits for.
    pub const PAGES: usize = WORDS * 64;

    /// None yet.
    pub const fn new() -> Self {
        Self([const { AtomicU64::new(0) }; WORDS])
    }

    /// Whether page `page` is one of them. A page it has no bit for never is.
    pub fn has(&self, page: u32) -> bool {
        let page = page as usize;
        self.0
            .get(page / 64)
            .is_some_and(|word| word.load(Ordering::Relaxed) & (1 << (page % 64)) != 0)
    }

    /// Page `page` is one of them from now on. Returns whether it was not until now: one caller is told
    /// so for each page, however many say it at once.
    ///
    /// Relaxed: the bit guards no other memory. The page was written by the boot loader, before any
    /// thread ran, and nobody writes it since.
    pub fn add(&self, page: u32) -> bool {
        let page = page as usize;
        let bit = 1 << (page % 64);
        self.0
            .get(page / 64)
            .is_some_and(|word| word.fetch_or(bit, Ordering::Relaxed) & bit == 0)
    }

    /// How many they are.
    pub fn count(&self) -> u64 {
        self.0
            .iter()
            .map(|word| u64::from(word.load(Ordering::Relaxed).count_ones()))
            .sum()
    }
}

impl<const WORDS: usize> Default for PageSet<WORDS> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What one thread of the model does to one address, a step at a time. Each step is made under
    /// the space's lock, so the steps of two threads interleave and never overlap.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Step {
        /// The first half of a touch: which page is it, and is it in already?
        Look,
        /// The second half: the page that was looked up has been checked; enter it.
        Enter,
        /// The mapping goes, its entry with it.
        Unmap,
        /// Execute is taken away.
        Reduce,
        /// Another image is mapped there, if nothing is.
        MapOther,
    }

    /// The address: its record, and what the page tables have there (the image, the page and
    /// whether it executes).
    #[derive(Clone, Debug, Default)]
    struct Address {
        record: Option<SealedPage<u8>>,
        entry: Option<(u8, u32, bool)>,
        entries_written: u32,
    }

    const OURS: u8 = 1;
    const OTHER: u8 = 2;

    /// Runs one step. `seen` is what this thread's `Look` found.
    fn run(step: Step, address: &mut Address, seen: &mut Option<(u8, u32)>) {
        match step {
            Step::Look => {
                *seen = address
                    .record
                    .filter(|r| !r.entered)
                    .map(|r| (r.image, r.page));
            }
            Step::Enter => {
                let (Some((image, page)), Some(record)) = (*seen, &mut address.record) else {
                    return;
                };
                if let Enter::Now(access) = record.enter(image, page) {
                    assert!(address.entry.is_none(), "an entry is never replaced");
                    address.entry = Some((image, page, access == Access::ReadExecute));
                    address.entries_written += 1;
                }
            }
            Step::Unmap => {
                if address.record.take().is_some_and(|r| r.entered) {
                    assert!(address.entry.take().is_some());
                }
            }
            Step::Reduce => {
                if let Some(record) = &mut address.record {
                    assert!(record.may_become(Access::Read));
                    record.execute = false;
                    if let Some((.., execute)) = &mut address.entry {
                        *execute = false;
                    }
                }
            }
            Step::MapOther => {
                if address.record.is_none() {
                    address.record = Some(SealedPage::new(OTHER, 9, false));
                }
            }
        }
        // What holds after every step: the tables have exactly what an entered record says.
        let says = address
            .record
            .filter(|r| r.entered)
            .map(|r| (r.image, r.page, r.execute));
        assert_eq!(says, address.entry);
    }

    /// Every way the steps of `a` and `b` can interleave, run from a fresh mapping of our page, and
    /// `done` told of each end.
    fn every_order(a: &[Step], b: &[Step], done: &mut dyn FnMut(&Address)) {
        fn go(
            a: &[Step],
            b: &[Step],
            address: &Address,
            seen: [Option<(u8, u32)>; 2],
            done: &mut dyn FnMut(&Address),
        ) {
            if a.is_empty() && b.is_empty() {
                done(address);
            }
            for who in 0..2 {
                let (mut rest, mut now, mut seen) = ([a, b], address.clone(), seen);
                if let Some((&step, after)) = rest[who].split_first() {
                    rest[who] = after;
                    run(step, &mut now, &mut seen[who]);
                    go(rest[0], rest[1], &now, seen, done);
                }
            }
        }
        let start = Address {
            record: Some(SealedPage::new(OURS, 4, true)),
            ..Address::default()
        };
        go(a, b, &start, [None; 2], done);
    }

    /// Two touches of one page: in every order it is entered once, and the second finds it there.
    #[test]
    fn two_touches_at_once_enter_the_page_once() {
        let touch = [Step::Look, Step::Enter];
        let mut orders = 0;
        every_order(&touch, &touch, &mut |end| {
            orders += 1;
            assert_eq!(end.entry, Some((OURS, 4, true)));
            assert_eq!(end.entries_written, 1);
        });
        assert_eq!(orders, 6);
    }

    /// A touch against an unmap, and against an unmap with another image mapped in its place: no
    /// order leaves an entry without its record, nor one of the page that was checked where the
    /// other image is now.
    #[test]
    fn a_touch_never_enters_a_page_that_is_gone() {
        let touch = [Step::Look, Step::Enter];
        every_order(&touch, &[Step::Unmap], &mut |end| {
            assert!(end.record.is_none() && end.entry.is_none());
        });
        every_order(&touch, &[Step::Unmap, Step::MapOther], &mut |end| {
            assert!(end.record.is_some_and(|r| r.image == OTHER));
            assert!(end.entry.is_none_or(|(image, ..)| image == OTHER));
        });
    }

    /// Execute that was taken away is away, whether the page was entered before or after.
    #[test]
    fn a_page_entered_after_a_reduction_has_what_is_left() {
        let touch = [Step::Look, Step::Enter];
        let mut orders = 0;
        every_order(&touch, &[Step::Reduce], &mut |end| {
            orders += 1;
            assert_eq!(end.entry, Some((OURS, 4, false)));
        });
        assert_eq!(orders, 3);
    }

    #[test]
    fn a_page_of_another_image_or_another_page_is_not_the_one_checked() {
        let mut record = SealedPage::new(OURS, 4, false);
        assert_eq!(record.enter(OTHER, 4), Enter::Gone);
        assert_eq!(record.enter(OURS, 5), Enter::Gone);
        assert!(!record.entered);
        assert_eq!(record.enter(OURS, 4), Enter::Now(Access::Read));
        assert_eq!(record.enter(OURS, 4), Enter::There);
        assert_eq!(record.enter(OTHER, 4), Enter::Gone);
    }

    /// Nothing is ever given to a sealed page after it was mapped, and write never.
    #[test]
    fn a_sealed_page_only_loses() {
        for (execute, access, may) in [
            (false, Access::Read, true),
            (false, Access::ReadExecute, false),
            (false, Access::ReadWrite, false),
            (true, Access::Read, true),
            (true, Access::ReadExecute, true),
            (true, Access::ReadWrite, false),
        ] {
            let page = SealedPage::new(OURS, 0, execute);
            assert_eq!(page.may_become(access), may, "{execute} {access:?}");
        }
    }

    #[test]
    fn each_page_has_a_bit_of_its_own_and_those_past_the_last_have_none() {
        let set = PageSet::<2>::new();
        assert_eq!(PageSet::<2>::PAGES, 128);
        assert_eq!(set.count(), 0);
        for page in [0, 63, 64, 127] {
            assert!(!set.has(page));
            assert!(set.add(page), "{page} is new");
            assert!(!set.add(page), "{page} is there");
            assert!(set.has(page));
        }
        let there: Vec<u32> = (0..200).filter(|&page| set.has(page)).collect();
        assert_eq!(there, [0, 63, 64, 127]);
        assert!(!set.add(128) && !set.add(u32::MAX));
        assert!(!set.has(128) && !set.has(u32::MAX));
        assert_eq!(set.count(), 4);
    }
}
