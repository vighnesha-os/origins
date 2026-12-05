//! The panic boot's part on the display's way back (TASKS item 239; owner item 450): a processor that is
//! in the holder's address space answers no shootdown, so it may still reach the screen; or the space is
//! being changed, and that change does not end. Nobody may have the screen until that has passed: not the
//! console, and not another process.
//!
//! It is in that boot and no other because it keeps a processor out of reach for seconds, which every
//! other proof would feel. Two holders, each with a kernel thread in its space, on a processor of its
//! own, that does nothing there with interrupts off:
//!
//! - **Taken from a holder that draws:** the kernel takes the display away, and the shootdown is not
//!   answered. The holder's next write faults and it ends, all while the processor stays away.
//! - **Unmapped by its holder,** which is told that a processor did not answer (`timed_out`), closes its
//!   handle and exits.
//!
//! Each time the console does not have the screen while the processor stays, the holder's `TERMINATED`
//! raised or not, and another process is refused it. Once the processor has left the space, the console
//! has the screen. A display lent after that is the panic boot's own.
//!
//! **During a change:** the kernel takes the display from a third holder, which draws, while it has that
//! space's turn to change itself. It gives up after a second, says so, and lets the space go; whoever reaps
//! threads next then ends what it began.
#![forbid(unsafe_code)]

use core::fmt::Write;
use core::sync::atomic::{AtomicBool, Ordering};

use origin_abi::{Error, OK};
use origin_frame::display::DisplayMemory;
use origin_frame::objref::ObjectRef;
use origin_frame::sync::SpinLock;
use origin_frame::userspace::UserSpace;

use super::{
    AT, DISPLAY, DrawsForEver, KERNEL, PATIENCE, PRESENT, Ready, WHOLE, WRITE, all_of, all_zero,
    close, draw_for_ever, h, kernel_channel, lend, map, program, readable, tell, unmap_mapping,
    with_the_console,
};
use crate::console::{Console, LENDING};
use crate::cpu::{self, CpuIndex};
use crate::display::{self, NotLent};
use crate::lending::{Refused, State};
use crate::process::Ending;
use crate::sched;

/// How each line of it begins.
const LINE: &str = "origin-kernel: panic boot: unreached";

/// The space the thread that stays away goes into.
static SPACE: SpinLock<Option<ObjectRef<UserSpace>>> = SpinLock::new(None);
/// It is inside, with interrupts off, and must come out.
static INSIDE: AtomicBool = AtomicBool::new(false);
static LEAVE: AtomicBool = AtomicBool::new(false);

/// The thread that goes into [`SPACE`] and answers nothing until [`LEAVE`].
extern "sysv64" fn stays_away(_: u64) -> ! {
    if let Some(space) = cpu::without_interrupts(|| SPACE.lock().take()) {
        space.stay_inside(&INSIDE, &LEAVE);
    }
    sched::finish(|| INSIDE.store(false, Ordering::Release))
}

/// Puts processor `cpu` into `holder`'s space, where it answers nothing: `None` if it did not get there.
fn keep_away(holder: &Ready, cpu: CpuIndex, tsc_hz: u64) -> Option<()> {
    let space = holder.process.memory()?;
    LEAVE.store(false, Ordering::Release);
    cpu::without_interrupts(|| *SPACE.lock() = Some(space));
    sched::spawn(cpu, stays_away, 0).ok()?;
    let inside = || INSIDE.load(Ordering::Acquire);
    sched::yield_until(inside, tsc_hz, 10);
    inside().then_some(())
}

/// What is so while the processor stays in the space of a holder that has ended, and after it has left.
struct Seen {
    /// Nobody has the screen, a second after every processor could have asked again.
    nobody: bool,
    /// Another process is refused it, for that reason.
    refused: bool,
    /// The console has it once the processor has left.
    back: bool,
}

/// Looks, lets the processor go, and looks again.
fn look(com1: &Console, other: &Ready, tsc_hz: u64) -> Seen {
    let refused =
        display::lend_display(&other.process, com1) == Err(NotLent::Refused(Refused::Stranded));
    sched::yield_until(|| LENDING.state() != State::Stranded, tsc_hz, 1);
    let nobody = LENDING.state() == State::Stranded && !LENDING.state().console_draws();
    LEAVE.store(true, Ordering::Release);
    sched::yield_until(
        || with_the_console() && !INSIDE.load(Ordering::Acquire),
        tsc_hz,
        10,
    );
    Seen {
        nobody,
        refused,
        back: with_the_console(),
    }
}

/// Says what was seen, after `how` the display went back.
fn say(com1: &mut Console, how: core::fmt::Arguments<'_>, seen: &Seen, ok: bool) -> bool {
    let ok = ok && seen.nobody && seen.refused && seen.back;
    let _ = writeln!(
        com1,
        "{LINE}: {how}; while the processor stayed nobody had the screen: {}, and another process was refused it: {}; once it had left, the console had it: {}{}",
        seen.nobody,
        seen.refused,
        seen.back,
        if ok { "" } else { ": panic boot failed" }
    );
    ok
}

/// The kernel takes the display from a holder that draws.
fn recalled(
    com1: &mut Console,
    memory: &DisplayMemory,
    [on, away]: [CpuIndex; 2],
    other: &Ready,
    tsc_hz: u64,
) -> Option<bool> {
    let program = draw_for_ever(com1, memory, on, tsc_hz)?;
    keep_away(&program.0, away, tsc_hz)?;
    let drew = program.draws();
    let DrawsForEver(ready) = program;
    let taken = display::recall() && LENDING.state() == State::Stranded;
    let ended = ready.gone(tsc_hz, 10) && ready.faulted(&all_of(memory.pages()), WRITE, PRESENT);
    let seen = look(com1, other, tsc_hz);
    Some(say(
        com1,
        format_args!(
            "taken from a holder that drew: {drew}, while CPU {} in its space answered nothing: {taken}; its next write faulted and it ended: {ended}",
            away.get()
        ),
        &seen,
        drew && taken && ended,
    ))
}

/// Its holder unmaps the display, closes its handle and exits.
fn unmapped(
    com1: &mut Console,
    memory: &DisplayMemory,
    [on, away]: [CpuIndex; 2],
    other: &Ready,
    tsc_hz: u64,
) -> Option<bool> {
    let mut p = program(memory.pages())?;
    let s = &mut p.script;
    s.call(map(h(0), h(DISPLAY), WHOLE, OK));
    all_zero(s, memory);
    let mapped = s.reported();
    s.call(readable(h(KERNEL)));
    s.call(unmap_mapping(
        h(0),
        AT,
        memory.bytes(),
        Error::TimedOut.raw(),
    ));
    s.call(close("", h(DISPLAY), OK));
    let ready = Ready::new(p)?;
    let (kernel, go) = kernel_channel(&ready, KERNEL)?;
    lend(com1, &ready, tsc_hz).ok()?;
    ready.start(on)?;
    sched::yield_until(|| ready.process.reports().len() >= mapped, tsc_hz, PATIENCE);
    keep_away(&ready, away, tsc_hz)?;
    let told = tell(&kernel, go);
    let ended = ready.gone(tsc_hz, 20) && ready.process.ending() == Some(Ending::Exited(0));
    let timed_out = told && ready.right();
    ready.explain(com1, "display", "unmapping");
    let seen = look(com1, other, tsc_hz);
    Some(say(
        com1,
        format_args!(
            "unmapped by its holder, which was told that a processor did not answer: {timed_out}; it closed its handle and ended: {ended}"
        ),
        &seen,
        timed_out && ended,
    ))
}

/// The kernel takes the display from a holder that draws, whose space is being changed for longer than it
/// waits.
fn during_a_change(
    com1: &mut Console,
    memory: &DisplayMemory,
    on: CpuIndex,
    other: &Ready,
    tsc_hz: u64,
) -> Option<bool> {
    let program = draw_for_ever(com1, memory, on, tsc_hz)?;
    let drew = program.draws();
    let DrawsForEver(ready) = program;
    let space = ready.process.memory()?;
    let (mut nobody, mut refused) = (false, false);
    space.while_changing(|| {
        nobody = display::recall() && LENDING.state() == State::Stranded;
        refused =
            display::lend_display(&other.process, com1) == Err(NotLent::Refused(Refused::Stranded));
    });
    drop(space);
    sched::yield_until(with_the_console, tsc_hz, 10);
    let back = with_the_console();
    let ended = ready.gone(tsc_hz, 10) && ready.faulted(&all_of(memory.pages()), WRITE, PRESENT);
    let ok = drew && nobody && refused && back && ended;
    let _ = writeln!(
        com1,
        "{LINE}: taken from a holder that drew: {drew}, while its address space was being changed: nobody had the screen: {nobody}, and another process was refused it: {refused}; once that change had ended, the console had it: {back}; its next write faulted and it ended: {ended}{}",
        if ok { "" } else { ": panic boot failed" }
    );
    Some(ok)
}

/// All three, on a machine with the two processors they need besides the boot processor. `false` if a part
/// of it did not hold, or could not be set up, which it says.
pub(crate) fn prove(
    com1: &mut Console,
    memory: &DisplayMemory,
    cpus: [CpuIndex; 2],
    tsc_hz: u64,
) -> bool {
    let ran = program(memory.pages())
        .and_then(Ready::new)
        .and_then(|other| {
            Some([
                recalled(com1, memory, cpus, &other, tsc_hz)?,
                unmapped(com1, memory, cpus, &other, tsc_hz)?,
                during_a_change(com1, memory, cpus[0], &other, tsc_hz)?,
            ])
        });
    if ran.is_none() {
        LEAVE.store(true, Ordering::Release);
        let _ = writeln!(com1, "{LINE}: it could not be set up: panic boot failed");
    }
    ran == Some([true; 3])
}
