//! A user address space (CLAUDE.md §28, §29; ADR-0004 H2; ADR-0005 P1, P11; ADR-0011 N6): the
//! page tables of a process and the frames they map, owned by one object and reached only
//! through checked operations.
//!
//! A process cannot name the kernel's memory and the kernel never trusts a user address: every
//! copy to or from one goes through [`UserSpace::copy_in`] or [`UserSpace::copy_out`], which
//! check the range against this space's own tables and recover from a fault at the copy
//! instruction. Dropping a space frees its tables and frames, but only if no processor
//! still has it loaded (`tlb::root_loaded`): a safe caller that drops one too early leaks the
//! memory instead of leaving a processor running on freed page tables.
//!
//! # A space that changes while it runs
//!
//! Every operation takes `&self`: the space's own threads may be running on other processors.
//!
//! - `state` holds the page tables and the records of what is mapped. It is taken briefly, with
//!   interrupts off, and never held across a TLB shootdown, so that it stays safe to spin on.
//! - `editor` makes changes to the space one at a time: taken around every change and held for
//!   as long as the TLBs need to catch up with it. Whoever waits for it serves shootdown requests
//!   in its loop, so waiting for it can never hold up the shootdown its holder is waiting for.
//!   What an idle flow may have to change, the display's way back, is made in short sections, each
//!   with the turn and with interrupts off ([`UserSpace::take_display`]).
//!
//! The page-table memory of a space is freed only with the space, and no page is freed while
//! `state` could still lead to it, so a walk of the tables never reaches freed memory.
//!
//! An unmap edits the tables under `state` a round at a time, and shoots each round down on the
//! processors that have this space loaded before it releases that round's frames: a frame
//! leaves its old owner only once no TLB can lead to it (`Confirmation::change`). If a
//! processor does not answer, the unmap is still made to its end. One flush of the whole space
//! then decides whether the frames taken out since are released or leaked, and the caller is
//! told if they were leaked (S3-5b's review, finding A). A protect goes the same way.
//!
//! A map of a sealed image enters no page (ADR-0005 K6). Each is entered once the kernel has checked it,
//! at its first touch ([`UserSpace::enter_sealed`]), and `sealedpage` has the rules of what that can race
//! with. It holds `state` and not `editor`, since it changes one record that it finds as the caller saw it,
//! and it needs no memory: the map made the tables and the records.
//!
//! A map adds a translation that was not present, which no TLB can hold: it needs no shootdown of its
//! own. But if a flush of the space is owed, a map asks for that one first and waits for it, for as long as
//! a shootdown waits for a processor at most (`edit_to_map`).
//! A protect does, also when it only adds access: a processor that still caches the old
//! permissions would take a page fault for an access now allowed, and a fault ends a user thread.
//! Every change that needs one reports what it cost ([`Change`]), so the layer above can
//! charge for it or limit it (a program that maps and unmaps in a loop interrupts every other
//! processor its threads run on, each time).

use alloc::vec::Vec;
use core::ops::Range;
#[cfg(origin_panic_boot)]
use core::sync::atomic::AtomicBool;
use core::sync::atomic::{AtomicU64, Ordering};

use origin_abi::Error;
use origin_paging::{
    Access, AddressSpace, Attributes, Cache, ENTRIES, MapError, PAGE, Table, TableMemory,
    Translation,
};
use origin_sync::shootdown::{Confirmation, Cost, Request, Rounds, Stalled};
use origin_sync::{SpinGuard, SpinLock};

use crate::addr::PhysAddr;
use crate::aliases::{Aliases, Mode};
use crate::display::DisplayMemory;
use crate::memory::{self, OwnedFrame};
use crate::objref::ObjectRef;
use crate::sealed::{ImageRef, SealedImage};
use crate::sealedpage::{Enter, SealedPage};
use crate::tablebound::{self, Refusal, RunRefusal};
use crate::usercopy::{self, UserAccess, UserRange};

/// Page-table frames one space may own (enough for a few scattered megabytes), its PML4
/// included.
pub const MAX_TABLES: usize = 32;

/// The levels of tables a user address is translated through: the user half's address bits
/// above a page's offset, as many to a level as a table has entries (four, on x86-64).
const LEVELS: usize = ((usercopy::USER_END + PAGE).trailing_zeros() - PAGE.trailing_zeros())
    .div_ceil(ENTRIES.trailing_zeros()) as usize;

/// The most pages one space can map: of its [`MAX_TABLES`] tables, at least one at each level
/// above the leaves is not a leaf, and each leaf maps [`ENTRIES`] pages. The kernel-wide bound
/// counts a space's page records up to it (ADR-0005 G5).
pub const MAX_USER_PAGES: usize = (MAX_TABLES - (LEVELS - 1)) * ENTRIES;

/// How many spaces have given their memory back, for the proofs of when that happens.
static SPACES_FREED: AtomicU64 = AtomicU64::new(0);

/// How many address spaces have given their tables and frames back since the kernel started.
pub fn spaces_freed() -> u64 {
    SPACES_FREED.load(Ordering::Relaxed)
}

/// The page-table frames of one space.
struct Tables {
    frames: Vec<OwnedFrame>,
    /// Why the last table asked for was refused, if it was: the space's bound of [`MAX_TABLES`],
    /// or a want of memory (S3-5b's review, finding C).
    refused: Option<Refusal>,
}

impl TableMemory for Tables {
    fn allocate_table(&mut self) -> Option<u64> {
        let frame = match tablebound::one_more(&mut self.frames, MAX_TABLES, memory::allocate_frame)
        {
            Ok(frame) => frame,
            Err(refusal) => {
                self.refused = Some(refusal);
                return None;
            }
        };
        let p = core::ptr::with_exposed_provenance_mut::<u8>(frame.virt());
        // SAFETY: the allocator just handed out this frame, which only this space now owns;
        // the direct map makes it writable at `p`.
        unsafe { p.write_bytes(0, PAGE as usize) };
        Some(frame.phys().raw())
    }

    fn table(&self, addr: u64) -> Option<&Table> {
        let frame = self.frames.iter().find(|f| f.phys().raw() == addr)?;
        let p = core::ptr::with_exposed_provenance::<Table>(frame.virt());
        // SAFETY: `addr` is a zeroed frame this space allocated for its tables (found just
        // above, so it is still owned), live until this space is dropped, reachable through the
        // direct map, and only ever accessed as atomics; `Table` is valid for any bits.
        Some(unsafe { &*p })
    }
}

/// A user page frame this space maps, named by where it is mapped and what it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UserFrame {
    virt: u64,
    phys: PhysAddr,
}

impl UserFrame {
    /// The frame's physical address, for reports.
    pub const fn phys(self) -> PhysAddr {
        self.phys
    }
}

/// The most pages one round of a change handles: how long it holds `state` with interrupts off,
/// and how many pages a shootdown covers at most.
const CHUNK: usize = 128;

/// A frame that can be mapped into several address spaces at once. Each mapping holds a
/// reference, given up only after its own shootdown, and the frame goes back to the allocator
/// with the last reference: so no processor can reach it by then, through any space.
///
/// What is in it is shared with ring 3, so it is reached only by volatile copies, never as a
/// Rust reference.
#[derive(Clone, Debug)]
pub struct SharedFrame {
    inner: ObjectRef<SharedInner>,
}

#[derive(Debug)]
struct SharedInner {
    phys: PhysAddr,
    /// `Some` until it is dropped: the frame moves out to be freed.
    frame: Option<OwnedFrame>,
    /// Its writable and executable mappings, in every space: never both (review finding 5).
    aliases: Aliases,
}

impl Drop for SharedInner {
    fn drop(&mut self) {
        if let Some(frame) = self.frame.take() {
            let _ = memory::free_frame(frame);
        }
    }
}

impl SharedFrame {
    /// A fresh frame, zeroed, or `None` without memory.
    pub fn new() -> Option<Self> {
        Self::adopt(memory::zeroed_frame()?)
    }

    /// The frame at `phys`, if it is free, zeroed: for a proof that needs to see one particular
    /// frame reused. Any free frame is as good as another to the rest of the kernel.
    pub fn claim(phys: PhysAddr) -> Option<Self> {
        let frame = memory::claim_frame(phys)?;
        memory::zero_frame(&frame);
        Self::adopt(frame)
    }

    fn adopt(frame: OwnedFrame) -> Option<Self> {
        let phys = frame.phys();
        // On failure the value comes back and is dropped, which frees the frame.
        ObjectRef::try_new(SharedInner {
            phys,
            frame: Some(frame),
            aliases: Aliases::new(),
        })
        .ok()
        .map(|inner| Self { inner })
    }

    /// The frame's physical address.
    #[must_use]
    pub fn phys(&self) -> PhysAddr {
        self.inner.phys
    }

    /// How many mappings, in every space, make this frame writable, and how many executable:
    /// one of the two is always 0 (review finding 5).
    #[must_use]
    pub fn mappings(&self) -> (u32, u32) {
        self.inner.aliases.counts()
    }

    /// Writes `value` at `offset`, once, as a volatile store. `false` unless that is an
    /// 8-aligned offset inside the frame.
    #[must_use]
    pub fn write_u64(&self, offset: usize, value: u64) -> bool {
        let Some(p) = self.word(offset) else {
            return false;
        };
        // SAFETY: `word` checked the offset, and this reference keeps the frame allocated. A
        // volatile store: the frame may be mapped into ring 3, so a racing access touches only
        // user memory.
        unsafe { p.write_volatile(value) };
        true
    }

    /// The word at `offset`, read once, as a volatile load. `None` unless that is an
    /// 8-aligned offset inside the frame.
    #[must_use]
    pub fn read_u64(&self, offset: usize) -> Option<u64> {
        let p = self.word(offset)?;
        // SAFETY: as in `write_u64`; the value is plain data and is not trusted.
        Some(unsafe { p.read_volatile() })
    }

    /// Where the kernel reaches the word at `offset`, if that is an 8-aligned offset inside
    /// the frame.
    fn word(&self, offset: usize) -> Option<*mut u64> {
        let inside = offset
            .checked_add(8)
            .is_some_and(|end| end <= PAGE as usize);
        if !inside || !offset.is_multiple_of(8) {
            return None;
        }
        let base = direct_map(self.phys());
        Some(base.wrapping_add(offset).cast())
    }
}

/// What a mapping owns of the frame it maps.
#[derive(Debug)]
enum Frame {
    /// A frame only this space has: freed when it is unmapped.
    Private(OwnedFrame),
    /// A reference to a frame other spaces may map too, counted in its [`Aliases`] with `mode`.
    /// `pending` is a mode this mapping had until a change of permissions, still counted until
    /// the shootdown of that change has completed.
    Shared {
        frame: SharedFrame,
        mode: Mode,
        pending: Mode,
    },
    /// A page of the display's own memory ([`UserSpace::map_display`]): no frame of the
    /// allocator's, so nothing to free or to count when it is unmapped.
    Device(PhysAddr),
    /// A page of a sealed image ([`UserSpace::map_sealed`]), in the tables or not yet. It is never
    /// writable, so no other mapping of it has to be counted, and the allocator never hands its frame
    /// out, so there is nothing to free either.
    Sealed(SealedPage<ImageRef>),
}

impl Frame {
    /// The frame's physical address.
    fn phys(&self) -> PhysAddr {
        match self {
            Self::Private(frame) => frame.phys(),
            Self::Shared { frame, .. } => frame.phys(),
            Self::Device(phys) => *phys,
            Self::Sealed(page) => page.image.phys(page.page),
        }
    }

    /// Whether the tables have an entry for it: only a sealed page can be recorded without one.
    const fn is_entered(&self) -> bool {
        match self {
            Self::Private(_) | Self::Shared { .. } | Self::Device(_) => true,
            Self::Sealed(page) => page.entered,
        }
    }

    /// Gives back a mode left from a change of permissions, once no processor can use it.
    fn give_back_pending(&mut self) {
        if let Self::Shared { frame, pending, .. } = self {
            frame.inner.aliases.give_back(*pending);
            *pending = Mode::Plain;
        }
    }

    /// Gives up this mapping's hold on the frame: only with no processor able to reach it
    /// through this mapping.
    fn release(mut self) {
        self.give_back_pending();
        match self {
            Self::Private(frame) => {
                let _ = memory::free_frame(frame);
            }
            Self::Shared { frame, mode, .. } => {
                frame.inner.aliases.give_back(mode);
                drop(frame);
            }
            Self::Device(_) | Self::Sealed(_) => {}
        }
    }
}

/// One mapped page, and the frame it maps.
#[derive(Debug)]
struct Mapping {
    virt: u64,
    frame: Frame,
}

/// The size and alignment of the record a space keeps for each page it maps, in each of its two
/// tables of them: what it maps, and the room an unmap moves records into. The kernel-wide bound
/// counts both tables at [`MAX_USER_PAGES`] (ADR-0005 G5).
pub const PAGE_RECORD: (usize, usize) = (
    core::mem::size_of::<Mapping>(),
    core::mem::align_of::<Mapping>(),
);

/// The size and alignment of the one allocation [`SharedFrame::new`] makes besides its frame:
/// what a memory object keeps for each of its pages (ADR-0005 G5).
pub const SHARED_FRAME: (usize, usize) = ObjectRef::<SharedInner>::ALLOCATION;

/// What a change to a space cost, for whoever pays for it (N14 step 3, S3-5b): each shootdown
/// interrupted `interrupts` processors, between them, while they ran.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Change {
    /// The pages it removed or changed.
    pub pages: u64,
    /// The TLB shootdowns it took (one per [`CHUNK`] pages at most).
    pub shootdowns: u32,
    /// The interrupts those sent to other processors.
    pub interrupts: u32,
}

impl Change {
    /// A change of `pages` pages that cost `cost`.
    const fn of(pages: u64, cost: Cost) -> Self {
        Self {
            pages,
            shootdowns: cost.shootdowns,
            interrupts: cost.interrupts,
        }
    }
}

/// Why a change to a space failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeError {
    /// The tables refused it, or it asked for addresses this space cannot map.
    /// [`MapError::OutOfMemory`] is a want of memory: no free frame, or no room for records.
    Map(MapError),
    /// The space has used up the frames one space may have for its page tables (`MAX_TABLES`,
    /// 32), and the change needs another: a limit of the space, not a want of memory (S3-5b's
    /// review, finding C; ADR-0005 D4's `limit` where `Map(OutOfMemory)` is its `no_memory`).
    Limit,
    /// A processor did not answer within the shootdown's patience, and the flush of the whole
    /// space that ends such a change did not complete either, so a processor may still hold a
    /// translation. The change is made all the same: every page it names has its final entry
    /// in the tables. Nothing it took out after the first stall is reused: an unmap's frames
    /// are leaked, and a protect's old modes stay counted until a later flush of the space
    /// completes. The space stays unconfirmed, so the next change starts with that flush
    /// (S3-5b's review, finding A).
    Stalled {
        /// The processor.
        cpu: usize,
        /// The request it did not answer ([`Stalled::generation`]).
        generation: u64,
    },
    /// A shared frame would be writable through one mapping and executable through another
    /// (review finding 5). Nothing was changed.
    WriteAndExecute,
    /// The display is not the caller's to map any more ([`UserSpace::map_display`]). Nothing was
    /// changed.
    Withheld,
}

impl From<MapError> for ChangeError {
    fn from(e: MapError) -> Self {
        Self::Map(e)
    }
}

impl From<Stalled> for ChangeError {
    fn from(stalled: Stalled) -> Self {
        Self::Stalled {
            cpu: stalled.cpu,
            generation: stalled.generation,
        }
    }
}

/// How far the display's memory has come on its way out of a space ([`UserSpace::take_display`]).
#[derive(Clone, Copy, Debug, Default)]
pub struct Taking {
    /// The pages before this one are out of the tables.
    next: u64,
    /// The processor that did not answer the last flush, and what it must answer past.
    stalled: Option<Stalled>,
}

impl Taking {
    /// The processor that did not answer, by its index.
    pub fn waits_for(&self) -> Option<usize> {
        self.stalled.map(|stalled| stalled.cpu)
    }
}

/// What one step of [`UserSpace::take_display`] came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub enum Taken {
    /// No processor can reach the display through the space.
    Gone,
    /// Some of it is out of the tables. There is more to do, at once.
    Some,
    /// Nothing was done: another is changing the space at this moment; or a processor did not answer,
    /// and has neither answered since nor left the space ([`Taking::waits_for`]).
    NotNow,
    /// The tables do not hold what the space's records say, so nobody can tell what they still give.
    Broken,
}

/// What entering a sealed page that was checked came to ([`UserSpace::enter_sealed`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub enum Entered {
    /// The page is in the tables: this call entered it, or another was faster.
    Here,
    /// Something else is mapped there by now, or nothing.
    Gone,
    /// Nobody has found the page to be what its hash says.
    Unchecked,
    /// The tables do not hold what the space's records say.
    Broken,
}

/// What `state` holds.
struct State {
    space: AddressSpace,
    tables: Tables,
    /// What this space maps, by ascending address: each entry is a present user leaf, or a sealed
    /// page that has not been entered yet, and each present user leaf has an entry.
    mapped: Vec<Mapping>,
    /// Empty, and with room for everything in `mapped`: what an unmap moves its records into,
    /// so that giving memory back never needs memory.
    spare: Vec<Mapping>,
}

impl State {
    /// A new, empty space with the kernel half `half`, or `None` without memory.
    fn new(half: &[u64; 256]) -> Option<Self> {
        let mut tables = Tables {
            frames: Vec::new(),
            refused: None,
        };
        let mut space = AddressSpace::new(&mut tables).ok()?;
        space.set_upper_half(&tables, half).ok()?;
        Some(Self {
            space,
            tables,
            mapped: Vec::new(),
            spare: Vec::new(),
        })
    }

    /// Where `virt`'s entry is, or would go, in `mapped`.
    fn position(&self, virt: u64) -> usize {
        self.mapped.partition_point(|m| m.virt < virt)
    }

    /// The record of the page at `virt`.
    fn mapping(&self, virt: u64) -> Option<&Mapping> {
        self.mapped
            .get(self.position(virt))
            .filter(|m| m.virt == virt)
    }

    /// Maps the user page `virt` to `frame` with `access`, or gives the frame back with the
    /// reason. Nothing changes on failure.
    fn map(&mut self, virt: u64, frame: Frame, access: Access) -> Result<(), (MapError, Frame)> {
        let needed = self.mapped.len() + 1;
        if self.mapped.try_reserve(1).is_err() || self.spare.try_reserve(needed).is_err() {
            return Err((MapError::OutOfMemory, frame));
        }
        let at = self.position(virt);
        if let Err(e) = self
            .space
            .map_user(&mut self.tables, virt, frame.phys().raw(), access)
        {
            return Err((e, frame));
        }
        self.mapped.insert(at, Mapping { virt, frame });
        Ok(())
    }

    /// Makes ready to map `count` pages from `base` to `end`: refuses if one of them is mapped,
    /// and makes the room for their records and every page table they need, so that
    /// [`map_run`](Self::map_run) cannot fail for want of either. On a failure, what it made
    /// stays, unused: room in two vectors, and empty tables this space frees with the rest.
    ///
    /// A run whose records would pass [`MAX_USER_PAGES`] is refused as a limit before any room is
    /// made for them (`tablebound::ready_records`): such a run could never be mapped, and room
    /// made for it would stay in both tables, so that what a space holds would depend on the size
    /// of an object another process made (task S4-3; ADR-0005 G5). A page already mapped is
    /// still refused first, as before.
    fn prepare_run(&mut self, base: u64, end: u64, count: usize) -> Result<(), ChangeError> {
        let overlap = self
            .mapped
            .get(self.position(base))
            .filter(|m| m.virt < end)
            .map(|m| m.virt);
        match tablebound::ready_records(
            overlap,
            &mut self.mapped,
            &mut self.spare,
            count,
            MAX_USER_PAGES,
        ) {
            Ok(()) => {}
            Err(RunRefusal::AlreadyMapped(virt)) => {
                return Err(MapError::AlreadyMapped(virt).into());
            }
            Err(RunRefusal::Limit) => return Err(ChangeError::Limit),
            Err(RunRefusal::NoMemory) => return Err(MapError::OutOfMemory.into()),
        }
        self.tables.refused = None;
        match self
            .space
            .prepare_user(&mut self.tables, base, count as u64)
        {
            Ok(_) => Ok(()),
            Err(MapError::OutOfMemory) if self.tables.refused == Some(Refusal::Limit) => {
                Err(ChangeError::Limit)
            }
            Err(e) => Err(e.into()),
        }
    }

    /// Maps `frames`, one page each from `virt`, with `access`, after
    /// [`prepare_run`](Self::prepare_run) made ready for them: each frame is counted in its
    /// aliases with `mode` already. Only corrupt tables can make an entry fail, and then the
    /// pages before it stay mapped, recorded, and the failure says how many those are.
    fn map_run(
        &mut self,
        virt: u64,
        frames: &[SharedFrame],
        mode: Mode,
        access: Access,
    ) -> Result<(), (usize, MapError)> {
        let at = self.position(virt);
        let before = self.mapped.len();
        let mut failed = None;
        for (k, frame) in (0..).zip(frames) {
            let page = virt + k * PAGE;
            if let Err(e) = self
                .space
                .map_user(&mut self.tables, page, frame.phys().raw(), access)
            {
                failed = Some(e);
                break;
            }
            // No allocation: `prepare_run` made the room.
            self.mapped.push(Mapping {
                virt: page,
                frame: Frame::Shared {
                    frame: frame.clone(),
                    mode,
                    pending: Mode::Plain,
                },
            });
        }
        let mapped = self.mapped.len() - before;
        // The new records go where `virt` belongs: every record from `at` on lies above the run.
        if let Some(above) = self.mapped.get_mut(at..) {
            above.rotate_right(mapped);
        }
        failed.map_or(Ok(()), |e| Err((mapped, e)))
    }

    /// As [`map_run`](Self::map_run), `count` pages of device memory from `phys`: user, read and
    /// write, never executable, uncached.
    fn map_device_run(
        &mut self,
        virt: u64,
        phys: u64,
        count: u64,
    ) -> Result<(), (usize, MapError)> {
        let at = self.position(virt);
        let before = self.mapped.len();
        let attributes = Attributes {
            access: Access::ReadWrite,
            user: true,
            global: false,
            cache: Cache::Uncached,
        };
        let mut failed = None;
        for offset in (0..count).map(|k| k * PAGE) {
            let (page, phys) = (virt + offset, phys + offset);
            if let Err(e) = self.space.map(&mut self.tables, page, phys, attributes) {
                failed = Some(e);
                break;
            }
            // No allocation: `prepare_run` made the room.
            self.mapped.push(Mapping {
                virt: page,
                frame: Frame::Device(PhysAddr::new(phys)),
            });
        }
        let mapped = self.mapped.len() - before;
        if let Some(above) = self.mapped.get_mut(at..) {
            above.rotate_right(mapped);
        }
        failed.map_or(Ok(()), |e| Err((mapped, e)))
    }

    /// Records pages `first` to `first + count` of `image`, one each from `virt`, after
    /// [`prepare_run`](Self::prepare_run) made ready for them. None is entered.
    fn record_sealed(&mut self, virt: u64, image: ImageRef, first: u32, count: u32, execute: bool) {
        let at = self.position(virt);
        // No allocation: `prepare_run` made the room.
        self.mapped.extend((0..count).map(|k| Mapping {
            virt: virt + u64::from(k) * PAGE,
            frame: Frame::Sealed(SealedPage::new(image, first + k, execute)),
        }));
        if let Some(above) = self.mapped.get_mut(at..) {
            above.rotate_right(count as usize);
        }
    }

    /// Enters the sealed page at `virt`, if it is still `seen`'s page of its image and is not in yet.
    fn enter_sealed(&mut self, virt: u64, seen: &SealedPage<ImageRef>) -> Entered {
        let at = self.position(virt);
        let page = match self.mapped.get_mut(at) {
            Some(Mapping {
                virt: here,
                frame: Frame::Sealed(page),
            }) if *here == virt => page,
            _ => return Entered::Gone,
        };
        match page.enter(seen.image, seen.page) {
            Enter::Gone => Entered::Gone,
            Enter::There => Entered::Here,
            Enter::Now(access) => {
                let phys = page.image.phys(page.page).raw();
                // Needs no table: the map made them, and they go only with the space.
                if self
                    .space
                    .map_user(&mut self.tables, virt, phys, access)
                    .is_ok()
                {
                    return Entered::Here;
                }
                page.entered = false;
                Entered::Broken
            }
        }
    }

    /// Counts the mode `access` gives the shared frames among the next [`CHUNK`] mapped pages of
    /// `[start, end)`: where it is the end of the range, `Ok(None)`; where a frame would be
    /// writable through one mapping and executable through another, the page it stopped at.
    /// Pages before that one were counted, and `unclaim_modes` gives them back.
    fn claim_modes(&mut self, start: u64, end: u64, access: Access) -> Result<Option<u64>, u64> {
        let lo = self.position(start);
        let hi = self.position(end).min(lo + CHUNK);
        let new = Mode::of(access);
        let mut next = None;
        for mapping in self.mapped.get(lo..hi).unwrap_or(&[]) {
            next = Some(mapping.virt + PAGE);
            // Device memory is never executed, whoever asks (ADR-0021 G1 (c)).
            if matches!(mapping.frame, Frame::Device(_)) && new == Mode::Execute {
                return Err(mapping.virt);
            }
            if let Frame::Sealed(page) = &mapping.frame
                && !page.may_become(access)
            {
                return Err(mapping.virt);
            }
            let Frame::Shared { frame, mode, .. } = &mapping.frame else {
                continue;
            };
            let flip = matches!(
                (*mode, new),
                (Mode::Write, Mode::Execute) | (Mode::Execute, Mode::Write)
            );
            if *mode != new && (flip || !frame.inner.aliases.take(new)) {
                return Err(mapping.virt);
            }
        }
        Ok(next)
    }

    /// Gives back what `claim_modes` counted for `access` in `[start, stop)`.
    fn unclaim_modes(&mut self, start: u64, stop: u64, access: Access) {
        let (lo, hi) = (self.position(start), self.position(stop));
        let new = Mode::of(access);
        for mapping in self.mapped.get(lo..hi).unwrap_or(&[]) {
            if let Frame::Shared { frame, mode, .. } = &mapping.frame
                && *mode != new
            {
                frame.inner.aliases.give_back(new);
            }
        }
    }

    /// Gives the next [`CHUNK`] mapped pages of `[start, end)` the permissions `access`, or says
    /// there are none left. A shared frame's old mode stays counted, as `pending`, until the
    /// caller has shot the old permissions down (`give_back_pending`).
    fn protect(&mut self, start: u64, end: u64, access: Access) -> Option<Reprotected> {
        let lo = self.position(start);
        let hi = self.position(end).min(lo + CHUNK);
        let new = Mode::of(access);
        let round = self.mapped.get_mut(lo..hi)?;
        let (first, last) = (round.first()?.virt, round.last()?.virt);
        let mut changed = 0;
        for mapping in round {
            // A sealed page has what its record says, also when it is entered later.
            if let Frame::Sealed(page) = &mut mapping.frame {
                page.execute = access == Access::ReadExecute;
                if !page.entered {
                    continue;
                }
            }
            if self.space.protect(&mut self.tables, mapping.virt, access) == Ok(true) {
                changed += 1;
                if let Frame::Shared {
                    frame,
                    mode,
                    pending,
                } = &mut mapping.frame
                    && *mode != new
                {
                    match (*pending, *mode) {
                        (Mode::Plain, old) => *pending = old,
                        // A mode an earlier change left pending (its shootdown stalled, and no
                        // flush has completed since) stays, and keeps the frame's kind counted:
                        // the old mode's own count can go.
                        (kept, old) if kept == old => frame.inner.aliases.give_back(old),
                        // The old mode is read-only, which is not counted. The other kind
                        // cannot be counted beside the pending one (`claim_modes`).
                        _ => {}
                    }
                    *mode = new;
                }
            }
        }
        Some(Reprotected {
            changed,
            request: Request::covering(first, last),
            next: last + PAGE,
        })
    }

    /// Gives back the modes left pending in `[start, stop)`: their old permissions have been
    /// shot down.
    fn give_back_pending(&mut self, start: u64, stop: u64) {
        let (lo, hi) = (self.position(start), self.position(stop));
        for mapping in self.mapped.get_mut(lo..hi).unwrap_or(&mut []) {
            mapping.frame.give_back_pending();
        }
    }

    /// Takes what is mapped of the display's pages `pages`, at most [`CHUNK`] of them, out of the
    /// tables, and their records with them. Page `k` of it is at `phys + k * PAGE`, and was mapped at
    /// `base + k * PAGE`: what is mapped there now and is not that page stays. They hold no memory to
    /// give back. Returns how many it took, or `None` if the tables do not hold what a record says.
    fn retire_display(&mut self, base: u64, phys: u64, pages: Range<u64>) -> Option<u64> {
        let (lo, hi) = (
            self.position(base + pages.start * PAGE),
            self.position(base + pages.end * PAGE),
        );
        let (space, tables) = (&mut self.space, &mut self.tables);
        let (mut taken, mut broken) = (0, false);
        self.mapped
            .extract_if(lo..hi, |m| {
                let display =
                    matches!(&m.frame, Frame::Device(p) if p.raw() == phys + (m.virt - base));
                if !display || broken {
                    return false;
                }
                broken = space.unmap(tables, m.virt).is_err();
                taken += u64::from(!broken);
                !broken
            })
            .for_each(drop);
        (!broken).then_some(taken)
    }

    /// Takes the next [`CHUNK`] pages of `[start, end)` out of the tables and moves their
    /// records into `into`: the translations that can still lead to them, how many there were
    /// and where the next round starts, or `None` if there is nothing left to take. The frames
    /// stay allocated, and the caller gives them back only once no processor can reach them
    /// (`Confirmation::change`). The record of a sealed page that was never entered just goes: no
    /// processor could ever reach the page through it.
    fn retire(
        &mut self,
        start: u64,
        end: u64,
        into: &mut Vec<Mapping>,
    ) -> Result<Option<Retired>, MapError> {
        let lo = self.position(start);
        let hi = self.position(end).min(lo + CHUNK);
        if lo == hi {
            return Ok(None);
        }
        // No allocation: `into` is the spare vector, which every map leaves with room for all
        // the records.
        into.try_reserve(hi - lo)
            .map_err(|_| MapError::OutOfMemory)?;
        let mut cleared = lo;
        let (mut first, mut last) = (u64::MAX, 0);
        let mut next = start;
        for mapping in self.mapped.get(lo..hi).unwrap_or(&[]) {
            if mapping.frame.is_entered() {
                if self.space.unmap(&mut self.tables, mapping.virt).is_err() {
                    break;
                }
                first = first.min(mapping.virt);
                last = last.max(mapping.virt);
            }
            next = mapping.virt + PAGE;
            cleared += 1;
        }
        if cleared == lo {
            return Err(MapError::UnknownTable(start));
        }
        into.extend(
            self.mapped
                .drain(lo..cleared)
                .filter(|mapping| mapping.frame.is_entered()),
        );
        Ok(Some(Retired {
            pages: (cleared - lo) as u64,
            request: (first <= last).then(|| Request::covering(first, last)),
            next,
        }))
    }
}

/// What one round of a change of permissions did (`State::protect`).
struct Reprotected {
    /// The pages whose permissions it changed.
    changed: u64,
    /// The translations that may still hold the old permissions.
    request: Request,
    /// Where the next round starts.
    next: u64,
}

/// What one round of an unmap took out of the tables (`State::retire`).
struct Retired {
    /// The pages it took out.
    pages: u64,
    /// The translations that can still lead to them: none if no page of the round was ever entered.
    request: Option<Request>,
    /// Where the next round starts.
    next: u64,
}

/// An unmap of `[cursor, end)`, as [`Confirmation::change`] makes it: each round takes up to
/// [`CHUNK`] mapped pages out of the tables, and their records, with their frames, wait in
/// `taken` until no processor can reach them.
struct Unmapping<'a> {
    space: &'a UserSpace,
    cursor: u64,
    end: u64,
    /// The space's spare vector while the unmap runs, with room for every record it can take.
    taken: Vec<Mapping>,
    /// The pages taken out so far.
    pages: u64,
}

impl Unmapping<'_> {
    /// Gives back every frame waiting: no processor can reach one through this space any more.
    fn release(&mut self) {
        for mapping in self.taken.drain(..) {
            mapping.frame.release();
        }
    }
}

impl Rounds for Unmapping<'_> {
    type Error = ChangeError;

    fn prepare(&mut self) -> Result<(), ChangeError> {
        Ok(())
    }

    fn round(&mut self) -> Result<Option<Request>, ChangeError> {
        loop {
            let (cursor, end, taken) = (self.cursor, self.end, &mut self.taken);
            let Some(retired) = self.space.with_state(|s| s.retire(cursor, end, taken))? else {
                return Ok(None);
            };
            self.cursor = retired.next;
            self.pages += retired.pages;
            // A round of sealed pages that were never entered needs no shootdown, and took nothing
            // that has to wait for one.
            if retired.request.is_some() {
                return Ok(retired.request);
            }
        }
    }

    fn shot(&mut self) {
        self.release();
    }

    fn flushed(&mut self) {
        self.release();
        // Every old permission is gone everywhere too, including any a stall left counted.
        self.space.with_state(|s| s.give_back_pending(0, u64::MAX));
    }

    fn lost(&mut self) {
        // A processor may still reach these frames: they stay allocated, for good.
        for mapping in self.taken.drain(..) {
            core::mem::forget(mapping);
        }
    }
}

/// A change of the permissions of `[start, end)` to `access`, as [`Confirmation::change`]
/// makes it: each round changes up to [`CHUNK`] mapped pages, and a shared frame's old mode
/// stays counted, as pending, until no processor can use the old permissions.
struct Reprotecting<'a> {
    space: &'a UserSpace,
    access: Access,
    start: u64,
    end: u64,
    /// Where the round just made began, and where the next one begins.
    round: u64,
    cursor: u64,
    /// The pages whose permissions changed so far.
    pages: u64,
}

impl Rounds for Reprotecting<'_> {
    type Error = ChangeError;

    fn prepare(&mut self) -> Result<(), ChangeError> {
        self.space.claim_modes(self.start, self.end, self.access)
    }

    fn round(&mut self) -> Result<Option<Request>, ChangeError> {
        let (end, access) = (self.end, self.access);
        loop {
            let cursor = self.cursor;
            let Some(round) = self.space.with_state(|s| s.protect(cursor, end, access)) else {
                return Ok(None);
            };
            (self.round, self.cursor) = (cursor, round.next);
            self.pages += round.changed;
            // A round that changed nothing needs no shootdown: it left nothing pending.
            if round.changed != 0 {
                return Ok(Some(round.request));
            }
        }
    }

    fn shot(&mut self) {
        let (start, stop) = (self.round, self.cursor);
        self.space.with_state(|s| s.give_back_pending(start, stop));
    }

    fn flushed(&mut self) {
        self.space.with_state(|s| s.give_back_pending(0, u64::MAX));
    }

    fn lost(&mut self) {
        // The old modes stay counted, as pending, until a flush of the whole space completes.
    }
}

/// One user address space: its own lower half and the kernel's half.
pub struct UserSpace {
    /// The PML4's physical address, which never changes.
    root: u64,
    /// Changes to the space go one at a time: see the module documentation.
    editor: SpinLock<()>,
    state: SpinLock<State>,
    /// Whether a stalled shootdown of this space has not been made good yet (review finding
    /// 3). Changed only under `editor`.
    confirmation: Confirmation,
    /// Where the display's memory was last mapped in this space, or 0 ([`Self::map_display`]). It may
    /// have been unmapped since. Read and changed only under `editor`.
    display_at: AtomicU64,
}

impl core::fmt::Debug for UserSpace {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("UserSpace")
            .field("root", &self.root)
            .finish_non_exhaustive()
    }
}

/// The end of the `pages` pages from `virt`, if they are whole pages of the user half.
fn user_range_end(virt: u64, pages: u64) -> Result<u64, MapError> {
    if !virt.is_multiple_of(PAGE) {
        return Err(MapError::Misaligned(virt));
    }
    if !usercopy::is_user_address(virt) {
        return Err(MapError::NonCanonical(virt));
    }
    pages
        .checked_mul(PAGE)
        .and_then(|bytes| virt.checked_add(bytes))
        .filter(|&end| end <= usercopy::USER_END)
        .ok_or(MapError::Overflow)
}

/// Where the kernel reaches the frame at `phys`: its address in the direct map.
fn direct_map(phys: PhysAddr) -> *mut u8 {
    core::ptr::with_exposed_provenance_mut(crate::phys::to_virt(phys.raw()) as usize)
}

impl UserSpace {
    /// A new, empty space with the kernel's half mapped, or `None` without memory.
    pub fn new() -> Option<Self> {
        Self::from_state(State::new(crate::vm::kernel_half()?)?)
    }

    /// A space around tables that have just been built.
    fn from_state(state: State) -> Option<Self> {
        Some(Self {
            root: state.space.root(),
            editor: SpinLock::new(()),
            state: SpinLock::new(state),
            confirmation: Confirmation::new(),
            display_at: AtomicU64::new(0),
        })
    }

    /// Runs `f` on this space's tables and records, with interrupts off.
    fn with_state<R>(&self, f: impl FnOnce(&mut State) -> R) -> R {
        crate::cpu::without_interrupts(|| f(&mut self.state.lock()))
    }

    /// Takes this space's turn to change, serving TLB requests meanwhile (module documentation).
    /// System calls come here with interrupts on, and a waiter that the holder has been
    /// preempted under is preempted in turn; with interrupts off (the boot flow) nothing
    /// preempts the waiter, so it must not contend with a holder on its own processor. Not for an
    /// idle flow, which could be switched out with the turn and not run again
    /// ([`take_display`](Self::take_display)).
    fn edit(&self) -> SpinGuard<'_, ()> {
        loop {
            if let Some(turn) = self.editor.try_lock() {
                return turn;
            }
            crate::tlb::service();
            core::hint::spin_loop();
        }
    }

    /// [`edit`](Self::edit), for a call that maps. If pages have left the tables and not every processor
    /// has been asked to drop them, it asks first: once all have answered, what is mapped where they were is
    /// what every thread of this space reaches there. So a call that maps is not made holding a lock as
    /// [`unmap`](Self::unmap) says, either.
    ///
    /// A processor that does not answer in time fails no map. One that serves late serves the request that
    /// is current by then, which can name other pages, and drops only those (`Shootdown::answered`). So it
    /// can go back to a thread of this space with an old translation, and that thread then still reaches what
    /// was mapped here before. That is this space's own harm: the flush stays owed, so nobody else is given
    /// the display or a frame it may still reach.
    fn edit_to_map(&self) -> SpinGuard<'_, ()> {
        let turn = self.edit();
        let _ = self.confirm();
        turn
    }

    /// As [`new`](Self::new), with the top-level entry of the kernel probe page's slot empty:
    /// what every space used to look like when a kernel mapping was made in a slot of its own
    /// after the space was created. Only for `KernelProbe::read_without_its_slot`, the in-boot
    /// control of that proof, which drops it before it returns: a space that breaks H2 is never
    /// handed out (review housekeeping). Visiting it is harmless: nothing but a `KernelProbe` is
    /// ever mapped in that slot, so all the code, stacks and data the kernel touches stay mapped.
    pub(crate) fn without_probe_slot() -> Option<Self> {
        let mut half = *crate::vm::kernel_half()?;
        *half.get_mut(crate::vm::PROBE_SLOT)? = 0;
        Self::from_state(State::new(&half)?)
    }

    /// Whether this space's PML4 entries 256–511 are the ones the kernel fixed at boot
    /// (ADR-0004 H2).
    #[must_use]
    pub fn shares_kernel_half(&self) -> bool {
        let own = self.with_state(|s| s.space.upper_half(&s.tables));
        match (own, crate::vm::kernel_half()) {
            (Some(own), Some(fixed)) => origin_paging::same_kernel_half(&own, fixed),
            _ => false,
        }
    }

    /// The physical address of this space's top-level table (the value for CR3), for reports
    /// and proofs; the scheduler loads the space through [`activate`](Self::activate).
    pub const fn root(&self) -> u64 {
        self.root
    }

    /// Makes this space the current one on the calling processor, for the thread the
    /// scheduler is about to resume: only at the scheduler's switch point (`trap::Switch`),
    /// so that nothing else can leave a processor on a space the scheduler did not choose
    /// (review finding 2). Safe: the space is complete (it maps the kernel's half, built by
    /// [`new`](Self::new)), and it stays alive for this borrow; the scheduler holds a reference
    /// per thread that runs in it, and a dropped space's memory is not freed while a processor
    /// still has it loaded.
    pub fn activate(&self, _switch: &crate::trap::Switch) {
        // SAFETY: `root` is the PML4 of this complete address space, whose kernel half is the
        // kernel's (built by `new`), so the code, stacks and data running now stay mapped.
        unsafe { crate::cpu::write_cr3(self.root) };
    }

    /// Reads a byte at `addr` through this space's own tables, on this processor, and says what
    /// happened (`cpu::probe_read`): for the boot proofs. The processor visits this space with
    /// interrupts off and goes back to the one it was on, so the scheduler's choice stands
    /// (review finding 2). The page's translation is dropped first, so the read walks these
    /// tables whatever an earlier read left in the TLB (finding 4).
    pub fn probe_read(&self, addr: u64) -> crate::cpu::Probe {
        // The space stays alive for this borrow, and is complete (`new`).
        crate::tlb::visit(self.root, || {
            crate::cpu::invlpg(addr);
            crate::cpu::probe_read(addr)
        })
    }

    /// The frame mapped at the user page holding `virt` in this space, if any.
    pub fn frame_of(&self, virt: u64) -> Option<UserFrame> {
        let page = virt & !(PAGE - 1);
        self.with_state(|s| {
            let phys = s.mapping(page)?.frame.phys();
            Some(UserFrame { virt: page, phys })
        })
    }

    /// Maps the user page `virt` to a fresh zeroed frame this space owns, with `access`. Only
    /// inside the user half.
    ///
    /// # Errors
    ///
    /// [`ChangeError::Limit`] when the page needs one more page table than the space may have,
    /// and [`ChangeError::Map`] for the rest: [`MapError::OutOfMemory`] is a want of memory, as
    /// for [`map_shared_run`](Self::map_shared_run) (S3-5b's review, finding C; S4-1's review,
    /// finding F4). Nothing is mapped on any of them.
    pub fn map_page(&self, virt: u64, access: Access) -> Result<UserFrame, ChangeError> {
        if !usercopy::is_user_address(virt) || usercopy::USER_END - virt < PAGE {
            return Err(MapError::NonCanonical(virt).into());
        }
        let frame = memory::zeroed_frame().ok_or(MapError::OutOfMemory)?;
        let phys = frame.phys();
        let _turn = self.edit_to_map();
        let mapped = self.with_state(|s| {
            s.tables.refused = None;
            s.map(virt, Frame::Private(frame), access)
                .map_err(|(e, frame)| match e {
                    MapError::OutOfMemory if s.tables.refused == Some(Refusal::Limit) => {
                        (ChangeError::Limit, frame)
                    }
                    e => (ChangeError::Map(e), frame),
                })
        });
        match mapped {
            Ok(()) => Ok(UserFrame { virt, phys }),
            Err((e, frame)) => {
                frame.release();
                Err(e)
            }
        }
    }

    /// Maps the user page `virt` to `frame`, with `access`, as this space's own mapping of a
    /// frame others may map too: [`map_shared_run`](Self::map_shared_run) with one frame.
    ///
    /// # Errors
    ///
    /// As `map_shared_run`'s; nothing is mapped on any of them.
    pub fn map_shared(
        &self,
        virt: u64,
        frame: &SharedFrame,
        access: Access,
    ) -> Result<(), ChangeError> {
        self.map_shared_run(virt, core::slice::from_ref(frame), access)
    }

    /// Maps `frames`, one page each from the user page `base`, all with `access`, as this
    /// space's own mappings of frames others may map too: every one of them, or none (S3-5b's
    /// review, finding B). Needs no shootdown of its own: a translation that was not present is in no
    /// TLB once every processor has been asked about what left the tables (`edit_to_map`), and after a
    /// failure no entry of the run has ever been present.
    ///
    /// Everything that can fail is done for the whole run before its first entry is written:
    /// the check that no page of it is mapped, the room for its records, its page tables, and
    /// each frame's count of writable or executable mappings. The entries are then written a
    /// round of [`CHUNK`] at a time.
    ///
    /// # Errors
    ///
    /// Each before any entry of the run is written. The page tables it needed stay made, and
    /// empty, for this space to use later.
    ///
    /// - [`ChangeError::Map`]: `base` is not a page of the user half, or the run does not fit
    ///   there; [`MapError::AlreadyMapped`] with the first page of the run that is mapped;
    ///   [`MapError::OutOfMemory`] without a free frame for a table, or memory for the records.
    /// - [`ChangeError::Limit`]: the run needs a page table, and this space has as many as one
    ///   space may have (finding C).
    /// - [`ChangeError::WriteAndExecute`] if a frame would then be writable through one mapping
    ///   and executable through another, in any space (review finding 5).
    pub fn map_shared_run(
        &self,
        base: u64,
        frames: &[SharedFrame],
        access: Access,
    ) -> Result<(), ChangeError> {
        let end = user_range_end(base, frames.len() as u64)?;
        // The address may be a program's, whoever the caller is: it stays in the user half on
        // a path where the processor guessed the check wrong, too (ADR-0017 Z9). After the
        // check it is unchanged. The run's tables are walked and filled by it.
        let base = crate::nospec::user_address(base);
        if frames.is_empty() {
            return Ok(());
        }
        let mode = Mode::of(access);
        let _turn = self.edit_to_map();
        self.with_state(|s| s.prepare_run(base, end, frames.len()))?;
        // Counted before any entry is written; the counts taken go back if one cannot be.
        for (counted, frame) in frames.iter().enumerate() {
            if !frame.inner.aliases.take(mode) {
                for frame in frames.iter().take(counted) {
                    frame.inner.aliases.give_back(mode);
                }
                return Err(ChangeError::WriteAndExecute);
            }
        }
        let mut virt = base;
        for round in frames.chunks(CHUNK) {
            if let Err((mapped, e)) = self.with_state(|s| s.map_run(virt, round, mode, access)) {
                // Only with corrupt tables. The pages this call mapped go again, shot down,
                // and the frames it did not reach give back their counts.
                let stopped = virt + mapped as u64 * PAGE;
                let _ = self.unmap_range(base, stopped);
                let reached = ((stopped - base) / PAGE) as usize;
                for frame in frames.iter().skip(reached) {
                    frame.inner.aliases.give_back(mode);
                }
                return Err(e.into());
            }
            virt += round.len() as u64 * PAGE;
        }
        Ok(())
    }

    /// Maps the whole of the display's memory at `base`, user, read and write, never executable
    /// and uncached: every page of it, or none (ADR-0021 G1; ADR-0005 Amendment 12). It is the
    /// one way a space gets device memory, and `memory` is the one value that names any: the
    /// framework makes it, once, from the framebuffer it checked ([`crate::display::take`]).
    /// [`unmap`](Self::unmap) takes it away as any run, and frees nothing. The kernel takes it away
    /// with [`take_display`](Self::take_display), which needs to know neither whether it is mapped nor
    /// where.
    ///
    /// `held` says whether the display is still lent to this space's process, and is asked in this
    /// space's turn to change. So one that takes the display away makes `held` false first, then
    /// unmaps it: a map that had asked before is made by then and goes, and one that asks after is
    /// refused. `held` runs with that turn held: it only reads.
    ///
    /// # Errors
    ///
    /// Each before any entry is written: [`ChangeError::Map`] and [`ChangeError::Limit`], as
    /// [`map_shared_run`](Self::map_shared_run), and [`ChangeError::Withheld`].
    pub fn map_display(
        &self,
        base: u64,
        memory: &DisplayMemory,
        held: impl FnOnce() -> bool,
    ) -> Result<(), ChangeError> {
        let end = user_range_end(base, memory.pages())?;
        // As in `map_shared_run` (Z9).
        let base = crate::nospec::user_address(base);
        let count = usize::try_from(memory.pages()).map_err(|_| ChangeError::Limit)?;
        let _turn = self.edit_to_map();
        if !held() {
            return Err(ChangeError::Withheld);
        }
        self.with_state(|s| s.prepare_run(base, end, count))?;
        self.display_at.store(base, Ordering::Relaxed);
        let mut done = 0;
        while done < memory.pages() {
            let round = (memory.pages() - done).min(CHUNK as u64);
            let (virt, phys) = (base + done * PAGE, memory.phys().raw() + done * PAGE);
            if let Err((mapped, e)) = self.with_state(|s| s.map_device_run(virt, phys, round)) {
                // Only with corrupt tables, as in `map_shared_run`.
                let _ = self.unmap_range(base, virt + mapped as u64 * PAGE);
                return Err(e.into());
            }
            done += round;
        }
        Ok(())
    }

    /// Maps the `count` pages of `image` from its page `first` at `base`, user and read-only, and
    /// executable if `execute`: every one of them, or none (ADR-0005 K5, K6). It is the one way a space
    /// gets a page of an image of the boot loader's.
    ///
    /// No page is entered into the tables. The first touch of each is a page fault, and the kernel then
    /// checks the page and enters it ([`sealed_at`](Self::sealed_at),
    /// [`enter_sealed`](Self::enter_sealed)). Everything that can fail is done here, for the whole run,
    /// so that a touch never needs memory.
    ///
    /// Whether the image may be executed, and which of its pages, is the caller's to know. No mapping of
    /// it is ever writable, and none is made executable afterwards ([`protect`](Self::protect)).
    ///
    /// # Errors
    ///
    /// Each with nothing mapped: [`ChangeError::Map`] and [`ChangeError::Limit`], as
    /// [`map_shared_run`](Self::map_shared_run), and [`MapError::Overflow`] for pages the image does not
    /// have.
    pub fn map_sealed(
        &self,
        base: u64,
        image: &'static SealedImage,
        first: u32,
        count: u32,
        execute: bool,
    ) -> Result<(), ChangeError> {
        let end = user_range_end(base, u64::from(count))?;
        // As in `map_shared_run` (Z9).
        let base = crate::nospec::user_address(base);
        if first
            .checked_add(count)
            .is_none_or(|last| last > image.pages())
        {
            return Err(MapError::Overflow.into());
        }
        if count == 0 {
            return Ok(());
        }
        let _turn = self.edit_to_map();
        self.with_state(|s| s.prepare_run(base, end, count as usize))?;
        let mut done = 0;
        while done < count {
            let round = (count - done).min(CHUNK as u32);
            let virt = base + u64::from(done) * PAGE;
            self.with_state(|s| {
                s.record_sealed(virt, ImageRef(image), first + done, round, execute);
            });
            done += round;
        }
        Ok(())
    }

    /// The page of a sealed image that this space maps at `addr`, entered or not; `None` if it maps
    /// something else there, or nothing. `addr` may be anything a program touched.
    pub fn sealed_at(&self, addr: u64) -> Option<SealedPage<ImageRef>> {
        // It is compared with the space's records, and indexes nothing. In the user half on a wrongly
        // guessed path all the same, as every program's address here (Z9).
        let page = crate::nospec::user_address(addr) & !(PAGE - 1);
        self.with_state(|s| match &s.mapping(page)?.frame {
            Frame::Sealed(page) => Some(*page),
            _ => None,
        })
    }

    /// Enters the page `seen` that [`sealed_at`](Self::sealed_at) found at `addr`, which the caller has
    /// checked since. Needs no shootdown: the entry was not present, so no TLB holds it, and a page that
    /// was unmapped here before was answered for by the map ([`edit_to_map`](Self::edit_to_map)). Needs
    /// no memory.
    ///
    /// The caller held no lock meanwhile, so the space may have changed: what is entered is the page
    /// that was checked, at an address where it still is, with what its record allows now
    /// (`sealedpage`).
    pub fn enter_sealed(&self, addr: u64, seen: &SealedPage<ImageRef>) -> Entered {
        if !seen.image.is_right(seen.page) {
            return Entered::Unchecked;
        }
        let virt = crate::nospec::user_address(addr) & !(PAGE - 1);
        self.with_state(|s| s.enter_sealed(virt, seen))
    }

    /// Takes the display's memory out of this space, if it is mapped here, and nothing else: what is
    /// mapped now where the display was is not the display's, and stays. The display can no longer be
    /// mapped here by now (`held`, [`map_display`](Self::map_display)). Must not be called holding a
    /// lock as [`unmap`](Self::unmap) says.
    ///
    /// This is one step of it, and `taking` says how far the steps before it came. Any flow can make the
    /// next one, once the step before has returned. After [`Taken::Gone`] no processor can reach the
    /// display through this space, whoever unmapped it: an earlier change of this space that a processor
    /// did not answer is made good first.
    ///
    /// A step never waits for the space's turn to change, and holds it in one section with interrupts
    /// off: it takes [`CHUNK`] pages out, or makes the one flush at the end, as long as a shootdown always
    /// is. So a flow that is switched out, an idle one for as long as any thread is ready, has not got it.
    /// A processor that did not answer is asked again only once it has answered something since, or has
    /// left the space.
    pub fn take_display(&self, memory: &DisplayMemory, taking: &mut Taking) -> Taken {
        if let Some(stalled) = taking.stalled
            && !crate::tlb::answered(stalled)
            && crate::tlb::holds(stalled.cpu, self.root)
        {
            return Taken::NotNow;
        }
        crate::cpu::without_interrupts(|| {
            let Some(_turn) = self.editor.try_lock() else {
                // Whoever has it may be waiting for this processor's answer.
                crate::tlb::service();
                return Taken::NotNow;
            };
            if taking.next < memory.pages() {
                let end = (taking.next + CHUNK as u64).min(memory.pages());
                if self.retire_display(memory, taking.next..end).is_none() {
                    return Taken::Broken;
                }
                taking.next = end;
                return Taken::Some;
            }
            match self.confirm() {
                Ok(()) => Taken::Gone,
                Err(stalled) => {
                    taking.stalled = Some(stalled);
                    Taken::NotNow
                }
            }
        })
    }

    /// With this space's turn to change: what is mapped of those pages of the display's memory leaves
    /// the tables, and a flush is owed for it. `None` if the tables are not as the records say.
    fn retire_display(&self, memory: &DisplayMemory, pages: Range<u64>) -> Option<()> {
        // It was mapped there by `map_display`, so it is a range this space can have.
        let base = self.display_at.load(Ordering::Relaxed);
        let phys = memory.phys().raw();
        if self.with_state(|s| s.retire_display(base, phys, pages))? != 0 {
            self.confirmation.owe();
        }
        Some(())
    }

    /// With this space's turn to change: makes good an earlier change some processor did not answer,
    /// or was not asked about, if there is one, by a flush of the whole space on every processor in it.
    fn confirm(&self) -> Result<(), Stalled> {
        let flushed = self
            .confirmation
            .settle(|| crate::tlb::shootdown_space(self.root, Request::NonGlobal))?;
        if flushed.is_some() {
            // As after a change's own flush: every old permission is gone everywhere.
            self.with_state(|s| s.give_back_pending(0, u64::MAX));
        }
        Ok(())
    }

    /// Runs `f` with this space's turn to change, as another thread's change would have it. For the panic
    /// boot, and in no other build.
    #[cfg(origin_panic_boot)]
    pub fn while_changing(&self, f: impl FnOnce()) {
        let _turn = self.edit();
        f();
    }

    /// Goes into this space on this processor, sets `inside`, and stays until `leave` is set, with
    /// interrupts off and no request answered; then puts back what was there. For the panic boot's
    /// processor that does not answer, and in no other build.
    #[cfg(origin_panic_boot)]
    pub fn stay_inside(&self, inside: &AtomicBool, leave: &AtomicBool) {
        // The space stays alive for this borrow, and is complete (`new`).
        crate::tlb::visit(self.root, || {
            inside.store(true, Ordering::Release);
            while !leave.load(Ordering::Acquire) {
                core::hint::spin_loop();
            }
        });
    }

    /// Removes every mapping in the `pages` pages from `virt`, and gives back their frames.
    /// When it returns, no processor can reach them through this space, and a frame this
    /// space alone mapped is free. Pages not mapped are left alone. Safe with this space's
    /// threads running: one that touches a page after its translation is gone takes a fault.
    ///
    /// Must not be called holding a lock another processor may wait for with interrupts off.
    ///
    /// # Errors
    ///
    /// - [`ChangeError::Map`] for a range this space cannot have, before anything changes.
    /// - [`ChangeError::Stalled`]: a processor did not answer, and every page of the range is
    ///   unmapped all the same; the frames taken out after the stall are leaked.
    pub fn unmap(&self, virt: u64, pages: u64) -> Result<Change, ChangeError> {
        let end = user_range_end(virt, pages)?;
        // As in `map_shared_run`, whatever the caller (Z9): here it is compared with the
        // space's records rather than walked, and kept in the user half all the same.
        let virt = crate::nospec::user_address(virt);
        let _turn = self.edit();
        self.unmap_range(virt, end)
    }

    /// [`unmap`](Self::unmap)'s change of `[virt, end)`, by a caller that has this space's turn
    /// to change (`editor`).
    fn unmap_range(&self, virt: u64, end: u64) -> Result<Change, ChangeError> {
        let taken = self.with_state(|s| core::mem::take(&mut s.spare));
        let mut unmapping = Unmapping {
            space: self,
            cursor: virt,
            end,
            taken,
            pages: 0,
        };
        let outcome = self.confirmation.change(&mut unmapping, |request| {
            crate::tlb::shootdown_space(self.root, request)
        });
        // Every record it took has been given back or lost by now: the vector is empty again.
        let Unmapping { taken, pages, .. } = unmapping;
        self.with_state(|s| s.spare = taken);
        Ok(Change::of(pages, outcome?))
    }

    /// Whether a change to this space is not known to have reached every processor: a
    /// shootdown stalled, and no flush has completed since (review finding 3).
    pub fn change_unconfirmed(&self) -> bool {
        self.confirmation.is_unconfirmed()
    }

    /// Gives every page mapped in the `pages` pages from `virt` the permissions `access`. When
    /// it returns, no processor can use the old ones. Pages not mapped are left alone. Safe
    /// with this space's threads running: one whose access the new permissions refuse takes a
    /// fault. Must not be called holding a lock as [`unmap`](Self::unmap) says.
    ///
    /// # Errors
    ///
    /// - [`ChangeError::Map`] for a range this space cannot have, before anything changes.
    /// - [`ChangeError::WriteAndExecute`], before anything changes, if a shared frame would then
    ///   be writable through one mapping and executable through another, in any space, or if it
    ///   would go from writable to executable or back in one step (review finding 5); or if a sealed
    ///   page would become writable, or executable when it is not (ADR-0005 K6).
    /// - [`ChangeError::Stalled`]: a processor did not answer, and every page of the range has
    ///   its new permissions all the same; the old ones stay counted until a later flush.
    pub fn protect(&self, virt: u64, pages: u64, access: Access) -> Result<Change, ChangeError> {
        let end = user_range_end(virt, pages)?;
        // As in `unmap` (Z9).
        let virt = crate::nospec::user_address(virt);
        let _turn = self.edit();
        let mut reprotecting = Reprotecting {
            space: self,
            access,
            start: virt,
            end,
            round: virt,
            cursor: virt,
            pages: 0,
        };
        let cost = self.confirmation.change(&mut reprotecting, |request| {
            crate::tlb::shootdown_space(self.root, request)
        })?;
        Ok(Change::of(reprotecting.pages, cost))
    }

    /// Counts the mode `access` gives every shared frame mapped in `[start, end)`, or counts
    /// none of them and refuses (review finding 5). Called under `editor`, so the records do not
    /// change between the rounds.
    fn claim_modes(&self, start: u64, end: u64, access: Access) -> Result<(), ChangeError> {
        let mut cursor = start;
        loop {
            match self.with_state(|s| s.claim_modes(cursor, end, access)) {
                Ok(Some(next)) => cursor = next,
                Ok(None) => return Ok(()),
                Err(stopped) => {
                    self.with_state(|s| s.unclaim_modes(start, stopped, access));
                    return Err(ChangeError::WriteAndExecute);
                }
            }
        }
    }

    /// How many processors have this space loaded: what the next change would interrupt, so
    /// that a caller can price it before making it.
    pub fn processors_loaded(&self) -> u32 {
        crate::tlb::processors_holding(self.root)
    }

    /// Copies `bytes` into the frame `frame` of this space, at `offset`, with volatile
    /// writes. `false` if `frame` is no longer mapped there, if it is the display's or a sealed
    /// image's, or if the range is not inside it.
    pub fn write_frame(&self, frame: UserFrame, offset: usize, bytes: &[u8]) -> bool {
        if offset
            .checked_add(bytes.len())
            .is_none_or(|end| end > PAGE as usize)
        {
            return false;
        }
        self.with_state(|s| {
            let Some(mapping) = s.mapping(frame.virt) else {
                return false;
            };
            if mapping.frame.phys() != frame.phys {
                return false;
            }
            // Device memory is not in the direct map, and nothing writes a sealed page (K5).
            if matches!(mapping.frame, Frame::Device(_) | Frame::Sealed(_)) {
                return false;
            }
            let p = direct_map(frame.phys);
            for (i, &byte) in bytes.iter().enumerate() {
                let at = p.wrapping_add(offset + i);
                // SAFETY: the frame is one this space maps (found above) and `state` is held,
                // so it stays allocated; the direct map makes it writable, and `offset + i` is
                // inside the page (checked). A volatile byte store: the frame may be mapped
                // into ring 3, so a racing user access touches only user memory.
                unsafe { at.write_volatile(byte) };
            }
            true
        })
    }

    /// The little-endian `u64` at `virt` in this space, read once (`None` unless `virt` is
    /// 8-aligned and mapped, and to memory: the display is not in the direct map).
    pub fn read_u64(&self, virt: u64) -> Option<u64> {
        if !virt.is_multiple_of(8) {
            return None;
        }
        self.with_state(|s| {
            if matches!(s.mapping(virt & !(PAGE - 1))?.frame, Frame::Device(_)) {
                return None;
            }
            let leaf = s.space.translate(&s.tables, virt)?;
            let p =
                core::ptr::with_exposed_provenance::<u64>(crate::phys::to_virt(leaf.phys) as usize);
            // SAFETY: `translate` found the page mapped in this space and `state` is held, so
            // nothing can unmap and free its frame during the read; the offset of `virt` is
            // 8-aligned and inside the page. A volatile read of plain data; a user thread may
            // be writing the word, so no reference is formed and the value is not trusted.
            Some(unsafe { p.read_volatile() })
        })
    }

    /// How this space's tables translate the user address `virt`.
    pub fn translate(&self, virt: u64) -> Option<Translation> {
        self.with_state(|s| s.space.translate(&s.tables, virt))
    }

    /// Whether this space is the one loaded on the calling processor (its CR3 holds this root).
    fn loaded_here(&self) -> bool {
        crate::cpu::read_cr3() == self.root
    }

    /// Copies into `dst` from the user range `[src, src + dst.len())` of this space, checked
    /// against its tables, with a fault at the copy instruction recovered as an error.
    /// `Err` if the space is not the one loaded on this processor.
    pub fn copy_in(&self, dst: &mut [u8], src: u64) -> Result<(), Error> {
        let range = self.checked(src, dst.len() as u64, UserAccess::Read)?;
        if range.is_empty() {
            return Ok(());
        }
        let target = dst.as_mut_ptr().expose_provenance() as u64;
        // The address is a program's: it stays in the user half on a wrongly guessed path too
        // (ADR-0017 Z9). After the check it is unchanged.
        let src = crate::nospec::user_address(src);
        // SAFETY: `dst` is a live kernel buffer of `range.len()` bytes that this call owns;
        // `src` was checked against this space's own tables, and this space is the one loaded
        // here (`checked`); a fault during the copy is recovered at the copy instruction.
        if unsafe { crate::cpu::copy_user(target, src, range.len()) } {
            Ok(())
        } else {
            Err(Error::Fault)
        }
    }

    /// Copies `src` to the user range at `dst`, as [`copy_in`](Self::copy_in) the other way.
    pub fn copy_out(&self, dst: u64, src: &[u8]) -> Result<(), Error> {
        let range = self.checked(dst, src.len() as u64, UserAccess::Write)?;
        if range.is_empty() {
            return Ok(());
        }
        let source = src.as_ptr().expose_provenance() as u64;
        // As in `copy_in`: unchanged after the check, and in the user half without it.
        let dst = crate::nospec::user_address(dst);
        // SAFETY: as in `copy_in`: `src` is a live kernel buffer, and the destination was
        // checked to be present, writable user memory of this space, the one loaded here.
        if unsafe { crate::cpu::copy_user(dst, source, range.len()) } {
            Ok(())
        } else {
            Err(Error::Fault)
        }
    }

    /// Checks a user pointer and length against this space's tables (the system-call layer's
    /// validation before it consumes anything). `Err` if this space is not loaded on this
    /// processor: the copy must run on its own page tables.
    pub fn check_user(&self, addr: u64, len: u64, access: UserAccess) -> Result<(), Error> {
        self.checked(addr, len, access).map(drop)
    }

    fn checked(&self, addr: u64, len: u64, access: UserAccess) -> Result<UserRange, Error> {
        if !self.loaded_here() {
            return Err(Error::Fault);
        }
        let range = UserRange::new(addr, len)?;
        // The walk of this space's tables goes by a program's address, so each page it visits
        // stays in the user half on a path where the processor guessed `UserRange::new`'s check
        // wrong (ADR-0017 Z9). After the check every page is unchanged. With the mask, such a
        // path walks address 0: this space's own lower-half entries, which the program's own
        // accesses walk anyway.
        usercopy::check_mapped(&range, access, |page| {
            self.translate(crate::nospec::user_address(page))
        })?;
        Ok(range)
    }
}

impl Drop for UserSpace {
    fn drop(&mut self) {
        let mut state = self.state.lock();
        // Leak (not free) a space a processor still has loaded (see the module docs).
        if crate::tlb::root_loaded(self.root) {
            core::mem::forget(core::mem::take(&mut state.mapped));
            core::mem::forget(core::mem::take(&mut state.tables.frames));
            return;
        }
        for mapping in state.mapped.drain(..) {
            mapping.frame.release();
        }
        for frame in state.tables.frames.drain(..) {
            let _ = memory::free_frame(frame);
        }
        SPACES_FREED.fetch_add(1, Ordering::Relaxed);
    }
}
