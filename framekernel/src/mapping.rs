//! The rules of memory objects and their mappings that need no hardware (ADR-0005 P7, P11 as
//! C6, C7 and C8 decide; ADR-0011 N14 step 3, task S3-5b), tested on the host: what a map
//! request asks for, a process's records of its whole mappings, where a random placement lands,
//! and the budget that limits unmap and protect (`THREAT_MODEL_ADDRESS_SPACES.md` T15, T16). The
//! kernel's `memory_object` applies them to address spaces.
//!
//! - **A request** names what a mapping allows (read, and at most one of write and execute),
//!   the object's pages it maps, and where: at random, or at a fixed address. Write with execute,
//!   or no read, is `invalid_args`; a right the handle lacks is `access_denied`; a range outside
//!   the object or the user half, or not in whole pages, is `invalid_args`.
//! - **Execute is a sealed object's alone** (K6): of an image the Code Integrity Table lists, and
//!   wholly inside its executable range. Anything else asked with execute is `access_denied`, and
//!   so is write of a sealed object ([`Kind::Sealed`]).
//! - **A process's mappings** are whole: unmap and protect act on exactly one (C7). A record is
//!   reserved, busy, before its pages are mapped, and is busy again while it changes, so the
//!   address space's own work runs with none of these records' locks held. An unmap or protect
//!   that names a busy mapping is `should_wait`, with nothing changed: a retry takes the mapping
//!   or finds it gone (the note on D5, the owner's item 155).
//! - **The budget** is a generic cell rate: each unit (one shootdown, or one processor it
//!   interrupts) costs an interval of credit, and at most `burst` units can be spent ahead of
//!   time. A change is priced before it runs and refused if the budget cannot pay.
//! - **What a program chose and the kernel then looks something up by** goes through
//!   `origin_frame::nospec` here, so that it stays in range on a path the processor took by
//!   guessing a check wrong (ADR-0017 Z9): a request's offset and length, which pick the
//!   object's frames, and the address and length of a run of pages, which pick the page-table
//!   entries an address space walks ([`check`], [`user_run`]).
#![forbid(unsafe_code)]

use alloc::vec::Vec;

use origin_abi::{Error, map_access, map_flags};
use origin_frame::nospec;
use origin_frame::usercopy::{USER_END, USER_START};

/// Bytes in a page (the definition's `page_size`).
pub const PAGE: u64 = origin_abi::PAGE_SIZE;
/// The most pages one shootdown covers: the framework's round of a change
/// (`userspace::CHUNK`). Used only to price a change before it runs; what it actually cost is
/// charged afterwards.
pub const PAGES_PER_SHOOTDOWN: u64 = 128;
/// A random placement lands on a page in `[PLACE_LOW, PLACE_HIGH)`: the upper part of the user
/// half (ADR-0004 H1), clear of the low addresses programs are placed at. Start records are
/// placed in the same region (`launch`), and a placement steps over every mapping.
pub const PLACE_LOW: u64 = 0x0000_1000_0000_0000;
/// One past the last address a random placement uses.
pub const PLACE_HIGH: u64 = 0x0000_7000_0000_0000;

/// What a mapping allows. Write and execute are never together (P7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Allow {
    /// Read only.
    Read,
    /// Read and write.
    ReadWrite,
    /// Read and execute: a sealed object's alone (K6; [`Kind::Sealed`]).
    ReadExecute,
}

impl Allow {
    /// What the definition's `map_access` bits ask for. Write with execute, no read, or a bit
    /// this version does not define is `InvalidArgs`.
    pub const fn from_bits(bits: u32) -> Result<Self, Error> {
        let write = bits & map_access::WRITE != 0;
        let execute = bits & map_access::EXECUTE != 0;
        if bits & !map_access::ALL != 0 || bits & map_access::READ == 0 {
            return Err(Error::InvalidArgs);
        }
        match (write, execute) {
            (true, true) => Err(Error::InvalidArgs),
            (true, false) => Ok(Self::ReadWrite),
            (false, true) => Ok(Self::ReadExecute),
            (false, false) => Ok(Self::Read),
        }
    }

    /// The rights a handle needs to map this.
    pub const fn needs(self) -> u32 {
        match self {
            Self::Read => origin_abi::rights::READ,
            Self::ReadWrite => origin_abi::rights::READ | origin_abi::rights::WRITE,
            Self::ReadExecute => origin_abi::rights::READ | origin_abi::rights::EXECUTE,
        }
    }

    /// Whether this allows nothing that `other` does not.
    pub const fn within(self, other: Self) -> bool {
        matches!(
            (self, other),
            (Self::Read, _)
                | (Self::ReadWrite, Self::ReadWrite)
                | (Self::ReadExecute, Self::ReadExecute)
        )
    }
}

/// What kind of memory an object stands for, which decides what a handle to it needs and what may
/// be mapped of it (ADR-0005 C7 and Amendment 12; the coordinating session's ruling Q2 on TASKS
/// item 239).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Frames from the allocator (C7).
    Frames,
    /// The display's own memory, lent to one process (ADR-0021 G1). Its handle has `map` and no
    /// other right, and `map` gives the one mapping there is: the whole of it, read and write,
    /// in its holder's own space.
    Display,
    /// An image whose pages cannot change, each checked before it is entered (K5). Nothing of it is
    /// ever mapped writable (K6).
    Sealed {
        /// What the Code Integrity Table says of the image at this moment: the one run of its pages
        /// that may be mapped executable, as the first of them and how many. `None` if the table
        /// does not list it.
        executable: Option<(u64, u64)>,
    },
}

impl Kind {
    /// The rights a handle to it needs for a mapping that allows `allow`.
    pub const fn needs(self, allow: Allow) -> u32 {
        match self {
            Self::Frames | Self::Sealed { .. } => allow.needs(),
            Self::Display => origin_abi::rights::MAP,
        }
    }

    /// Whether a mapping of this kind of object ever allows `allow`, whatever its handle has: only
    /// a sealed object's executes, and a sealed object's never writes (K6).
    const fn ever(self, allow: Allow) -> bool {
        match allow {
            Allow::Read => true,
            Allow::ReadWrite => !matches!(self, Self::Sealed { .. }),
            Allow::ReadExecute => matches!(self, Self::Sealed { .. }),
        }
    }

    /// Whether the `pages` pages from `first` may be mapped to allow `allow`: a mapping that
    /// executes lies wholly inside the run the Code Integrity Table lists (K6). So an image's
    /// headers and data are never executable, though they lie in the same object as its code.
    fn lists(self, allow: Allow, first: u64, pages: u64) -> bool {
        let Self::Sealed { executable } = self else {
            return true;
        };
        allow != Allow::ReadExecute
            || executable.is_some_and(|(from, count)| {
                first
                    .checked_sub(from)
                    .and_then(|into| into.checked_add(pages))
                    .is_some_and(|end| end <= count)
            })
    }

    /// Whether a mapping that allows `allow`, of `pages` pages from `first`, is one this kind of
    /// object of `object_pages` pages has at all.
    const fn offers(self, allow: Allow, first: u64, pages: u64, object_pages: u64) -> bool {
        match self {
            Self::Frames | Self::Sealed { .. } => true,
            Self::Display => {
                matches!(allow, Allow::ReadWrite) && first == 0 && pages == object_pages
            }
        }
    }

    /// Whether it may be mapped into a process other than the caller, through a handle to that
    /// process.
    pub const fn maps_into_others(self) -> bool {
        !matches!(self, Self::Display)
    }

    /// Whether what a mapping of it allows may be reduced afterwards.
    pub const fn can_protect(self) -> bool {
        !matches!(self, Self::Display)
    }
}

/// `bytes` as whole pages, or `InvalidArgs` if it is not a multiple of a page.
pub const fn whole_pages(bytes: u64) -> Result<u64, Error> {
    if !bytes.is_multiple_of(PAGE) {
        return Err(Error::InvalidArgs);
    }
    Ok(bytes / PAGE)
}

/// The end of `pages` pages from `base`, if they are page-aligned and inside the user half.
pub fn user_range_end(base: u64, pages: u64) -> Option<u64> {
    if !base.is_multiple_of(PAGE) || base < USER_START {
        return None;
    }
    pages
        .checked_mul(PAGE)
        .and_then(|bytes| base.checked_add(bytes))
        .filter(|&end| end <= USER_END)
}

/// `value` if it is at most `max`. What comes back is at most `max` on a wrongly guessed path
/// too: `nospec::length`, for a count of pages (ADR-0017 Z9).
fn at_most(value: u64, max: u64) -> Option<u64> {
    let max = usize::try_from(max).unwrap_or(usize::MAX);
    nospec::length(usize::try_from(value).ok()?, max).map(|kept| kept as u64)
}

/// The run of `pages` pages from `base` to give an address space: `None` unless it is at least
/// one page, page-aligned and inside the user half ([`user_range_end`]).
///
/// The address and the count are a program's, and the space walks its page tables by them. So
/// both come back through `nospec`: on a wrongly guessed path too, the run lies in the user
/// half (ADR-0017 Z9). On the path that is kept they are what was given.
pub fn user_run(base: u64, pages: u64) -> Option<(u64, u64)> {
    if pages == 0 {
        return None;
    }
    user_range_end(base, pages)?;
    // At least one page fits above it, so `base` is below `USER_END`, here and after the clamp.
    let base = nospec::user_address(base);
    let pages = at_most(pages, (USER_END - base) / PAGE)?;
    Some((base, pages))
}

/// A map request's fields, as the generated decoder read them (it has refused bits the
/// definition does not declare).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Request {
    /// `map_access` bits.
    pub access: u32,
    /// `map_flags` bits.
    pub flags: u32,
    /// Where the mapping starts in the object, in bytes.
    pub offset: u64,
    /// How many bytes it maps.
    pub length: u64,
    /// With `FIXED`, where it goes.
    pub address: u64,
}

/// Where a mapping goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// At a random free address.
    Anywhere,
    /// At this address, all of whose pages must be free.
    At(u64),
}

/// A valid request: what the mapping allows, the object's pages it maps, and where.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Asked {
    /// What it allows.
    pub allow: Allow,
    /// The object's first page it maps.
    pub first: u64,
    /// How many pages.
    pub pages: u64,
    /// Where.
    pub place: Place,
}

/// Checks `request` against an object of `kind` and `object_pages` pages held with the rights
/// `held`, in this order: what it allows and whether the kind ever does, the handle's rights for
/// that, the range in the object, whether it may be executable and whether the kind offers it, then
/// the placement.
///
/// The pages it returns are inside the object, and a fixed address's run inside the user half,
/// on a wrongly guessed path too (ADR-0017 Z9): everything the map then looks up by them
/// (the object's frames, the page tables, a random place) takes them from here.
pub fn check(kind: Kind, request: &Request, object_pages: u64, held: u32) -> Result<Asked, Error> {
    let allow = Allow::from_bits(request.access)?;
    let needs = kind.needs(allow);
    if !kind.ever(allow) || held & needs != needs {
        return Err(Error::AccessDenied);
    }
    let first = whole_pages(request.offset)?;
    let pages = whole_pages(request.length)?;
    if pages == 0
        || first
            .checked_add(pages)
            .is_none_or(|end| end > object_pages)
    {
        return Err(Error::InvalidArgs);
    }
    // The offset and the length are a program's and pick the object's frames
    // (`MemoryObject::run`). `nospec` keeps them inside the object on a wrongly guessed path
    // too; the check above has refused whatever these would.
    let pages = at_most(pages, object_pages).ok_or(Error::InvalidArgs)?;
    let first = at_most(first, object_pages - pages).ok_or(Error::InvalidArgs)?;
    if !kind.lists(allow, first, pages) {
        return Err(Error::AccessDenied);
    }
    if !kind.offers(allow, first, pages, object_pages) {
        return Err(Error::InvalidArgs);
    }
    let (pages, place) = match request.flags {
        0 if request.address == 0 => (pages, Place::Anywhere),
        // So is a fixed address, which picks the page-table entries the pages go into.
        map_flags::FIXED => match user_run(request.address, pages) {
            Some((base, pages)) => (pages, Place::At(base)),
            None => return Err(Error::InvalidArgs),
        },
        _ => return Err(Error::InvalidArgs),
    };
    Ok(Asked {
        allow,
        first,
        pages,
        place,
    })
}

/// Which of an object's frames `asked` maps: the places of its pages among them, in order.
/// `None` if they cannot be counted; `check` has refused a request past the object's end, and
/// has kept `asked`'s pages inside the object on a wrongly guessed path (ADR-0017 Z9).
pub fn frames(asked: &Asked) -> Option<core::ops::Range<usize>> {
    let first = usize::try_from(asked.first).ok()?;
    let end = first.checked_add(usize::try_from(asked.pages).ok()?)?;
    Some(first..end)
}

/// Where a random draw places `pages` pages: a page of `[PLACE_LOW, PLACE_HIGH)` at which they
/// fit, or `None` if there are none or they cannot fit there at all.
///
/// `check` refuses a request for no pages. Without the refusal here, a draw for none could give
/// `PLACE_HIGH` itself, one past the region (TASKS item 202).
pub fn place(random: u64, pages: u64) -> Option<u64> {
    if pages == 0 {
        return None;
    }
    let slots = ((PLACE_HIGH - PLACE_LOW) / PAGE).checked_sub(pages)? + 1;
    Some(PLACE_LOW + (random % slots) * PAGE)
}

/// Draws of a random place before a map gives up on finding a free one.
pub const PLACEMENT_TRIES: u32 = 8;

/// Finds `pages` pages a place at random. Up to [`PLACEMENT_TRIES`] times, `draw` gives a
/// random number and `take` is given the place it makes ([`place`]): `Ok(true)` if the pages
/// went in there, `Ok(false)` if the place is taken. Returns the first place that took them.
///
/// `NotSupported` if a draw gives no number (the kernel's generator refused, ADR-0016), and,
/// once a number is drawn, `InvalidArgs` if there are no pages or they fit nowhere in the
/// region; an error of `take` ends the search with that error. `Limit` if every draw landed on
/// something mapped: that is a bound of the process's own address space, and `no_memory` stays
/// for frames and the kernel's heap (ADR-0005, the notes on D4 and D5; the owner's item 156).
pub fn place_at_random(
    pages: u64,
    mut draw: impl FnMut() -> Option<u64>,
    mut take: impl FnMut(u64) -> Result<bool, Error>,
) -> Result<u64, Error> {
    for _ in 0..PLACEMENT_TRIES {
        let random = draw().ok_or(Error::NotSupported)?;
        let base = place(random, pages).ok_or(Error::InvalidArgs)?;
        if take(base)? {
            return Ok(base);
        }
    }
    Err(Error::Limit)
}

/// Why an address space refused to map a run of pages. The framework's own errors are not built
/// on the host; `memory_object` names each of them in these words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// A page of the run is mapped already.
    Mapped,
    /// The space has as many page tables as one space may have, and the run needs another.
    Tables,
    /// No free frame for a page table, or no kernel memory for the space's records.
    Memory,
    /// The display was taken back from this process ([`Kind::Display`]; ADR-0021 G1 (b)): the
    /// handle maps nothing any more.
    Withheld,
    /// Anything else: addresses the space cannot map, or a frame that would be writable and
    /// executable. `check` and this version's mappings rule both out.
    Other,
}

impl Refused {
    /// The status of a map whose run was refused (ADR-0005 D4): `limit` at the bound on a
    /// space's page tables, `no_memory` for a want of memory. `None` if only the place is
    /// taken: a fixed address there is `invalid_args` (D5), and a random draw is made again.
    pub const fn status(self) -> Option<Error> {
        match self {
            Self::Mapped => None,
            Self::Tables => Some(Error::Limit),
            Self::Memory => Some(Error::NoMemory),
            Self::Withheld => Some(Error::AccessDenied),
            Self::Other => Some(Error::InvalidArgs),
        }
    }
}

/// What an unmap or protect of `pages` pages may cost at most: one unit per shootdown and per
/// processor each one may interrupt, with `loaded` processors holding the space, and one more
/// round first if an earlier change stalled (`unconfirmed`).
pub fn price(pages: u64, loaded: u32, unconfirmed: bool) -> u64 {
    let rounds = pages.div_ceil(PAGES_PER_SHOOTDOWN) + u64::from(unconfirmed);
    rounds.saturating_mul(1 + u64::from(loaded))
}

/// A rate its creator sets for a process: `burst` units at once, refilled at `per_second`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rate {
    /// Units that can be spent at once.
    pub burst: u32,
    /// Units the budget regains each second.
    pub per_second: u32,
}

/// A budget of shootdowns and interrupts (T15, T16), as a generic cell rate: each unit costs
/// `interval` nanoseconds, and the credit spent may run at most `tau` nanoseconds ahead of the
/// clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Budget {
    interval: u64,
    tau: u64,
    /// The time at which everything spent so far will have been earned back.
    earned_at: u64,
}

impl Budget {
    /// A full budget at `rate`. A rate of 0 per second refills once a second at most. A rate
    /// above a unit a nanosecond counts as a unit a nanosecond: its interval would be 0, every
    /// unit free and the burst no bound at all.
    pub const fn new(rate: Rate) -> Self {
        const SECOND: u64 = 1_000_000_000;
        let per_second = if rate.per_second == 0 {
            1
        } else if rate.per_second as u64 > SECOND {
            SECOND
        } else {
            rate.per_second as u64
        };
        let interval = SECOND / per_second;
        Self {
            interval,
            tau: (rate.burst as u64).saturating_mul(interval),
            earned_at: 0,
        }
    }

    /// Spends `units` at `now` (nanoseconds on the monotonic clock) if the budget allows them;
    /// otherwise spends nothing and says so.
    pub fn try_spend(&mut self, now: u64, units: u64) -> bool {
        let start = self.earned_at.max(now);
        let Some(after) = units
            .checked_mul(self.interval)
            .and_then(|cost| start.checked_add(cost))
        else {
            return false;
        };
        if after - now > self.tau {
            return false;
        }
        self.earned_at = after;
        true
    }

    /// Spends `units` at `now` whether the budget allows them or not: what a change cost
    /// beyond its price.
    pub fn charge(&mut self, now: u64, units: u64) {
        self.earned_at = self
            .earned_at
            .max(now)
            .saturating_add(units.saturating_mul(self.interval));
    }
}

/// One whole mapping of an object, `T`.
#[derive(Debug)]
struct Record<T> {
    base: u64,
    pages: u64,
    allow: Allow,
    /// Being mapped, unmapped or protected: no other change may touch it, and one that tries
    /// is told to wait.
    busy: bool,
    object: T,
}

impl<T> Record<T> {
    fn end(&self) -> u64 {
        self.base + self.pages * PAGE
    }
}

/// A process's whole mappings (C7), at most `limit` of them; each holds its object `T`.
#[derive(Debug)]
pub struct Mappings<T> {
    records: Vec<Record<T>>,
    limit: usize,
    /// The process has ended: nothing more is taken.
    closed: bool,
}

impl<T> Mappings<T> {
    /// The size and alignment of one record of a whole mapping. The kernel-wide bound counts
    /// the growing list of them at its limit (ADR-0005 G5).
    pub const RECORD: (usize, usize) = (
        core::mem::size_of::<Record<T>>(),
        core::mem::align_of::<Record<T>>(),
    );

    /// None yet, and room for `limit`.
    pub const fn new(limit: usize) -> Self {
        Self {
            records: Vec::new(),
            limit,
            closed: false,
        }
    }

    /// How many there are, made or being made.
    pub fn len(&self) -> usize {
        self.records.len()
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// Whether any mapping, made or being made, has a page in the `pages` pages from `base`.
    /// For no pages, whether `base` lies strictly inside one.
    pub fn overlaps(&self, base: u64, pages: u64) -> bool {
        let end = base.saturating_add(pages.saturating_mul(PAGE));
        self.records.iter().any(|r| r.base < end && base < r.end())
    }

    /// Whether one more mapping may be made: `InvalidArgs` once the process has ended, then
    /// `Limit` at the limit. In D5's order, what is asked comes before the quotas, and the
    /// quotas before the placement.
    pub fn room(&self) -> Result<(), Error> {
        if self.closed {
            Err(Error::InvalidArgs)
        } else if self.records.len() >= self.limit {
            Err(Error::Limit)
        } else {
            Ok(())
        }
    }

    /// Reserves the `pages` pages from `base` for a mapping of `object` being made, busy until
    /// [`made`](Self::made). Refused, in D5's order: with `InvalidArgs` for a run that is not at
    /// least one page, page-aligned, inside the user half; then as [`room`](Self::room) says;
    /// then with `InvalidArgs` over another mapping; and with `NoMemory` without memory for the
    /// record. The object comes back with the refusal.
    ///
    /// No caller gives a run the first refusal is for: `check`'s fixed run comes through
    /// `user_run`, and `place`'s runs lie in the user half. Taken, a run of no pages would share
    /// a mapping's base with it, and one past `u64::MAX` would overflow its record's end (TASKS
    /// item 202). Unlike `user_run`'s, this check needs no `nospec`: `reserve` only refuses and
    /// records, and indexes nothing by the run. The mapping is made from `check`'s clamped run
    /// for a fixed address, and at a place `place` gives, with `check`'s count of pages, for a
    /// place the kernel chooses.
    ///
    /// `memory_object.rs`'s `put` reads an `InvalidArgs` from here as "over another mapping".
    /// That is right only because `check` and `place` are proved to give user runs. A caller
    /// that passes any other run needs an error of its own for it.
    pub fn reserve(
        &mut self,
        base: u64,
        pages: u64,
        allow: Allow,
        object: T,
    ) -> Result<(), (Error, T)> {
        if pages == 0 || user_range_end(base, pages).is_none() {
            return Err((Error::InvalidArgs, object));
        }
        if let Err(e) = self.room() {
            return Err((e, object));
        }
        if self.overlaps(base, pages) {
            return Err((Error::InvalidArgs, object));
        }
        if self.records.try_reserve(1).is_err() {
            return Err((Error::NoMemory, object));
        }
        self.records.push(Record {
            base,
            pages,
            allow,
            busy: true,
            object,
        });
        Ok(())
    }

    /// The mapping reserved at `base` is made.
    pub fn made(&mut self, base: u64) {
        if let Some(r) = self.records.iter_mut().find(|r| r.base == base) {
            r.busy = false;
        }
    }

    /// Takes the whole mapping that is exactly the `pages` pages from `base` for a change: what
    /// it allows. `InvalidArgs` if there is none. `ShouldWait` if another call is making or
    /// changing it at this moment: it is not taken and stays as it was, and a retry takes it
    /// or finds it gone (ADR-0005, the note on D5; the owner's item 155).
    pub fn begin(&mut self, base: u64, pages: u64) -> Result<Allow, Error> {
        let r = self
            .records
            .iter_mut()
            .find(|r| r.base == base && r.pages == pages)
            .ok_or(Error::InvalidArgs)?;
        if r.busy {
            return Err(Error::ShouldWait);
        }
        r.busy = true;
        Ok(r.allow)
    }

    /// The change to the mapping at `base` is over, and it now allows `allow`.
    pub fn end(&mut self, base: u64, allow: Allow) {
        if let Some(r) = self.records.iter_mut().find(|r| r.base == base) {
            r.allow = allow;
            r.busy = false;
        }
    }

    /// Takes the mapping at `base` out of the records: its object, for the caller to drop
    /// with no lock held.
    pub fn remove(&mut self, base: u64) -> Option<T> {
        let at = self.records.iter().position(|r| r.base == base)?;
        Some(self.records.swap_remove(at).object)
    }

    /// Whether a mapping, made or being made, is of an object `wanted` picks.
    pub fn any(&self, wanted: impl Fn(&T) -> bool) -> bool {
        self.records.iter().any(|r| wanted(&r.object))
    }

    /// The object of the mapping at `base`.
    pub fn object(&self, base: u64) -> Option<&T> {
        self.records
            .iter()
            .find(|r| r.base == base)
            .map(|r| &r.object)
    }

    /// The mapping whose object `wanted` picks, for one that takes the object away from the process
    /// whatever the process is doing with it: its first address, and whether it was taken for the
    /// change, as [`begin`](Self::begin) takes it. If it was not, another call is making or changing
    /// it at this moment, its record is that call's to remove, and the place may be another mapping's
    /// as soon as it has.
    pub fn seize(&mut self, wanted: impl Fn(&T) -> bool) -> Option<(u64, bool)> {
        let r = self.records.iter_mut().find(|r| wanted(&r.object))?;
        let taken = !core::mem::replace(&mut r.busy, true);
        Some((r.base, taken))
    }

    /// What the mapping at `base` allows, and whether it is changing.
    pub fn get(&self, base: u64) -> Option<(u64, Allow, bool)> {
        self.records
            .iter()
            .find(|r| r.base == base)
            .map(|r| (r.pages, r.allow, r.busy))
    }

    /// Takes every record out and refuses any more: the process has ended. The objects come
    /// back to be dropped with no lock held.
    pub fn close(&mut self) -> Vec<T> {
        self.closed = true;
        core::mem::take(&mut self.records)
            .into_iter()
            .map(|r| r.object)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use origin_abi::rights;

    const RW: u32 = map_access::READ | map_access::WRITE;
    const ALL_RIGHTS: u32 = rights::MEMORY_OBJECT;

    fn request(access: u32, flags: u32, offset: u64, length: u64, address: u64) -> Request {
        Request {
            access,
            flags,
            offset,
            length,
            address,
        }
    }

    #[test]
    fn access_is_read_and_at_most_one_of_write_and_execute() {
        assert_eq!(Allow::from_bits(map_access::READ), Ok(Allow::Read));
        assert_eq!(Allow::from_bits(RW), Ok(Allow::ReadWrite));
        assert_eq!(
            Allow::from_bits(map_access::READ | map_access::EXECUTE),
            Ok(Allow::ReadExecute)
        );
        for bad in [
            0,
            map_access::WRITE,
            map_access::EXECUTE,
            map_access::ALL,
            map_access::WRITE | map_access::EXECUTE,
            map_access::READ | 1 << 3,
        ] {
            assert_eq!(Allow::from_bits(bad), Err(Error::InvalidArgs), "{bad:#b}");
        }
    }

    #[test]
    fn protect_may_only_reduce() {
        use Allow::{Read, ReadExecute, ReadWrite};
        for new in [Read, ReadWrite, ReadExecute] {
            for old in [Read, ReadWrite, ReadExecute] {
                let within = new == Read || new == old;
                assert_eq!(new.within(old), within, "{new:?} of {old:?}");
            }
        }
    }

    #[test]
    fn a_valid_request_names_its_pages_and_its_place() {
        assert_eq!(
            check(
                Kind::Frames,
                &request(RW, 0, PAGE, 2 * PAGE, 0),
                4,
                ALL_RIGHTS
            ),
            Ok(Asked {
                allow: Allow::ReadWrite,
                first: 1,
                pages: 2,
                place: Place::Anywhere,
            })
        );
        let at = 0x0000_3000_0000_0000;
        assert_eq!(
            check(
                Kind::Frames,
                &request(map_access::READ, map_flags::FIXED, 0, 4 * PAGE, at),
                4,
                ALL_RIGHTS
            ),
            Ok(Asked {
                allow: Allow::Read,
                first: 0,
                pages: 4,
                place: Place::At(at),
            })
        );
    }

    #[test]
    fn each_malformed_request_is_refused_for_its_own_reason() {
        let at = 0x0000_3000_0000_0000;
        let cases = [
            // What it allows.
            (request(0, 0, 0, PAGE, 0), Error::InvalidArgs),
            (request(map_access::ALL, 0, 0, PAGE, 0), Error::InvalidArgs),
            (
                request(map_access::READ | map_access::EXECUTE, 0, 0, PAGE, 0),
                Error::AccessDenied,
            ),
            // The range in the object.
            (request(RW, 0, 0, 0, 0), Error::InvalidArgs),
            (request(RW, 0, 1, PAGE, 0), Error::InvalidArgs),
            (request(RW, 0, 0, PAGE + 1, 0), Error::InvalidArgs),
            (request(RW, 0, 0, 5 * PAGE, 0), Error::InvalidArgs),
            (request(RW, 0, 4 * PAGE, PAGE, 0), Error::InvalidArgs),
            (request(RW, 0, !(PAGE - 1), PAGE, 0), Error::InvalidArgs),
            (request(RW, 0, PAGE, !(PAGE - 1), 0), Error::InvalidArgs),
            // The placement.
            (request(RW, 0, 0, PAGE, at), Error::InvalidArgs),
            (
                request(RW, map_flags::FIXED, 0, PAGE, 0),
                Error::InvalidArgs,
            ),
            (
                request(RW, map_flags::FIXED, 0, PAGE, at + 1),
                Error::InvalidArgs,
            ),
            (
                request(RW, map_flags::FIXED, 0, PAGE, USER_END),
                Error::InvalidArgs,
            ),
            (
                request(RW, map_flags::FIXED, 0, 2 * PAGE, USER_END - PAGE),
                Error::InvalidArgs,
            ),
            (
                request(RW, map_flags::FIXED, 0, PAGE, 0xFFFF_8000_0000_0000),
                Error::InvalidArgs,
            ),
            (request(RW, 1 << 1, 0, PAGE, 0), Error::InvalidArgs),
        ];
        for (asked, why) in cases {
            assert_eq!(
                check(Kind::Frames, &asked, 4, ALL_RIGHTS),
                Err(why),
                "{asked:?}"
            );
        }
    }

    #[test]
    fn a_mapping_needs_the_rights_it_gives() {
        let read = request(map_access::READ, 0, 0, PAGE, 0);
        let write = request(RW, 0, 0, PAGE, 0);
        assert!(check(Kind::Frames, &read, 1, rights::READ | rights::MAP).is_ok());
        assert_eq!(
            check(Kind::Frames, &read, 1, rights::MAP),
            Err(Error::AccessDenied)
        );
        assert_eq!(
            check(Kind::Frames, &write, 1, rights::READ | rights::MAP),
            Err(Error::AccessDenied)
        );
        assert!(
            check(
                Kind::Frames,
                &write,
                1,
                rights::READ | rights::WRITE | rights::MAP
            )
            .is_ok()
        );
    }

    #[test]
    fn a_count_within_its_bound_comes_back_unchanged_and_one_past_it_does_not() {
        assert_eq!(at_most(0, 0), Some(0));
        assert_eq!(at_most(3, 3), Some(3));
        assert_eq!(at_most(4, 3), None);
        assert_eq!(at_most(1, 0), None);
        assert_eq!(at_most(u64::MAX, u64::MAX), Some(u64::MAX));
        assert_eq!(at_most(u64::MAX, u64::MAX - 1), None);
    }

    #[test]
    fn a_run_for_an_address_space_is_whole_pages_of_the_user_half_and_comes_back_as_given() {
        let at = 0x0000_3000_0000_0000;
        assert_eq!(user_run(at, 4), Some((at, 4)));
        assert_eq!(user_run(USER_START, 1), Some((USER_START, 1)));
        // The last page of the user half, and the whole of it.
        assert_eq!(user_run(USER_END - PAGE, 1), Some((USER_END - PAGE, 1)));
        let all = (USER_END - USER_START) / PAGE;
        assert_eq!(user_run(USER_START, all), Some((USER_START, all)));
        for (base, pages) in [
            (USER_END - PAGE, 2),
            (USER_START, all + 1),
            (USER_END, 1),
            (at + 1, 1),
            (0, 1),
            (0xFFFF_8000_0000_0000, 1),
            (PAGE, u64::MAX),
            // No pages is no run, wherever it is: `USER_END` itself is no address to walk from.
            (at, 0),
            (USER_END, 0),
        ] {
            assert_eq!(user_run(base, pages), None, "{base:#x} + {pages} pages");
        }
    }

    #[test]
    fn a_request_keeps_its_pages_and_its_fixed_address_through_the_clamps() {
        // Every page of the object, its last page alone, and its last page at the last page of
        // the user half: the largest values each clamp lets through.
        let whole = check(Kind::Frames, &request(RW, 0, 0, 8 * PAGE, 0), 8, ALL_RIGHTS).unwrap();
        assert_eq!(
            (whole.first, whole.pages, whole.place),
            (0, 8, Place::Anywhere)
        );
        let last = USER_END - PAGE;
        let fixed = check(
            Kind::Frames,
            &request(RW, map_flags::FIXED, 7 * PAGE, PAGE, last),
            8,
            ALL_RIGHTS,
        )
        .unwrap();
        assert_eq!(
            (fixed.first, fixed.pages, fixed.place),
            (7, 1, Place::At(last))
        );
        assert_eq!(frames(&fixed), Some(7..8));
        // One page more than the user half has above the address is refused, as before.
        assert_eq!(
            check(
                Kind::Frames,
                &request(RW, map_flags::FIXED, 6 * PAGE, 2 * PAGE, last),
                8,
                ALL_RIGHTS
            ),
            Err(Error::InvalidArgs)
        );
    }

    #[test]
    fn the_last_user_page_can_be_mapped_but_nothing_past_it() {
        assert_eq!(user_range_end(USER_END - PAGE, 1), Some(USER_END));
        assert_eq!(user_range_end(USER_END - PAGE, 2), None);
        assert_eq!(
            user_range_end(0, 1),
            None,
            "the null page is not user memory"
        );
        assert_eq!(user_range_end(USER_START, 1), Some(USER_START + PAGE));
        assert_eq!(user_range_end(PAGE, u64::MAX), None);
    }

    #[test]
    fn a_request_maps_its_own_pages_of_the_object() {
        let later = check(
            Kind::Frames,
            &request(RW, 0, 3 * PAGE, 2 * PAGE, 0),
            8,
            ALL_RIGHTS,
        )
        .expect("valid");
        assert_eq!(frames(&later), Some(3..5));
        let whole =
            check(Kind::Frames, &request(RW, 0, 0, 8 * PAGE, 0), 8, ALL_RIGHTS).expect("valid");
        assert_eq!(frames(&whole), Some(0..8));
        let last = check(
            Kind::Frames,
            &request(RW, 0, 7 * PAGE, PAGE, 0),
            8,
            ALL_RIGHTS,
        )
        .expect("valid");
        assert_eq!(frames(&last), Some(7..8));
        let uncountable = Asked {
            allow: Allow::Read,
            first: u64::MAX,
            pages: 2,
            place: Place::Anywhere,
        };
        assert_eq!(frames(&uncountable), None);
    }

    #[test]
    fn a_refused_run_has_the_status_of_what_refused_it() {
        assert_eq!(
            Refused::Tables.status(),
            Some(Error::Limit),
            "a bound of the space"
        );
        assert_eq!(
            Refused::Memory.status(),
            Some(Error::NoMemory),
            "a want of memory"
        );
        assert_eq!(Refused::Other.status(), Some(Error::InvalidArgs));
        assert_eq!(
            Refused::Withheld.status(),
            Some(Error::AccessDenied),
            "the display was taken back: no other place would do"
        );
        assert_eq!(
            Refused::Mapped.status(),
            None,
            "the place is taken: its map says what that means"
        );
    }

    #[test]
    fn a_random_place_fits_in_the_region() {
        for random in [0, 1, u64::MAX, 0x1234_5678_9ABC_DEF0] {
            for pages in [1, 2, 512] {
                let at = place(random, pages).expect("fits");
                assert!(at >= PLACE_LOW && at.is_multiple_of(PAGE));
                assert!(at + pages * PAGE <= PLACE_HIGH);
            }
        }
        let all = (PLACE_HIGH - PLACE_LOW) / PAGE;
        assert_eq!(place(u64::MAX, all), Some(PLACE_LOW));
        assert_eq!(place(0, all + 1), None);
    }

    #[test]
    fn eight_taken_places_in_a_row_are_limit() {
        // The owner's item 156: a bound of the process's own address space, not a want of
        // memory, and not a ninth draw.
        assert_eq!(PLACEMENT_TRIES, 8);
        let (mut draws, mut takes) = (0u64, 0usize);
        let mut seen = [0u64; 8];
        let got = place_at_random(
            3,
            || {
                draws += 1;
                Some(draws)
            },
            |base| {
                seen[takes] = base;
                takes += 1;
                Ok(false)
            },
        );
        assert_eq!(got, Err(Error::Limit));
        assert_eq!(
            (draws, takes),
            (8, 8),
            "eight draws, each one tried, and no ninth"
        );
        // Each try was the place its own draw made.
        for (random, base) in (1u64..).zip(seen) {
            assert_eq!(Some(base), place(random, 3));
        }
    }

    #[test]
    fn a_random_place_is_drawn_until_one_is_free() {
        // Seven taken and the eighth free: the eighth draw's place.
        let (mut draws, mut takes) = (0u64, 0u32);
        let got = place_at_random(
            2,
            || {
                draws += 1;
                Some(draws * 1000)
            },
            |_| {
                takes += 1;
                Ok(takes == 8)
            },
        );
        assert_eq!(got, Ok(place(8000, 2).expect("fits")));
        assert_eq!((draws, takes), (8, 8));
        // A free place ends the search: nothing more is drawn.
        let mut draws = 0u32;
        let got = place_at_random(
            1,
            || {
                draws += 1;
                Some(5)
            },
            |_| Ok(true),
        );
        assert_eq!(got, Ok(place(5, 1).expect("fits")));
        assert_eq!(draws, 1);
        // No number: nothing is tried.
        let mut takes = 0u32;
        let got = place_at_random(
            1,
            || None,
            |_| {
                takes += 1;
                Ok(false)
            },
        );
        assert_eq!(got, Err(Error::NotSupported));
        assert_eq!(takes, 0);
        // A generator that refuses after three draws: not `limit`, which is for eight taken.
        let (mut draws, mut takes) = (0u64, 0u32);
        let got = place_at_random(
            1,
            || {
                draws += 1;
                (draws <= 3).then_some(draws)
            },
            |_| {
                takes += 1;
                Ok(false)
            },
        );
        assert_eq!(got, Err(Error::NotSupported));
        assert_eq!(takes, 3);
        // A try that fails ends the search with its own status, and nothing more is drawn.
        let mut draws = 0u32;
        let got = place_at_random(
            1,
            || {
                draws += 1;
                Some(9)
            },
            |_| Err(Error::NoMemory),
        );
        assert_eq!(got, Err(Error::NoMemory));
        assert_eq!(draws, 1);
        // Pages that fit nowhere in the region: a bad argument, and nothing is tried.
        let all = (PLACE_HIGH - PLACE_LOW) / PAGE;
        let mut takes = 0u32;
        let got = place_at_random(
            all + 1,
            || Some(0),
            |_| {
                takes += 1;
                Ok(true)
            },
        );
        assert_eq!(got, Err(Error::InvalidArgs));
        assert_eq!(takes, 0);
    }

    #[test]
    fn a_change_is_priced_per_round_and_per_processor() {
        assert_eq!(price(1, 0, false), 1);
        assert_eq!(price(1, 1, false), 2);
        assert_eq!(price(128, 3, false), 4);
        assert_eq!(price(129, 3, false), 8);
        assert_eq!(price(1, 1, true), 4);
        assert_eq!(price(u64::MAX, u32::MAX, true), u64::MAX);
    }

    #[test]
    fn the_budget_spends_its_burst_then_waits_for_its_rate() {
        let second = 1_000_000_000;
        let mut budget = Budget::new(Rate {
            burst: 8,
            per_second: 8,
        });
        let now = 5 * second;
        for _ in 0..4 {
            assert!(budget.try_spend(now, 2));
        }
        // Refused, and nothing spent: still refused at once, allowed once a unit is earned.
        assert!(!budget.try_spend(now, 2));
        assert!(!budget.try_spend(now + second / 8, 2));
        assert!(budget.try_spend(now + second / 4, 2));
        // A price larger than the burst is never allowed.
        let mut fresh = Budget::new(Rate {
            burst: 8,
            per_second: 8,
        });
        assert!(!fresh.try_spend(now, 9));
        assert!(fresh.try_spend(now, 8));
    }

    #[test]
    fn a_charge_beyond_the_price_delays_the_next_spend() {
        let second = 1_000_000_000;
        let mut budget = Budget::new(Rate {
            burst: 4,
            per_second: 4,
        });
        assert!(budget.try_spend(second, 1));
        budget.charge(second, 3);
        assert!(!budget.try_spend(second, 1), "four units spent");
        assert!(budget.try_spend(second + second / 4, 1));
        // A huge charge saturates rather than wraps.
        budget.charge(second, u64::MAX);
        assert!(!budget.try_spend(u64::MAX - 1, 1));
    }

    #[test]
    fn no_rate_makes_a_unit_free() {
        // At and above a unit a nanosecond. Above it the interval would be 0 without the bound.
        for per_second in [1_000_000_000, 1_000_000_001, u32::MAX] {
            let mut budget = Budget::new(Rate {
                burst: 2,
                per_second,
            });
            assert!(!budget.try_spend(7, 3), "{per_second}: above the burst");
            assert!(budget.try_spend(7, 2), "{per_second}");
            assert!(!budget.try_spend(7, 1), "{per_second}: the burst is spent");
            // A nanosecond later one unit is earned back, not two.
            assert!(!budget.try_spend(8, 2), "{per_second}");
            assert!(budget.try_spend(8, 1), "{per_second}");
            // What a change cost beyond its price still delays the next one.
            budget.charge(8, 5);
            assert!(!budget.try_spend(13, 1), "{per_second}: the charge is owed");
            assert!(budget.try_spend(14, 1), "{per_second}");
            // No burst allows nothing, at any rate.
            let mut none = Budget::new(Rate {
                burst: 0,
                per_second,
            });
            assert!(!none.try_spend(7, 1), "{per_second}: no burst");
        }
    }

    #[test]
    fn mappings_are_whole_bounded_and_never_overlap() {
        let mut m: Mappings<u32> = Mappings::new(2);
        let a = 0x0000_2000_0000_0000;
        assert_eq!(m.reserve(a, 2, Allow::ReadWrite, 1), Ok(()));
        // Busy until made: nothing may change it.
        assert_eq!(m.begin(a, 2), Err(Error::ShouldWait));
        m.made(a);
        // Overlaps, at either end and inside.
        for (base, pages) in [(a, 1), (a + PAGE, 1), (a - PAGE, 2), (a - PAGE, 4)] {
            assert_eq!(
                m.reserve(base, pages, Allow::Read, 9),
                Err((Error::InvalidArgs, 9)),
                "{base:#x} {pages}"
            );
        }
        // Touching is not overlapping.
        assert_eq!(m.reserve(a + 2 * PAGE, 1, Allow::Read, 2), Ok(()));
        assert_eq!(
            m.reserve(a - 4 * PAGE, 1, Allow::Read, 3),
            Err((Error::Limit, 3))
        );
        // Only exactly a whole mapping can be changed.
        assert_eq!(m.begin(a, 1), Err(Error::InvalidArgs));
        assert_eq!(m.begin(a + PAGE, 1), Err(Error::InvalidArgs));
        assert_eq!(m.begin(a, 2), Ok(Allow::ReadWrite));
        assert_eq!(m.begin(a, 2), Err(Error::ShouldWait), "already changing");
        m.end(a, Allow::Read);
        assert_eq!(m.get(a), Some((2, Allow::Read, false)));
        assert_eq!(m.remove(a), Some(1));
        assert_eq!(m.remove(a), None);
        assert_eq!(m.len(), 1);
        // Once closed, everything comes back and nothing more is taken: the process has ended.
        assert_eq!(m.close(), [2]);
        assert!(m.is_empty());
        assert_eq!(
            m.reserve(a, 1, Allow::Read, 4),
            Err((Error::InvalidArgs, 4))
        );
    }

    /// Whoever takes an object away finds its mapping whatever state it is in, and is told whose the
    /// record is to remove.
    #[test]
    fn a_seized_mapping_is_the_taker_s_unless_another_call_has_it() {
        let mut m: Mappings<u32> = Mappings::new(3);
        let a = 0x0000_2000_0000_0000;
        let b = a + 16 * PAGE;
        assert_eq!(m.reserve(a, 2, Allow::ReadWrite, 1), Ok(()));
        m.made(a);
        assert_eq!(m.reserve(b, 3, Allow::ReadWrite, 2), Ok(()));
        assert!(m.any(|&o| o == 2) && !m.any(|&o| o == 9));
        assert_eq!((m.object(a), m.object(b)), (Some(&1), Some(&2)));
        assert_eq!(m.object(a + PAGE), None, "by its first address alone");

        // Being made, and then being changed: the record is the other call's.
        assert_eq!(m.seize(|&o| o == 2), Some((b, false)));
        assert_eq!(m.get(b), Some((3, Allow::ReadWrite, true)), "as it was");
        m.made(b);
        assert_eq!(m.begin(b, 3), Ok(Allow::ReadWrite));
        assert_eq!(m.seize(|&o| o == 2), Some((b, false)));
        m.end(b, Allow::ReadWrite);

        // Nobody's: the taker has it, and no other call can change it or take it too.
        assert_eq!(m.seize(|&o| o == 2), Some((b, true)));
        assert_eq!(m.begin(b, 3), Err(Error::ShouldWait));
        assert_eq!(m.seize(|&o| o == 2), Some((b, false)));
        assert_eq!(m.remove(b), Some(2));
        assert_eq!(m.seize(|&o| o == 2), None);
        assert_eq!(m.get(a), Some((2, Allow::ReadWrite, false)), "untouched");
    }

    #[test]
    fn a_mapping_another_call_is_changing_says_wait() {
        let mut m: Mappings<u32> = Mappings::new(2);
        let a = 0x0000_2000_0000_0000;
        // Being made: the call that maps it has not told its caller yet.
        assert_eq!(m.reserve(a, 2, Allow::ReadWrite, 1), Ok(()));
        assert_eq!(m.begin(a, 2), Err(Error::ShouldWait), "being made");
        assert_eq!(
            m.get(a),
            Some((2, Allow::ReadWrite, true)),
            "the refusal took nothing: it is still its maker's"
        );
        m.made(a);
        // Being changed.
        assert_eq!(m.begin(a, 2), Ok(Allow::ReadWrite));
        assert_eq!(m.begin(a, 2), Err(Error::ShouldWait), "being changed");
        assert_eq!(m.begin(a, 2), Err(Error::ShouldWait), "and again");
        assert_eq!(m.get(a), Some((2, Allow::ReadWrite, true)));
        // What is no one mapping is a bad argument, busy or not.
        assert_eq!(m.begin(a, 1), Err(Error::InvalidArgs));
        assert_eq!(m.begin(a + PAGE, 1), Err(Error::InvalidArgs));
        assert_eq!(m.begin(a + 2 * PAGE, 2), Err(Error::InvalidArgs));
        // A retry takes the mapping once the change is over, with what it now allows ...
        m.end(a, Allow::Read);
        assert_eq!(m.begin(a, 2), Ok(Allow::Read));
        // ... or finds it gone.
        assert_eq!(m.begin(a, 2), Err(Error::ShouldWait));
        assert_eq!(m.remove(a), Some(1));
        assert_eq!(m.begin(a, 2), Err(Error::InvalidArgs));
    }

    #[test]
    fn room_says_why_not_in_d5s_order() {
        let mut m: Mappings<u32> = Mappings::new(1);
        assert_eq!(m.room(), Ok(()));
        assert_eq!(m.reserve(0x0000_2000_0000_0000, 1, Allow::Read, 1), Ok(()));
        assert_eq!(m.room(), Err(Error::Limit));
        assert_eq!(
            m.reserve(0x0000_3000_0000_0000, 1, Allow::Read, 2),
            Err((Error::Limit, 2)),
            "the quota before the placement"
        );
        let _ = m.close();
        // Ended, with room again: what is asked comes before the quota.
        assert_eq!(m.room(), Err(Error::InvalidArgs));
        let mut none: Mappings<u32> = Mappings::new(0);
        assert_eq!(none.room(), Err(Error::Limit));
        let _ = none.close();
        assert_eq!(none.room(), Err(Error::InvalidArgs));
    }

    /// TASKS item 202: a run that is not at least one page, page-aligned, inside the user half
    /// is refused before the quota, with its object back and nothing changed.
    #[test]
    fn reserve_refuses_a_run_that_is_not_a_user_run() {
        let mut m: Mappings<u32> = Mappings::new(2);
        let a = 0x0000_2000_0000_0000;
        assert_eq!(m.reserve(a, 2, Allow::ReadWrite, 1), Ok(()));
        m.made(a);
        // Each run but the first lies clear of the mapping, so that `overlaps` would take it
        // (the review's R202-1).
        let b = a + 4 * PAGE;
        let past = (USER_END - b) / PAGE + 1;
        for (base, pages, why) in [
            (a, 0, "no pages at a mapping's base"),
            (b, 0, "no pages beside it"),
            (b + 8, 1, "a base that is no page's"),
            (0, 1, "below the user half"),
            (USER_END, 1, "at the user half's end"),
            (b, past, "past the user half"),
            (0u64.wrapping_sub(PAGE), 2, "past u64::MAX"),
            (b, u64::MAX, "more pages than can be counted"),
        ] {
            assert_eq!(
                m.reserve(base, pages, Allow::Read, 9),
                Err((Error::InvalidArgs, 9)),
                "{why}"
            );
        }
        assert_eq!(m.len(), 1, "nothing taken");
        assert_eq!(
            m.get(a),
            Some((2, Allow::ReadWrite, false)),
            "the mapping as it was"
        );
        assert_eq!(m.reserve(b, 1, Allow::Read, 2), Ok(()));
        // At the limit, each half of the refusal comes before the quota (R202-2).
        for (base, pages, why) in [
            (a + 8 * PAGE, 0, "no pages"),
            (a + 8 * PAGE + 8, 1, "a base that is no page's"),
            (0, 1, "below the user half"),
        ] {
            assert_eq!(
                m.reserve(base, pages, Allow::Read, 3),
                Err((Error::InvalidArgs, 3)),
                "what is asked, before the quota: {why}"
            );
        }
        assert_eq!(
            m.reserve(a + 8 * PAGE, 1, Allow::Read, 4),
            Err((Error::Limit, 4))
        );
    }

    /// TASKS item 202: no pages have no place, so a placement of none is refused.
    #[test]
    fn no_pages_have_no_place() {
        let slots = (PLACE_HIGH - PLACE_LOW) / PAGE;
        for random in [0, 1, slots - 1, slots, u64::MAX] {
            assert_eq!(place(random, 0), None, "{random:#x}");
        }
        assert_eq!(
            place_at_random(0, || Some(slots), |_| Ok(true)),
            Err(Error::InvalidArgs)
        );
    }

    /// The display's handle has `map` alone, and that gives its one mapping: all of it, read and
    /// write (ADR-0021 G1 (c); ADR-0005 Amendment 12). Nothing else of it is offered, whatever the
    /// handle had.
    #[test]
    fn the_display_is_mapped_whole_read_write_by_map_alone() {
        const PAGES: u64 = 1000;
        let whole = Request {
            access: map_access::READ | map_access::WRITE,
            flags: 0,
            offset: 0,
            length: PAGES * PAGE,
            address: 0,
        };
        let asked = check(Kind::Display, &whole, PAGES, rights::MAP).unwrap();
        assert_eq!(
            (asked.allow, asked.first, asked.pages),
            (Allow::ReadWrite, 0, PAGES)
        );
        // The same handle on ordinary memory maps nothing: the rule is the display's alone.
        assert_eq!(
            check(Kind::Frames, &whole, PAGES, rights::MAP),
            Err(Error::AccessDenied)
        );
        // Without `map` nothing, though every other right is there.
        assert_eq!(
            check(Kind::Display, &whole, PAGES, rights::ALL & !rights::MAP),
            Err(Error::AccessDenied)
        );
        let with = |change: &dyn Fn(&mut Request)| {
            let mut request = whole;
            change(&mut request);
            check(Kind::Display, &request, PAGES, rights::ALL)
        };
        // Read only, a part from the start, a part at the end, and one page more than there is.
        assert_eq!(
            with(&|r| r.access = map_access::READ),
            Err(Error::InvalidArgs)
        );
        assert_eq!(with(&|r| r.length -= PAGE), Err(Error::InvalidArgs));
        assert_eq!(
            with(&|r| {
                r.offset = PAGE;
                r.length -= PAGE;
            }),
            Err(Error::InvalidArgs)
        );
        assert_eq!(with(&|r| r.length += PAGE), Err(Error::InvalidArgs));
        // Never executable.
        assert_eq!(
            with(&|r| r.access = map_access::READ | map_access::EXECUTE),
            Err(Error::AccessDenied)
        );
        // At an address of its holder's choosing, as any mapping.
        assert!(
            with(&|r| {
                r.flags = map_flags::FIXED;
                r.address = 0x4000_0000;
            })
            .is_ok()
        );
    }

    /// The display alone is not mapped into another process, nor reduced afterwards.
    #[test]
    fn the_display_stays_in_its_holder_s_space_as_it_was_mapped() {
        for kind in [Kind::Frames, SEALED, UNLISTED] {
            assert!(kind.maps_into_others() && kind.can_protect(), "{kind:?}");
        }
        assert!(!Kind::Display.maps_into_others() && !Kind::Display.can_protect());
    }

    /// An image of ten pages, of which the table lists four from the fourth as executable.
    const SEALED: Kind = Kind::Sealed {
        executable: Some((3, 4)),
    };
    /// The same image with its root not in the table.
    const UNLISTED: Kind = Kind::Sealed { executable: None };
    const IMAGE_PAGES: u64 = 10;
    const IMAGE_RIGHTS: u32 = rights::READ | rights::MAP | rights::EXECUTE;
    const RX: u32 = map_access::READ | map_access::EXECUTE;

    /// Every run of a sealed object's pages, asked read-only and executable, against K6 written out
    /// page by page: each page inside the object, and for execute each page one the table lists.
    #[test]
    fn a_sealed_object_executes_only_its_listed_pages() {
        for first in 0..=IMAGE_PAGES + 1 {
            for pages in 1..=IMAGE_PAGES + 2 {
                let inside = first + pages <= IMAGE_PAGES;
                let listed = (first..first + pages).all(|page| (3..7).contains(&page));
                for (kind, access, right) in [
                    (SEALED, map_access::READ, true),
                    (SEALED, RX, listed),
                    (UNLISTED, map_access::READ, true),
                    (UNLISTED, RX, false),
                ] {
                    let asked = request(access, 0, first * PAGE, pages * PAGE, 0);
                    let got = check(kind, &asked, IMAGE_PAGES, IMAGE_RIGHTS);
                    let want = match (inside, right) {
                        (false, _) => Err(Error::InvalidArgs),
                        (true, false) => Err(Error::AccessDenied),
                        (true, true) => Ok((first, pages)),
                    };
                    let got = got.map(|a| (a.first, a.pages));
                    assert_eq!(got, want, "{kind:?} {access:#b} {first}+{pages}");
                }
            }
        }
    }

    /// What no handle and no table can give: write of a sealed object, execute of anything else,
    /// and the two together (K6, P7). Each with every right there is.
    #[test]
    fn no_right_makes_a_sealed_object_writable_or_another_executable() {
        let ask = |kind, access| {
            let asked = request(access, 0, 3 * PAGE, PAGE, 0);
            check(kind, &asked, IMAGE_PAGES, rights::ALL).map(|a| a.allow)
        };
        assert_eq!(ask(SEALED, RX), Ok(Allow::ReadExecute));
        assert_eq!(ask(SEALED, RW), Err(Error::AccessDenied));
        assert_eq!(ask(UNLISTED, RW), Err(Error::AccessDenied));
        assert_eq!(ask(Kind::Frames, RW), Ok(Allow::ReadWrite));
        assert_eq!(ask(Kind::Frames, RX), Err(Error::AccessDenied));
        assert_eq!(ask(Kind::Display, RX), Err(Error::AccessDenied));
        for kind in [SEALED, UNLISTED, Kind::Frames, Kind::Display] {
            assert_eq!(ask(kind, RW | map_access::EXECUTE), Err(Error::InvalidArgs));
        }
    }

    /// A sealed object's handle maps it read-only with `read`, and executable with `execute` too.
    #[test]
    fn a_sealed_object_needs_the_rights_its_mapping_gives() {
        let ask = |access, held| {
            check(
                SEALED,
                &request(access, 0, 3 * PAGE, PAGE, 0),
                IMAGE_PAGES,
                held,
            )
            .is_ok()
        };
        assert!(ask(map_access::READ, rights::READ));
        assert!(!ask(map_access::READ, rights::EXECUTE));
        assert!(ask(RX, rights::READ | rights::EXECUTE));
        assert!(!ask(RX, rights::READ));
        assert!(!ask(RX, rights::EXECUTE));
    }

    /// A run the table should never list, at the numbers' end, lists nothing it does not hold.
    #[test]
    fn a_listed_run_past_what_can_be_counted_is_not_wrapped() {
        let lists = |executable, first, pages| {
            let kind = Kind::Sealed {
                executable: Some(executable),
            };
            kind.lists(Allow::ReadExecute, first, pages)
        };
        assert!(lists((u64::MAX - 1, 1), u64::MAX - 1, 1));
        assert!(!lists((u64::MAX - 1, 1), u64::MAX - 1, 2));
        assert!(!lists((u64::MAX, 3), 1, 1));
        assert!(!lists((2, u64::MAX), 3, u64::MAX));
        assert!(!lists((5, 0), 5, 1));
    }
}

/// Kani's proofs of this module's host-built logic (TASKS item 143, step 4, and item 168):
/// `cargo xtask kani`.
#[cfg(kani)]
mod proofs;
