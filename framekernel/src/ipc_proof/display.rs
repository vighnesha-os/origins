//! Boot proof of the display capability (ADR-0021 G1 to G3; ADR-0005 Amendment 12; TASKS item
//! 239): ring-3 programs hold the display one after another, reach it through the system calls,
//! and the kernel takes it back from each in a different way, and looks at the screen through its
//! own mapping.
//!
//! - **Refused:** the first holder's handle maps nothing executable, no part of the display, not
//!   for reading alone, not into another process, and not twice; its mapping cannot be reduced; the
//!   handle can be neither duplicated nor sent.
//! - **Described:** `display_info` gives a holder the size, the line, the format and the length the
//!   kernel found, and refuses a structure too short, one it cannot reach, and what is not the display.
//! - **Cleared:** it then reads its mapping, the padding of each line and the end of the last page with
//!   it, and finds zero, though the console had drawn. So does the second holder, after the first has
//!   drawn on all of it. QEMU's screen is read whole; of one with more than [`LOOKED_AT`] words, as many
//!   are read from its start as from its end, since each read goes over the bus.
//! - **The display, and all of it:** what the first holder writes to every word is what the kernel
//!   reads through its own mapping of the display. Its account is charged nothing. Every page of its
//!   mapping is for a program, to read and write and never to execute, and uncached.
//! - **Nobody else draws:** the kernel prints a line while the holder has the screen. It is on the UART,
//!   and what the holder drew is still on all of the screen.
//! - **One holder:** while it has the display, another process is refused it, and a process that
//!   was never lent it can neither map nor close it by the value of the holder's handle.
//! - **Taken back,** three ways. The first holder closes its handle: no page of the display is mapped
//!   for it any more, and its next read faults. The
//!   second ends without unmapping it, by jumping into its mapping, where the instruction fetch
//!   faults. The third draws without pause on another processor, where there is one, and never
//!   asks for anything again: the kernel takes the display away, and its next write faults. Each
//!   time the console has the screen again, with its own line first on it, which xtask compares
//!   with what the screen shows.
//! - **Only the display is taken back:** a holder unmaps it, maps an object of its own at the same
//!   place and closes its handle. The object stays.
//! - **A handle from before** stands for nothing: the kernel takes the display from a holder that
//!   waits, and leaves no page of it mapped there, and lends it to another. The first one's handle then
//!   maps nothing and still describes the display, and closing it takes nothing from the second.
//! - **An ended process** is not lent it: the console keeps the screen.
//! - **Costs,** as figures that judge nothing (G1 (e)): the hand-over with its clear, one frame
//!   drawn through the mapping, and the largest message copied from the screen and to it by the
//!   kernel, which copies with interrupts on (the coordinating session's ruling Q5 on TASKS item
//!   239).
//!
//! A processor that does not answer while the display is taken back, and a change of the holder's address
//! space that does not end, are the panic boot's alone (`unreached`): they last for seconds.
//!
//! A machine whose display cannot be lent says why, and has nothing to prove. If the proof fails,
//! the display is not lent in that boot ([`display::withhold`]; ADR-0013 R2).
#![forbid(unsafe_code)]

use alloc::vec::Vec;
use core::fmt::Write;
use core::ops::Range;

use origin_abi::limits::MAX_MESSAGE_BYTES;
use origin_abi::{
    Error, Handle, OK, display_info, map_access, pixel_format, rights, syscall as sys,
};
use origin_frame::display::{DisplayMemory, PixelOrder};

use super::memory_objects::{
    FIXED, OBJECT_1, PLENTY, Program, READ, READ_WRITE, create_object, faulting_read, limits,
    map_object, map_pages, object_pages, out, protect_mapping, request_at, unmap_mapping,
};
use super::ready::{CLOCKS, FETCH, PRESENT, Ready, WRITE, clock, kernel_channel, pseudo, tell};
use super::{
    Arg, Imm, MSG, Script, Step, Want, await_end, close, copy32, create, dup, h, readable,
    reported_u64, slot_addr, step, value_at, write_slot,
};
use crate::console::{Console, LENDING};
use crate::cpu::{self, CpuIndex};
use crate::display::{self, NotLent};
use crate::ipc::{self, Object};
use crate::lending::{Refused, State};
use crate::mapping::PAGE;
use crate::process::{Ending, Process};
use crate::{memory, sched};

#[cfg(origin_panic_boot)]
pub(crate) mod unreached;

/// Where a holder's mapping of a display of `pages` pages is.
const fn all_of(pages: u64) -> Range<u64> {
    AT..AT + pages * PAGE
}

/// Where a holder maps the display, and where a second mapping of it would go: a gigabyte each,
/// clear of everything else a proof's program has.
const AT: u64 = 0x0000_0010_0000_0000;
const ELSEWHERE: u64 = 0x0000_0011_0000_0000;

/// What the first holder draws.
const FIRST: u32 = 0x00A5_5A3C;
/// What the second draws: two `ud2` instructions, so a processor that executed it, rather than
/// refusing to fetch it, would end the program with another exception than a page fault.
const SECOND: u32 = 0x0B0F_0B0F;
/// What the third draws.
const THIRD: u32 = 0x0033_7755;

/// The map requests, at `request_at(k)` in every program: the whole display, and then each form it
/// refuses, and last an object of one page where the display was.
const WHOLE: u64 = 0;
const EXECUTE: u64 = 1;
const PART: u64 = 2;
const READ_ONLY: u64 = 3;
const AGAIN: u64 = 4;
const INSTEAD: u64 = 5;

/// Where the display is described: a structure of the size the interface has, and one four bytes
/// short.
const INFO: u64 = request_at(6);
const SHORT_INFO: u64 = request_at(7);

/// Handle slots: the process's own handle is in slot 0.
const DISPLAY: u64 = 1;
const OTHER: u64 = 2;
const KERNEL: u64 = 3;
/// A second channel from the kernel, for a holder that waits for it twice.
const KERNEL_AGAIN: u64 = 7;
/// The two ends of a channel of the first holder's own.
const OWN: u64 = 4;

/// An object of the program's own.
const OBJECT: u64 = 6;

/// Where a program keeps its count of frames and a word to write.
const FRAMES: u64 = 20;
const WORD: u64 = 21;
/// What that word is.
const OWN_WORD: u32 = 0x00C0_FFEE;

/// How long a program may take to draw or read the whole screen: some millions of uncached
/// accesses, on an emulated processor that shares its host.
const PATIENCE: u64 = 60;

const PSEUDO_OR32: u64 = -10i64 as u64;
const PSEUDO_FILL32: u64 = -11i64 as u64;
const PSEUDO_DRAW: u64 = -12i64 as u64;
const PSEUDO_JUMP: u64 = -13i64 as u64;

/// The most words of the display that are read back at a time: each read is one over the bus, at a
/// microsecond or more on real hardware (an assumption; ADR-0021 measured writes alone), and a large screen
/// has eight million. QEMU's has fewer than this, and is read whole.
const LOOKED_AT: usize = 1 << 20;

/// The words that are read back, of a display of `words`: all, or as many from its start as from its end.
const fn looked_at(words: usize) -> [Range<usize>; 2] {
    if words <= LOOKED_AT {
        [0..words, words..words]
    } else {
        [0..LOOKED_AT / 2, words - LOOKED_AT / 2..words]
    }
}

/// Every word of the mapping that is looked at holds zero.
fn all_zero(script: &mut Script, memory: &DisplayMemory) {
    for words in looked_at(memory.words()) {
        if !words.is_empty() {
            script.call(pseudo(
                PSEUDO_OR32,
                [AT + 4 * words.start as u64, words.len() as u64, 0, 0],
                Want::Value(0),
            ));
        }
    }
}

/// Writes `value` to each of the `words` words of the mapping.
const fn fill(words: u64, value: u32) -> Step {
    pseudo(PSEUDO_FILL32, [AT, words, value as u64, 0], Want::Nothing)
}

/// Does so for ever, counting the frames at `out(FRAMES)`.
const fn draw(words: u64, value: u32) -> Step {
    pseudo(
        PSEUDO_DRAW,
        [AT, words, value as u64, out(FRAMES)],
        Want::Nothing,
    )
}

/// Jumps into the mapping.
const fn jump() -> Step {
    pseudo(PSEUDO_JUMP, [AT, 0, 0, 0], Want::Nothing)
}

/// A program, its scratch memory holding the requests for a display of `pages` pages. It may have
/// one page of memory of its own.
fn program(pages: u64) -> Option<Program> {
    let program = Program::bare(limits(1, 2, PLENTY))?;
    program.image.write(OBJECT_1, &object_pages(1))?;
    program
        .image
        .write(out(WORD), &u64::from(OWN_WORD).to_le_bytes())?;
    let requests: [(u64, Vec<u8>); 6] = [
        (WHOLE, map_pages(READ_WRITE, FIXED, 0, pages, AT)),
        (
            EXECUTE,
            map_pages(READ | map_access::EXECUTE, FIXED, 0, pages, AT),
        ),
        (PART, map_pages(READ_WRITE, FIXED, 0, pages - 1, AT)),
        (READ_ONLY, map_pages(READ, FIXED, 0, pages, AT)),
        (AGAIN, map_pages(READ_WRITE, FIXED, 0, pages, ELSEWHERE)),
        (INSTEAD, map_pages(READ_WRITE, FIXED, 0, 1, AT)),
    ];
    for (k, request) in requests {
        program.image.write(request_at(k), &request)?;
    }
    for (at, size) in [
        (INFO, display_info::SIZE),
        (SHORT_INFO, display_info::SIZE - 4),
    ] {
        program.image.write(at, &size.to_le_bytes())?;
    }
    Some(program)
}

/// A map of the display behind `object`, into `process`, as request `k` asks.
fn map(process: Arg, object: Arg, k: u64, want: i64) -> Step {
    map_object(process, object, k, out(0), want)
}

/// `display_info` of the display behind `display`, into the structure at `info`.
fn describe(display: Arg, info: u64, want: i64) -> Step {
    step("", sys::DISPLAY_INFO, &[display, Imm(info)], want)
}

/// The format `display_info` names `memory`'s in, and a word for it.
fn format_of(memory: &DisplayMemory) -> (u32, &'static str) {
    match memory.order() {
        PixelOrder::Bgrx => (pixel_format::BGRX, "blue"),
        PixelOrder::Rgbx => (pixel_format::RGBX, "red"),
    }
}

/// Describes `memory` into [`INFO`], and reports each 32-bit word the kernel writes there.
fn described(p: &mut Program, memory: &DisplayMemory) {
    let length = memory.bytes();
    p.script.call(describe(h(DISPLAY), INFO, OK));
    for (at, word) in [
        (display_info::WIDTH_AT, memory.width()),
        (display_info::HEIGHT_AT, memory.height()),
        (display_info::STRIDE_AT, memory.stride()),
        (display_info::FORMAT_AT, format_of(memory).0),
        (display_info::FORMAT_AT + 4, 0),
        (display_info::LENGTH_AT, length as u32),
        (display_info::LENGTH_AT + 4, (length >> 32) as u32),
    ] {
        p.script
            .call(value_at("", INFO + at as u64, u64::from(word)));
    }
}

/// Each line ends `: display failed` unless all of it holds.
fn verdict(ok: bool) -> &'static str {
    if ok { "" } else { ": display failed" }
}

/// Whether every word of the display that is looked at holds `value`, read through the kernel's own
/// mapping.
fn shows(memory: &DisplayMemory, value: u32) -> bool {
    looked_at(memory.words())
        .into_iter()
        .flatten()
        .all(|word| memory.read(word) == Some(value))
}

/// Whether `process` has the whole display at [`AT`], every page of it for a program, to read and write
/// and never to execute, and uncached.
fn mapped_as_it_must_be(process: &Process, memory: &DisplayMemory) -> bool {
    process.memory().is_some_and(|space| {
        (0..memory.pages()).all(|k| {
            space
                .translate(AT + k * PAGE)
                .is_some_and(|t| t.user && t.writable && !t.executable && t.uncached)
        })
    })
}

/// Whether no page of the display is mapped for `process`, which lives.
fn none_of_it(process: &Process, memory: &DisplayMemory) -> bool {
    process
        .memory()
        .is_some_and(|space| (0..memory.pages()).all(|k| space.translate(AT + k * PAGE).is_none()))
}

/// The console has the screen, and may lend it again.
fn with_the_console() -> bool {
    LENDING.state() == State::Console
}

// ------------------------------------------------------------------ the first holder

/// The first holder's script. Returns where its clocks' reports begin.
fn first_script(p: &mut Program, memory: &DisplayMemory) -> usize {
    let (pages, words) = (memory.pages(), memory.words() as u64);
    let denied = Error::AccessDenied.raw();
    let invalid = Error::InvalidArgs.raw();
    let display = h(DISPLAY);
    let bytes = (pages * PAGE).min(MAX_MESSAGE_BYTES as u64);
    // What it is told of the display, and what it is refused.
    described(p, memory);
    let s = &mut p.script;
    s.call(describe(display, SHORT_INFO, invalid));
    s.call(describe(display, AT, Error::Fault.raw()));
    s.call(describe(h(0), INFO, Error::WrongType.raw()));
    // What the handle does not allow.
    s.call(map(h(0), display, EXECUTE, denied));
    s.call(map(h(0), display, PART, invalid));
    s.call(map(h(0), display, READ_ONLY, invalid));
    s.call(map(h(OTHER), display, WHOLE, denied));
    s.call(dup("", display, rights::MAP, OWN, denied));
    s.call(create(OWN));
    s.call(step(
        "",
        sys::CHANNEL_WRITE,
        &[h(OWN), Imm(MSG), Imm(4), Imm(slot_addr(DISPLAY)), Imm(1)],
        denied,
    ));
    // What it does, once.
    s.call(map(h(0), display, WHOLE, OK));
    s.call(map(h(0), display, AGAIN, Error::Limit.raw()));
    s.call(protect_mapping(h(0), AT, pages * PAGE, READ, denied));
    all_zero(s, memory);
    s.call(clock(0));
    s.call(fill(words, FIRST));
    s.call(clock(1));
    s.call(value_at("", AT + 4 * (words - 1), u64::from(FIRST)));
    // The largest message, from the screen and back to the same place.
    s.call(clock(2));
    s.call(step(
        "",
        sys::CHANNEL_WRITE,
        &[h(OWN), Imm(AT), Imm(bytes), Imm(0), Imm(0)],
        OK,
    ));
    s.call(clock(3));
    s.call(step(
        "",
        sys::CHANNEL_READ,
        &[
            h(OWN + 1),
            Imm(AT),
            Imm(bytes),
            Imm(0),
            Imm(0),
            Imm(super::SIZES),
        ],
        OK,
    ));
    s.call(clock(4));
    let clocks = s.reported();
    for k in 0..5 {
        s.call(value_at("", out(CLOCKS + k), 0));
        s.call(value_at("", out(CLOCKS + k) + 4, 0));
    }
    // The kernel looks at the screen, and lets it go on; then at its mapping.
    s.call(readable(h(KERNEL)));
    s.call(close("", display, OK));
    s.call(readable(h(KERNEL_AGAIN)));
    s.call(faulting_read(AT));
    clocks
}

/// Lends the display to `ready` and puts the handle in its slot [`DISPLAY`]: the handle, and the
/// microseconds it took.
fn lend(com1: &Console, ready: &Ready, tsc_hz: u64) -> Result<(Handle, u64), NotLent> {
    let from = cpu::rdtsc();
    let handle = display::lend_display(&ready.process, com1)?;
    let micros = cpu::rdtsc().wrapping_sub(from) / (tsc_hz / 1_000_000).max(1);
    if write_slot(&ready.process, DISPLAY, handle) {
        Ok((handle, micros))
    } else {
        Err(NotLent::Failed(Error::Fault))
    }
}

/// The figures of the first holder's clocks, in microseconds: a frame, the largest message from the
/// screen, and to it.
fn figures(reports: &[u64], clocks: usize) -> Option<[u64; 3]> {
    let at = |k: usize| reported_u64(reports, clocks + 2 * k);
    let between = |a: usize, b: usize| Some(at(b)?.checked_sub(at(a)?)? / 1000);
    Some([between(0, 1)?, between(2, 3)?, between(3, 4)?])
}

/// The first holder, and what nobody else can do meanwhile.
fn first(
    com1: &mut Console,
    memory: &DisplayMemory,
    other: &Ready,
    cpu: CpuIndex,
    tsc_hz: u64,
) -> Option<bool> {
    let pages = memory.pages();
    let mut p = program(pages)?;
    let clocks = first_script(&mut p, memory);
    let ready = Ready::new(p)?;
    let (kernel, go) = kernel_channel(&ready, KERNEL)?;
    let (kernel_again, go_again) = kernel_channel(&ready, KERNEL_AGAIN)?;
    let strong = ready
        .process
        .grant(Object::Process(other.process.clone()), rights::PROCESS)
        .ok()?;
    write_slot(&ready.process, OTHER, strong).then_some(())?;
    let (handle, micros) = match lend(com1, &ready, tsc_hz) {
        Ok(lent) => lent,
        Err(why) => {
            let _ = writeln!(
                com1,
                "origin-kernel: display: the first holder was not lent it: {why}{}",
                verdict(false)
            );
            return None;
        }
    };
    let lent = LENDING.state() == State::Lent;
    // It has drawn, and waits for the kernel, once it has reported its clocks.
    let wanted = clocks + 10;
    ready.start(cpu)?;
    let drawn = || ready.process.reports().len() >= wanted || ready.process.ending().is_some();
    sched::yield_until(drawn, tsc_hz, PATIENCE);
    let mapped = mapped_as_it_must_be(&ready.process, memory);
    let _ = writeln!(
        com1,
        "origin-kernel: display: a holder has the screen, and this line is on the UART alone"
    );
    let all_of_it = shows(memory, FIRST);
    let uncharged = ready.process.account.committed() == 0;

    // Nobody else has it, or can have it, meanwhile.
    let second_lend =
        display::lend_display(&other.process, com1) == Err(NotLent::Refused(Refused::Out));
    let mut p = program(pages)?;
    p.script
        .call(map(h(0), Imm(handle), WHOLE, Error::BadHandle.raw()));
    p.script
        .call(close("", Imm(handle), Error::BadHandle.raw()));
    let stranger = Ready::new(p)?;
    stranger.start(cpu)?;
    let no_handle = stranger.gone(tsc_hz, 10)
        && stranger.right()
        && stranger.process.ending() == Some(Ending::Exited(0));
    let still = LENDING.state() == State::Lent;

    // It closes its handle, and waits.
    let told = tell(&kernel, go);
    let closes = || ready.process.reports().len() >= wanted + 2 || ready.process.ending().is_some();
    sched::yield_until(closes, tsc_hz, 10);
    let none = with_the_console() && none_of_it(&ready.process, memory);
    let told = told && tell(&kernel_again, go_again);
    let _ = await_end(&ready.process, tsc_hz, 10);
    let script = told && ready.right();
    let faulted = ready.faulted(&all_of(pages), 0, PRESENT | WRITE | FETCH);
    let closed = none && faulted && with_the_console();
    let _ = ready.gone(tsc_hz, 10);

    if told {
        ready.explain(com1, "display", "first");
    }
    let held = lent && still && script && mapped && all_of_it && uncharged;
    let _ = writeln!(
        com1,
        "origin-kernel: display: lent as {pages} pages, read and write; display_info told its holder {} by {} pixels, {} bytes a line, {} first, and refused a short structure, one it could not write and what is not the display; its handle maps nothing executable, no part, not for reading alone, not into another process and not twice, and is neither duplicated nor sent; its holder read zero first in each of the {} words looked at: {script}; its mapping is uncached and no page of it can be executed: {mapped}; what it wrote is in each of those words, after a line the kernel printed meanwhile: {all_of_it}; it was charged no memory: {uncharged}{}",
        memory.width(),
        memory.height(),
        memory.stride(),
        format_of(memory).1,
        looked_at(memory.words())
            .map(|words| words.len())
            .iter()
            .sum::<usize>(),
        verdict(held)
    );
    let alone = second_lend && no_handle;
    let _ = writeln!(
        com1,
        "origin-kernel: display: while it was lent another process was refused it: {second_lend}; a process without the handle could neither map nor close it: {no_handle}{}",
        verdict(alone)
    );
    let _ = writeln!(
        com1,
        "origin-kernel: display: its holder closed the handle, and the console had the screen with no page of it left mapped: {none}; its next read faulted: {faulted}{}",
        verdict(closed)
    );
    let shown = figures(&ready.process.reports(), clocks);
    let _ = match shown {
        Some([frame, from, to]) => writeln!(
            com1,
            "origin-kernel: display: {} KiB handed over, cleared, in {micros} us; one frame written through the mapping in {frame} us; the largest message copied from the screen in {from} us and to it in {to} us, with interrupts on (figures of this machine; no budget)",
            memory.bytes() >> 10
        ),
        None => writeln!(
            com1,
            "origin-kernel: display: its holder's clocks could not be read{}",
            verdict(false)
        ),
    };
    Some(held && alone && closed && shown.is_some())
}

// ------------------------------------------------------------------ the holders after it

/// The second holder, `ready`, whose script [`second_script`] wrote: it finds nothing of the first,
/// and ends without giving the display back.
fn second(
    com1: &mut Console,
    memory: &DisplayMemory,
    ready: &Ready,
    cpu: CpuIndex,
    tsc_hz: u64,
) -> Option<bool> {
    if let Err(why) = lend(com1, ready, tsc_hz) {
        let _ = writeln!(
            com1,
            "origin-kernel: display: the second holder was not lent it: {why}{}",
            verdict(false)
        );
        return None;
    }
    ready.start(cpu)?;
    let gone = ready.gone(tsc_hz, PATIENCE);
    let cleared = ready.right();
    let fetch = ready.faulted(&all_of(memory.pages()), PRESENT | FETCH, WRITE);
    let back = gone && with_the_console();
    ready.explain(com1, "display", "second");
    let _ = writeln!(
        com1,
        "origin-kernel: display: a second holder read zero, nothing of the first's: {cleared}; it jumped into its mapping and the fetch faulted: {fetch}; it ended with the display mapped, and the console had the screen by its TERMINATED: {back}{}",
        verdict(cleared && fetch && back)
    );
    // It has ended: it can be lent nothing.
    let dead = matches!(
        display::lend_display(&ready.process, com1),
        Err(NotLent::Failed(_))
    ) && with_the_console();
    let _ = writeln!(
        com1,
        "origin-kernel: display: a process that has ended is not lent it, and the console keeps the screen: {dead}{}",
        verdict(dead)
    );
    Some(cleared && fetch && back && dead)
}

/// A holder that unmaps the display itself, puts an object of its own in the same place and closes its
/// handle: the kernel takes the display back, and the object stays where it is.
fn instead(com1: &mut Console, memory: &DisplayMemory, cpu: CpuIndex, tsc_hz: u64) -> Option<bool> {
    let mut p = program(memory.pages())?;
    let s = &mut p.script;
    s.call(map(h(0), h(DISPLAY), WHOLE, OK));
    s.call(unmap_mapping(h(0), AT, memory.bytes(), OK));
    s.call(create_object(OBJECT_1, OBJECT, OK));
    s.call(map(h(0), h(OBJECT), INSTEAD, OK));
    s.call(describe(h(OBJECT), INFO, Error::WrongType.raw()));
    s.call(copy32(out(WORD), AT));
    s.call(close("", h(DISPLAY), OK));
    s.call(value_at("", AT, u64::from(OWN_WORD)));
    let ready = Ready::new(p)?;
    if let Err(why) = lend(com1, &ready, tsc_hz) {
        let _ = writeln!(
            com1,
            "origin-kernel: display: a holder that unmaps it was not lent it: {why}{}",
            verdict(false)
        );
        return None;
    }
    ready.start(cpu)?;
    let ended = ready.gone(tsc_hz, 10) && ready.process.ending() == Some(Ending::Exited(0));
    let stays = ended && ready.right();
    let back = with_the_console();
    ready.explain(com1, "display", "unmapping");
    let _ = writeln!(
        com1,
        "origin-kernel: display: a holder unmapped it, mapped an object of its own in its place and closed its handle: the object stayed: {stays}; the console had the screen: {back}{}",
        verdict(stays && back)
    );
    Some(stays && back)
}

/// The kernel takes the display from a holder that waits, and lends it to another process. The first
/// one's handle then stands for nothing: it maps nothing, the place it had is free, and closing it
/// takes nothing from the second. It still describes the display. The second never runs, and gives the
/// display back when the kernel gives up launching it.
fn stale(com1: &mut Console, memory: &DisplayMemory, cpu: CpuIndex, tsc_hz: u64) -> Option<bool> {
    let mut p = program(memory.pages())?;
    p.script.call(map(h(0), h(DISPLAY), WHOLE, OK));
    let mapped = p.script.reported();
    p.script.call(readable(h(KERNEL)));
    let denied = Error::AccessDenied.raw();
    p.script.call(map(h(0), h(DISPLAY), WHOLE, denied));
    p.script.call(map(h(0), h(DISPLAY), AGAIN, denied));
    let invalid = Error::InvalidArgs.raw();
    p.script
        .call(unmap_mapping(h(0), AT, memory.bytes(), invalid));
    described(&mut p, memory);
    p.script.call(close("", h(DISPLAY), OK));
    let ready = Ready::new(p)?;
    let next = Ready::new(program(memory.pages())?)?;
    let (kernel, go) = kernel_channel(&ready, KERNEL)?;
    if let Err(why) = lend(com1, &ready, tsc_hz) {
        let _ = writeln!(
            com1,
            "origin-kernel: display: a holder that waits was not lent it: {why}{}",
            verdict(false)
        );
        return None;
    }
    ready.start(cpu)?;
    let waits = || ready.process.reports().len() >= mapped || ready.process.ending().is_some();
    sched::yield_until(waits, tsc_hz, 10);
    let recalled = display::recall();
    sched::yield_until(with_the_console, tsc_hz, 10);
    let none = none_of_it(&ready.process, memory);
    let lent = lend(com1, &next, tsc_hz).is_ok();
    let told = tell(&kernel, go);
    let ended = ready.gone(tsc_hz, 10) && ready.process.ending() == Some(Ending::Exited(0));
    let nothing = recalled && told && ended && ready.right();
    let kept = lent && LENDING.state() == State::Lent;
    // The second has no thread, so nothing of it is ever reaped: it is abandoned, as by a launch that
    // failed, and the display goes back with everything else it has.
    next.process.abandon();
    let back = with_the_console();
    ready.explain(com1, "display", "waiting");
    let _ = writeln!(
        com1,
        "origin-kernel: display: the kernel took it from a holder that waited, with no page of it left mapped: {none}; and lent it to another: the first one's handle mapped nothing, still described it and was closed: {nothing}; the second kept the display: {kept}; it was abandoned before it ran, and the console had the screen: {back}{}",
        verdict(none && nothing && kept && back)
    );
    Some(none && nothing && kept && back)
}

/// A program that holds the display and draws on all of it, again and again, without pause.
pub(crate) struct DrawsForEver(Ready);

impl DrawsForEver {
    /// How often it has drawn the whole display.
    fn frames(&self) -> u64 {
        let space = self.0.process.memory();
        space
            .and_then(|space| space.read_u64(out(FRAMES)))
            .unwrap_or(0)
    }

    /// It has drawn the whole display twice, and goes on.
    pub(crate) fn draws(&self) -> bool {
        self.frames() >= 2 && self.0.process.ending().is_none()
    }
}

/// Lends the display to a new program, starts it on `cpu`, and gives it time to draw the whole of it
/// twice ([`DrawsForEver::draws`]). Also the panic boot's, whose panic finds it drawing.
pub(crate) fn draw_for_ever(
    com1: &mut Console,
    memory: &DisplayMemory,
    cpu: CpuIndex,
    tsc_hz: u64,
) -> Option<DrawsForEver> {
    let (pages, words) = (memory.pages(), memory.words() as u64);
    let mut p = program(pages)?;
    p.script.call(map(h(0), h(DISPLAY), WHOLE, OK));
    all_zero(&mut p.script, memory);
    p.script.call(draw(words, THIRD));
    let ready = Ready::new(p)?;
    if let Err(why) = lend(com1, &ready, tsc_hz) {
        let _ = writeln!(
            com1,
            "origin-kernel: display: a holder that draws without pause was not lent it: {why}{}",
            verdict(false)
        );
        return None;
    }
    ready.start(cpu)?;
    let program = DrawsForEver(ready);
    sched::yield_until(
        || program.frames() >= 2 || program.0.process.ending().is_some(),
        tsc_hz,
        PATIENCE,
    );
    Some(program)
}

/// A third holder draws without pause on `cpu`, and the kernel takes the display from it.
fn third(
    com1: &mut Console,
    memory: &DisplayMemory,
    cpu: CpuIndex,
    elsewhere: bool,
    tsc_hz: u64,
) -> Option<bool> {
    let program = draw_for_ever(com1, memory, cpu, tsc_hz)?;
    let drawing = program.draws();
    let DrawsForEver(ready) = program;
    let from = cpu::rdtsc();
    let recalled = display::recall();
    let micros = cpu::rdtsc().wrapping_sub(from) / (tsc_hz / 1_000_000).max(1);
    // On a loaded host its processor may have been too late to answer, and the kernel asks again.
    sched::yield_until(with_the_console, tsc_hz, 10);
    let with_console = with_the_console();
    let _ = await_end(&ready.process, tsc_hz, 10);
    let stopped = ready.faulted(&all_of(memory.pages()), WRITE, PRESENT | FETCH) && ready.right();
    let gone = ready.gone(tsc_hz, 10);
    ready.explain(com1, "display", "third");
    let nobody = !display::recall();
    let ok = drawing && recalled && with_console && stopped && gone && nobody;
    let _ = writeln!(
        com1,
        "origin-kernel: display: a third holder drew without pause{}: {drawing}; the kernel took the display from it, in {micros} us with the console's line: {}; its next write faulted: {stopped}{}",
        if elsewhere {
            " on another processor"
        } else {
            ""
        },
        recalled && with_console && nobody,
        verdict(ok)
    );
    Some(ok)
}

// ------------------------------------------------------------------ the proof

/// The holders, one after another.
fn holders(
    com1: &mut Console,
    memory: &DisplayMemory,
    cpus: &[CpuIndex],
    bsp: CpuIndex,
    tsc_hz: u64,
) -> bool {
    let (pages, words) = (memory.pages(), memory.words() as u64);
    let far = cpus.iter().copied().find(|&c| c != bsp);
    let on = far.unwrap_or(bsp);
    let second_holder = || {
        let mut p = program(pages)?;
        p.script.call(map(h(0), h(DISPLAY), WHOLE, OK));
        all_zero(&mut p.script, memory);
        p.script.call(fill(words, SECOND));
        p.script.call(jump());
        Ready::new(p)
    };
    let ran = second_holder().and_then(|other| {
        Some([
            first(com1, memory, &other, on, tsc_hz)?,
            second(com1, memory, &other, on, tsc_hz)?,
            instead(com1, memory, on, tsc_hz)?,
            stale(com1, memory, on, tsc_hz)?,
            third(com1, memory, on, far.is_some(), tsc_hz)?,
        ])
    });
    match ran {
        Some(parts) => parts == [true; 5],
        None => {
            let _ = writeln!(
                com1,
                "origin-kernel: display: the proof's programs could not be built, lent the display or started{}",
                verdict(false)
            );
            false
        }
    }
}

/// The display proof, with a leak check of its own. Called from the boot flow with every
/// scheduler running, after the proofs whose lines the screen would lose: what is on the screen
/// when the display is lent is gone for good.
pub(crate) fn prove_display(
    com1: &mut Console,
    cpus: &[CpuIndex],
    bsp: CpuIndex,
    tsc_hz: u64,
) -> bool {
    let display = match display::memory() {
        Ok(display) => display,
        Err(why) => {
            let _ = writeln!(
                com1,
                "origin-kernel: display: {why}; it is lent to nobody, and there is nothing to prove"
            );
            return true;
        }
    };
    // Settled first, so that only this proof moves the counts (TASKS item 67).
    let settled_before = sched::settle(tsc_hz);
    let before = memory::stats();
    let ok = holders(com1, display, cpus, bsp, tsc_hz);
    let same = || {
        memory::stats().map(|(h, f)| (h.bytes_in_use, f))
            == before.map(|(h, f)| (h.bytes_in_use, f))
    };
    ipc::reap_closed();
    let settled_after = sched::settle(tsc_hz);
    sched::yield_until(same, tsc_hz, 2);
    let back = same() && settled_before.is_ok() && settled_after.is_ok();
    let (heap_now, frames_now) = memory::stats().map_or((0, 0), |(h, f)| (h.bytes_in_use, f));
    // After the counts are read, so that the words' own allocation is not in them.
    let unsettled = sched::not_settled(settled_before, settled_after);
    let (heap_before, frames_before) = before.map_or((0, 0), |(h, f)| (h.bytes_in_use, f));
    let _ = writeln!(
        com1,
        "origin-kernel: display: every process and object of the proof is gone: heap {heap_now} bytes (was {heap_before}), {frames_now} free frames (was {frames_before}){unsettled}{}",
        verdict(back)
    );
    let ok = ok && back;
    if !ok {
        display::withhold();
    }
    ok
}
