//! Starting the other processors: the handshake between the boot processor and one application
//! processor, and the start-up slots they run from (CLAUDE.md §24 SMP start-up and the CPU
//! online/offline lifecycle; ADR-0003 K6; ADR-0008 C4 and C7 with its correction; TASKS item 250).
//!
//! The boot processor starts the APs one at a time. Each runs from a **start-up slot:** a page of
//! trampoline code and, after it, a page of its data (stack, entry and argument), below 640 KiB
//! ([`find_slots`]). An AP that misses its handshake may be slow rather than dead, and the INIT the
//! boot processor sends it may be lost (ADR-0008 C7's correction). So two things hold without it:
//! - **it does not join late.** Each start-up is settled exactly once, by a compare-and-swap
//!   from "undecided", by whichever side gets there first: the AP with its answer, or the
//!   boot processor with [`Outcome::Abandoned`] when it stops waiting. An AP whose answer
//!   comes second never joins: it halts;
//! - **it takes nothing that is another's.** Its slot is retired ([`Slots`]): no other processor
//!   is ever started from it, so whatever the late AP reads there is still its own.
//!
//! Safe code, host-tested, including the race between the two sides on real threads.
#![forbid(unsafe_code)]

use core::sync::atomic::{AtomicU64, Ordering};

use origin_boot_info::{MemoryRegion, RegionKind};

/// The size of a page, as the start-up slots count them.
const PAGE: u64 = 4096;

/// The most start-up slots a boot has. Every AP that gives no answer takes one for good, so this
/// many may, and then no further AP is started.
pub const MAX_SLOTS: usize = 4;

/// Where a start-up slot ends at the latest: 640 KiB, the end of conventional memory. A start-up
/// message names a page below 1 MiB, and what lies from here to there is the display's and the
/// firmware's.
const LOW_END: u64 = 0xA_0000;

/// Where the slots begin if they can: 64 KiB. Pages below it are taken only for slots that find no
/// place above, as a precaution only: no vendor or UEFI document read for this says that firmware
/// uses them, and nothing here has shown it. A retired slot must stay whole.
const PREFERRED: u64 = 0x1_0000;

/// The start-up slots of this boot, by the address of each one's code page; its data page follows
/// it. Found once, from the memory map, and never handed out for anything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StartSlots {
    /// The code pages in the order they are used, then zeros.
    code: [u64; MAX_SLOTS],
    count: usize,
}

impl StartSlots {
    /// The slots' code pages, in the order they are used.
    pub fn code_pages(&self) -> &[u64] {
        self.code.get(..self.count).unwrap_or(&[])
    }

    /// Both pages of each slot, as the ranges to keep from everything else.
    pub fn ranges(&self) -> impl Iterator<Item = (u64, u64)> {
        self.code_pages().iter().map(|&code| (code, 2))
    }

    /// The first address after the last slot, or 0 without one.
    fn end(&self) -> u64 {
        self.code_pages()
            .iter()
            .max()
            .map_or(0, |&code| code + 2 * PAGE)
    }

    /// Where `pages` usable pages lie together, clear of every slot and of page 0: in the first
    /// region that has them. A region that begins below 640 KiB and goes on above it may hold both.
    pub fn clear_of_them(&self, regions: &[MemoryRegion], pages: u64) -> Option<u64> {
        regions
            .iter()
            .filter(|r| r.kind == RegionKind::Usable as u32 && r.base != 0)
            .find_map(|r| {
                let end = r.base.checked_add(r.pages.checked_mul(PAGE)?)?;
                let base = r.base.max(self.end());
                (base < end && (end - base) / PAGE >= pages).then_some(base)
            })
    }
}

/// Finds up to [`MAX_SLOTS`] pairs of pages that are usable RAM and end below 640 KiB: the lowest from
/// 64 KiB up, and then, if there are fewer, the lowest below it. Page 0 is never one, so that no slot's
/// address is null.
pub fn find_slots(regions: &[MemoryRegion]) -> StartSlots {
    let usable = |page: u64| {
        regions.iter().any(|r| {
            r.kind == RegionKind::Usable as u32
                && page >= r.base
                && page + PAGE <= r.base.saturating_add(r.pages.saturating_mul(PAGE))
        })
    };
    let mut found = StartSlots {
        code: [0; MAX_SLOTS],
        count: 0,
    };
    for (from, to) in [(PREFERRED, LOW_END), (PAGE, PREFERRED)] {
        let mut page = from;
        while page + 2 * PAGE <= to {
            let Some(slot) = found.code.get_mut(found.count) else {
                return found;
            };
            if usable(page) && usable(page + PAGE) {
                *slot = page;
                found.count += 1;
                page += PAGE;
            }
            page += PAGE;
        }
    }
    found
}

/// Which start-up slot the next AP runs from.
///
/// While every AP answers, one slot serves all of them in turn: an AP that has answered or refused
/// has left the trampoline and read its data. One that gave no answer may still be in it, for any
/// time, so its slot is retired for good and the next AP gets another.
#[derive(Debug, PartialEq, Eq)]
pub struct Slots {
    /// How many there are.
    count: usize,
    /// How many are retired: always the first ones, so the one in use is the next.
    retired: usize,
}

impl Slots {
    /// `count` slots, none used yet.
    pub const fn new(count: usize) -> Self {
        Self { count, retired: 0 }
    }

    /// The slot the next AP runs from, or `None` once every slot is retired.
    pub const fn next(&self) -> Option<usize> {
        if self.retired < self.count {
            Some(self.retired)
        } else {
            None
        }
    }

    /// Whether the AP `apic_id`, whose start-up ended with `outcome`, is known to have left the slot it
    /// was started from. If not, the slot is retired ([`Self::retire`]).
    pub fn left(outcome: Outcome, apic_id: u32) -> bool {
        match outcome {
            Outcome::Answered(id) => id == apic_id,
            Outcome::Refused(Refusal::NoX2Apic | Refusal::NoRecord) => true,
            // Another processor spoke: nothing is known of the one that was started.
            Outcome::Refused(Refusal::NotMine) | Outcome::Abandoned => false,
        }
    }

    /// Retires the slot [`Self::next`] named: a processor may still be in it.
    pub fn retire(&mut self) {
        if self.retired < self.count {
            self.retired += 1;
        }
    }

    /// How many are retired.
    pub const fn retired(&self) -> usize {
        self.retired
    }
}

/// Why an AP refused its start-up. It halts either way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// It has no x2APIC, which the kernel requires (ADR-0003 K5).
    NoX2Apic,
    /// It is not the processor its CPU index was assigned to (ADR-0008 C4).
    NotMine,
    /// Its CPU index has no record in the TLB shootdown, so it would never be asked to flush
    /// (review finding F6 of 2026-11-14): a per-CPU table was not sized for it.
    NoRecord,
}

/// How one AP's start-up was settled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The AP answered with this x2APIC ID.
    Answered(u32),
    /// The AP refused.
    Refused(Refusal),
    /// The boot processor stopped waiting before the AP answered.
    Abandoned,
}

// The word's encodings. 0 is undecided and an answer is its ID + 1 (1 to 2^32); the others
// are above 2^32, so no x2APIC ID can be read as one of them.
const UNDECIDED: u64 = 0;
const NO_RECORD: u64 = u64::MAX - 3;
const NO_X2APIC: u64 = u64::MAX - 2;
const NOT_MINE: u64 = u64::MAX - 1;
const ABANDONED: u64 = u64::MAX;

impl Outcome {
    const fn encode(self) -> u64 {
        match self {
            Self::Answered(id) => id as u64 + 1,
            Self::Refused(Refusal::NoX2Apic) => NO_X2APIC,
            Self::Refused(Refusal::NotMine) => NOT_MINE,
            Self::Refused(Refusal::NoRecord) => NO_RECORD,
            Self::Abandoned => ABANDONED,
        }
    }

    /// The outcome a word holds, or `None` while it is undecided. Only [`Handshake`] writes
    /// the word, so any other value is one of the encodings above. A value that is not
    /// reads as [`Outcome::Abandoned`], under which no AP joins.
    fn decode(word: u64) -> Option<Self> {
        match word {
            UNDECIDED => None,
            NO_X2APIC => Some(Self::Refused(Refusal::NoX2Apic)),
            NOT_MINE => Some(Self::Refused(Refusal::NotMine)),
            NO_RECORD => Some(Self::Refused(Refusal::NoRecord)),
            ABANDONED => Some(Self::Abandoned),
            answer => {
                Some(u32::try_from(answer.wrapping_sub(1)).map_or(Self::Abandoned, Self::Answered))
            }
        }
    }
}

/// One AP's start-up handshake: undecided until one side settles it, then fixed.
#[derive(Debug)]
pub struct Handshake(AtomicU64);

impl Handshake {
    /// An undecided start-up.
    pub const fn new() -> Self {
        Self(AtomicU64::new(UNDECIDED))
    }

    /// The AP's answer: it is up, with x2APIC ID `apic_id`. Returns whether this settled
    /// the start-up. Only then may the AP join; otherwise the boot processor had already
    /// stopped waiting for it.
    pub fn answer(&self, apic_id: u32) -> bool {
        self.settle(Outcome::Answered(apic_id)).is_ok()
    }

    /// The AP's refusal. Returns whether this settled the start-up.
    pub fn refuse(&self, why: Refusal) -> bool {
        self.settle(Outcome::Refused(why)).is_ok()
    }

    /// The boot processor stops waiting. Returns the outcome in force: the AP's answer or
    /// refusal if one came first, else [`Outcome::Abandoned`], after which no answer can
    /// settle the start-up.
    pub fn abandon(&self) -> Outcome {
        match self.settle(Outcome::Abandoned) {
            Ok(()) => Outcome::Abandoned,
            Err(first) => first,
        }
    }

    /// The outcome, once settled.
    pub fn outcome(&self) -> Option<Outcome> {
        Outcome::decode(self.0.load(Ordering::Acquire))
    }

    /// Settles the start-up with `outcome` if it is still undecided; otherwise returns the
    /// outcome that came first. Release on success publishes what this side wrote before
    /// (the AP's tables); acquire on failure sees what the other side wrote.
    fn settle(&self, outcome: Outcome) -> Result<(), Outcome> {
        match self.0.compare_exchange(
            UNDECIDED,
            outcome.encode(),
            Ordering::AcqRel,
            Ordering::Acquire,
        ) {
            Ok(_) => Ok(()),
            Err(first) => Err(Outcome::decode(first).unwrap_or(Outcome::Abandoned)),
        }
    }
}

impl Default for Handshake {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Rng, cases};
    use core::sync::atomic::AtomicUsize;
    use std::sync::Arc;
    use std::thread;

    /// Arrives at `ready`, spins until the other side has too, then spins `jitter` more
    /// times: both sides start together, neither one sleeping, and either may be first.
    fn start_together(ready: &AtomicUsize, jitter: usize) {
        ready.fetch_add(1, Ordering::AcqRel);
        while ready.load(Ordering::Acquire) < 2 {
            core::hint::spin_loop();
        }
        for _ in 0..jitter {
            core::hint::spin_loop();
        }
    }

    const LOADER: u32 = RegionKind::LoaderReclaimable as u32;
    const USABLE: u32 = RegionKind::Usable as u32;

    fn region(base: u64, pages: u64, kind: u32) -> MemoryRegion {
        MemoryRegion {
            base,
            pages,
            kind,
            reserved: 0,
        }
    }

    #[test]
    fn the_slots_are_the_lowest_pairs_of_usable_pages_from_64_kib_up() {
        let slots = find_slots(&[region(0, 0xA0, USABLE), region(0x10_0000, 64, USABLE)]);
        assert_eq!(slots.code_pages(), [0x1_0000, 0x1_2000, 0x1_4000, 0x1_6000]);
        assert_eq!(slots.end(), 0x1_8000);
        let ranges: Vec<_> = slots.ranges().collect();
        assert_eq!(
            ranges,
            [(0x1_0000, 2), (0x1_2000, 2), (0x1_4000, 2), (0x1_6000, 2)]
        );
    }

    #[test]
    fn pages_below_64_kib_are_taken_only_for_what_finds_no_place_above() {
        // Two pairs above, and more than enough below: the lowest of those, but never page 0.
        let slots = find_slots(&[region(0, 16, USABLE), region(0x1_2000, 5, USABLE)]);
        assert_eq!(slots.code_pages(), [0x1_2000, 0x1_4000, 0x1000, 0x3000]);
        // What lies after them all is after the highest, not after the last.
        assert_eq!(slots.end(), 0x1_6000);
    }

    #[test]
    fn a_page_that_is_not_usable_is_in_no_slot() {
        // Pages 1 to 2, 4 and 6 to 8 are usable: one pair, a page alone, and a pair with one over.
        let slots = find_slots(&[
            region(0x1000, 2, USABLE),
            region(0x3000, 1, LOADER),
            region(0x4000, 1, USABLE),
            region(0x5000, 1, LOADER),
            region(0x6000, 3, USABLE),
        ]);
        assert_eq!(slots.code_pages(), [0x1000, 0x6000]);
        assert_eq!(slots.end(), 0x8000);
    }

    #[test]
    fn a_pair_may_lie_in_two_regions() {
        let slots = find_slots(&[region(0x9_E000, 1, USABLE), region(0x9_F000, 1, USABLE)]);
        assert_eq!(slots.code_pages(), [0x9_E000]);
        assert_eq!(slots.end(), LOW_END);
    }

    #[test]
    fn nothing_at_640_kib_or_above_is_a_slot() {
        for regions in [
            vec![region(0x9_F000, 256, USABLE)],
            vec![region(0xA_0000, 256, USABLE)],
            vec![region(0x10_0000, 1 << 20, USABLE)],
            vec![region(0, 1, USABLE)],
            vec![],
        ] {
            let slots = find_slots(&regions);
            assert_eq!(slots.code_pages(), [0_u64; 0], "{regions:?}");
            assert_eq!(slots.end(), 0);
        }
    }

    #[test]
    fn a_region_that_wraps_the_address_space_is_not_read_as_low_memory() {
        let slots = find_slots(&[
            region(0x1000, u64::MAX, LOADER),
            region(u64::MAX - 0xFFF, u64::MAX, USABLE),
        ]);
        assert_eq!(slots.code_pages(), [0_u64; 0]);
    }

    #[test]
    fn what_is_kept_clear_of_the_slots_begins_after_the_last_one() {
        // One region below 640 KiB that goes on above it: both the slots and the pages lie in it.
        let long = [region(0x1000, 1000, USABLE)];
        let slots = find_slots(&long);
        assert_eq!(slots.end(), 0x1_8000);
        assert_eq!(slots.clear_of_them(&long, 977), Some(0x1_8000));
        assert_eq!(slots.clear_of_them(&long, 978), None);
        // The first region that still has the pages once the slots are taken out of it.
        let regions = [
            region(0, 1, USABLE),
            region(0x1_0000, 30, USABLE),
            region(0x10_0000, 25, LOADER),
            region(0x20_0000, 25, USABLE),
        ];
        let slots = find_slots(&regions);
        assert_eq!(slots.clear_of_them(&regions, 22), Some(0x1_8000));
        assert_eq!(slots.clear_of_them(&regions, 23), Some(0x20_0000));
        assert_eq!(slots.clear_of_them(&regions, 26), None);
        // A region that wraps, or ends before the last slot, has no room.
        let odd = [
            region(0x1000, 2, USABLE),
            region(0x5000, 2, USABLE),
            region(u64::MAX - 0xFFF, u64::MAX, USABLE),
        ];
        let slots = find_slots(&odd);
        assert_eq!(slots.code_pages(), [0x1000, 0x5000]);
        assert_eq!(slots.clear_of_them(&odd, 1), None);
    }

    /// Every slot of a random memory map is a pair of usable pages below 640 KiB, no two share a
    /// page, and there is another one only if fewer than [`MAX_SLOTS`] were taken.
    #[test]
    fn the_slots_of_any_memory_map_are_usable_low_and_apart() {
        let mut rng = Rng::new(0x57A7_0250);
        for _ in 0..cases(2000) {
            let mut usable = [false; 0xB0];
            let mut regions = Vec::new();
            let mut at = 0;
            while at < usable.len() as u64 {
                let pages = (1 + rng.below(12)).min(usable.len() - at as usize) as u64;
                let kind = if rng.below(2) == 0 { USABLE } else { LOADER };
                regions.push(region(at * PAGE, pages, kind));
                for page in at..at + pages {
                    usable[page as usize] = kind == USABLE;
                }
                at += pages;
            }
            let slots = find_slots(&regions);
            let mut free = usable;
            free[0] = false;
            for &code in slots.code_pages() {
                assert!(code % PAGE == 0 && code + 2 * PAGE <= LOW_END);
                for page in [code / PAGE, code / PAGE + 1] {
                    assert!(free[page as usize], "{code:#x} of {regions:?}");
                    free[page as usize] = false;
                }
            }
            if slots.code_pages().len() < MAX_SLOTS {
                // A pair lies on one side of 64 KiB, so 0xF and 0x10 are none.
                let another = (1..0x9F).any(|p| p != 0xF && free[p] && free[p + 1]);
                assert!(!another, "a pair was left out: {slots:?} of {regions:?}");
            }
        }
    }

    /// What the boot processor does when a start-up has ended (`smp::StartUp::settled`).
    fn settle(slots: &mut Slots, outcome: Outcome, apic_id: u32) {
        if !Slots::left(outcome, apic_id) {
            slots.retire();
        }
    }

    #[test]
    fn one_slot_serves_every_ap_that_answers_or_refuses() {
        let mut slots = Slots::new(MAX_SLOTS);
        for apic_id in 1..200 {
            assert_eq!(slots.next(), Some(0));
            settle(
                &mut slots,
                match apic_id % 4 {
                    0 => Outcome::Refused(Refusal::NoX2Apic),
                    1 => Outcome::Refused(Refusal::NoRecord),
                    _ => Outcome::Answered(apic_id),
                },
                apic_id,
            );
        }
        assert_eq!(slots.retired(), 0);
    }

    #[test]
    fn the_slot_of_an_ap_that_gave_no_answer_is_never_used_again() {
        let mut slots = Slots::new(MAX_SLOTS);
        let mut given = Vec::new();
        for apic_id in 1..20 {
            let Some(slot) = slots.next() else {
                assert_eq!(
                    given.len(),
                    MAX_SLOTS,
                    "every slot was given before the end"
                );
                break;
            };
            let late = apic_id % 2 == 0;
            assert!(!given.contains(&slot), "a retired slot was given again");
            if late {
                given.push(slot);
                settle(&mut slots, Outcome::Abandoned, apic_id);
            } else {
                settle(&mut slots, Outcome::Answered(apic_id), apic_id);
                assert_eq!(slots.next(), Some(slot));
            }
        }
        assert_eq!(given, [0, 1, 2, 3]);
        assert_eq!(slots.retired(), MAX_SLOTS);
        // Nothing brings one back.
        settle(&mut slots, Outcome::Answered(1), 1);
        slots.retire();
        assert_eq!((slots.next(), slots.retired()), (None, MAX_SLOTS));
    }

    #[test]
    fn an_answer_of_another_processor_retires_the_slot() {
        // The one that was started may still be in it.
        let mut slots = Slots::new(2);
        settle(&mut slots, Outcome::Answered(7), 3);
        assert_eq!(slots.next(), Some(1));
        settle(&mut slots, Outcome::Refused(Refusal::NotMine), 4);
        assert_eq!(slots.next(), None);
    }

    #[test]
    fn without_a_slot_no_ap_is_started() {
        assert_eq!(Slots::new(0).next(), None);
    }

    /// The boot processor's deadline against a late answer, for a row of APs: whichever comes
    /// first, the slot is kept exactly if the AP joined, and a late one never shares its slot.
    #[test]
    fn a_late_answer_never_frees_a_slot() {
        let mut slots = Slots::new(MAX_SLOTS);
        let mut late = Vec::new();
        for (apic_id, deadline_first) in [(1, false), (2, true), (3, true), (4, false)] {
            let slot = slots.next().expect("a slot is left");
            assert!(!late.contains(&slot));
            let h = Handshake::new();
            let joined = if deadline_first {
                assert_eq!(h.abandon(), Outcome::Abandoned);
                h.answer(apic_id)
            } else {
                let joined = h.answer(apic_id);
                assert_eq!(h.abandon(), Outcome::Answered(apic_id));
                joined
            };
            settle(&mut slots, h.outcome().expect("settled"), apic_id);
            assert_eq!(joined, !deadline_first);
            assert_eq!(slots.next() == Some(slot), joined);
            if !joined {
                late.push(slot);
            }
        }
        assert_eq!(late, [0, 1]);
    }

    #[test]
    fn an_answer_in_time_stands() {
        let h = Handshake::new();
        assert_eq!(h.outcome(), None);
        assert!(h.answer(256));
        assert_eq!(h.abandon(), Outcome::Answered(256));
        assert_eq!(h.outcome(), Some(Outcome::Answered(256)));
    }

    #[test]
    fn an_answer_after_the_deadline_does_not_join() {
        let h = Handshake::new();
        assert_eq!(h.abandon(), Outcome::Abandoned);
        assert!(!h.answer(1), "a late AP must not join");
        assert!(!h.refuse(Refusal::NotMine));
        assert_eq!(h.outcome(), Some(Outcome::Abandoned));
        // Giving up twice changes nothing.
        assert_eq!(h.abandon(), Outcome::Abandoned);
    }

    #[test]
    fn a_refusal_settles_the_start_up_like_an_answer() {
        for why in [Refusal::NoX2Apic, Refusal::NotMine, Refusal::NoRecord] {
            let h = Handshake::new();
            assert!(h.refuse(why));
            assert!(!h.answer(3));
            assert_eq!(h.abandon(), Outcome::Refused(why));
            assert_eq!(h.outcome(), Some(Outcome::Refused(why)));
        }
    }

    #[test]
    fn only_the_first_answer_counts() {
        // Two processors answering on one start record: the second is told it did not join.
        let h = Handshake::new();
        assert!(h.answer(2));
        assert!(!h.answer(3));
        assert_eq!(h.outcome(), Some(Outcome::Answered(2)));
    }

    #[test]
    fn every_apic_id_round_trips_and_differs_from_the_other_outcomes() {
        let others = [
            Outcome::Refused(Refusal::NoX2Apic),
            Outcome::Refused(Refusal::NotMine),
            Outcome::Refused(Refusal::NoRecord),
            Outcome::Abandoned,
        ];
        let edges = [
            0,
            1,
            254,
            255,
            256,
            420,
            u32::MAX - 2,
            u32::MAX - 1,
            u32::MAX,
        ];
        let mut rng = Rng::new(0xA9_5747);
        let random = (0..cases(10_000)).map(|_| rng.next() as u32);
        for id in edges.into_iter().chain(random) {
            let h = Handshake::new();
            assert!(h.answer(id));
            assert_eq!(h.outcome(), Some(Outcome::Answered(id)), "ID {id}");
            for other in others {
                assert_ne!(Outcome::Answered(id).encode(), other.encode(), "ID {id}");
            }
        }
        for other in others {
            assert_eq!(Outcome::decode(other.encode()), Some(other));
        }
    }

    #[test]
    fn a_word_no_outcome_encodes_never_reads_as_an_answer() {
        for word in [(1 << 32) + 1, 1 << 40, u64::MAX - 4] {
            assert_eq!(Outcome::decode(word), Some(Outcome::Abandoned), "{word:#x}");
        }
    }

    /// The AP's answer and the boot processor's deadline race on real threads, started
    /// together with random jitter: exactly one side settles each start-up, both agree on
    /// which, and each side wins some rounds (so the race really ran both ways).
    #[test]
    fn the_answer_and_the_deadline_race_with_one_winner_both_sides_agree_on() {
        let rounds = cases(2000);
        let mut rng = Rng::new(0x0DEA_D11E);
        let (mut answered, mut abandoned) = (0, 0);
        for round in 0..rounds {
            let id = round as u32;
            let h = Arc::new(Handshake::new());
            let ready = Arc::new(AtomicUsize::new(0));
            let (ap_jitter, bsp_jitter) = (rng.below(200), rng.below(200));
            let ap = {
                let (h, ready) = (Arc::clone(&h), Arc::clone(&ready));
                thread::spawn(move || {
                    start_together(&ready, ap_jitter);
                    h.answer(id)
                })
            };
            start_together(&ready, bsp_jitter);
            let bsp = h.abandon();
            let joined = ap.join().expect("the AP thread");
            match bsp {
                Outcome::Answered(got) => {
                    assert!(
                        joined,
                        "round {round}: the boot processor saw an answer the AP lost"
                    );
                    assert_eq!(got, id);
                    answered += 1;
                }
                Outcome::Abandoned => {
                    assert!(
                        !joined,
                        "round {round}: the AP joined after the boot processor gave up"
                    );
                    abandoned += 1;
                }
                Outcome::Refused(why) => panic!("round {round}: refused {why:?}"),
            }
            assert_eq!(h.outcome(), Some(bsp));
        }
        assert_eq!(answered + abandoned, rounds);
        assert!(
            answered > 0 && abandoned > 0,
            "the race never went one way: {answered} answered, {abandoned} abandoned"
        );
    }
}
