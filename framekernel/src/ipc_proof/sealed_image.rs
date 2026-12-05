//! Boot proof of sealed images (ADR-0005 K5 and K6; ONBF §8.2; TASKS items 244 and 245, part 2):
//! ring-3 programs map the image the boot loader verified, read it, run it and are refused everything
//! else, through the system calls, and the kernel looks at their page tables and counts its own
//! comparisons.
//!
//! The proof makes four images of its own from the boot loader's, each with no page compared yet: twice the
//! same pages with the same hashes, and twice the same pages with the list of hashes moved by one, so that
//! no page is what its hash says. One of those two has the root of that list, which the table does not
//! have, and the other the image's own, which it has. Nothing is written to the image, and this proof
//! touches no page through the one in the table.
//!
//! - **Entered one by one:** a map of the whole image enters no page and compares none. The first touch
//!   of one page compares that page and enters it alone, to be read and neither written nor executed. The
//!   mapping is not made writable afterwards, and an unmap of the whole takes that page with it.
//! - **The image's bytes:** what a program then sends to the kernel from its mapping is the image, byte
//!   for byte. It reads the same pages through a second mapping, and each has been compared once. The
//!   kernel's own reading, for that message, entered what the program had not touched. The program is
//!   charged for none of it.
//! - **Executed:** the program maps the pages the table lists as executable and calls a `ret` in them.
//!   That page is entered, executable and not writable, and no other of the mapping. It takes execute
//!   away: from the page that is in, and from one it touches afterwards. It is not given back, and its next
//!   call there ends it.
//! - **Refused,** each through handles with every right there is: the image written, here and in another
//!   process; written and executed; executed with one page before the listed run, with one after it, and
//!   whole; an image whose root is not listed, executed; ordinary memory executed, here and in another
//!   process. And a handle with no `execute`; and a handle with the rights a sealed image has, duplicated
//!   or sent.
//! - **Into another process:** the program maps the listed run into a second process through its handle
//!   to it, and that one runs it.
//! - **One touch that is not allowed** ends its thread with the page fault it always was: a write of a page
//!   that is not in, a write of one that is, and a call into a page mapped to be read.
//! - **A page that is not what its hash says,** of an image that the table lists, is not entered, and the
//!   thread ends with an ending of its own: one that read it, one that had two system calls read it, and
//!   one that called into it, mapped executable (ADR-0005 K9's third control). The first to touch a page
//!   has it compared, and the kernel prints a line that names the image and the page. Those after it
//!   end with neither.
//! - **An unmap under a comparison:** a program touches a page for the first time, itself or through a system
//!   call, and the kernel unmaps it as soon as the comparison has begun. If the unmap is first, the page
//!   is not entered when the comparison ends, and the program faults on it. How often the unmap was first is
//!   printed, and the verdict does not rest on it: with one processor it seldom is.
//! - **Touches against unmaps:** two threads, on two other processors where there are, have the kernel read
//!   the first page again and again, while the kernel maps it and unmaps it. After each unmap, once the
//!   calls of that moment are over, nothing is entered there.
//! - **Interrupts were on** at every comparison that a touch had made in this boot ([`sealed::masked`]).
//! - **Costs,** as figures that judge nothing (CL66).
//!
//! A machine whose boot loader verified no program says so, and has nothing to prove. If the proof
//! fails, nothing more is mapped executable from an image in that boot ([`cit::withhold`];
//! ADR-0013 R2).
#![forbid(unsafe_code)]

use alloc::vec::Vec;
use core::fmt::Write;
use core::ops::Range;

use origin_abi::limits::MAX_MESSAGE_BYTES;
use origin_abi::{Error, Handle, OK, map_access, rights, syscall as sys};
use origin_frame::objref::ObjectRef;
use origin_frame::once::SetOnce;
use origin_frame::proof_programs::{self, DATA};
use origin_frame::sealed::SealedImage;
use origin_frame::userspace::UserSpace;

use super::memory_objects::{
    FIXED, PLENTY, Program, READ, READ_WRITE, faulting_read, limits, map_object, map_pages, out,
    protect_mapping, request_at, unmap_mapping,
};
use super::ready::{CLOCKS, FETCH, PRESENT, Ready, WRITE, clock, kernel_channel, pseudo, tell};
use super::{
    CODE, Image, Imm, MSG, RBUF, STACK, Script, Step, Want, close, copy32, create, dup, h, read,
    readable, reported_u64, slot_addr, step, value_at, write_slot,
};
use crate::console::Console;
use crate::cpu::{self, CpuIndex};
use crate::handles::Need;
use crate::ipc::{self, Object};
use crate::mapping::{PAGE, Request};
use crate::memory_object::{self, MemoryObject};
use crate::process::{Ending, Process};
use crate::sealed::{self, Damaged};
use crate::{cit, memory, sched};

/// Where a program maps the whole image, where it maps it again, where it maps the pages it runs, and
/// where the mappings would go that are refused: a gigabyte each, clear of everything else a proof's
/// program has.
const AT: u64 = 0x0000_0012_0000_0000;
const AGAIN_AT: u64 = 0x0000_0013_0000_0000;
const RUN_AT: u64 = 0x0000_0014_0000_0000;
const TRIED_AT: u64 = 0x0000_0015_0000_0000;

/// Handle slots: the process's own handle is in slot 0.
const IMAGE: u64 = 1;
const KERNEL: u64 = 2;
/// The image, the one that is not listed and ordinary memory, each with every right.
const IMAGE_ALL: u64 = 3;
const MOVED_ALL: u64 = 4;
const MEMORY_ALL: u64 = 5;
/// The image without `execute`.
const IMAGE_READ: u64 = 6;
const OTHER: u64 = 7;
/// The two ends of a channel of the program's own.
const OWN: u64 = 8;

/// The most pages that are read: as many as one message carries.
const LOOKED_AT: u32 = (MAX_MESSAGE_BYTES as u64 / PAGE) as u32;
/// The most pages of one figure, and of those a program touches once it may not run them.
const TIMED: u32 = 8;
/// The most pages that are unmapped while they are compared.
const RACED: u32 = 8;
/// Where in a page a program reads a word.
const WITHIN: u64 = 0x40;
/// Where it puts one.
const SPARE: u64 = out(22);

const EXECUTE: u32 = map_access::READ | map_access::EXECUTE;
/// A `ret`.
const RET: u8 = 0xC3;
const PSEUDO_CALL: u64 = -14i64 as u64;

/// How often the first page is mapped and unmapped under the threads that have it read.
const ROUNDS: u64 = 64;
/// How long the proof waits for a program to come as far as it must.
const PATIENCE: u64 = 20;

/// Calls the `ret` at `at`, in ring 3.
const fn call(at: u64) -> Step {
    pseudo(PSEUDO_CALL, [at, 0, 0, 0], Want::Nothing)
}

/// Each line ends `: sealed image failed` unless all of it holds.
fn verdict(ok: bool) -> &'static str {
    if ok { "" } else { ": sealed image failed" }
}

// ------------------------------------------------------------------ the images

/// The images the proof makes: the boot loader's with no page compared, and again for the races; and the
/// one whose hashes are not its pages', with the root of those hashes and with the boot loader's.
static FRESH: SetOnce<SealedImage> = SetOnce::new();
static AGAIN_FRESH: SetOnce<SealedImage> = SetOnce::new();
static MOVED: SetOnce<SealedImage> = SetOnce::new();
static ALTERED: SetOnce<SealedImage> = SetOnce::new();

/// What the proof maps.
#[derive(Clone, Copy)]
struct Images {
    fresh: &'static SealedImage,
    /// Its pages are compared in [`unmapped_while_compared`] and nowhere else.
    raced: &'static SealedImage,
    /// No page is right, and the table does not list it.
    moved: &'static SealedImage,
    /// No page is right, and the table lists it.
    altered: &'static SealedImage,
    pages: u32,
    /// The pages the table lists as executable, as the first and how many.
    run: (u32, u32),
    /// Where in those there is a `ret`, in bytes from their start.
    ret: u64,
    /// How many pages are read, from the first. The last of them is the one touched alone.
    looked_at: u32,
}

impl Images {
    /// `None` if the image has not what every program has: a page of its headers, code that returns,
    /// and something after its code.
    fn new(image: &SealedImage) -> Option<Self> {
        let hashes = image.page_hashes();
        let moved = hashes.get(1..)?;
        let root = onbf_merkle::root_of_leaves(moved.len() as u64 * PAGE, moved).ok()?;
        let listed = *image.root();
        for (place, hashes, root) in [
            (&FRESH, hashes, listed),
            (&AGAIN_FRESH, hashes, listed),
            (&MOVED, moved, root),
            (&ALTERED, moved, listed),
        ] {
            let _ = place.set(image.with_page_hashes(hashes, root).ok()?);
        }
        let (first, count) = cit::table()?.executable(image.root())?;
        let run = (u32::try_from(first).ok()?, u32::try_from(count).ok()?);
        // The last page with one, so that the pages before it stay untouched if there are any.
        let ret = (0..run.1).rev().find_map(|k| {
            let at = image.page(run.0 + k)?.iter().position(|&b| b == RET)?;
            Some(u64::from(k) * PAGE + at as u64)
        })?;
        let pages = image.pages();
        let whole = run.0 >= 1 && run.0 + run.1 < pages;
        whole.then_some(Self {
            fresh: FRESH.get()?,
            raced: AGAIN_FRESH.get()?,
            moved: MOVED.get()?,
            altered: ALTERED.get()?,
            pages,
            run,
            ret,
            looked_at: pages.min(LOOKED_AT),
        })
    }

    /// The page that is touched alone.
    const fn alone(&self) -> u32 {
        self.looked_at - 1
    }

    /// The pages of each figure: not the one touched alone.
    fn timed(&self) -> u32 {
        self.alone().min(TIMED)
    }

    /// Which page of the run has the `ret`.
    const fn ret_page(&self) -> u64 {
        self.ret / PAGE
    }

    /// How many pages of the run are touched once they may not run. The one with the `ret` is in before.
    fn reduced(&self) -> u32 {
        self.run.1.min(TIMED)
    }

    /// The bytes of the pages that are read.
    fn looked_at(&self) -> impl Iterator<Item = &'static u8> {
        let image = self.fresh;
        (0..self.looked_at)
            .filter_map(move |k| image.page(k))
            .flatten()
    }
}

/// The word at [`WITHIN`] of page `k` of the image.
fn word(image: &SealedImage, k: u32) -> Option<u64> {
    let from = WITHIN as usize;
    let word = image.page(k)?.get(from..from + 4)?;
    Some(u64::from(u32::from_le_bytes(word.try_into().ok()?)))
}

/// A memory object of `image`, behind one more handle of `process` with the rights `held`, whose
/// value goes into its `slot`.
fn give(process: &Process, image: &'static SealedImage, held: u32, slot: u64) -> Option<()> {
    let object = ObjectRef::try_new(MemoryObject::of_sealed_image(image)).ok()?;
    give_object(process, object, held, slot)
}

fn give_object(
    process: &Process,
    object: ObjectRef<MemoryObject>,
    held: u32,
    slot: u64,
) -> Option<()> {
    let handle = process.grant(Object::Memory(object), held).ok()?;
    write_slot(process, slot, handle).then_some(())
}

/// A program whose requests are `requests`, the `k`th at `request_at(k)`. It may have one page of
/// memory of its own.
fn program(requests: &[Vec<u8>]) -> Option<Program> {
    let program = Program::bare(limits(1, 4, PLENTY))?;
    for (k, request) in requests.iter().enumerate() {
        program.image.write(request_at(k as u64), request)?;
    }
    Some(program)
}

/// A map of the object behind handle slot `object`, into the process behind `process`, as request `k`
/// asks.
fn map(process: u64, object: u64, k: usize, want: i64) -> Step {
    map_object(h(process), h(object), k as u64, out(0), want)
}

// ------------------------------------------------------------------ the program that reads and runs it

/// Whether nothing of the image, mapped at `at`, is in `space`'s tables.
fn none_in(space: &UserSpace, at: u64, pages: u32) -> bool {
    (0..pages).all(|k| space.translate(at + u64::from(k) * PAGE).is_none())
}

/// What `process` has in its tables at a run of pages.
struct Entered {
    /// How many of the pages.
    pages: usize,
    /// Each is for a program, and none is writable.
    read_only: bool,
    /// How many can be executed.
    executable: usize,
}

fn entered(process: &Process, at: u64, pages: Range<u32>) -> Entered {
    let mut found = Entered {
        pages: 0,
        read_only: true,
        executable: 0,
    };
    let Some(space) = process.memory() else {
        return found;
    };
    for t in pages.filter_map(|k| space.translate(at + u64::from(k) * PAGE)) {
        found.pages += 1;
        found.read_only &= t.user && !t.writable;
        found.executable += usize::from(t.executable);
    }
    found
}

/// Waits until the kernel has looked, and says so.
fn until_told(s: &mut Script) {
    s.call(readable(h(KERNEL)));
    s.call(read("", h(KERNEL), RBUF, 16, OK));
}

/// Where the reader's script stops for the kernel, as how many reports it has made, and where its
/// clocks' values begin.
struct Stops {
    mapped: usize,
    touched: usize,
    /// Which report is the answer to the change to write.
    to_write: usize,
    unmapped: usize,
    clocks: usize,
    all_read: usize,
    ran: usize,
    reduced: usize,
}

/// Its requests.
const WHOLE: usize = 0;
const AGAIN: usize = 1;
const RUN: usize = 2;

/// The reader's script.
fn reader_script(p: &mut Program, images: &Images) -> Option<Stops> {
    let s = &mut p.script;
    let alone = images.alone();
    let bytes = u64::from(images.looked_at) * PAGE;
    let (_, count) = images.run;
    s.call(map(0, IMAGE, WHOLE, OK));
    let mapped = s.reported();
    until_told(s);
    s.call(value_at(
        "",
        AT + u64::from(alone) * PAGE + WITHIN,
        word(images.fresh, alone)?,
    ));
    let touched = s.reported();
    until_told(s);
    let denied = Error::AccessDenied.raw();
    let whole = u64::from(images.pages) * PAGE;
    let to_write = s.reported();
    s.call(protect_mapping(h(0), AT, whole, READ_WRITE, denied));
    s.call(unmap_mapping(h(0), AT, whole, OK));
    let unmapped = s.reported();
    until_told(s);
    // Mapped there again, which needs the place to be free. Touched first through this mapping, then through
    // a second, and then once more.
    s.call(map(0, IMAGE, WHOLE, OK));
    s.call(map(0, IMAGE, AGAIN, OK));
    for (k, at) in [AT, AGAIN_AT, AGAIN_AT].into_iter().enumerate() {
        s.call(clock(k as u64));
        for page in 0..images.timed() {
            s.call(copy32(at + u64::from(page) * PAGE, SPARE));
        }
    }
    s.call(clock(3));
    let clocks = s.reported();
    for k in 0..4 {
        s.call(value_at("", out(CLOCKS + k), 0));
        s.call(value_at("", out(CLOCKS + k) + 4, 0));
    }
    // The bytes, as the kernel reads them through each mapping.
    for at in [AT, AGAIN_AT] {
        s.call(step(
            "",
            sys::CHANNEL_WRITE,
            &[h(KERNEL), Imm(at), Imm(bytes), Imm(0), Imm(0)],
            OK,
        ));
    }
    let all_read = s.reported();
    until_told(s);
    // It runs.
    let run = u64::from(count) * PAGE;
    s.call(map(0, IMAGE, RUN, OK));
    s.call(call(RUN_AT + images.ret));
    s.call(value_at("", SPARE + 4, 0));
    let ran = s.reported();
    until_told(s);
    // And does so no more.
    s.call(protect_mapping(h(0), RUN_AT, run, READ, OK));
    s.call(protect_mapping(h(0), RUN_AT, run, EXECUTE, denied));
    for k in 0..images.reduced() {
        s.call(copy32(RUN_AT + u64::from(k) * PAGE, SPARE));
    }
    s.call(value_at("", SPARE + 4, 0));
    let reduced = s.reported();
    until_told(s);
    s.call(call(RUN_AT + images.ret));
    Some(Stops {
        mapped,
        touched,
        to_write,
        unmapped,
        clocks,
        all_read,
        ran,
        reduced,
    })
}

/// The reader, stopping for the kernel.
struct Reader {
    ready: Ready,
    stops: Stops,
    /// The process with the kernel's end of its channel, and that end.
    kernel: Process,
    end: Handle,
    tsc_hz: u64,
}

impl Reader {
    /// Waits until it has made `reports` reports or has ended: whether it has made them.
    fn at(&self, reports: usize) -> bool {
        let process = &self.ready.process;
        let there = || process.reports().len() >= reports;
        sched::yield_until(
            || there() || process.ending().is_some(),
            self.tsc_hz,
            PATIENCE,
        );
        there()
    }

    /// Lets it go on.
    fn go(&self) -> bool {
        tell(&self.kernel, self.end)
    }

    /// Whether the next message it sent is the image, as far as it is read.
    fn sent_the_image(&self, images: &Images) -> bool {
        let most = MAX_MESSAGE_BYTES;
        match ipc::channel_read(&self.kernel.handles, self.end, Need::NOTHING, most, 0) {
            Ok(ipc::Read::Message { bytes, .. }) => {
                bytes.len() == images.looked_at as usize * PAGE as usize
                    && bytes.iter().eq(images.looked_at())
            }
            _ => false,
        }
    }
}

/// The reader, and what the kernel finds at each of its stops.
fn reader(com1: &mut Console, images: &Images, cpu: CpuIndex, tsc_hz: u64) -> Option<bool> {
    let (first, count) = images.run;
    let mut p = program(&[
        map_pages(READ, FIXED, 0, images.pages.into(), AT),
        map_pages(READ, FIXED, 0, images.pages.into(), AGAIN_AT),
        map_pages(EXECUTE, FIXED, first.into(), count.into(), RUN_AT),
    ])?;
    let stops = reader_script(&mut p, images)?;
    let ready = Ready::new(p)?;
    let (kernel, end) = kernel_channel(&ready, KERNEL)?;
    give(&ready.process, images.fresh, rights::SEALED_IMAGE, IMAGE)?;
    ready.start(cpu)?;
    let reader = Reader {
        ready,
        stops,
        kernel,
        end,
        tsc_hz,
    };
    let process = &reader.ready.process;
    let image = images.fresh;
    let before = sealed::compared();
    let compared = || sealed::compared() - before;
    let of = |at: u64| entered(process, at, 0..images.pages);

    let there = reader.at(reader.stops.mapped);
    let nothing = there && of(AT).pages == 0 && compared() == 0 && image.right() == 0;
    let there = reader.go() && reader.at(reader.stops.touched);
    let only = entered(process, AT, images.alone()..images.looked_at);
    let one = there
        && of(AT).pages == 1
        && (only.pages, only.read_only, only.executable) == (1, true, 0)
        && compared() == 1
        && image.right() == 1;
    let _ = writeln!(
        com1,
        "origin-kernel: sealed image: a map of its {} pages entered none and compared none: {nothing}; a program then touched page {}, which was compared and entered alone, to be read and neither written nor executed: {one}{}",
        images.pages,
        images.alone(),
        verdict(nothing && one)
    );
    let there = reader.go() && reader.at(reader.stops.unmapped);
    let taken = there && of(AT).pages == 0;
    let answer = process.reports().get(reader.stops.to_write).copied();
    let refused = answer == Some(Error::AccessDenied.raw() as u64);
    let _ = writeln!(
        com1,
        "origin-kernel: sealed image: it was refused a change of the mapping to be written: {refused}; its unmap of all {} pages, with that one in, left none in: {taken}{}",
        images.pages,
        verdict(refused && taken)
    );

    let there = reader.go() && reader.at(reader.stops.all_read);
    let same = there && reader.sent_the_image(images) && reader.sent_the_image(images);
    let looked_at = images.looked_at as usize;
    let each = [AT, AGAIN_AT].map(of);
    let read = each
        .iter()
        .all(|e| (e.pages, e.read_only, e.executable) == (looked_at, true, 0));
    let once = compared() == looked_at as u64 && image.right() == looked_at as u64;
    let uncharged = process.account.committed() == 0;
    let _ = writeln!(
        com1,
        "origin-kernel: sealed image: what it sent of the first {looked_at} pages, from this mapping and from a second, is the image: {same}; they were entered in both to be read alone: {read}; each was compared once: {once}; it is charged no memory for them: {uncharged}{}",
        verdict(same && read && once && uncharged)
    );

    let there = reader.go() && reader.at(reader.stops.ran);
    let of_run = |pages: Range<u32>| entered(process, RUN_AT, pages);
    let ret_page = images.ret_page() as u32;
    let run = of_run(0..count);
    let called = of_run(ret_page..ret_page + 1);
    let ran = there
        && (run.pages, run.read_only, run.executable) == (1, true, 1)
        && called.executable == 1;
    let there = reader.go() && reader.at(reader.stops.reduced);
    let run = of_run(0..count);
    let touched = images.reduced() + u32::from(ret_page >= images.reduced());
    let reduced =
        there && (run.pages, run.read_only, run.executable) == (touched as usize, true, 0);
    let there = reader.go() && super::await_end(process, tsc_hz, 10);
    let at = RUN_AT + images.ret;
    let ended = there
        && reader.ready.faulted(&(at..at + 1), PRESENT | FETCH, WRITE)
        && reader.ready.right();
    reader.ready.explain(com1, "sealed image", "first");
    let _ = writeln!(
        com1,
        "origin-kernel: sealed image: it called a ret in page {} of the {count} the table lists from page {first}, and that page alone was entered, executable and not writable: {ran}; it took execute away, from that page and from those it touched afterwards: {reduced}; execute was not given back, and its next call there ended it: {ended}{}",
        first + ret_page,
        verdict(ran && reduced && ended)
    );
    let costs = figures(com1, images, &reader);
    let gone = reader.ready.gone(tsc_hz, 10);
    Some(
        nothing
            && one
            && refused
            && taken
            && same
            && read
            && once
            && ran
            && reduced
            && ended
            && uncharged
            && costs
            && gone,
    )
}

/// The figures (CL66): a page touched for the first time, with the comparison and without it, and one that
/// is in, as the program's own clock has them; and the comparison alone, as the kernel's.
fn figures(com1: &mut Console, images: &Images, reader: &Reader) -> bool {
    let reports = reader.ready.process.reports();
    let at = |k: usize| reported_u64(&reports, reader.stops.clocks + 2 * k);
    let pages = u64::from(images.timed()).max(1);
    let each = |k: usize| Some(at(k + 1)?.checked_sub(at(k)?)? / pages);
    let alone = {
        let image = images.fresh;
        let from = cpu::rdtsc();
        let right = (0..images.looked_at)
            .filter(|&k| {
                image
                    .page(k)
                    .is_some_and(|page| cit::page_is_right(image.page_hashes(), k, page))
            })
            .count();
        let ticks = cpu::rdtsc().wrapping_sub(from);
        let nanos = u128::from(ticks) * 1_000_000_000 / u128::from(reader.tsc_hz.max(1));
        (right == images.looked_at as usize)
            .then(|| nanos as u64 / u64::from(images.looked_at).max(1))
    };
    let (Some(first), Some(later), Some(there), Some(alone)) = (each(0), each(1), each(2), alone)
    else {
        let _ = writeln!(
            com1,
            "origin-kernel: sealed image: its program's clocks could not be read{}",
            verdict(false)
        );
        return false;
    };
    let _ = writeln!(
        com1,
        "origin-kernel: sealed image: a page: {first} ns at its first touch, {later} ns at its first touch in a second mapping, {there} ns once it is in, each with the proof's own loop, over {pages} pages; {alone} ns for the comparison alone, over {} (figures of this machine; no budget)",
        images.looked_at
    );
    true
}

// ------------------------------------------------------------------ what is refused

/// A program that is refused everything a sealed image must not become, and then maps the listed run
/// into another process, which runs it.
fn refusals(com1: &mut Console, images: &Images, cpu: CpuIndex, tsc_hz: u64) -> Option<bool> {
    let (first, count) = (u64::from(images.run.0), u64::from(images.run.1));
    let pages = u64::from(images.pages);
    let denied = Error::AccessDenied.raw();
    let invalid = Error::InvalidArgs.raw();
    let tried = |access, first, pages| map_pages(access, FIXED, first, pages, TRIED_AT);
    let write = READ_WRITE;
    // Each with the handle it is asked of, the process it is asked for and the answer. They are all asked
    // for at one address, which the last two then get: the kernel moves no mapping out of the way, so
    // nothing is there of those before them.
    let cases = [
        (tried(write, first, 1), IMAGE_ALL, 0, denied),
        (tried(write, first, 1), IMAGE_ALL, OTHER, denied),
        (
            tried(write | map_access::EXECUTE, first, 1),
            IMAGE_ALL,
            0,
            invalid,
        ),
        (tried(EXECUTE, first - 1, 1), IMAGE_ALL, 0, denied),
        (tried(EXECUTE, first - 1, count + 1), IMAGE_ALL, 0, denied),
        (tried(EXECUTE, first + count, 1), IMAGE_ALL, 0, denied),
        (tried(EXECUTE, first, count + 1), IMAGE_ALL, 0, denied),
        (tried(EXECUTE, 0, pages), IMAGE_ALL, 0, denied),
        (tried(READ, pages, 1), IMAGE_ALL, 0, invalid),
        (tried(EXECUTE, first, count), MOVED_ALL, 0, denied),
        (tried(EXECUTE, first, count), IMAGE_READ, 0, denied),
        (tried(EXECUTE, 0, 1), MEMORY_ALL, 0, denied),
        (tried(EXECUTE, 0, 1), MEMORY_ALL, OTHER, denied),
        (tried(READ, 0, pages), IMAGE, 0, OK),
        (tried(EXECUTE, first, count), IMAGE, OTHER, OK),
    ];
    let requests: Vec<Vec<u8>> = cases.iter().map(|(request, ..)| request.clone()).collect();
    let mut p = program(&requests)?;
    let s = &mut p.script;
    for (k, &(_, object, process, want)) in cases.iter().enumerate() {
        s.call(map(process, object, k, want));
    }
    s.call(dup("", h(IMAGE), rights::READ, OWN, denied));
    s.call(create(OWN));
    s.call(step(
        "",
        sys::CHANNEL_WRITE,
        &[h(OWN), Imm(MSG), Imm(4), Imm(slot_addr(IMAGE)), Imm(1)],
        denied,
    ));
    s.call(close("", h(IMAGE), OK));
    let ready = Ready::new(p)?;
    let mut p = program(&[])?;
    p.script.call(call(TRIED_AT + images.ret));
    let other = Ready::new(p)?;

    let process = &ready.process;
    let owner = Process::proof(limits(1, 0, PLENTY), (CODE, CODE + PAGE), 0)?;
    let memory = ObjectRef::try_new(MemoryObject::create(&owner.account, PAGE).ok()?).ok()?;
    give(process, images.fresh, rights::SEALED_IMAGE, IMAGE)?;
    give(process, images.fresh, rights::ALL, IMAGE_ALL)?;
    give(process, images.moved, rights::ALL, MOVED_ALL)?;
    give(
        process,
        images.fresh,
        rights::ALL & !rights::EXECUTE,
        IMAGE_READ,
    )?;
    give_object(process, memory, rights::ALL, MEMORY_ALL)?;
    let strong = process
        .grant(Object::Process(other.process.clone()), rights::PROCESS)
        .ok()?;
    write_slot(process, OTHER, strong).then_some(())?;

    ready.start(cpu)?;
    let refused =
        ready.gone(tsc_hz, 10) && process.ending() == Some(Ending::Exited(0)) && ready.right();
    ready.explain(com1, "sealed image", "refused");
    // Its creator has ended: the mapping is the other process's own.
    other.start(cpu)?;
    let runs = other.gone(tsc_hz, 10) && other.process.ending() == Some(Ending::Exited(0));
    let _ = writeln!(
        com1,
        "origin-kernel: sealed image: through handles with every right it was not mapped writable, here or in another process, nor executable but for the {count} listed pages, nor was an image that is not listed, nor ordinary memory; a handle without execute did not give it, and the image's own handle was neither duplicated nor sent: {refused}; its listed pages, mapped into another process, ran there: {runs}{}",
        verdict(refused && runs)
    );
    Some(refused && runs)
}

/// One touch that a mapping to be read does not allow, in a program of its own each: the thread ends with
/// a page fault that says what it did, whether the page was in or not.
fn not_allowed(com1: &mut Console, images: &Images, cpu: CpuIndex, tsc_hz: u64) -> Option<bool> {
    let mut one = |steps: &[Step], at: u64, error, clear| {
        let mut p = program(&[map_pages(READ, FIXED, 0, images.pages.into(), AT)])?;
        p.script.call(map(0, IMAGE, 0, OK));
        for &step in steps {
            p.script.call(step);
        }
        let ready = Ready::new(p)?;
        give(&ready.process, images.fresh, rights::SEALED_IMAGE, IMAGE)?;
        ready.start(cpu)?;
        let gone = ready.gone(tsc_hz, 10);
        ready.explain(com1, "sealed image", "stopped");
        Some(gone && ready.right() && ready.faulted(&(at..at + 4), error, clear))
    };
    let ret = AT + u64::from(images.run.0) * PAGE + images.ret;
    let write = copy32(MSG, AT);
    let written = one(&[write], AT, WRITE, PRESENT | FETCH)?;
    let written_in = one(&[copy32(AT, SPARE), write], AT, PRESENT | WRITE, FETCH)?;
    let fetched = one(&[call(ret)], ret, FETCH, PRESENT | WRITE)?;
    let ok = written && written_in && fetched;
    let _ = writeln!(
        com1,
        "origin-kernel: sealed image: of pages mapped to be read, a write of one that was not in ended its thread: {written}; so did a write of one that was: {written_in}; and a call into one: {fetched}{}",
        verdict(ok)
    );
    Some(ok)
}

// ------------------------------------------------------------------ pages that are not right

/// Programs that touch a page that is not what its hash says: themselves, through system calls and by
/// running it. The table lists the image, and the page is mapped executable for the last, so that its hash
/// alone is what stops it.
fn damaged(com1: &mut Console, images: &Images, cpu: CpuIndex, tsc_hz: u64) -> Option<bool> {
    let altered = images.altered;
    let [a, b, c, d, e, f, g, i, ..] = *altered.root();
    let root = [a, b, c, d, e, f, g, i];
    let (first, count) = images.run;
    let before = sealed::compared();
    let mut one = |steps: &[Step], page: u32| {
        let mut p = program(&[
            map_pages(READ, FIXED, 0, images.pages.into(), AT),
            map_pages(EXECUTE, FIXED, first.into(), count.into(), RUN_AT),
        ])?;
        p.script.call(map(0, IMAGE, 0, OK));
        p.script.call(map(0, IMAGE, 1, OK));
        for &step in steps {
            p.script.call(step);
        }
        let ready = Ready::new(p)?;
        give(&ready.process, altered, rights::SEALED_IMAGE, IMAGE)?;
        let space = ready.process.memory()?;
        ready.start(cpu)?;
        let ended = super::await_end(&ready.process, tsc_hz, 10);
        let none = none_in(&space, AT, images.pages) && none_in(&space, RUN_AT, count);
        drop(space);
        let gone = ready.gone(tsc_hz, 10);
        ready.explain(com1, "sealed image", "damaged");
        let ending = Some(Ending::Damaged(Damaged { root, page }));
        Some(ended && none && gone && ready.right() && ready.process.ending() == ending)
    };
    // The calls' statuses are never seen: the thread ends on its way out.
    let touched = one(&[faulting_read(AT + PAGE)], 1)?;
    let message = [h(OWN), Imm(AT + 8), Imm(64), Imm(0), Imm(0)];
    let sent = one(&[create(OWN), unseen(sys::CHANNEL_WRITE, &message)], 0)?;
    // The page of the first program.
    let asked = one(&[asks(AT + PAGE)], 1)?;
    let code = first + images.ret_page() as u32;
    let ran = one(&[call(RUN_AT + images.ret)], code)?;
    let pages = if code == 1 { 2 } else { 3 };
    let compared = sealed::compared() - before;
    let once = (compared, altered.wrong(), altered.right()) == (pages, pages, 0);
    let ok = touched && sent && asked && ran && once;
    let _ = writeln!(
        com1,
        "origin-kernel: sealed image: with the list of hashes moved by one, under the listed root, a read of a page ended its thread with an integrity fault: {touched}; so did a message from one: {sent}; a request in one: {asked}; and a call into one mapped executable: {ran}; none was entered, and each was compared once, whoever touched it afterwards: {once}{}",
        verdict(ok)
    );
    Some(ok)
}

/// A call whose status is not reported.
fn unseen(number: u64, args: &[super::Arg]) -> Step {
    Step {
        want: Want::Nothing,
        ..step("", number, args, OK)
    }
}

/// A call that has the kernel read a request at `at`, which is none.
fn asks(at: u64) -> Step {
    unseen(sys::MEMORY_OBJECT_CREATE, &[Imm(at), Imm(slot_addr(OWN))])
}

// ------------------------------------------------------------------ an unmap under a comparison

/// The kernel maps one page of `images.raced` into a program that touches it, and unmaps it as soon as the
/// comparison of it has begun. Each page is compared here for the first time, so that it lasts as long as
/// the hashing of a page. The program touches the first page itself, has the kernel read the second, and
/// so on.
///
/// If the unmap is first, the comparison ends with nothing to enter. If it is not, the page is entered and
/// goes with the unmap, and the program may have read it. A program that has read it waits until the unmap
/// is over: on one processor it has the whole comparison and its read behind it before the kernel goes on,
/// and the unmap must still find it.
fn unmapped_while_compared(
    com1: &mut Console,
    images: &Images,
    cpu: CpuIndex,
    tsc_hz: u64,
) -> Option<bool> {
    let pages = images.pages.min(RACED);
    let image = images.raced;
    let (mut right, mut unmap_first) = (0, 0);
    for k in 0..pages {
        let mut p = program(&[])?;
        if k % 2 == 1 {
            p.script.call(asks(AT));
        }
        // It ends here, if the page is gone.
        p.script.call(faulting_read(AT));
        until_told(&mut p.script);
        let ready = Ready::new(p)?;
        let (kernel, go) = kernel_channel(&ready, KERNEL)?;
        let process = &ready.process;
        let space = process.memory()?;
        let object = ObjectRef::try_new(MemoryObject::of_sealed_image(image)).ok()?;
        let (compared, gone) = (sealed::compared(), sealed::gone());
        let mapped = maps(process, &object, k);
        ready.start(cpu)?;
        let begun = || sealed::compared() != compared;
        sched::yield_until(begun, tsc_hz, PATIENCE);
        let begun = begun();
        let unmapped = memory_object::unmap(process, process, AT, PAGE) == Ok(());
        // Refused if it has ended.
        let _ = tell(&kernel, go);
        let ended = super::await_end(process, tsc_hz, 10);
        let none = none_in(&space, AT, 1);
        drop(space);
        let faulted = ready.faulted(&(AT..AT + 4), 0, PRESENT | WRITE | FETCH);
        let first = sealed::gone() != gone;
        let ending = faulted || (!first && process.ending() == Some(Ending::Exited(0)));
        let over = ready.gone(tsc_hz, 10);
        right += u32::from(mapped && begun && unmapped && ended && none && ending && over);
        unmap_first += u32::from(first);
    }
    let once = image.right() == u64::from(pages);
    let ok = right == pages && once;
    let _ = writeln!(
        com1,
        "origin-kernel: sealed image: {pages} pages were each unmapped as soon as the comparison of them had begun: nothing was left in, and a program that came too late faulted, {right} times; the unmap was first at least once: {}, {unmap_first} times; each was compared: {once}{}",
        unmap_first > 0,
        verdict(ok)
    );
    Some(ok)
}

/// Whether the kernel maps page `page` of `object`, an image's, to be read at [`AT`].
fn maps(process: &ObjectRef<Process>, object: &ObjectRef<MemoryObject>, page: u32) -> bool {
    let request = Request {
        access: READ,
        flags: FIXED,
        offset: u64::from(page) * PAGE,
        length: PAGE,
        address: AT,
    };
    let held = rights::SEALED_IMAGE;
    memory_object::map(process, process, object, held, &request, &|_| Ok(())) == Ok(AT)
}

// ------------------------------------------------------------------ touches against unmaps

/// Where a touching thread has its four words ([`proof_programs::touch`]).
const fn words_of(thread: u64) -> u64 {
    DATA + 0x100 + 0x80 * thread
}

/// Two threads have the kernel read the image's first page without pause, while the kernel maps it and
/// unmaps it. Each of their calls may find the page not entered, entered or not mapped, and enters it at
/// the moment of another's touch or of an unmap.
fn against_unmaps(
    com1: &mut Console,
    images: &Images,
    cpus: [CpuIndex; 2],
    tsc_hz: u64,
) -> Option<bool> {
    let image = Image::new(limits(1, 1, PLENTY), proof_programs::touch())?;
    for thread in 0..2 {
        image.write_u64(words_of(thread), AT)?;
    }
    let &(_, data) = image.pages.iter().find(|&&(at, _)| at == DATA)?;
    let process = image.finish()?;
    let object = ObjectRef::try_new(MemoryObject::of_sealed_image(images.fresh)).ok()?;
    for (thread, cpu) in cpus.into_iter().enumerate() {
        let words = words_of(thread as u64);
        Process::start_thread(&process, cpu, CODE, STACK + PAGE, words).ok()?;
    }
    let space = process.memory()?;
    let count = |thread: u64, which: u64| space.read_u64(words_of(thread) + 8 * which).unwrap_or(0);
    let read = || [0, 1].map(|thread| count(thread, 1));
    let calls = || [0, 1].map(|thread| count(thread, 1) + count(thread, 2));
    // Whether each thread's count has risen by `more` since `from`, waiting for that.
    let risen = |now: &dyn Fn() -> [u64; 2], from: [u64; 2], more: u64| {
        let there = || {
            now()
                .iter()
                .zip(from)
                .all(|(now, from)| now.wrapping_sub(from) >= more)
        };
        sched::yield_until(
            || there() || process.ending().is_some(),
            tsc_hz,
            sched::OTHERS_PATIENCE,
        );
        there()
    };
    let mut served = 0;
    for round in 0..ROUNDS {
        let from = read();
        let mapped = maps(&process, &object, 0);
        // Every other time the unmap comes at once, and may find them at any point of a call.
        let seen = round % 2 == 1 || risen(&read, from, 1);
        let unmapped = memory_object::unmap(&process, &process, AT, PAGE) == Ok(());
        let from = calls();
        // Two more calls each: the one that the unmap found under way is over.
        let over = risen(&calls, from, 2);
        if !(mapped && seen && unmapped && over && space.translate(AT).is_none()) {
            break;
        }
        served += 1;
    }
    let unread = [0, 1].map(|thread| count(thread, 2)).iter().all(|&n| n > 0);
    for thread in 0..2 {
        let at = (words_of(thread) + 24 - DATA) as usize;
        let _ = process.write_page(data, at, &1u64.to_le_bytes());
    }
    drop(space);
    let ended = super::await_end(&process, tsc_hz, 10)
        && process.ending() == Some(Ending::Exited(0))
        && process.reports().is_empty();
    let ok = served == ROUNDS && unread && ended;
    let _ = writeln!(
        com1,
        "origin-kernel: sealed image: two threads had its first page read without pause while it was mapped and unmapped, every other time once both had read it and otherwise at once: {served} of {ROUNDS} times nothing was entered once it was unmapped; their calls were refused then: {unread}; both ended when they were told: {ended}{}",
        verdict(ok)
    );
    Some(ok)
}

// ------------------------------------------------------------------ the proof

/// The proof's parts, one after another.
fn parts(
    com1: &mut Console,
    image: &SealedImage,
    cpus: &[CpuIndex],
    bsp: CpuIndex,
    tsc_hz: u64,
) -> bool {
    let mut far = cpus.iter().copied().filter(|&c| c != bsp);
    let on = far.next().unwrap_or(bsp);
    let two = [on, far.next().unwrap_or(bsp)];
    let ran = Images::new(image).and_then(|images| {
        Some([
            reader(com1, &images, on, tsc_hz)?,
            refusals(com1, &images, on, tsc_hz)?,
            not_allowed(com1, &images, on, tsc_hz)?,
            damaged(com1, &images, on, tsc_hz)?,
            unmapped_while_compared(com1, &images, on, tsc_hz)?,
            against_unmaps(com1, &images, two, tsc_hz)?,
        ])
    });
    match ran {
        Some(parts) => parts == [true; 6],
        None => {
            let _ = writeln!(
                com1,
                "origin-kernel: sealed image: the proof's programs could not be built or started{}",
                verdict(false)
            );
            false
        }
    }
}

/// The proof of sealed images, with a leak check of its own. Called from the boot flow with every
/// scheduler running. Every mapping has a fixed address, so it needs no generator.
pub(crate) fn prove_sealed_image(
    com1: &mut Console,
    cpus: &[CpuIndex],
    bsp: CpuIndex,
    tsc_hz: u64,
) -> bool {
    let Some(image) = cit::table().and_then(|table| table.sealed().next()) else {
        let _ = writeln!(
            com1,
            "origin-kernel: sealed image: the boot loader verified no program, so there is no image to map, and nothing to prove"
        );
        return true;
    };
    // Settled first, so that only this proof moves the counts (TASKS item 67).
    let settled_before = sched::settle(tsc_hz);
    let before = memory::stats();
    let ok = parts(com1, image, cpus, bsp, tsc_hz);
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
    let untouched = image.right() == 0;
    let masked = sealed::masked();
    let ok = ok && back && untouched && masked == 0;
    let _ = writeln!(
        com1,
        "origin-kernel: sealed image: of the {} comparisons that a touch had made in this boot, {masked} were with interrupts off; none was through the table's own image: {untouched}; every process and object of the proof is gone: heap {heap_now} bytes (was {heap_before}), {frames_now} free frames (was {frames_before}){unsettled}{}",
        sealed::compared(),
        verdict(ok)
    );
    if !ok {
        cit::withhold();
        let withheld = cit::table().is_none_or(|table| table.executable(image.root()).is_none());
        let _ = writeln!(
            com1,
            "origin-kernel: sealed image: no image is executable from now on: {withheld}"
        );
    }
    ok
}
