//! Stopping every other processor for good, so that the last report a kernel makes is whole: no
//! processor that goes on prints into it, draws over it, or makes one of its own (TASKS items 239 and
//! 242; ADR-0021 G1 (b)).
//!
//! The processor that has something to report takes the one claim there is in a boot ([`claim`]), and
//! before it waits for anything or says a word it sends each other one that came online an NMI. Each
//! halts in its handler, where no interrupt and no further NMI resumes it. It waits for them, a bounded
//! time, and can say which did not answer ([`silent`]).
//!
//! - **The handler takes no lock, prints nothing and allocates nothing**, and reads nothing
//!   through GS: an NMI arrives at any instruction, in a section, in a program, or between the two
//!   of `swapgs`. It knows which processor it is on by the stack the processor put its frame on.
//! - **Nor does the asker** depend on where it stopped the machine: not on GS, as a report can be
//!   for an exception taken with a program's, and not on any lock, as a stopped processor may hold
//!   it for ever. Its own index is the one with its APIC's ID.
//! - **A section on the console's lock is let end** ([`unstopped`]), since the report needs that lock and
//!   what is under it whole. The processor marks that it is in one, the handler reads the mark and
//!   returns, and the section's end, some tens of microseconds later, halts the processor. It waits for
//!   no lock inside, so nothing it needs is a stopped processor's.
//! - **A processor that never came online is not asked and not waited for:** one that the boot
//!   processor gave up on waits for a start-up message, or it stops by itself (`smp`), and it has nothing
//!   that a report needs. One that is online and halted with interrupts off (`cpu::halt`) answers like
//!   any other, since an NMI ends a `hlt`.
//! - **The boot processor runs from the start,** so one that fails while it is being started stops it, or,
//!   if it fails before it can send an NMI, finds that the boot processor stops of itself where it waits
//!   for it ([`give_way`]).
//! - **One whose scheduler has not begun is not asked either.** It waits for that with interrupts off, after
//!   it has answered its start, and runs no thread.
//! - **One that comes online after the claim halts there and then** ([`online`]). It stores that it
//!   is online and then reads the claim; the asker stores the claim and then reads who is online.
//!   All four are `SeqCst`, so at least one of the two sees the other.
//! - **One claim a boot.** Two processors that fail at the same moment would otherwise stop each
//!   other, and leave no report at all: the second halts, has no report, and can be named ([`failed`]). So
//!   does the processor that has the claim, if its report fails in its turn: it is told so once
//!   ([`ReportFailed`]), to say it, and there is no second report and no second stop.
//! - **What it does not reach.** Devices: a command a driver had already handed to the disk's
//!   controller still completes; what a stopped processor had not handed over yet is never sent. And a
//!   processor that takes no NMI for as long as it is in firmware (SMM), or is still in the handler of an
//!   earlier one: it is silent, is named, and halts if it comes out.
//!
//! The rules, who may claim, who is asked, who is waited for, for how long, and who is silent, are
//! [`claim_for`], [`ask`], [`patience`] and [`stops`], tested on the host.
#![forbid(unsafe_code)]
// The rule is compiled for the host only to be tested there; what uses it is the kernel's.
#![cfg_attr(not(any(test, target_os = "none")), allow(dead_code))]

use core::sync::atomic::{AtomicU8, AtomicUsize, Ordering};

/// What the stop knows of one processor: it never came online; it runs; it is in a section a stop lets
/// end; it stopped; it did not answer in time, which stays so whatever it does later; or it failed itself
/// once another had the claim, and stopped for that.
const NEVER: u8 = 0;
const RUNNING: u8 = 1;
const SECTION: u8 = 2;
const STOPPED: u8 = 3;
const SILENT: u8 = 4;
const FAILED: u8 = 5;

/// One processor's word. Only the processor itself changes it, but for [`Self::give_up`].
#[derive(Debug)]
pub(crate) struct Word(AtomicU8);

impl Word {
    /// A processor that never came online.
    pub(crate) const fn new() -> Self {
        Self(AtomicU8::new(NEVER))
    }

    /// The boot processor, which runs from the start: one that fails while it is being started stops it.
    pub(crate) const fn boot() -> Self {
        Self(AtomicU8::new(RUNNING))
    }

    fn step(&self, from: u8, to: u8) -> bool {
        self.0
            .compare_exchange(from, to, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
    }

    /// It came online: a stop asks it. Never from [`STOPPED`]: that processor is gone for good.
    pub(crate) fn online(&self) {
        let _ = self.step(NEVER, RUNNING);
    }

    /// It begins a section that a stop lets end. `false` if it is not one a stop asks, or is in one.
    fn enter(&self) -> bool {
        self.step(RUNNING, SECTION)
    }

    /// It has ended that section.
    fn leave(&self) {
        let _ = self.step(SECTION, RUNNING);
    }

    fn in_section(&self) -> bool {
        self.0.load(Ordering::SeqCst) == SECTION
    }

    /// It does nothing more.
    pub(crate) fn stopped(&self) {
        let _ = self.step(RUNNING, STOPPED) || self.step(SECTION, STOPPED);
    }

    /// It failed, has no report, and does nothing more.
    fn fail(&self) {
        let _ = self.step(RUNNING, FAILED) || self.step(SECTION, FAILED);
    }

    /// It did not answer in time. `false` if it has, by now.
    fn give_up(&self) -> bool {
        self.step(RUNNING, SILENT) || self.step(SECTION, SILENT)
    }

    fn runs(&self) -> bool {
        matches!(self.0.load(Ordering::SeqCst), RUNNING | SECTION)
    }

    fn came_online(&self) -> bool {
        self.0.load(Ordering::SeqCst) != NEVER
    }

    fn silent(&self) -> bool {
        self.0.load(Ordering::SeqCst) == SILENT
    }

    fn failed(&self) -> bool {
        self.0.load(Ordering::SeqCst) == FAILED
    }
}

/// Nobody has the claim.
const NOBODY: usize = 0;
/// A processor the kernel cannot tell from any other has it: its APIC was not in x2APIC mode yet.
const SOMEBODY: usize = usize::MAX;

/// What stands in the claim's word for processor `me`, by its index, if it has one.
fn word_of(me: Option<usize>) -> usize {
    me.map_or(SOMEBODY, |index| index + 1)
}

/// What became of an attempt at the claim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Attempt {
    /// This processor has it now.
    Got,
    /// It had it already, since earlier in the same failure: its report failed.
    Again,
    /// Another has it, or one that cannot be told from any other.
    Lost,
}

/// Takes the claim in `claimed` for processor `me`, if nobody has it.
fn claim_for(claimed: &AtomicUsize, me: Option<usize>) -> Attempt {
    match claimed.compare_exchange(NOBODY, word_of(me), Ordering::SeqCst, Ordering::SeqCst) {
        Ok(_) => Attempt::Got,
        Err(by) if me.is_some() && by == word_of(me) => Attempt::Again,
        Err(_) => Attempt::Lost,
    }
}

/// Whether an NMI that processor `taken_by` took, if its stack told which that is, is the last thing
/// it does, with `claimed` in the claim's word: not before there is a claim, not for the processor that
/// has it, whose report an NMI from elsewhere must not cut short, and not inside a section, whose end
/// asks the same ([`ends`]). One that cannot be told from any other has sent none: this is from elsewhere.
fn stops(claimed: usize, taken_by: Option<usize>, in_section: bool) -> bool {
    claimed != SOMEBODY && claimed != NOBODY && claimed != word_of(taken_by) && !in_section
}

/// Whether the end of a section is the last thing processor `me` does: once any other has the claim.
fn ends(claimed: usize, me: usize) -> bool {
    claimed != NOBODY && claimed != word_of(Some(me))
}

/// The TSC rate to assume before the clock has measured one (`monotonic::tsc_hz` is then 1).
const MIN_TSC_HZ: u64 = 1_000_000_000;

/// How long a stop waits, in ticks of a TSC of `tsc_hz`: a tenth of a second. A processor takes an NMI at
/// its next instruction, and a section ends in tens of microseconds; only one in firmware (SMM), or a
/// virtual one its host does not run, is late, and the figure is for those. Before the clock has measured
/// the rate, it is 100 million ticks: a tenth of a second at 1 GHz and less on a faster one, 20 ms at
/// 5 GHz.
fn patience(tsc_hz: u64) -> u64 {
    tsc_hz.max(MIN_TSC_HZ) / 10
}

/// What a stop needs of the machine.
pub(crate) trait Machine {
    /// Processor `index`'s word; `None` past the processors the kernel has.
    fn word(&self, index: usize) -> Option<&Word>;
    /// Sends processor `index` an NMI.
    fn send(&self, index: usize);
    /// The time, in ticks of the clock the patience is in.
    fn now(&self) -> u64;
}

/// What became of the other processors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stopped {
    /// The processors that had come online, but for the asker: each was asked, unless it had stopped
    /// of its own by then.
    pub asked: usize,
    /// How many of them did not answer in time, and may still be running ([`silent`] names them).
    pub silent: usize,
}

/// Asks every processor that runs, but `me`, and waits for all of them for at most `patience`
/// ticks. Every one is asked before the first is waited for.
///
/// The wait also ends after `patience` readings of the clock, so that it has an end even if the clock
/// stands still. Where it moves, that is never first: a reading takes more than a tick.
pub(crate) fn ask(machine: &impl Machine, me: usize, patience: u64) -> Stopped {
    let others = || {
        (0..)
            .map_while(|index| Some((index, machine.word(index)?)))
            .filter(move |(index, _)| *index != me)
    };
    // Each is asked once, whatever its word says by the time the next is asked. One that failed itself
    // since the claim, and stopped for that, is counted and not asked.
    let mut asked = 0;
    for (index, word) in others().filter(|(_, word)| word.came_online()) {
        if word.runs() {
            machine.send(index);
        }
        asked += 1;
    }
    let start = machine.now();
    let mut readings = 1;
    while others().any(|(_, word)| word.runs())
        && readings < patience
        && machine.now().wrapping_sub(start) < patience
    {
        readings += 1;
        core::hint::spin_loop();
    }
    Stopped {
        asked,
        silent: others().filter(|(_, word)| word.give_up()).count(),
    }
}

/// Which of `tops`, the tops of the processors' NMI stacks in the order of their indexes, belongs
/// to the stack of `size` bytes that `frame` is on.
pub(crate) fn taken_by(
    frame: u64,
    size: u64,
    mut tops: impl Iterator<Item = Option<u64>>,
) -> Option<usize> {
    tops.position(|top| top.is_some_and(|top| frame < top && top - frame <= size))
}

/// Every processor's word.
#[cfg(target_os = "none")]
pub(crate) static WORDS: crate::percpu::PerCpu<Word> =
    crate::percpu::PerCpu::new("origin_frame::stop::WORDS", Word::boot(), Word::new);

#[cfg(target_os = "none")]
mod machine {
    use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    use super::{Attempt, Machine, NOBODY, Stopped, WORDS, Word};
    use crate::cpu::{self, CpuIndex};
    use crate::timer::NmiSender;

    /// Who has the claim. Once somebody does, every NMI another processor takes is its last.
    static CLAIMED: AtomicUsize = AtomicUsize::new(NOBODY);
    /// The report of the processor that has it failed, and it was told.
    static TOLD: AtomicBool = AtomicBool::new(false);
    /// Every other processor was asked, and the wait for them has ended.
    static ENDED: AtomicBool = AtomicBool::new(false);

    struct Nmis<'a>(NmiSender<'a>);

    impl Machine for Nmis<'_> {
        fn word(&self, index: usize) -> Option<&Word> {
            WORDS.get(CpuIndex::new(index)?.get())
        }

        fn send(&self, index: usize) {
            if let Some(apic_id) = CpuIndex::new(index).and_then(CpuIndex::apic_id) {
                self.0.send(apic_id);
            }
        }

        fn now(&self) -> u64 {
            cpu::rdtsc()
        }
    }

    /// This processor came online: called with the index `tlb::mark_online` made a target. If the
    /// last report is being made, it does not return.
    pub(crate) fn online(me: cpu::ThisCpu<'_>) {
        if let Some(word) = WORDS.this(me) {
            word.online();
            if CLAIMED.load(Ordering::SeqCst) != NOBODY {
                word.stopped();
                cpu::halt();
            }
        }
    }

    /// The right to stop the other processors, and to make the last report.
    #[derive(Debug)]
    pub struct Claim<'a>(Option<(NmiSender<'a>, usize)>);

    /// The report of the processor that has the claim failed in its turn. It may say so, and halts.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct ReportFailed {
        /// [`stop_others`](Claim::stop_others) had ended. If not, it failed in there: some processors may
        /// not have been asked to stop, or it was still waiting for them.
        pub stop_ended: bool,
    }

    /// Takes the boot's one claim for this processor. From any context; `here` keeps the caller on
    /// its processor.
    ///
    /// It succeeds for one caller in a boot. On any other processor it halts here, and answers the stop
    /// if that processor has one to answer.
    ///
    /// # Errors
    ///
    /// [`ReportFailed`], once in a boot: this processor has the claim already. The next time it halts
    /// here, so a caller that fails again in saying so goes no further. One with no index of its own cannot be
    /// told from another, so its second failure halts here at once, as another processor's does.
    pub fn claim(here: crate::trap::Here<'_>) -> Result<Claim<'_>, ReportFailed> {
        // By the APIC's ID, not through GS. Without an index of its own it would stop itself.
        let me = NmiSender::here(here).and_then(|sender| {
            let index = (0..cpu::count()).find(|&index| {
                CpuIndex::new(index).and_then(CpuIndex::apic_id) == Some(sender.own())
            })?;
            Some((sender, index))
        });
        match super::claim_for(&CLAIMED, me.as_ref().map(|(_, index)| *index)) {
            Attempt::Got => return Ok(Claim(me)),
            Attempt::Again if !TOLD.swap(true, Ordering::SeqCst) => {
                return Err(ReportFailed {
                    stop_ended: ENDED.load(Ordering::SeqCst),
                });
            }
            Attempt::Again => {}
            Attempt::Lost => {
                if let Some(word) = me.and_then(|(_, index)| WORDS.get(index)) {
                    word.fail();
                }
            }
        }
        cpu::halt()
    }

    /// Runs `f`, a section on a lock the last report needs, which a stop lets end. If one has begun by
    /// then, the processor halts here, with `f` done and its lock let go. `f` must be as short as a
    /// section of the console's, must let go of the lock it takes, and must not wait for one. `here`
    /// shows that interrupts are off.
    ///
    /// Called with the kernel's GS, as every section is but those of the last report itself, which needs
    /// no such care: nobody stops its processor.
    pub fn unstopped<T>(here: crate::trap::Here<'_>, f: impl FnOnce() -> T) -> T {
        // Before the boot processor has its tables it has no index, and no stop asks it. An
        // application processor has both before it runs anything of the kernel's.
        let me = cpu::tables_ready().then(|| cpu::this_cpu(here));
        let word = me.and_then(|me| WORDS.this(me)).filter(|w| w.enter());
        let result = f();
        if let Some((word, me)) = word.zip(me) {
            word.leave();
            // An NMI taken inside changed nothing, and the claim was made before it was sent.
            if super::ends(CLAIMED.load(Ordering::SeqCst), me.index().get()) {
                word.stopped();
                cpu::halt();
            }
        }
        result
    }

    /// Halts this processor if another has the claim, as the end of a section does. For the boot processor
    /// where it waits for one it started, and before it resets that one: the one may be failing, so early
    /// that it cannot stop the boot processor itself ([`Claim::stop_others`]).
    pub(crate) fn give_way() {
        cpu::without_interrupts_here(|here| unstopped(here, || ()));
    }

    /// The processors that did not answer the stop, by their indexes, once
    /// [`stop_others`](Claim::stop_others) has returned.
    pub fn silent() -> impl Iterator<Item = usize> {
        (0..cpu::count()).filter(|&index| WORDS.get(index).is_some_and(Word::silent))
    }

    /// The processors that failed themselves once another had the claim, by their indexes: no report is
    /// made of that. Complete for those that did before [`stop_others`](Claim::stop_others) returned.
    pub fn failed() -> impl Iterator<Item = usize> {
        (0..cpu::count()).filter(|&index| WORDS.get(index).is_some_and(Word::failed))
    }

    impl Claim<'_> {
        /// Stops every other processor that came online, for good, and waits for them for at most a
        /// tenth of a second (the module's documentation, and [`super::patience`]). The caller must not
        /// need any of them again: a lock one of them holds outside [`unstopped`] is never released.
        ///
        /// `None` if this processor can send none: its APIC is not in x2APIC mode, or its ID is none
        /// the kernel has. That is early in its start, before any processor runs the scheduler.
        pub fn stop_others(self) -> Option<Stopped> {
            let (sender, me) = self.0?;
            let patience = super::patience(crate::monotonic::tsc_hz());
            let stopped = super::ask(&Nmis(sender), me, patience);
            ENDED.store(true, Ordering::SeqCst);
            Some(stopped)
        }
    }

    /// The processor whose NMI stack `frame` is on.
    fn taken_by(frame: u64) -> Option<usize> {
        let tops = (0..cpu::count())
            .map(|index| CpuIndex::new(index).and_then(cpu::interrupt_stack_tops))
            .map(|tops| tops.map(|[_, nmi, _, _]| nmi));
        super::taken_by(frame, cpu::IST_STACK_SIZE as u64, tops)
    }

    /// The NMI handler's part, with its frame's address: returns at once unless the last report is
    /// another processor's to make, and then never, but to end a section ([`unstopped`]).
    pub(crate) fn taken(frame: u64) {
        #[cfg(origin_panic_boot)]
        deaf::taken(taken_by(frame));
        let claimed = CLAIMED.load(Ordering::SeqCst);
        if claimed == NOBODY {
            return;
        }
        let by = taken_by(frame);
        let word = by.and_then(|index| WORDS.get(index));
        if super::stops(claimed, by, word.is_some_and(Word::in_section)) {
            if let Some(word) = word {
                word.stopped();
            }
            cpu::halt()
        }
    }

    /// The panic boot's processors that answer no NMI: each stays in the handler of one it sent itself, and
    /// the processor takes no further one until that handler returns; and the one that fails as it starts. In
    /// no other build.
    #[cfg(origin_panic_boot)]
    pub mod deaf {
        use core::sync::atomic::{AtomicU64, Ordering};

        use super::{CLAIMED, NOBODY};
        use crate::cpu;
        use crate::timer::NmiSender;

        /// Who must stay in the handler of its next NMI, who does, and who fails there once another
        /// processor has the claim: a bit for each index below 64.
        static ASKED: AtomicU64 = AtomicU64::new(0);
        static INSIDE: AtomicU64 = AtomicU64::new(0);
        static FAILS: AtomicU64 = AtomicU64::new(0);

        /// Takes processor `cpu`, which the caller is on, out of reach for good. If it `fails`, it panics
        /// there as soon as another processor has the claim: that alone stops it.
        pub fn stay(here: crate::trap::Here<'_>, cpu: usize, fails: bool) -> ! {
            FAILS.fetch_or(u64::from(fails) << cpu, Ordering::SeqCst);
            ASKED.fetch_or(1 << cpu, Ordering::SeqCst);
            if let Some(sender) = NmiSender::here(here) {
                sender.send(sender.own());
            }
            loop {
                core::hint::spin_loop();
            }
        }

        /// Whether processor `cpu` is in its handler for good.
        pub fn is_inside(cpu: usize) -> bool {
            INSIDE.load(Ordering::SeqCst) & 1 << cpu != 0
        }

        /// The last processor of a machine of six or seven panics as it starts, where `answered` says: with
        /// six once it has answered the boot processor, which it then stops; with seven before that, when
        /// it can send no NMI.
        pub(crate) fn fails_as_it_starts(me: usize, answered: bool) {
            let count = cpu::count();
            if me + 1 == count && matches!((count, answered), (6, true) | (7, false)) {
                panic!("panic boot: on purpose, as it starts");
            }
        }

        pub(super) fn taken(by: Option<usize>) {
            let Some(bit) = by.and_then(|index| 1u64.checked_shl(index as u32)) else {
                return;
            };
            if ASKED.load(Ordering::SeqCst) & bit != 0 {
                INSIDE.fetch_or(bit, Ordering::SeqCst);
                while FAILS.load(Ordering::SeqCst) & bit == 0
                    || CLAIMED.load(Ordering::SeqCst) == NOBODY
                {
                    core::hint::spin_loop();
                }
                panic!("panic boot: on purpose, in the handler of an NMI");
            }
        }
    }
}

#[cfg(all(target_os = "none", origin_panic_boot))]
pub use machine::deaf;
#[cfg(target_os = "none")]
pub use machine::{Claim, ReportFailed, claim, failed, silent, unstopped};
#[cfg(target_os = "none")]
pub(crate) use machine::{give_way, online, taken};

#[cfg(test)]
mod tests {
    use super::*;
    use core::cell::{Cell, RefCell};
    use std::vec::Vec;

    /// Processors whose words are given, some of which answer an NMI, and a clock that moves one
    /// tick a reading.
    struct Fake {
        words: Vec<Word>,
        /// Which answer, and after how many readings of the clock.
        answers: Vec<Option<u64>>,
        sent: RefCell<Vec<usize>>,
        clock: Cell<u64>,
    }

    impl Fake {
        /// One processor for each entry: never online, or online and answering after so long, or
        /// not at all.
        fn new(processors: &[Option<Option<u64>>]) -> Self {
            let words: Vec<Word> = processors
                .iter()
                .map(|online| {
                    let word = Word::new();
                    if online.is_some() {
                        word.online();
                    }
                    word
                })
                .collect();
            Self {
                words,
                answers: processors.iter().map(|p| p.unwrap_or(None)).collect(),
                sent: RefCell::new(Vec::new()),
                clock: Cell::new(0),
            }
        }
    }

    impl Machine for Fake {
        fn word(&self, index: usize) -> Option<&Word> {
            self.words.get(index)
        }

        fn send(&self, index: usize) {
            self.sent.borrow_mut().push(index);
        }

        fn now(&self) -> u64 {
            let now = self.clock.get();
            self.clock.set(now + 1);
            for &index in self.sent.borrow().iter() {
                if self.answers[index].is_some_and(|after| now >= after) {
                    self.words[index].stopped();
                }
            }
            now
        }
    }

    const PARKED: Option<Option<u64>> = None;
    const AT_ONCE: Option<Option<u64>> = Some(Some(0));
    const NEVER_ANSWERS: Option<Option<u64>> = Some(None);

    /// A processor parked by INIT never came online: it is sent nothing and is not silent. One
    /// that is halted is online, and its NMI ends the halt, so it answers as any other.
    #[test]
    fn a_parked_processor_is_neither_asked_nor_silent() {
        let machine = Fake::new(&[AT_ONCE, PARKED, AT_ONCE, AT_ONCE, PARKED]);
        assert_eq!(
            ask(&machine, 0, 100),
            Stopped {
                asked: 2,
                silent: 0
            }
        );
        assert_eq!(*machine.sent.borrow(), [2, 3]);
    }

    /// The asker, wherever it is, is never sent one.
    #[test]
    fn the_asker_is_not_asked() {
        for me in 0..3 {
            let machine = Fake::new(&[AT_ONCE, AT_ONCE, AT_ONCE]);
            assert_eq!(ask(&machine, me, 100).asked, 2);
            assert!(!machine.sent.borrow().contains(&me), "{me}");
            assert!(machine.words[me].runs());
        }
    }

    /// The wait ends with the last answer, or with the patience, and the silent are counted and can be
    /// named: those, and no other, also if one of them stops later.
    #[test]
    fn the_wait_is_bounded_and_names_the_silent() {
        let machine = Fake::new(&[
            AT_ONCE,
            Some(Some(20)),
            NEVER_ANSWERS,
            AT_ONCE,
            NEVER_ANSWERS,
        ]);
        assert_eq!(
            ask(&machine, 0, 100),
            Stopped {
                asked: 4,
                silent: 2
            }
        );
        assert!(machine.clock.get() <= 103, "{}", machine.clock.get());
        machine.words[4].stopped();
        let silent = |machine: &Fake| -> Vec<usize> {
            (0..machine.words.len())
                .filter(|&index| machine.words[index].silent())
                .collect()
        };
        assert_eq!(silent(&machine), [2, 4]);
        // All answer, the last after 20 readings: it does not wait out its patience.
        let machine = Fake::new(&[AT_ONCE, Some(Some(20)), AT_ONCE]);
        assert_eq!(ask(&machine, 0, 100).silent, 0);
        assert!(silent(&machine).is_empty());
        assert!(machine.clock.get() <= 25, "{}", machine.clock.get());
        // Alone: nobody to wait for.
        assert_eq!(ask(&Fake::new(&[AT_ONCE]), 0, 100).asked, 0);
    }

    /// One that failed itself since the claim, and halted, is counted among the others and not asked, and
    /// can be told from one the stop stopped, also when it takes no NMI.
    #[test]
    fn one_that_failed_too_is_counted_and_not_asked() {
        let machine = Fake::new(&[AT_ONCE, NEVER_ANSWERS, AT_ONCE, PARKED]);
        machine.words[1].fail();
        assert_eq!(
            ask(&machine, 0, 100),
            Stopped {
                asked: 2,
                silent: 0
            }
        );
        assert_eq!(*machine.sent.borrow(), [2]);
        let failed = |index: usize| machine.words[index].failed();
        assert!(failed(1) && !failed(2) && !failed(3));
        // Neither one that was stopped before nor one that never came online can fail any more.
        machine.words[2].fail();
        machine.words[3].fail();
        assert!(!failed(2) && !failed(3));
    }

    /// The boot processor is asked, and waited for, also while no other has come online: a processor
    /// that fails as it is started stops it.
    #[test]
    fn the_boot_processor_is_asked_by_one_it_is_starting() {
        let mut machine = Fake::new(&[AT_ONCE, PARKED]);
        machine.words[0] = Word::boot();
        assert_eq!(
            ask(&machine, 1, 100),
            Stopped {
                asked: 1,
                silent: 0
            }
        );
        assert_eq!(*machine.sent.borrow(), [0]);
        assert!(!machine.words[0].runs() && !machine.words[0].silent());
    }

    /// A processor that was stopped stays so: coming online afterwards changes nothing.
    #[test]
    fn a_stopped_processor_never_runs_again() {
        let word = Word::new();
        word.online();
        word.stopped();
        word.online();
        assert!(!word.runs());
    }

    /// With a clock that stands still, the wait ends after as many readings as it has ticks to wait.
    #[test]
    fn the_wait_ends_though_the_clock_stands_still() {
        struct Still(Vec<Word>, Cell<u64>);
        impl Machine for Still {
            fn word(&self, index: usize) -> Option<&Word> {
                self.0.get(index)
            }
            fn send(&self, _: usize) {}
            fn now(&self) -> u64 {
                self.1.set(self.1.get() + 1);
                7
            }
        }
        let machine = Still(vec![Word::new(), Word::new()], Cell::new(0));
        machine.0.iter().for_each(Word::online);
        assert_eq!(ask(&machine, 0, 1000).silent, 1);
        assert_eq!(machine.1.get(), 1000);
    }

    /// A tenth of a second, and before the clock has measured a rate (it is then 1) a tenth of one at
    /// 1 GHz, so that the wait is neither nothing nor for ever.
    #[test]
    fn the_patience_is_a_tenth_of_a_second_also_before_the_clock_is_measured() {
        assert_eq!(patience(3_000_000_000), 300_000_000);
        for unmeasured in [0, 1, 999_999_999] {
            assert_eq!(patience(unmeasured), 100_000_000, "{unmeasured}");
        }
        assert_eq!(patience(u64::MAX), u64::MAX / 10);
    }

    /// Of two processors that fail at the same moment one has the claim, whichever comes first and
    /// whether the kernel can tell them apart or not. Nor has the same one it twice: its report has
    /// failed, and is followed by no other.
    #[test]
    fn one_claim_a_boot() {
        for (first, second) in [
            (Some(0), Some(1)),
            (Some(3), Some(0)),
            (Some(0), None),
            (None, Some(0)),
            (None, None),
        ] {
            let claimed = AtomicUsize::new(NOBODY);
            assert_eq!(claim_for(&claimed, first), Attempt::Got);
            assert_eq!(claim_for(&claimed, second), Attempt::Lost);
            let again = if first.is_some() {
                Attempt::Again
            } else {
                Attempt::Lost
            };
            assert_eq!(claim_for(&claimed, first), again);
            assert_eq!(claimed.into_inner(), word_of(first));
        }
    }

    /// Before the claim an NMI stops nobody; after it, everybody but the processor that has it, a
    /// processor whose stack does not say which it is among them.
    #[test]
    fn an_nmi_stops_everybody_but_the_claims_owner() {
        for by in [None, Some(0), Some(2)] {
            assert!(!stops(NOBODY, by, false), "{by:?}");
        }
        let claimed = word_of(Some(2));
        assert!(stops(claimed, Some(0), false));
        assert!(stops(claimed, None, false));
        assert!(!stops(claimed, Some(2), false));
        // The kernel cannot tell the owner: it sends none, so this one is from elsewhere, and whoever
        // takes it may be the owner.
        assert!(!stops(word_of(None), Some(0), false));
        assert!(!stops(word_of(None), None, false));
    }

    /// A processor in a section is asked and waited for, its NMI does not stop it, and the section's end
    /// does. One section has one end: an inner one leaves the outer's mark.
    #[test]
    fn a_section_is_let_end() {
        let claimed = word_of(Some(0));
        let word = Word::new();
        assert!(!word.enter(), "no stop asks it yet");
        word.online();
        assert!(word.enter());
        assert!(!word.enter());
        assert!(word.runs(), "so it is asked, and waited for");
        assert!(!stops(claimed, Some(1), word.in_section()));
        word.leave();
        assert!(stops(claimed, Some(1), word.in_section()));
        // The end asks for itself, also when the kernel cannot tell who has the claim.
        assert!(ends(claimed, 1) && ends(word_of(None), 1));
        assert!(!ends(claimed, 0) && !ends(NOBODY, 1));
        word.stopped();
        assert!(!word.runs());
        // One that stays in its section past the patience is silent, and its end changes that no more.
        let late = Word::new();
        late.online();
        assert!(late.enter());
        assert!(late.give_up());
        late.leave();
        late.stopped();
        assert!(late.silent() && !late.runs() && !late.in_section());
    }

    /// The NMI's frame is on one processor's stack, which says whose: the frame lies below the top
    /// and no further down than the stack is long.
    #[test]
    fn the_stack_names_the_processor() {
        let size = 0x4000;
        let tops = [Some(0x1_0000), None, Some(0x3_0000)];
        let by = |frame| taken_by(frame, size, tops.into_iter());
        assert_eq!(by(0x1_0000 - 176), Some(0));
        assert_eq!(by(0x3_0000 - 176), Some(2));
        assert_eq!(by(0x3_0000 - size), Some(2), "its lowest byte");
        assert_eq!(by(0x3_0000 - size - 8), None, "below it");
        assert_eq!(by(0x3_0000), None, "its top is past its end");
        assert_eq!(by(0x2_0000), None, "on no NMI stack");
    }
}
