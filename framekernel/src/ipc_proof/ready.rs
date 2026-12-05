//! A proof program that has its script and can be started, the kernel's channel to it, and what its
//! script reported: what the proofs of the display and of sealed images share.
#![forbid(unsafe_code)]

use alloc::vec::Vec;
use core::fmt::Write;
use core::ops::Range;

use origin_abi::{Handle, OK, rights, syscall as sys};
use origin_frame::objref::ObjectRef;
use origin_frame::proof_programs;

use super::memory_objects::{Program, out};
use super::{CODE, Imm, LIMITS, STACK, Step, Want, step, write_slot};
use crate::console::Console;
use crate::cpu::CpuIndex;
use crate::handles::Need;
use crate::ipc::{self, Object};
use crate::mapping::PAGE;
use crate::process::{Ending, Process};
use crate::sched;

/// Where a program keeps the clock's values: eight places at most.
pub(super) const CLOCKS: u64 = 4;

/// A step of the interpreter's own, reporting as `want` says.
pub(super) const fn pseudo(number: u64, args: [u64; 4], want: Want) -> Step {
    let [a, b, c, d] = args;
    Step {
        name: "",
        number,
        args: [Imm(a), Imm(b), Imm(c), Imm(d), Imm(0), Imm(0)],
        want,
    }
}

/// Reads the clock into the proof's `k`th place for it.
pub(super) fn clock(k: u64) -> Step {
    step("", sys::CLOCK_READ, &[Imm(out(CLOCKS + k))], OK)
}

/// A process with its script, not started.
pub(super) struct Ready {
    pub(super) process: ObjectRef<Process>,
    steps: Vec<Step>,
}

impl Ready {
    pub(super) fn new(program: Program) -> Option<Self> {
        let (process, steps) = program.finish()?;
        Some(Self { process, steps })
    }

    /// Starts it on `cpu`. It may run anywhere after that.
    pub(super) fn start(&self, cpu: CpuIndex) -> Option<()> {
        Process::start_thread(
            &self.process,
            cpu,
            CODE,
            STACK + PAGE,
            proof_programs::SCRIPT,
        )
        .ok()
        .map(drop)
    }

    /// Every call returned, and every report was, what its script says.
    pub(super) fn right(&self) -> bool {
        self.first_wrong().is_none()
    }

    /// The first of the script's reports that is not what it must be, or is missing: which it is,
    /// and what came.
    fn first_wrong(&self) -> Option<(usize, Option<u64>)> {
        let reports = self.process.reports();
        let wanted = self
            .steps
            .iter()
            .filter(|s| !matches!(s.want, Want::Nothing));
        let mut count = 0;
        for (at, s) in wanted.enumerate() {
            let got = reports.get(at).copied();
            let right = got.is_some_and(|got| match s.want {
                Want::Status(want) => got == want as u64,
                // A clock's value is reported as two words the script cannot know.
                Want::Value(want) => got == want || s.reports_a_clock(),
                Want::Nothing => true,
            });
            if !right {
                return Some((at, got));
            }
            count = at + 1;
        }
        (reports.len() > count).then(|| (count, reports.get(count).copied()))
    }

    /// Says which report was wrong, if one was: the line after it only says that one was.
    pub(super) fn explain(&self, com1: &mut Console, proof: &str, who: &str) {
        if let Some((at, got)) = self.first_wrong() {
            let _ = writeln!(
                com1,
                "origin-kernel: {proof}: the {who} holder's report {at} is not what its script says: {got:x?}: {proof} failed"
            );
        }
    }

    /// Its last thread ended on a page fault at one of the addresses `at`, with the bits `error` in
    /// its error code and none of `clear`.
    pub(super) fn faulted(&self, at: &Range<u64>, error: u64, clear: u64) -> bool {
        matches!(
            self.process.ending(),
            Some(Ending::Faulted { vector: 14, error: got, address })
                if at.contains(&address)
                    && got & error == error
                    && got & clear == 0
        )
    }

    /// `TERMINATED` is raised, within `seconds`: everything it held is back where it was.
    pub(super) fn gone(&self, tsc_hz: u64, seconds: u64) -> bool {
        let raised = || self.process.termination().raised();
        sched::yield_until(raised, tsc_hz, seconds);
        raised()
    }
}

impl Step {
    /// Whether it reports half of a clock's value.
    fn reports_a_clock(&self) -> bool {
        matches!(self.args.first(), Some(&Imm(at)) if (out(CLOCKS)..out(CLOCKS + 8)).contains(&at))
    }
}

/// Page-fault error code bits (Intel SDM Vol. 3A, 4.7): the page was present, a write, an
/// instruction fetch.
pub(super) const PRESENT: u64 = 1 << 0;
pub(super) const WRITE: u64 = 1 << 1;
pub(super) const FETCH: u64 = 1 << 4;

/// A channel from the kernel to `ready`, whose end goes into its `slot`: the process that
/// holds the kernel's end, never started, and that end's handle.
pub(super) fn kernel_channel(ready: &Ready, slot: u64) -> Option<(Process, Handle)> {
    let holder = Process::proof(LIMITS, (CODE, CODE + PAGE), 0)?;
    let (ours, theirs) = ipc::create_channel(&holder.account).ok()?;
    let theirs = ready
        .process
        .grant(Object::Channel(theirs), rights::CHANNEL)
        .ok()?;
    let ours = holder.grant(Object::Channel(ours), rights::CHANNEL).ok()?;
    write_slot(&ready.process, slot, theirs).then_some((holder, ours))
}

/// Sends a message from the kernel's end `go` of a [`kernel_channel`], which `kernel` holds.
pub(super) fn tell(kernel: &Process, go: Handle) -> bool {
    ipc::channel_write(
        &kernel.handles,
        &kernel.account,
        kernel.identity(),
        go,
        Need::NOTHING,
        alloc::vec![0; 4],
        &[],
        Need::NOTHING,
    )
    .is_ok()
}
