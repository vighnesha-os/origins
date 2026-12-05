//! Application-processor start-up (M3, first step; CLAUDE.md §24 SMP start-up, secondary
//! CPU initialization, per-CPU state).
//!
//! References: Intel SDM Vol. 3A, "Multiple-Processor Management" (the MP initialization
//! protocol: INIT, then two start-up IPIs; real-address mode at `vector << 12`) and
//! "Initializing IA-32e Mode" (PAE, CR3, EFER.LME, then CR0.PG); ACPI 6.6 §5.2.12 (MADT).
//!
//! 1. The processors come from the ACPI MADT (`crate::acpi`), so only enabled
//!    processors are started; nothing is broadcast. Each gets a dense CPU index
//!    (`crate::cpumap`, ADR-0008): the boot processor 0, the others in table order.
//!    Per-CPU state is indexed by it; the x2APIC ID, which may exceed 255, stays the
//!    processor's address for IPIs and interrupts. The MADT may list far more processors
//!    than are enabled (QEMU lists every possible one), so its list is read onto the heap.
//! 2. The APs start from **start-up slots** (`crate::apstart`): pairs of pages below 640 KiB that the
//!    boot set aside, a page with a copy of the trampoline and a page with its data (a 32/64-bit GDT,
//!    CR3, two far pointers, the stack, the entry and its argument). The start-up IPI names the code
//!    page, the copy has its own address in it, and its data lies beside it. The GDT descriptors
//!    are pre-marked accessed, so loading them never writes.
//! 3. The slots are mapped in **page tables of their own** (`vm::make_start_up_space`): the kernel half,
//!    and each slot at its physical address, its code read and execute, its data read and write. An AP
//!    turns paging on in them and goes to the kernel's own tables as its first act in the kernel. So the
//!    kernel's own tables never have a page in the lower half. Before a code page is executable there, it
//!    goes read-only in the direct map, for good: no mapping of it is ever writable again.
//! 4. For each AP, in turn: a stack and four interrupt stacks in the stack region
//!    (`crate::stack`), the page below each interrupt stack proven to fault, and heap
//!    `CpuTables`; then INIT, 10 ms, start-up IPI, 200 µs, a second start-up IPI if it is not
//!    up yet, and up to 200 ms for its handshake. The AP runs the trampoline (real → protected
//!    → long mode), then [`ap_entry`]: its own GDT and TSS,
//!    the shared IDT, the CPU-local area of its index (only if that index's APIC ID is its
//!    own), SMEP and SMAP, its local APIC in x2APIC mode, and the handshake with its APIC ID.
//! 5. **An AP that missed its handshake may only be slow,** and may go on at any later time (ADR-0008 C7
//!    and its correction; TASKS item 250). It must then do no harm, whatever INIT did to it:
//!    - each start-up is settled once: an answer that comes after the boot processor stopped waiting
//!      does not join. The AP says that it stopped ([`GIVEN_UP`]) and halts;
//!    - its slot is retired, with its stack, its tables and its start-up record: no other processor
//!      ever gets them, and the next AP runs from another slot. When none is left, no further AP is
//!      started;
//!    - the tables it starts on stay as they are for as long as the machine runs.
//!
//!    [`park`] sends it INIT all the same: one that takes it waits in a known state. An INIT that comes
//!    while a processor is in SMM is lost, as far as either vendor's manual says, so nothing rests on it.
//!    The park drill ([`drill`]) shows on the first AP what it usually does.
//!
//! Each AP then enters what the layers above named: its own scheduler.
//!
//! Sound against safe callers (ADR-0011 N6, N12: the AP trampoline is the framework's): [`start`]
//! is the only way in, it runs once, on the boot processor, and what it starts comes from the
//! firmware's MADT. Every processor it sends INIT or a start-up IPI to is one that has never run
//! kernel code, or one that was started and did not join, so no safe call can reach a processor
//! that is online.

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::arch::global_asm;
use core::fmt::Write;
use core::ptr;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering, fence};

use origin_paging::PAGE;

use crate::acpi::{self, Processor};
use crate::apstart::{Handshake, MAX_SLOTS, Outcome, Refusal, Slots, StartSlots};
use crate::cpu::{self, CpuIndex, CpuTables, rdtsc};
use crate::cpumap::CpuMap;
use crate::features::{ApLacks, FpuFit, FpuFormat, ap_lacks, fpu_fit};
use crate::percpu::{PerCpu, Sizing};
use crate::stack::GuardedStack;
use crate::timer::{ApicRead, X2Apic};
use crate::topology::CpuTopology;
use crate::trap::Pinned;
use crate::vm;

/// Each AP's kernel stack.
const AP_STACK_BYTES: usize = 64 * 1024;
/// The park drill's stack: the trampoline's call is all that uses it.
const DRILL_STACK_BYTES: usize = 4096;

/// ICR command for INIT, level assert (Intel SDM Vol. 3A, "Interrupt Command Register":
/// delivery mode 101b, level 1). Processors since the Pentium 4 take no INIT de-assert.
const INIT_ASSERT: u32 = 0x4500;
/// ICR command for a start-up IPI (delivery mode 110b), without its vector: the number of the page
/// the AP starts at, its slot's code page.
const STARTUP: u32 = 0x4600;
/// The time the MP initialization protocol gives a processor to complete INIT.
const INIT_MICROS: u64 = 10_000;
/// How long the boot processor waits for an AP after its second start-up IPI.
const HANDSHAKE_MICROS: u64 = 200_000;
/// How long the park drill watches the count of a processor it parked.
const STILL_MICROS: u64 = 1_000;

// The layout of a slot's data page, shared with the trampoline below.
const GDT: u64 = 0x00;
const GDTR: u64 = 0x20;
const CR3: u64 = 0x28;
const STACK: u64 = 0x30;
const ENTRY: u64 = 0x38;
const ARG: u64 = 0x40;
/// A far pointer to the trampoline's 32-bit part: an offset and a selector.
const TO_32: u64 = 0x48;
/// A far pointer to its 64-bit part.
const TO_64: u64 = 0x50;
/// In the late processors' boot: the byte that holds a processor in the trampoline.
#[cfg(origin_late_ap)]
const HELD: u64 = 0xFF0;

// The trampoline, copied into each slot's code page. Nothing in it depends on where it runs but the
// four bytes at `origin_ap_trampoline_page`, which the boot processor sets in each copy to the address
// of its page: EBX holds it throughout, and the slot's data page follows. So it has no relocations.
global_asm!(
    ".pushsection .text.origin_ap_trampoline, \"ax\", @progbits",
    ".balign 16",
    ".globl origin_ap_trampoline_start",
    ".hidden origin_ap_trampoline_start",
    ".globl origin_ap_trampoline_page",
    ".hidden origin_ap_trampoline_page",
    ".globl origin_ap_trampoline_32",
    ".hidden origin_ap_trampoline_32",
    ".globl origin_ap_trampoline_64",
    ".hidden origin_ap_trampoline_64",
    ".globl origin_ap_trampoline_end",
    ".hidden origin_ap_trampoline_end",
    ".code16",
    "origin_ap_trampoline_start:",
    "cli",
    "cld",
    // movl $page, %ebx
    ".byte 0x66, 0xBB",
    "origin_ap_trampoline_page:",
    ".long 0",
    // DS covers the data page.
    "leal 0x1000(%ebx), %eax",
    "shrl $4, %eax",
    "movw %ax, %ds",
    // A processor that is to be late waits here, before it has read any of its data.
    #[cfg(origin_late_ap)]
    "2:",
    #[cfg(origin_late_ap)]
    "pause",
    #[cfg(origin_late_ap)]
    "cmpb $0, 0xFF0",
    #[cfg(origin_late_ap)]
    "jne 2b",
    "lgdtl 0x20",
    "movl %cr0, %eax",
    "orl $1, %eax",
    "movl %eax, %cr0",
    // The far jump that ends the switch to protected mode. DS is still as real mode left it.
    "ljmpl *0x48",
    ".code32",
    "origin_ap_trampoline_32:",
    "movw $0x10, %ax",
    "movw %ax, %ds",
    "movw %ax, %es",
    "movw %ax, %ss",
    // CR4.PAE, then the PML4 of the start-up tables.
    "movl %cr4, %eax",
    "orl $0x20, %eax",
    "movl %eax, %cr4",
    "movl 0x1028(%ebx), %eax",
    "movl %eax, %cr3",
    // EFER.LME and EFER.NXE (the tables use NX).
    "movl $0xC0000080, %ecx",
    "rdmsr",
    "orl $0x900, %eax",
    "wrmsr",
    // CR0: clear CD and NW (a reset sets them, and INIT leaves them as they were), set PG and WP.
    "movl %cr0, %eax",
    "andl $0x9FFFFFFF, %eax",
    "orl $0x80010000, %eax",
    "movl %eax, %cr0",
    "ljmpl *0x1050(%ebx)",
    ".code64",
    "origin_ap_trampoline_64:",
    "movw $0x10, %ax",
    "movw %ax, %ds",
    "movw %ax, %es",
    "movw %ax, %ss",
    // The upper half of RBX is undefined after the switch to 64-bit mode: this clears it.
    "movl %ebx, %ebx",
    "movq 0x1030(%rbx), %rsp",
    "movq 0x1040(%rbx), %rdi",
    "movq 0x1038(%rbx), %rax",
    "xorl %ebp, %ebp",
    "callq *%rax",
    "1:",
    "cli",
    "hlt",
    "jmp 1b",
    "origin_ap_trampoline_end:",
    ".popsection",
    options(att_syntax),
);

unsafe extern "C" {
    static origin_ap_trampoline_start: u8;
    static origin_ap_trampoline_page: u8;
    static origin_ap_trampoline_32: u8;
    static origin_ap_trampoline_64: u8;
    static origin_ap_trampoline_end: u8;
}

/// What is known of a processor that was given up on at its start-up. It has one start-up slot for
/// good, so there is one of these for each slot.
struct GivenUp {
    /// Its CPU index in the upper half and its APIC ID in the lower; 0 while the slot is not retired,
    /// which is no AP, since the boot processor has index 0.
    who: AtomicU64,
    /// The CPU index of the processor that said it stopped by itself; 0 if none has.
    stopped: AtomicU64,
}

/// The processors given up on, by the slot each has.
static GIVEN_UP: [GivenUp; MAX_SLOTS] = [const {
    GivenUp {
        who: AtomicU64::new(0),
        stopped: AtomicU64::new(0),
    }
}; MAX_SLOTS];

/// This processor, CPU `index`, was given up on and runs all the same: it says so, and stops here for
/// good, with interrupts disabled. It touches nothing that anyone else has.
///
/// One that comes here before `cpu::init_ap` has no IDT. An NMI or a machine check that the platform sends
/// to every processor would shut it down, as it would one that is still in the trampoline: ADR-0008 C7's
/// note says what that does to the machine. The kernel sends NMIs to online processors alone.
fn stop_late(slot: usize, index: usize) -> ! {
    if let Some(given_up) = GIVEN_UP.get(slot) {
        given_up.stopped.store(index as u64, Ordering::Release);
    }
    cpu::halt()
}

/// Says of each processor that was given up on at its start-up what is known of it by now. Prints
/// nothing if there is none.
pub fn report_given_up(com1: &mut dyn Write) {
    for (index, apic_id, stopped) in given_up() {
        let _ = writeln!(
            com1,
            "origin-kernel: CPU {index} (APIC ID {apic_id}), given up on at its start-up, {}",
            if stopped {
                "came late, and stopped by itself"
            } else {
                "has not said that it stopped: it took the INIT, or it is still where it was"
            }
        );
    }
}

/// The processors given up on at their start-up: the CPU index, the APIC ID, and whether it has said
/// that it stopped by itself.
pub fn given_up() -> impl Iterator<Item = (u64, u32, bool)> {
    GIVEN_UP.iter().filter_map(|g| {
        let who = g.who.load(Ordering::Acquire);
        let stopped = g.stopped.load(Ordering::Acquire);
        (who != 0).then_some((who >> 32, who as u32, stopped == who >> 32))
    })
}

/// What the boot processor hands one AP, and how its start-up was settled.
struct ApStart {
    /// Settled once, by the AP's answer or refusal or by the boot processor's deadline,
    /// whichever comes first.
    handshake: Handshake,
    /// The start-up slot it runs from.
    slot: usize,
    /// The AP's own GDT and TSS.
    tables: *mut CpuTables,
    /// The tops of its interrupt stacks, in the stack region: #DF, NMI, #MC, #DB.
    interrupt_stacks: [u64; 4],
    /// The CPU index the AP takes; discovery assigned it the AP's APIC ID.
    index: CpuIndex,
    /// Where the AP goes once it is online: the layers above's scheduler.
    main: fn(Pinned<'static>, &X2Apic) -> !,
    /// What the AP found it lacks, set before it refuses (`Refusal` has room only for its
    /// x2APIC), so the boot processor can name it: 0, [`LACKS_SMEP_SMAP`],
    /// [`LACKS_BASELINE`] or [`LACKS_FPU_ROOM`].
    lacks: AtomicU64,
    /// Its FPU format, XCR0 and enabled size (ADR-0020 S6), written before its answer or its
    /// refusal and read by the boot processor after, so it can name an AP whose format
    /// differs or does not fit.
    fpu_xcr0: AtomicU64,
    fpu_size: AtomicU64,
}

/// An AP's [`ApStart::lacks`]: no SMEP or no SMAP, which ADR-0003 requires on every CPU.
const LACKS_SMEP_SMAP: u64 = 1;
/// An AP's [`ApStart::lacks`]: below the x86-64-v3 baseline (CLAUDE.md §14), or without the
/// AVX state XCR0 must hold.
const LACKS_BASELINE: u64 = 2;
/// An AP's [`ApStart::lacks`]: its enabled XSAVE state is larger than every thread's FPU area,
/// the boot processor's (ADR-0020 S6; TASKS item 94).
const LACKS_FPU_ROOM: u64 = 3;

/// The processors online, by CPU index, the boot processor first.
///
/// A copy (`Clone`) is a snapshot of this boot's processors as they came online. It stays true
/// only while no processor goes offline: CPU offlining (CLAUDE.md §24) must revisit every copy.
/// The one copy today is integrity's pulled phase's, for its helpers' moves back (TASKS item 155;
/// `migration_proof`), and it is dropped with that phase's shared state at the phase's end.
#[derive(Debug, Clone)]
pub struct Online {
    cpus: Vec<CpuIndex>,
    count: usize,
    /// Every processor the MADT marks enabled is online: none can still be running
    /// firmware code.
    complete: bool,
}

impl Online {
    fn one() -> Self {
        Self {
            cpus: alloc::vec![CpuIndex::BOOT],
            count: 1,
            complete: false,
        }
    }

    fn add(&mut self, index: CpuIndex) {
        // Ascending, as `takes_part_in_moves`' binary search needs (R94-11): the boot
        // processor is index 0, and the APs are started and added in the order of their indexes.
        debug_assert!(self.cpus.last().is_none_or(|last| last.get() < index.get()));
        self.cpus.push(index);
        self.count = self.cpus.len();
    }

    /// Whether every enabled processor came online.
    pub const fn complete(&self) -> bool {
        self.complete
    }

    /// Their CPU indexes, the boot processor first: where threads are spawned.
    pub fn cpus(&self) -> &[CpuIndex] {
        self.cpus.get(..self.count).unwrap_or(&[])
    }

    /// Their x2APIC IDs, in the same order: for topology and NUMA affinity.
    pub fn apic_ids(&self) -> Vec<u32> {
        self.cpus().iter().filter_map(|c| c.apic_id()).collect()
    }

    /// Whether processor `index` may take part in a move of a thread, as source or
    /// destination (ADR-0020 S6, N9): it is online, and it recorded an FPU format alike the
    /// boot processor's. Asked through the processors online, so one that was given up on and whose
    /// record says alike never takes part (the review of TASKS item 94, R94-3).
    pub fn takes_part_in_moves(&self, index: CpuIndex) -> bool {
        // In ascending order: the boot processor's index is 0, and the APs are started and
        // added in the order of their indexes.
        self.cpus()
            .binary_search_by_key(&index.get(), |c| c.get())
            .is_ok()
            && cpu::fpu_alike(index)
    }
}

/// Brings up every enabled AP the MADT lists. Returns the processors online, the boot
/// processor included.
///
/// Between reading the MADT and sending the first INIT it sizes every per-CPU table for the
/// indexes the MADT gave (ADR-0008 Amendment 1, D1): the framework's
/// ([`crate::percpu::size_per_cpu`]), then the kernel's, through `size_kernel`, its crate's one
/// sizing function. No AP whose index a table does not hold is started.
///
/// `flow` is the boot flow's witness (ADR-0020 S3; TASKS item 93). Each AP's own flow is made
/// in its entry and handed to `ap_main` with its local APIC.
pub fn start(
    flow: Pinned<'_>,
    com1: &mut dyn Write,
    ap_main: fn(Pinned<'static>, &X2Apic) -> !,
    size_kernel: fn(&mut Sizing),
) -> Online {
    let mut online = Online::one();
    // Read here, never taken from a caller: the delays below are what lets a processor settle
    // into what it was given, and the memory map says where the start-up slots may lie.
    let (Some(boot), Some(tsc_hz)) = (crate::early::boot_data(), crate::timer::calibrated_tsc_hz())
    else {
        let _ = writeln!(
            com1,
            "origin-kernel: AP start-up needs the boot data and a calibrated TSC: AP start-up failed"
        );
        return online;
    };
    let info = boot.info();
    // The boot flow's index (ADR-0020 S3; TASKS item 93): it never moves.
    let me = cpu::this_cpu(flow.here());
    // The timer bring-up switched this APIC to x2APIC mode; without it no AP is started.
    let Some(lapic) = X2Apic::here(me) else {
        let _ = writeln!(
            com1,
            "origin-kernel: the local APIC is not in x2APIC mode: AP start-up failed"
        );
        return online;
    };
    let bsp = lapic.read(ApicRead::Id) as u32;
    if me.index() != CpuIndex::BOOT || CpuIndex::BOOT.apic_id() != Some(bsp) {
        let _ = writeln!(
            com1,
            "origin-kernel: the CPU-local area names {}, not APIC ID {bsp}: AP start-up failed",
            me.index().named()
        );
        return online;
    }
    // One start-up for the whole boot, only ever from the boot processor (checked above): a
    // second would send INIT to processors that are running.
    if STARTED.swap(true, Ordering::AcqRel) {
        let _ = writeln!(
            com1,
            "origin-kernel: AP start-up has run already: nothing started"
        );
        return online;
    }
    // The boot processor's FPU format is the one every AP is held to, and its area holds it
    // by construction (`cpu::record_boot_fpu`): alike once it has been recorded.
    cpu::record_cpu_state(me, cpu::boot_fpu_format().is_some());
    // The boot processor's interrupt stacks are in the kernel's image; nothing could guard
    // them before the kernel's own tables were live.
    // SAFETY: the boot processor's interrupt stacks lie above their guard pages and have not
    // been used down that far, and nothing else touches a guard page.
    let bsp_guards = unsafe { cpu::protect_interrupt_stacks() }
        .and_then(|guards| probe_guards(&guards))
        .map(|proven| INTERRUPT_STACK_GUARDS.store(proven, Ordering::Relaxed));
    let (map, disagreeing) = match discover(info.acpi_rsdp, bsp) {
        Ok(found) => found,
        Err(e) => {
            let _ = writeln!(com1, "origin-kernel: ACPI processor discovery failed: {e}");
            return online;
        }
    };
    let mut capable = if map.online_capable() > 0 {
        alloc::format!(", {} online-capable", map.online_capable())
    } else {
        alloc::string::String::new()
    };
    // Review finding F11 of 2026-11-14: a processor listed again with other flags is counted,
    // and its most usable listing kept.
    if disagreeing > 0 {
        capable.push_str(&alloc::format!(
            ", {disagreeing} listed again with other flags (the most usable listing kept)"
        ));
    }
    let _ = write!(
        com1,
        "origin-kernel: ACPI MADT: {} processors, {} enabled{capable} (largest APIC ID listed {}); CPU index 0 for the boot processor (APIC ID {bsp})",
        map.listed(),
        map.enabled(),
        map.highest().unwrap_or(bsp),
    );
    match map.started() {
        1 => {}
        2 => {
            let _ = write!(com1, ", 1 for the other enabled processor");
        }
        n => {
            let _ = write!(
                com1,
                ", 1-{} for the other enabled processors in table order",
                n - 1
            );
        }
    }
    if !map.boot_listed() {
        let _ = write!(com1, "; the MADT does not list the boot processor");
    }
    if map.reserved() > 0 {
        let _ = write!(
            com1,
            ", {}-{} reserved for the online-capable ones",
            map.started(),
            map.indexed() - 1
        );
    }
    if map.invalid() > 0 {
        let _ = write!(
            com1,
            "; {} with the broadcast APIC ID refused",
            map.invalid()
        );
    }
    let _ = writeln!(com1);
    // ADR-0008 Amendment 1, D1 and D3: every per-CPU table holds every index before any AP is
    // sent INIT. The kernel stacks' region grows first, and the tables are sized for its room,
    // so no table takes memory for a processor the region cannot hold (review finding F8 of
    // 2026-11-14); the count is the fewest any table could hold. The processors past it stay in
    // firmware, counted.
    let growth = crate::stack::grow(map.indexed());
    let mut sizing = Sizing::new(map.indexed().min(growth.room));
    crate::percpu::size_per_cpu(&mut sizing);
    size_kernel(&mut sizing);
    let count = sizing.reached.max(1);
    let fixed = cpu::fix_count(count);
    report_bounds(com1, &map, &sizing, growth, count, fixed);
    if !fixed {
        return online;
    }
    // Every AP's APIC ID is on record before any AP starts: each checks its own.
    for (i, apic_id) in map.iter().skip(1) {
        if let Some(index) = CpuIndex::new(i) {
            cpu::assign(index, apic_id);
        }
    }
    // The processors to start: the enabled ones the tables and the region hold.
    let to_start = map.started().min(count);
    let mut start_up = match prepare(boot.start_slots()) {
        Ok(start_up) => start_up,
        Err(why) => {
            let _ = writeln!(com1, "origin-kernel: AP start-up not possible: {why}");
            return online;
        }
    };
    if !start_up.report(com1) {
        return online;
    }
    // The park drill, on the first AP: what INIT does to a processor that runs. Nothing below rests
    // on it. An AP that did not stop is told to, is given up on and left out; the others start.
    let mut left_out = None;
    if to_start > 1
        && let Some((i, apic_id)) = map.iter().nth(1)
        && let Some(index) = CpuIndex::new(i)
        && !drill_and_report(com1, &lapic, index, apic_id, tsc_hz, &mut start_up)
    {
        left_out = Some(i);
    }
    // ADR-0008 Amendment 1, D8: one at a time; the total is printed.
    let started_at = rdtsc();
    let mut no_memory = 0;
    let mut no_slot = 0;
    // The APs that came online with another FPU format, to name (ADR-0020 S6), and how many
    // of them the heap had no room to name.
    let mut differing = Vec::new();
    let mut unnamed = 0_usize;
    for (i, apic_id) in map
        .iter()
        .take(to_start)
        .skip(1)
        .filter(|&(i, _)| Some(i) != left_out)
    {
        let Some(index) = CpuIndex::new(i) else {
            continue;
        };
        match start_one(&lapic, index, apic_id, tsc_hz, ap_main, &mut start_up) {
            Ok((micros, format)) => {
                online.add(index);
                // Named if the heap has room for its entry; otherwise counted, so the start-up
                // never fails for a name (review finding F8 of 2026-11-14; R94-4).
                if !cpu::fpu_alike(index) {
                    if differing.try_reserve(1).is_ok() {
                        differing.push((index, format));
                    } else {
                        unnamed += 1;
                    }
                }
                let _ = writeln!(
                    com1,
                    "origin-kernel: CPU {index} (APIC ID {apic_id}) online after {micros} us: own GDT, TSS and IDT, x2APIC",
                );
            }
            Err(NotStarted::NoFpuRoom(needs)) => {
                let _ = writeln!(
                    com1,
                    "origin-kernel: CPU {index} (APIC ID {apic_id}): its enabled XSAVE state needs {needs} bytes, more than the kernel's {}-byte areas; sent INIT: AP start-up failed",
                    cpu::fpu_area_size()
                );
            }
            Err(NotStarted::Memory(why)) => {
                no_memory += 1;
                let _ = writeln!(
                    com1,
                    "origin-kernel: CPU {index} (APIC ID {apic_id}): {why}: never sent INIT, stays in firmware: AP start-up failed"
                );
            }
            Err(NotStarted::NoSlot) => {
                no_slot += 1;
                let _ = writeln!(
                    com1,
                    "origin-kernel: CPU {index} (APIC ID {apic_id}): no start-up slot is left, since each has a processor that was given up on: never sent INIT, stays in firmware: AP start-up failed"
                );
            }
            Err(NotStarted::Failed(why)) => {
                let _ = writeln!(
                    com1,
                    "origin-kernel: CPU {index} (APIC ID {apic_id}): {why}: AP start-up failed"
                );
            }
        }
    }
    let start_micros = rdtsc().wrapping_sub(started_at) / (tsc_hz / 1_000_000).max(1);
    // The lower half belongs to user space (ADR-0004 H1), and to the start-up tables alone.
    let clear = !start_up
        .pages
        .iter()
        .any(|&code| vm::is_mapped(code) || vm::is_mapped(code + PAGE));
    online.complete = online.count == map.started()
        && count >= map.started()
        && map.covers_enabled()
        && sizing.again == 0
        && clear;
    let _ = writeln!(
        com1,
        "origin-kernel: SMP: {} of {} enabled processors online; the kernel's own tables map none of the start-up pages: {clear}{}",
        online.count,
        map.enabled(),
        if clear { "" } else { ": AP start-up failed" }
    );
    let tried = to_start.saturating_sub(1 + usize::from(left_out.is_some()) + no_slot);
    let _ = writeln!(
        com1,
        "origin-kernel: SMP: application processors started one at a time (ADR-0008 C7, Amendment 1 D8): {tried} in {} ms, {} us each on average; {no_memory} never sent INIT for want of memory; start-up slots: {} retired, each with a processor that was given up on",
        start_micros / 1000,
        start_micros.checked_div(tried as u64).unwrap_or(0),
        start_up.slots.retired(),
    );
    // Each processor's interrupt stacks end at a guard page that faults, and each put its own
    // control state where the kernel's rules need it.
    let proven = INTERRUPT_STACK_GUARDS.load(Ordering::Relaxed);
    let expected = online.count as u64 * 4;
    if bsp_guards.is_ok() && proven == expected {
        let _ = writeln!(
            com1,
            "origin-kernel: page protection: interrupt-stack guard pages: {proven} of {expected} faulted (4 per processor)"
        );
    } else {
        let _ = writeln!(
            com1,
            "origin-kernel: page protection violated: interrupt-stack guard pages: {proven} of {expected} faulted ({})",
            bsp_guards.err().unwrap_or("an application processor's")
        );
    }
    let holding = cpu::cpu_states_holding(online.cpus());
    let _ = writeln!(
        com1,
        "origin-kernel: CPU state: machine checks raise #MC, x87 errors raise #MF, ring 3 has no RDPMC, FSGSBASE or SYSENTER, no debug breakpoint armed: {holding} of {} processors{}",
        online.count,
        if holding == online.count {
            ""
        } else {
            ": CPU baseline failed"
        }
    );
    report_fpu_formats(com1, &online, &differing, unnamed);
    online
}

/// Prints ADR-0020 S6's line: the boot processor's FPU format and area, how many processors
/// online share it and so take part in moves, and each AP online that does not, with its own.
fn report_fpu_formats(
    com1: &mut dyn Write,
    online: &Online,
    differing: &[(CpuIndex, FpuFormat)],
    unnamed: usize,
) {
    let alike = cpu::fpu_formats_alike(online.cpus());
    let _ = match cpu::boot_fpu_format() {
        Some(boot) => write!(
            com1,
            "origin-kernel: FPU format: the boot processor's XCR0 {:#x} and {} bytes of enabled XSAVE state, in areas of {} bytes; {alike} of {} processors alike",
            boot.xcr0,
            boot.enabled_size,
            cpu::fpu_area_size(),
            online.count,
        ),
        None => write!(
            com1,
            "origin-kernel: FPU format: the boot processor's was not recorded; {alike} of {} processors alike",
            online.count,
        ),
    };
    if alike == online.count {
        let _ = writeln!(com1, ", every one taking part in moves");
        return;
    }
    for (index, format) in differing {
        let _ = write!(
            com1,
            "; CPU {index} (XCR0 {:#x}, {} bytes) takes no part in moves",
            format.xcr0, format.enabled_size
        );
    }
    if unnamed > 0 {
        let _ = write!(
            com1,
            "; {unnamed} more take no part in moves, not named for want of memory"
        );
    }
    let _ = writeln!(com1, ": FPU format failed");
}

/// The kernel stacks' region's room, in processors, when its address space is the bound: its
/// reserve over the 32 slots each processor's share is (ADR-0008 Amendment 1, D3).
pub const REGION_ROOM: usize = crate::stack::MAX_PROCESSORS;

/// Prints ADR-0008 Amendment 1, D3's line: the indexes given, the bytes each costs, and each
/// bound that held a processor back.
fn report_bounds(
    com1: &mut dyn Write,
    map: &CpuMap,
    sizing: &Sizing,
    growth: crate::stack::Growth,
    count: usize,
    fixed: bool,
) {
    let room = growth.room;
    // The region's room first: the tables are sized for no more (`start`).
    let by_region = map.indexed().saturating_sub(room.max(1));
    let by_memory = map.indexed().min(room).saturating_sub(sizing.reached);
    let _ = write!(
        com1,
        "origin-kernel: CPU indexes: {} given at discovery ({} to start, {} reserved for online-capable processors); {} per-CPU tables hold {count} each, {} bytes per index, allocated once{}; kernel stacks' region: room for {room} processors, at most {REGION_ROOM} in its reserved address space; x2APIC IDs are 32-bit, {} with the broadcast ID refused; held back: ",
        map.indexed(),
        map.started(),
        map.reserved(),
        sizing.tables,
        sizing.bytes_per_index,
        if sizing.again > 0 {
            alloc::format!(", {} sized twice", sizing.again)
        } else {
            alloc::string::String::new()
        },
        map.invalid(),
    );
    match (by_memory, by_region) {
        (0, 0) => {
            let _ = write!(com1, "none");
        }
        _ => {
            let _ = write!(
                com1,
                "{by_memory} for want of memory for their tables, {by_region} {}: indexes {count} and up stay in firmware",
                // A region that could not grow for want of frames or slots holds them back for
                // want of memory, not by its reserve (review finding F12 of 2026-11-14).
                if growth.short_of_memory {
                    "for want of memory for the kernel stacks' region's page tables or slots"
                } else {
                    "by the kernel stacks' region"
                }
            );
        }
    }
    if !fixed || sizing.again > 0 {
        let _ = write!(com1, ": per-CPU sizing failed");
    }
    let _ = writeln!(com1);
}

/// Whether [`start`] has begun.
static STARTED: AtomicBool = AtomicBool::new(false);

/// What each processor read from CPUID about its own topology, by CPU index (CLAUDE.md §24,
/// §27; ADR-0008 C2). A hybrid part's leaves can differ between logical processors, so each
/// processor writes its own slot on itself ([`record_topology`]), before it reports online.
pub(crate) static TOPOLOGY: PerCpu<crate::sync::SpinLock<Option<CpuTopology>>> = PerCpu::new(
    "origin_frame::smp::TOPOLOGY",
    crate::sync::SpinLock::new(None),
    || crate::sync::SpinLock::new(None),
);

/// Reads this processor's topology from CPUID and records it under its CPU index. The
/// boot processor and every AP call this once, on themselves, with `me` read under their
/// start-up flow's witness (ADR-0020 S3; TASKS item 93).
pub fn record_topology(me: cpu::ThisCpu<'_>) {
    let own = CpuTopology::detect(cpu::cpuid_subleaf);
    if let Some(slot) = TOPOLOGY.this(me) {
        *slot.lock() = Some(own);
    }
}

/// What processor `index` recorded about itself, if it has.
pub fn topology_of(index: CpuIndex) -> Option<CpuTopology> {
    *TOPOLOGY.get(index.get())?.lock()
}

/// Guard pages proven unmapped, for the boot report.
static INTERRUPT_STACK_GUARDS: AtomicU64 = AtomicU64::new(0);

/// Proves that a read of each guard page in `guards` faults, and returns how many did.
fn probe_guards(guards: &[u64]) -> Result<u64, &'static str> {
    let mut proven = 0;
    for &guard in guards {
        match cpu::probe_read(guard) {
            cpu::Probe::Faulted { error: 0, address } if address == guard => {
                proven += 1;
            }
            _ => return Err("a guard page did not fault"),
        }
    }
    Ok(proven)
}

/// An application processor's four interrupt stacks (#DF, NMI, #MC, #DB), in the stack region
/// (ADR-0004 Amendment 1, A2): the unmapped space below each is its guard, so none is cut out
/// of the direct map. Proves that the page below each faults.
fn interrupt_stacks() -> Result<([GuardedStack; 4], u64), NotStarted> {
    let made = [(); 4].map(|()| GuardedStack::new(cpu::IST_STACK_SIZE));
    let [
        Some(double_fault),
        Some(nmi),
        Some(machine_check),
        Some(debug),
    ] = made
    else {
        return Err(NotStarted::Memory("no memory for the interrupt stacks"));
    };
    let stacks = [double_fault, nmi, machine_check, debug];
    let proven = probe_guards(&stacks.each_ref().map(GuardedStack::guard_addr))
        .map_err(NotStarted::Failed)?;
    Ok((stacks, proven))
}

/// Why an application processor did not come online.
enum NotStarted {
    /// The memory for its stacks or its generator could not be had: it was never sent INIT,
    /// and stays in firmware (ADR-0008 Amendment 1, D3).
    Memory(&'static str),
    /// Every start-up slot has a processor that was given up on: this one was never sent INIT, and
    /// stays in firmware (TASKS item 250).
    NoSlot,
    /// It was started and did not join, so it was sent INIT, or a check before that failed.
    Failed(&'static str),
    /// It refused because its enabled XSAVE state, this many bytes, is larger than every
    /// thread's FPU area, and was sent INIT (ADR-0020 S6; TASKS item 94).
    NoFpuRoom(u32),
}

/// RSDP → XSDT → MADT → the processors it lists → their CPU indexes, the boot processor
/// (APIC ID `bsp`) first. The MADT lists every processor the platform may ever have, enabled
/// or not (QEMU lists all of `maxcpus`, up to 4096 on q35), so the list is sized from the
/// table, on the heap: each processor structure is at least 8 bytes long.
fn discover(rsdp_addr: u64, bsp: u32) -> Result<(CpuMap, usize), &'static str> {
    let (listed, disagreeing) = madt_listing(rsdp_addr)?;
    Ok((CpuMap::new(bsp, &listed), disagreeing))
}

/// Every processor the MADT lists, enabled or not. The list is sized from the table, on the
/// heap: each processor structure is at least 8 bytes long.
/// Also returns how many listings of an APIC ID listed before disagree with it on its flags
/// (`acpi::madt_processors_counted`).
fn madt_listing(rsdp_addr: u64) -> Result<(Vec<Processor>, usize), &'static str> {
    let madt = crate::firmware::acpi_table(rsdp_addr, b"APIC").map_err(|e| {
        if e == "table not listed in the XSDT" {
            "no MADT"
        } else {
            e
        }
    })?;
    let mut listed = alloc::vec![Processor::default(); madt.len() / 8];
    let (count, disagreeing) =
        acpi::madt_processors_counted(madt, &mut listed).map_err(|_| "invalid MADT")?;
    listed.truncate(count);
    Ok((listed, disagreeing))
}

/// The x2APIC ID of every processor the MADT lists, enabled or not: the topology proof
/// checks the CPUID layout against them (CLAUDE.md §24, §27).
pub fn listed_apic_ids(rsdp_addr: u64) -> Result<Vec<u32>, &'static str> {
    Ok(madt_listing(rsdp_addr)?
        .0
        .iter()
        .map(|p| p.apic_id)
        .collect())
}

/// What the start-ups of this boot share.
struct StartUp {
    /// The slots' code pages. Each one's data page follows it.
    pages: &'static [u64],
    /// Which of them the next AP runs from.
    slots: Slots,
    /// The page tables the APs start on.
    space: vm::StartUpSpace,
}

impl StartUp {
    /// The slot the next AP runs from, and its code page.
    fn next(&self) -> Option<(usize, u64)> {
        let slot = self.slots.next()?;
        Some((slot, *self.pages.get(slot)?))
    }

    /// Gives up on the processor that was started from `slot`, the one [`Self::next`] named, and may
    /// still be in it: the slot is its own for good, and the boot remembers whose it is.
    fn give_up(&mut self, slot: usize, index: CpuIndex, apic_id: u32) {
        self.slots.retire();
        if let Some(given_up) = GIVEN_UP.get(slot) {
            let who = (index.get() as u64) << 32 | u64::from(apic_id);
            given_up.who.store(who, Ordering::Release);
        }
    }

    /// The start-up of CPU `index` from `slot`, the one [`Self::next`] named, ended with `outcome`.
    fn settled(&mut self, slot: usize, outcome: Outcome, index: CpuIndex, apic_id: u32) {
        if !Slots::left(outcome, apic_id) {
            self.give_up(slot, index, apic_id);
        }
    }

    /// Says which low pages the other processors start from, and whether the tables they start on hold
    /// to W^X. Returns the latter: without it no other processor is started. The slots and these tables
    /// are frames that nothing else ever gets.
    fn report(&self, com1: &mut dyn Write) -> bool {
        let _ = write!(
            com1,
            "origin-kernel: SMP: {} start-up slots, each a page of code and one of data below 640 KiB, at",
            self.pages.len()
        );
        for (i, page) in self.pages.iter().enumerate() {
            let _ = write!(com1, "{} {page:#x}", if i == 0 { "" } else { "," });
        }
        let _ = writeln!(
            com1,
            ": {} frames kept for good, with {} of page tables",
            2 * self.pages.len(),
            self.space.tables
        );
        let _ = if self.space.sound {
            writeln!(
                com1,
                "origin-kernel: page protection: the tables other processors start on map {} code pages to be read and executed, {} data pages to be read and written, nothing else in their lower half, and the kernel half as it is, where the code pages are read-only",
                self.pages.len(),
                self.pages.len()
            )
        } else {
            writeln!(
                com1,
                "origin-kernel: page protection violated: the tables other processors start on are not what they must be: none is started: AP start-up failed"
            )
        };
        self.space.sound
    }
}

/// Writes `value` at `offset` in the low page at `page`, through the direct map.
///
/// # Safety
///
/// `page` is a page of a start-up slot that [`Slots::next`] names or has not named yet, and no
/// processor that is still in that slot reads what is written: every AP started from it before has
/// answered, refused or counted in the drill, after it had read its stack, entry and argument. One that
/// did none of it has its slot for good, and nothing is written there again but what it waits for itself
/// (`late`, in a build of its own).
unsafe fn poke<T>(page: u64, offset: u64, value: T) {
    let p = ptr::with_exposed_provenance_mut::<T>(crate::phys::to_virt(page + offset) as usize);
    // SAFETY: the slots' pages are usable RAM that the boot set aside for this alone
    // (`apstart::find_slots`, `early`), mapped read/write by the direct map; `offset` is inside the page
    // and aligned for `T` at every call; and the caller's contract rules out a concurrent reader.
    unsafe { p.write_volatile(value) };
}

/// Writes what the next AP started from the slot at `code` runs with: its stack, the function it
/// enters and that function's argument.
fn hand_over(code: u64, stack_top: u64, entry: u64, arg: u64) {
    for (offset, value) in [(STACK, stack_top), (ENTRY, entry), (ARG, arg)] {
        // SAFETY: `code` is the slot `Slots::next` names (both callers take it from there), so every
        // processor started from it before has answered, refused or run the drill: it has left it.
        unsafe { poke(code + PAGE, offset, value) };
    }
    fence(Ordering::SeqCst);
}

/// Puts the trampoline into every slot's code page, makes the tables they run on, and writes into each
/// data page what every start-up from it has in common.
fn prepare(slots: &'static StartSlots) -> Result<StartUp, &'static str> {
    let pages = slots.code_pages();
    if pages.is_empty() {
        return Err("no two pages of usable RAM lie together below 640 KiB");
    }
    let start = (&raw const origin_ap_trampoline_start).addr() as u64;
    let offset = |label: *const u8| (label.addr() as u64).wrapping_sub(start);
    let len = offset(&raw const origin_ap_trampoline_end);
    if len > PAGE {
        return Err("trampoline too large");
    }
    let to_32 = offset(&raw const origin_ap_trampoline_32);
    let to_64 = offset(&raw const origin_ap_trampoline_64);
    for &code in pages {
        for page in [code, code + PAGE] {
            let p = ptr::with_exposed_provenance_mut::<u8>(crate::phys::to_virt(page) as usize);
            // SAFETY: a page of a slot that nothing was started from yet, mapped read/write by the
            // direct map and the start-up slots' alone.
            unsafe { p.write_bytes(0, PAGE as usize) };
        }
        // SAFETY: the source is the trampoline's bytes in the kernel's executable image (readable); the
        // destination is the slot's code page at its direct-map address (read/write, never executable),
        // of which they fill no more than a page; they do not overlap.
        unsafe {
            ptr::copy_nonoverlapping(
                ptr::with_exposed_provenance::<u8>(start as usize),
                ptr::with_exposed_provenance_mut::<u8>(crate::phys::to_virt(code) as usize),
                len as usize,
            );
        }
        // Where this copy runs. The four bytes are not aligned, so they are written one at a time.
        let at = offset(&raw const origin_ap_trampoline_page);
        for (i, byte) in (code as u32).to_le_bytes().into_iter().enumerate() {
            // SAFETY: nothing was started from this slot yet.
            unsafe { poke(code, at + i as u64, byte) };
        }
    }
    // From here on nothing can write a code page.
    let space = vm::make_start_up_space(pages)?;
    if space.root > u64::from(u32::MAX) {
        return Err("the PML4 is above 4 GiB, out of reach of 32-bit code");
    }
    for &code in pages {
        let data = code + PAGE;
        let far = |offset: u64, selector: u64| (code + offset) | selector << 32;
        // Null, 32-bit code, data, 64-bit code; all pre-marked accessed (type 0x9B / 0x93).
        let gdt = [
            0,
            0x00CF_9B00_0000_FFFF_u64,
            0x00CF_9300_0000_FFFF,
            0x00AF_9B00_0000_FFFF,
        ];
        let words = gdt
            .into_iter()
            .enumerate()
            .map(|(i, d)| (GDT + 8 * i as u64, d))
            .chain([
                (GDTR, (data + GDT) << 16 | 31),
                (CR3, space.root),
                (TO_32, far(to_32, 0x08)),
                (TO_64, far(to_64, 0x18)),
            ]);
        for (offset, value) in words {
            // SAFETY: as above.
            unsafe { poke(data, offset, value) };
        }
    }
    Ok(StartUp {
        pages,
        slots: Slots::new(pages.len()),
        space,
    })
}

/// Busy-waits `micros` microseconds on the TSC.
fn delay(micros: u64, tsc_hz: u64) {
    let start = rdtsc();
    let ticks = tsc_hz / 1_000_000 * micros;
    while rdtsc().wrapping_sub(start) < ticks {
        core::hint::spin_loop();
    }
}

/// Polls `ready` for up to `micros` microseconds; returns whether it became true. If a processor that
/// was started fails meanwhile, its report is the last thing that runs (`stop::give_way`).
fn within(micros: u64, tsc_hz: u64, ready: impl Fn() -> bool) -> bool {
    let begin = rdtsc();
    let ticks = tsc_hz / 1_000_000 * micros;
    while rdtsc().wrapping_sub(begin) < ticks {
        if ready() {
            return true;
        }
        crate::stop::give_way();
        core::hint::spin_loop();
    }
    ready()
}

/// The MP initialization protocol for the AP at `apic_id` (Intel SDM Vol. 3A, MP
/// initialization): INIT, 10 ms, a start-up IPI, 200 µs, a second start-up IPI if `up` is
/// not true yet, then up to 200 ms for `up`. Returns whether `up` became true.
///
/// # Safety
///
/// `code` must be the code page of a start-up slot that is ready for this AP: it runs it. No other
/// processor may be in that slot.
unsafe fn wake(
    lapic: &X2Apic,
    apic_id: u32,
    code: u64,
    tsc_hz: u64,
    up: impl Fn() -> bool,
) -> bool {
    // SAFETY: the caller's contract: INIT, then start-up IPIs, make the AP run the
    // trampoline in that slot with the data it was given.
    unsafe { lapic.send_ipi(apic_id, INIT_ASSERT) };
    delay(INIT_MICROS, tsc_hz);
    for wait in [200, HANDSHAKE_MICROS] {
        // SAFETY: as above; the start-up IPI's vector starts the AP at the slot's code page, which is
        // below 640 KiB, so its number fits the vector.
        unsafe { lapic.send_ipi(apic_id, STARTUP | (code >> 12) as u32) };
        if within(wait, tsc_hz, &up) {
            return true;
        }
    }
    false
}

/// Parks the AP at `apic_id`, unless the INIT is lost: INIT, then the 10 ms the MP protocol gives a
/// processor to complete it. INIT stops the processor wherever it is (the trampoline, `ap_entry`, the
/// halt after a refusal or a late answer, the drill's loop) and leaves it in
/// wait-for-SIPI (Intel SDM Vol. 3A, MP initialization). Only a start-up IPI runs it
/// again, and only [`wake`] sends those. One that arrives while the processor is in SMM is lost, as far as
/// either vendor's manual says (ADR-0008 C7's correction), and the processor goes on. So nothing is
/// given to anyone else because this has returned.
///
/// # Safety
///
/// The processor at `apic_id` must not be online: it must never have reached
/// `sched::run_ap`. Until then it runs no thread and takes no lock that another processor waits for (the
/// one it takes is of its own slot, in [`record_topology`]), so stopping it anywhere leaves nothing that
/// another processor waits for. One that fails takes the console's lock for its
/// report: that report is the kernel's last, and this processor gives way to it first. A processor that
/// fails between that and the INIT has its report cut off, and may leave that lock taken: this
/// processor then stops at its next line. What a late processor does in that instant is all it costs.
unsafe fn park(lapic: &X2Apic, index: CpuIndex, apic_id: u32, tsc_hz: u64) {
    crate::stop::give_way();
    #[cfg(origin_late_ap)]
    if late::loses_init(index) {
        return;
    }
    #[cfg(not(origin_late_ap))]
    let _ = index;
    // SAFETY: INIT only resets the processor at `apic_id` into wait-for-SIPI, and that
    // processor is not online (the caller's contract).
    unsafe { lapic.send_ipi(apic_id, INIT_ASSERT) };
    delay(INIT_MICROS, tsc_hz);
}

/// Starts the AP with x2APIC ID `apic_id` as CPU `index`; returns microseconds until its
/// handshake. Otherwise the AP was sent INIT ([`park`]), and if it gave no answer it has been given up
/// on: its slot is never used again, and neither is anything else it was given.
fn start_one(
    lapic: &X2Apic,
    index: CpuIndex,
    apic_id: u32,
    tsc_hz: u64,
    main: fn(Pinned<'static>, &X2Apic) -> !,
    start_up: &mut StartUp,
) -> Result<(u64, FpuFormat), NotStarted> {
    let (slot, code) = start_up.next().ok_or(NotStarted::NoSlot)?;
    // Every allocation here fails as `NotStarted::Memory`, and what was taken before it is freed
    // as it returns, so a processor short of memory stays in firmware, counted (ADR-0008
    // Amendment 1, D3; review finding F8 of 2026-11-14).
    let (interrupt_stacks, guards) = interrupt_stacks()?;
    let stack = GuardedStack::new(AP_STACK_BYTES)
        .ok_or(NotStarted::Memory("no memory for the AP stack"))?;
    // Its own GDT and TSS, which `init_ap` writes before the processor uses them.
    let tables =
        try_box(CpuTables::ZERO).ok_or(NotStarted::Memory("no memory for its GDT and TSS"))?;
    let mut start = try_box(ApStart {
        handshake: Handshake::new(),
        slot,
        tables: ptr::null_mut(),
        interrupt_stacks: interrupt_stacks.each_ref().map(GuardedStack::top),
        index,
        main,
        lacks: AtomicU64::new(0),
        fpu_xcr0: AtomicU64::new(0),
        fpu_size: AtomicU64::new(0),
    })
    .ok_or(NotStarted::Memory("no memory for its start-up record"))?;
    // Its random-number generator's stack and seed area (ADR-0016): made here, by the
    // processor that starts it, so that it finds both when it starts its generator
    // (`random::start_this_processor`), which allocates nothing.
    if !crate::random::prepare(index) {
        return Err(NotStarted::Memory(
            "no memory for its random-number generator",
        ));
    }
    let stack_top = stack.top();
    // Kept for ever: the AP runs on the first (its idle context) and takes its #DF, NMI, #MC
    // and #DB on the others; its tables and its start-up record too.
    core::mem::forget(stack);
    core::mem::forget(interrupt_stacks);
    start[0].tables = Box::into_raw(tables).cast::<CpuTables>();
    let start: &'static mut [ApStart; 1] = Box::leak(start);
    let start: &'static ApStart = &start[0];
    hand_over(
        code,
        stack_top,
        (ap_entry as *const ()).addr() as u64,
        ptr::from_ref(start).addr() as u64,
    );
    #[cfg(origin_late_ap)]
    late::hold(index, code);
    // The drill's processor may have come late to its end and said so, and is started for real here.
    if let Some(given_up) = GIVEN_UP.get(slot) {
        given_up.stopped.store(0, Ordering::Release);
    }

    let t0 = rdtsc();
    // SAFETY: the slot is ready for this AP (just now, and in `prepare`), so it runs the trampoline into
    // `ap_entry` with `start`; every AP started from it before has answered, refused or run the drill, so
    // it has left the slot (`Slots`).
    unsafe {
        wake(lapic, apic_id, code, tsc_hz, || {
            start.handshake.outcome().is_some()
        })
    };
    // Settle the start-up: an answer that came stands; without one, the AP can no longer
    // join.
    let outcome = start.handshake.abandon();
    // The AP wrote its format before it answered or refused; the settled outcome orders it.
    let format = FpuFormat {
        xcr0: start.fpu_xcr0.load(Ordering::Relaxed),
        enabled_size: start.fpu_size.load(Ordering::Relaxed) as u32,
    };
    start_up.settled(slot, outcome, index, apic_id);
    if outcome == Outcome::Answered(apic_id) {
        #[cfg(origin_late_ap)]
        late::answered();
        // Counted only now: `expected` is four per processor that came online.
        INTERRUPT_STACK_GUARDS.fetch_add(guards, Ordering::Relaxed);
        return Ok((
            rdtsc().wrapping_sub(t0) / (tsc_hz / 1_000_000).max(1),
            format,
        ));
    }
    // SAFETY: the AP is not online: its start-up was settled without it joining, so it
    // never reaches `sched::run_ap` (`ap_entry`).
    unsafe { park(lapic, index, apic_id, tsc_hz) };
    Err(NotStarted::Failed(match outcome {
        Outcome::Abandoned => {
            "no answer within 200 ms: given up on, with its start-up slot, and sent INIT"
        }
        Outcome::Refused(Refusal::NoX2Apic) => match start.lacks.load(Ordering::Acquire) {
            LACKS_SMEP_SMAP => "no SMEP or no SMAP; sent INIT",
            LACKS_BASELINE => "below the x86-64-v3 baseline; sent INIT",
            LACKS_FPU_ROOM => return Err(NotStarted::NoFpuRoom(format.enabled_size)),
            _ => "no x2APIC; sent INIT",
        },
        Outcome::Refused(Refusal::NotMine) | Outcome::Answered(_) => {
            "a different processor answered: given up on, with its start-up slot, and sent INIT"
        }
        Outcome::Refused(Refusal::NoRecord) => {
            "no TLB shootdown record for its CPU index; sent INIT"
        }
    }))
}

/// `value` on the heap, or `None` if the heap cannot hold it (review finding F8 of 2026-11-14).
/// `Box::try_new` is not stable on Rust 1.100.0: a one-element vector reserved with
/// `try_reserve_exact`, whose capacity is then its length, so boxing it allocates nothing more,
/// becomes a one-element array.
fn try_box<T>(value: T) -> Option<Box<[T; 1]>> {
    let mut one = Vec::new();
    one.try_reserve_exact(1).ok()?;
    one.push(value);
    one.into_boxed_slice().try_into().ok()
}

/// Counted by the processor in the park drill while it runs.
static DRILL_COUNT: AtomicU64 = AtomicU64::new(0);
/// Set once the park drill has seen what it wanted: whoever still counts stops.
static DRILL_OVER: AtomicBool = AtomicBool::new(false);

/// The park drill's entry from the trampoline, with the AP's CPU index in the upper half of `who` and
/// its start-up slot in the lower: count until INIT stops this processor, or until it is told to stop if
/// the INIT was lost.
/// Interrupts stay disabled (the trampoline ran `cli`), and it touches nothing else.
extern "sysv64" fn ap_drill(who: u64) -> ! {
    // SAFETY: just from the trampoline, on a stack of its own in the kernel half; it needs nothing of
    // its slot from here on.
    unsafe { vm::leave_start_up_space() };
    while !DRILL_OVER.load(Ordering::Acquire) {
        DRILL_COUNT.fetch_add(1, Ordering::Relaxed);
        core::hint::spin_loop();
    }
    stop_late(who as u32 as usize, (who >> 32) as usize)
}

/// What the park drill saw: the count when INIT was sent, and how far it moved in the
/// [`STILL_MICROS`] after INIT and its 10 ms (0 if the processor was parked).
struct Drill {
    at_init: u64,
    after: u64,
}

/// Why the park drill has nothing to show.
enum NoDrill {
    /// The AP was never started for it.
    NotStarted(&'static str),
    /// The AP was started and did not do what it was to do, so it has been given up on.
    GivenUp(&'static str),
}

/// Shows on this machine what [`park`] does: INIT stops a running processor within the 10 ms it is
/// given. The AP at `apic_id` is started into [`ap_drill`], which counts; once its count is seen moving
/// it is parked, and the count must then stand still. The AP is left in wait-for-SIPI, from which
/// [`start_one`] starts it for real. One that counted on is told to stop, and given up on. It cannot
/// show an INIT that is lost in SMM.
fn drill(
    lapic: &X2Apic,
    index: CpuIndex,
    apic_id: u32,
    tsc_hz: u64,
    start_up: &mut StartUp,
) -> Result<Drill, NoDrill> {
    let (slot, code) = start_up
        .next()
        .ok_or(NoDrill::NotStarted("no start-up slot"))?;
    let stack = GuardedStack::new(DRILL_STACK_BYTES)
        .ok_or(NoDrill::NotStarted("no memory for its stack"))?;
    let stack_top = stack.top();
    // Kept for ever: the drill's loop runs on it, and may do so at any later time.
    core::mem::forget(stack);
    hand_over(
        code,
        stack_top,
        (ap_drill as *const ()).addr() as u64,
        (index.get() as u64) << 32 | slot as u64,
    );
    let count = || DRILL_COUNT.load(Ordering::Acquire);
    // SAFETY: the slot is ready (`prepare`) and its data names `ap_drill` and a stack of its own, so the
    // AP runs the trampoline into a loop that only counts. No AP was started before.
    let ran = unsafe { wake(lapic, apic_id, code, tsc_hz, || count() > 0) };
    // Running now: the count moves on from where it was first seen.
    let first = count();
    let running = ran && within(HANDSHAKE_MICROS, tsc_hz, || count() > first);
    let at_init = count();
    // SAFETY: the AP runs `ap_drill` (or firmware's wait, if it never started); it never
    // reaches `sched::run_ap`.
    unsafe { park(lapic, index, apic_id, tsc_hz) };
    let parked_at = count();
    delay(STILL_MICROS, tsc_hz);
    let after = count().wrapping_sub(parked_at);
    // An AP that took the INIT never reads this. One that did not, or that comes only now, stops.
    DRILL_OVER.store(true, Ordering::Release);
    if !running || after != 0 {
        start_up.give_up(slot, index, apic_id);
    }
    if !running {
        return Err(NoDrill::GivenUp(if ran {
            "it stopped counting before INIT: given up on, with its start-up slot"
        } else {
            "it did not run the drill within 200 ms: given up on, with its start-up slot, and sent INIT"
        }));
    }
    Ok(Drill { at_init, after })
}

/// Runs the park drill on CPU `index` (APIC ID `apic_id`) and reports it. Returns whether that
/// processor may be started for real: false only if it has been given up on.
fn drill_and_report(
    com1: &mut dyn Write,
    lapic: &X2Apic,
    index: CpuIndex,
    apic_id: u32,
    tsc_hz: u64,
    start_up: &mut StartUp,
) -> bool {
    match drill(lapic, index, apic_id, tsc_hz, start_up) {
        Ok(d) => {
            let parked = d.after == 0;
            let _ = writeln!(
                com1,
                "origin-kernel: SMP: park drill: {} ran a counting loop from the trampoline (count {} at INIT); 10 ms after INIT, its count moved {} in {STILL_MICROS} us: parked {parked}{}",
                index.named(),
                d.at_init,
                d.after,
                if parked {
                    ""
                } else {
                    "; the INIT did not stop it, so it was told to stop, and is given up on with its start-up slot: AP start-up failed"
                }
            );
            parked
        }
        Err(why) => {
            let (why, start) = match why {
                NoDrill::NotStarted(why) => (why, true),
                NoDrill::GivenUp(why) => (why, false),
            };
            let _ = writeln!(
                com1,
                "origin-kernel: SMP: park drill: {}: {why}: AP start-up failed",
                index.named()
            );
            start
        }
    }
}

/// The late processors' boot (`--cfg origin_late_ap`; TASKS item 250): CPUs 1 to 3 and CPU 7 give no
/// answer in time, the INIT sent to each is lost, and each goes on later. CPU 1 is late in the park drill's
/// loop. CPU 2 is held in real mode, before it has read its data, until two more processors have come
/// online, and CPU 3 there until [`release_last`]. CPU 7 has set itself up and is late with its answer
/// alone. No image that is not this boot's has any of it.
#[cfg(origin_late_ap)]
pub mod late {
    use super::*;

    /// The last CPU index that is late before it has anything of the kernel's.
    const LAST: usize = 3;
    /// The CPU index that is late with its answer.
    const AT_ITS_ANSWER: usize = 7;
    /// The code pages in which CPU 2 and CPU 3 are held; 0 before and after.
    static HOLDS: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
    /// How many processors have come online.
    static ANSWERED: AtomicU64 = AtomicU64::new(0);

    /// Holds the AP that runs from the code page at `code` there, if it is CPU 2 or CPU 3, and lets any
    /// other through.
    pub(super) fn hold(index: CpuIndex, code: u64) {
        let hold = index.get().checked_sub(2).and_then(|i| HOLDS.get(i));
        if let Some(hold) = hold {
            hold.store(code, Ordering::Relaxed);
        }
        // SAFETY: as in `hand_over`, which its caller has just called: the AP is not started yet.
        unsafe { poke(code + PAGE, HELD, u8::from(hold.is_some())) };
    }

    /// Whether the INIT that would stop CPU `index` is lost.
    pub(super) fn loses_init(index: CpuIndex) -> bool {
        index.get() <= LAST || index.get() == AT_ITS_ANSWER
    }

    /// Holds CPU 7 just before its answer until it has been given up on, and lets any other through.
    pub(super) fn before_the_answer(start: &ApStart) {
        while start.index.get() == AT_ITS_ANSWER && start.handshake.outcome().is_none() {
            core::hint::spin_loop();
        }
    }

    /// A processor came online. After the second, CPU 2 goes on.
    pub(super) fn answered() {
        if ANSWERED.fetch_add(1, Ordering::Relaxed) == 1 {
            release(0);
        }
    }

    /// Lets CPU 3 go on. Returns whether it was held.
    pub fn release_last() -> bool {
        release(1)
    }

    fn release(hold: usize) -> bool {
        let code = HOLDS.get(hold).map_or(0, |h| h.swap(0, Ordering::Relaxed));
        if code != 0 {
            // SAFETY: a slot's data page; the one processor that reads this byte waits for this very
            // write, in the slot that is its own for good.
            unsafe { poke(code + PAGE, HELD, 0_u8) };
        }
        code != 0
    }
}

/// Ends the start-up of a processor that may not come online: it refuses, with `why`, and halts. If the
/// boot processor had given up on it by then, it says that it stopped.
fn refuse(start: &ApStart, why: Refusal) -> ! {
    if start.handshake.refuse(why) {
        cpu::halt();
    }
    stop_late(start.slot, start.index.get())
}

/// Where each AP enters Rust, on its own stack, from the trampoline.
extern "sysv64" fn ap_entry(start: *const ApStart) -> ! {
    // SAFETY: the boot processor leaked `start` for this AP (`start_one`), so it is valid
    // for ever and shared only through its handshake and the tables pointer.
    let start = unsafe { &*start };
    // SAFETY: just from the trampoline, on the stack made for this AP in the kernel half; it needs
    // nothing of its slot from here on.
    unsafe { vm::leave_start_up_space() };
    // Settled before it has said a word: the boot processor gave up on it, and the INIT it sent was
    // lost. It takes nothing of what it was given for its run, and stops.
    if start.handshake.outcome().is_some() {
        stop_late(start.slot, start.index.get());
    }
    // Its record in the TLB shootdown, before any other per-processor lookup: without one it
    // would never be asked to flush, and an address space could be freed under it. Every table
    // is sized before any AP starts, so this holds unless a table was missed; then it refuses,
    // and the boot processor counts it and names it (review findings F6 and N2 of
    // 2026-11-14). `has_record` is a length check: it cannot panic where a lookup would.
    if !crate::tlb::has_record(start.index) {
        refuse(start, Refusal::NoRecord);
    }
    // SAFETY: once per AP (each gets its own `start`), CPL 0, interrupts disabled (the
    // trampoline ran `cli`), after `cpu::init` on the boot processor; the tables are this
    // AP's alone, and so is `start.index` (the boot processor gives each index once). The
    // interrupt stacks are four stacks of `IST_STACK_SIZE` bytes in the stack region that the
    // boot processor made for this AP alone and keeps for ever (`start_one`).
    unsafe { cpu::init_ap(start.tables, start.index, start.interrupt_stacks) };
    // This AP's start-up flow, and its witness (ADR-0020 S3; TASKS item 93, the coordinating
    // session's ruling Q6): taken once, through the same check as the boot flow's
    // (`cpu::flow`), once `cpu::init_ap` has set the CPU-local area it reads, and passed down
    // to the scheduler. Interrupts have been off since the trampoline and stay off until its
    // scheduler's idle loop, which is this same flow, so nothing has switched a thread in here
    // and the check holds. If it did not, this processor's table would name a thread running,
    // so the index in its CPU-local area would be one already running threads, not the one it
    // was given: it refuses as `NotMine`, and the boot processor counts it and names it.
    let Some(flow) = cpu::flow() else {
        refuse(start, Refusal::NotMine);
    };
    let me = cpu::this_cpu(flow.here());
    // SAFETY: CPL 0; the kernel has no user mappings. Every processor enforces SMEP and SMAP.
    let (smep, smap) = unsafe { cpu::enable_smep_smap(me) };
    // SAFETY: CPL 0; the kernel's tables mark only the kernel half global.
    let _ = unsafe { crate::tlb::enable_global_pages(me) };
    cpu::check_pat(me);
    let cpuid = cpu::gather_cpuid();
    // SAFETY: CPL 0, this AP, once, before any SIMD runs on it.
    let format = unsafe { cpu::enable_simd(&cpuid) };
    // Its FPU format against the boot processor's, which was recorded before any AP started
    // (ADR-0020 S6, N9), and its state against the kernel's areas.
    let fit = fpu_fit(cpu::boot_fpu_format(), format, cpu::fpu_area_size());
    start.fpu_xcr0.store(format.xcr0, Ordering::Relaxed);
    start
        .fpu_size
        .store(u64::from(format.enabled_size), Ordering::Relaxed);
    // Every processor is held to what the boot processor is held to. One that falls short
    // does not come online: it refuses, halts, and the boot processor reports why.
    let baseline =
        crate::features::Features::decode(&cpuid).meets_baseline() && format.xcr0 & 0b111 == 0b111;
    // An AP whose state is too large: saving it would write past every thread's FPU area.
    let lacks = match ap_lacks(smep && smap, baseline, fit) {
        Some(ApLacks::SmepSmap) => LACKS_SMEP_SMAP,
        Some(ApLacks::Baseline) => LACKS_BASELINE,
        Some(ApLacks::FpuRoom) => LACKS_FPU_ROOM,
        None => 0,
    };
    if lacks != 0 {
        // Release: the format above is read with `lacks`.
        start.lacks.store(lacks, Ordering::Release);
        refuse(start, Refusal::NoX2Apic);
    }
    if !cpu::x2apic_supported() {
        refuse(start, Refusal::NoX2Apic);
    }
    #[cfg(origin_panic_boot)]
    crate::stop::deaf::fails_as_it_starts(me.index().get(), false);
    // SAFETY: CPL 0, this AP only, interrupts disabled, x2APIC supported, and the spurious
    // vector has a gate in the shared IDT.
    let lapic = unsafe { X2Apic::enable(me) };
    let id = lapic.read(ApicRead::Id) as u32;
    // The CPU-local area (GS) must hold the index this processor was given, and that index
    // must be this processor's APIC ID, or its scheduler would use another processor's
    // queue: otherwise answer with a value the boot processor rejects.
    let mine = me.index() == start.index && start.index.apic_id() == Some(id);
    if !mine {
        // Not the processor this index was given to: refuse, and do nothing more (no
        // timer, no scheduler; interrupts stay disabled).
        refuse(start, Refusal::NotMine);
    }
    // This processor's topology, read on itself: its leaves are its own (CLAUDE.md §24, §27).
    record_topology(me);
    // What it found about itself, in one store, once every check above has passed: so a
    // processor refused for any reason records nothing, and never takes part in moves. The
    // answer below orders the record before the boot processor sees it online.
    cpu::record_cpu_state(me, fit == FpuFit::Alike);
    #[cfg(origin_late_ap)]
    late::before_the_answer(start);
    // Join only if this answer settles the start-up. If the boot processor stopped waiting
    // first, CPU `index` stays offline: this processor says that it stopped, and does nothing more.
    if !start.handshake.answer(id) {
        stop_late(start.slot, start.index.get());
    }
    #[cfg(origin_panic_boot)]
    crate::stop::deaf::fails_as_it_starts(me.index().get(), true);
    // This processor's random-number generator (ADR-0016 R5): its instructions' start-up tests
    // and a first seed from the root, before anything can run here that asks for a value.
    crate::random::start_this_processor(me);
    // Its thermal LVT's sources, read on itself once it is online (ADR-0020 S9 and S17; TASKS item
    // 106, the coordinating session's ruling Q7): after its topology, which names its package.
    crate::hfi::start_this_processor(me);
    // M3: this processor's scheduler, on this same flow.
    (start.main)(flow, &lapic)
}
