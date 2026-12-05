//! Kani's proofs of `mapping.rs`'s host-built logic (ADR-0005 P7 as C6, C7 and C8 decide): a
//! map request's checks (TASKS item 143, step 4; row S73-07), and the pages, places, prices,
//! budget and records behind a mapping (TASKS item 168). Built only by `cargo kani`
//! (`cfg(kani)`), which no build of the kernel sets.
//!
//! # What is proved
//!
//! **A map request's checks** (item 143, step 4; M4 by item 239; M5 by item 244), for every request,
//! every object size and every set of rights the handle holds:
//! - **M1:** `Allow::from_bits` refuses a bit past the three defined, write with execute and
//!   no read as `invalid_args`, and otherwise gives `Read`, `ReadWrite` or `ReadExecute` as the
//!   bits say.
//! - **M2:** `check` is exactly [`expected_check`], written from C6 to C8, D2 and the module's
//!   stated order: what is allowed, then the handle's rights for it (read for any mapping, and
//!   write too for a writable one, as M3 pins `needs` to), then whole pages inside the object,
//!   then the placement (anywhere, or a fixed run of whole pages inside the user half). So it
//!   accepts every request those rules allow and refuses every other, with the error they give.
//!   Nothing of ordinary memory is executable, whatever the handle holds.
//! - **M4** (TASKS item 239; ADR-0005 Amendment 12): the same for the display's memory. `map` alone
//!   gives a mapping of the whole of it, read and write, and everything else has the error the rules
//!   give it: a part of it, or without write, is `invalid_args`.
//! - **M5** (TASKS item 244; ADR-0005 K6): the same for a sealed object, for every run the Code
//!   Integrity Table can give and for none. Nothing of it is writable, and a mapping is executable
//!   only if the table lists the image and every page of the mapping is in the listed run.
//! - **M3:** `within` is "allows nothing more", and `needs` is monotone in it, with `READ` for
//!   any mapping, `WRITE` exactly for a writable one and `EXECUTE` exactly for one that executes:
//!   the link between M2's rights and the ABI's. No two of the three allow both write and execute.
//!
//! **Pages, places and prices** (item 168), with no bound:
//! - **F1:** `frames` is `first..first + pages` when that can be counted in a `usize`, and
//!   `None` otherwise.
//! - **F2:** for every request `check` accepts, `frames` gives the object's pages that its
//!   offset and length name: at least one, all inside the object.
//! - **U1:** `user_run` is exactly a run of at least one page inside the user half
//!   ([`a_user_run`]), given back as it was asked, and `None` otherwise, for every base and
//!   count: what `check` passes for a fixed address, and what `unmap` and `protect` take their
//!   run by (`memory_object.rs`).
//! - **P1:** for one page or more that fit, `place` gives a page of `[PLACE_LOW, PLACE_HIGH)`
//!   with the whole run inside it ([`in_region`]), and so a run of the user half. No pages, and
//!   pages that do not fit, get none (TASKS item 202).
//! - **P2:** drawing a slot's number places the pages at that slot, so every place in the region
//!   can be drawn.
//! - **P3:** for every `place` with P1's property, `place_at_random` is its eight draws, each
//!   tried at its own draw's place. The harness replaces `place` with [`any_place`], which
//!   answers each call with any place that has P1's property, and records the call's arguments
//!   and its answer. `place_at_random` asks `place` once for each number drawn, with that number
//!   and the pages, and tries the pages exactly at that call's answer. It stops at the first
//!   missing number (`not_supported`), the first call that gives no place (`invalid_args`), a
//!   try's error, or a place that took them, and otherwise ends in `limit`. It draws, places and
//!   tries exactly as often as that says. The real `place` is one of the functions the stand-in
//!   answers for (P1), so P1 and P3 together prove `place_at_random` with it; P2 adds that every
//!   place in the region is one some draw reaches.
//! - **C1:** `price` is the shootdown rounds, plus one for an unconfirmed change, times one more
//!   than the processors it may interrupt (a unit for the round and one for each processor),
//!   saturated. A change of a page or more is never free.
//!
//! **The budget** (item 168; T15, T16 and D4's rate), with no bound:
//! - **B1:** `Budget::new` gives a full budget: nothing spent (`earned_at` 0), a unit costing
//!   1 ns to a second (B1a), a credit of exactly `burst × interval`, never saturated (B1b), and
//!   an interval of exactly the whole nanoseconds of a second over the rate, the rate clamped to
//!   1 to 10⁹ a second (B1c).
//! - **B2:** from any state at all, `try_spend` allows exactly what the cell rate allows, and
//!   spends exactly that or nothing: it allows when the cost and the spending's end can both be
//!   counted in a `u64`, and that end, from the later of `earned_at` and now, is at most `tau`
//!   past now. It changes nothing but `earned_at`.
//! - **B3:** from any state, `charge` spends the units, saturating, and changes nothing but
//!   `earned_at`.
//! - **B4:** in any window, the units allowed cost at most the window's length plus the burst's
//!   credit, over any number of calls. B4 is the induction step, from any state: with `credit`
//!   the window's start plus the cost of every unit allowed in it so far, at most the later of
//!   the window's start and `earned_at`, one more call of `try_spend` or `charge` keeps that
//!   bound and keeps the allowed cost within the window's length and the burst. The base case is
//!   the window's start, with nothing allowed yet.
//! - **B5, an argument and not a proof:** a price above the burst is never allowed, for every
//!   budget `new` makes and the calls after it. B2 says a call is allowed only when
//!   `max(earned_at, now) + units × interval − now ≤ tau`, with nothing overflowing. B1b says
//!   `tau` is exactly `burst × interval` for a new budget, and B1a that the interval is at least
//!   1 ns; B2 and B3 say no later call changes either. So `units ≥ burst + 1` costs at least
//!   `burst × interval + interval`, more than `tau`, and is refused. As one harness it ran past
//!   5 minutes with either of Kani's solvers: the solver must see that a product of two values
//!   it chooses grows with one of them.
//!
//! B4's "any number of calls" and B5's "the calls after it" rest on `Budget`'s fields being
//! private to `mapping.rs`, where only `new`, `try_spend` and `charge` touch them.
//!
//! **The records** (item 168; C7's whole mappings, D5's order and `should_wait`), up to three
//! records. Their invariant ([`whole`]): within the limit; none once closed; every record a run
//! of at least one page inside the user half; and no two sharing a page (in u128, exactly).
//! Each harness assumes it of the state before, asserts it of the state after, and covers its
//! interesting cases:
//! - **R0:** `new` makes mappings with no records, open, at the limit it is given, which keep
//!   the invariant, with room for a first record unless the limit is 0: the induction's base.
//! - **R1:** for every run, `reserve` refuses in D5's order: a run that is not a user run
//!   (`invalid_args`, TASKS item 202), an ended process (`invalid_args`), then the limit
//!   (`limit`), then a run over another mapping (`invalid_args`). A refusal changes nothing and
//!   gives the object back. A success adds exactly the new record, busy, after the others. One
//!   harness for each count of records before, 0 to 3. R1 asserts the invariant first, so that
//!   a control shows its assertion can fail.
//! - **R2:** `begin` takes only a whole mapping, exactly its base and pages, that no other call
//!   holds: busy, it gives `should_wait` and stays as it was; anything else is `invalid_args`.
//!   It changes nothing else.
//! - **R3:** `made`, `end` and `remove` act on the record at the base and on no other, and
//!   `remove` gives that record's object and keeps every other record.
//! - **R4:** `get`, `room`, `overlaps`, `len` and `is_empty` say what the records hold,
//!   including for a run whose end is past `u64::MAX`, which saturates. `overlaps` is proved for
//!   every count of pages: for none, it reports a base strictly inside a record, the formula
//!   R4 states, which is not "a page of the run" (`reserve` refuses such runs, TASKS item 202).
//! - **R5:** `close` gives back every record's object, in order, leaves none, and refuses any
//!   more.
//!
//! So by induction every state the operations reach from `new` keeps the invariant, and each
//! operation does what R1 to R5 say, while there are at most three records. The harnesses' states
//! differ from those `new` reaches in two ways the proofs rest on, by reading the code: the
//! records already have room for one more, so `reserve`'s `try_reserve` never allocates and the
//! `Vec`'s growth is never run (the proofs take a `Vec` to behave the same at any capacity); and
//! the objects are `u8` labels, 0 to the count less one, as `Mappings` never reads an object,
//! only moves it.
//!
//! **That three records are enough is an argument, not a proof.** Its premise: the operations
//! treat every record alike, with no branch on a record's position or on the count but
//! `len() >= limit`. Each finds one record by its base (and pages), or compares one run with
//! each record in turn. With three, the record found can have one before it and one after it,
//! so a search that stops at the wrong record, and `swap_remove` moving the last record into the
//! gap, are both seen. A fourth record adds no case of its own to these. The four records
//! `reserve_beside_three` leaves are shown whole, but no operation is proved on them.
//!
//! **Not proved here:**
//! - `Refused::status`, a four-arm `const` match its host tests pin.
//! - `reserve`'s `NoMemory`: Kani's allocator never fails, and the harnesses' records have room
//!   for one more, so that path is never taken. The host tests cannot reach it either.
//! - More than three records (the argument above).
//! - `memory_object.rs`, which drives these functions: its `put`, `pay`, `unmap` and `protect`.
//!   They build only for the kernel's target, so Kani cannot compile them on the host; the boot
//!   proofs show them. Their calls here are read, not proved: `put` gives `reserve` a run of
//!   `check`'s, fixed (`user_run`) or placed (`place_at_random`), and reads its `invalid_args`
//!   as "over another mapping", which is right only for such runs (TASKS item 202).
//! - Concurrency: the records and the budget sit behind the process's locks, and every proof
//!   here is sequential.
//! - `nospec`'s Mask form and the kernel's assembly for it: every lookup here takes the Fence
//!   form, whose host stand-in is the identity. The kept path's result is the same.
#![forbid(unsafe_code)]

use super::{
    Allow, Asked, Budget, Kind, Mappings, PAGE, PLACE_HIGH, PLACE_LOW, PLACEMENT_TRIES, Place,
    Rate, Record, Request, check, frames, place, place_at_random, price, user_run,
};
use alloc::vec::Vec;
use core::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use origin_abi::rights::{EXECUTE, MAP, READ, WRITE};
use origin_abi::{Error, map_access, map_flags};
use origin_frame::usercopy::{USER_END, USER_START};

/// `from_bits` for every value: M1, from the definition's `map_access` bits.
#[kani::proof]
fn allow_from_every_bits() {
    let bits: u32 = kani::any();
    let read = bits & map_access::READ != 0;
    let write = bits & map_access::WRITE != 0;
    let execute = bits & map_access::EXECUTE != 0;
    let unknown = bits & !map_access::ALL != 0;
    match Allow::from_bits(bits) {
        Ok(allow) => {
            kani::assert(
                !unknown && read && !(write && execute),
                "only defined bits, with read, never write with execute",
            );
            kani::assert(
                allow
                    == if write {
                        Allow::ReadWrite
                    } else if execute {
                        Allow::ReadExecute
                    } else {
                        Allow::Read
                    },
                "what the bits say",
            );
            kani::cover(allow == Allow::ReadWrite, "read and write allowed");
            kani::cover(allow == Allow::ReadExecute, "read and execute allowed");
        }
        Err(Error::InvalidArgs) => kani::assert(
            unknown || !read || (write && execute),
            "invalid_args only for an unknown bit, no read, or write with execute",
        ),
        Err(_) => kani::assert(false, "no other error"),
    }
}

/// `within` and `needs`: M3.
#[kani::proof]
fn within_is_allows_nothing_more() {
    let (a, b) = (any_allow(), any_allow());
    let writes = |x: Allow| x == Allow::ReadWrite;
    let executes = |x: Allow| x == Allow::ReadExecute;
    kani::assert(
        a.within(b) == ((!writes(a) || writes(b)) && (!executes(a) || executes(b))),
        "within: allows nothing more",
    );
    if a.within(b) {
        kani::assert(a.needs() & !b.needs() == 0, "needs is monotone in within");
    }
    kani::assert(a.needs() & READ != 0, "every mapping needs read");
    kani::assert((a.needs() & WRITE != 0) == writes(a), "write needs write");
    kani::assert(
        (a.needs() & EXECUTE != 0) == executes(a),
        "execute needs execute",
    );
    kani::cover(
        a.within(b) && writes(b) && a != b,
        "read within read and write",
    );
    kani::cover(
        a.within(b) && executes(b) && a != b,
        "read within read and execute",
    );
}

/// What `check` must return, written from C6 to C8, D2, Amendment 12, K6 and the module's order, not
/// through `check`'s helpers: what is allowed (M1 proves `from_bits` against the bits), the rights
/// for it, the pages, what the kind has, the placement.
fn expected_check(
    kind: Kind,
    request: &Request,
    object_pages: u64,
    held: u32,
) -> Result<Asked, Error> {
    let allow = Allow::from_bits(request.access)?;
    let needs = match (kind, allow) {
        (Kind::Frames | Kind::Display, Allow::ReadExecute)
        | (Kind::Sealed { .. }, Allow::ReadWrite) => return Err(Error::AccessDenied),
        (Kind::Frames | Kind::Sealed { .. }, Allow::Read) => READ,
        (Kind::Frames, Allow::ReadWrite) => READ | WRITE,
        (Kind::Sealed { .. }, Allow::ReadExecute) => READ | EXECUTE,
        (Kind::Display, _) => MAP,
    };
    if held & needs != needs {
        return Err(Error::AccessDenied);
    }
    if request.offset % PAGE != 0 || request.length % PAGE != 0 {
        return Err(Error::InvalidArgs);
    }
    let (first, pages) = (request.offset / PAGE, request.length / PAGE);
    if pages == 0
        || first
            .checked_add(pages)
            .is_none_or(|end| end > object_pages)
    {
        return Err(Error::InvalidArgs);
    }
    if kind == Kind::Display && (allow == Allow::Read || pages != object_pages) {
        return Err(Error::InvalidArgs);
    }
    if let Kind::Sealed { executable } = kind
        && allow == Allow::ReadExecute
    {
        // In u128, exactly: the run the table lists may be any two numbers.
        let Some((from, count)) = executable else {
            return Err(Error::AccessDenied);
        };
        let listed = u128::from(from)..u128::from(from) + u128::from(count);
        let last = u128::from(first) + u128::from(pages) - 1;
        if !listed.contains(&u128::from(first)) || !listed.contains(&last) {
            return Err(Error::AccessDenied);
        }
    }
    let place = match request.flags {
        0 if request.address == 0 => Place::Anywhere,
        flags if flags == map_flags::FIXED => {
            let base = request.address;
            let inside = base % PAGE == 0
                && base >= USER_START
                && pages
                    .checked_mul(PAGE)
                    .and_then(|bytes| base.checked_add(bytes))
                    .is_some_and(|end| end <= USER_END);
            if !inside {
                return Err(Error::InvalidArgs);
            }
            Place::At(base)
        }
        _ => return Err(Error::InvalidArgs),
    };
    Ok(Asked {
        allow,
        first,
        pages,
        place,
    })
}

/// `check` for every request, object size and rights: M2, exactly.
#[kani::proof]
fn check_every_request() {
    let request = Request {
        access: kani::any(),
        flags: kani::any(),
        offset: kani::any(),
        length: kani::any(),
        address: kani::any(),
    };
    let object_pages: u64 = kani::any();
    let held: u32 = kani::any();
    let got = check(Kind::Frames, &request, object_pages, held);
    kani::assert(
        got == expected_check(Kind::Frames, &request, object_pages, held),
        "check is exactly what C6 to C8 and D2 allow, in the module's order",
    );
    kani::cover(
        matches!(
            got,
            Ok(Asked {
                place: Place::At(_),
                ..
            })
        ),
        "a fixed mapping is accepted",
    );
    kani::cover(
        matches!(
            got,
            Ok(Asked {
                place: Place::Anywhere,
                ..
            })
        ),
        "a mapping placed anywhere is accepted",
    );
    kani::cover(
        got == Err(Error::AccessDenied),
        "a request past the rights is refused",
    );
}

/// `check` for every request on the display's memory, every size of it and every set of rights: M4,
/// exactly.
#[kani::proof]
fn check_every_request_on_the_display() {
    let request = Request {
        access: kani::any(),
        flags: kani::any(),
        offset: kani::any(),
        length: kani::any(),
        address: kani::any(),
    };
    let object_pages: u64 = kani::any();
    let held: u32 = kani::any();
    let got = check(Kind::Display, &request, object_pages, held);
    kani::assert(
        got == expected_check(Kind::Display, &request, object_pages, held),
        "check on the display is exactly what Amendment 12 allows, in the module's order",
    );
    kani::assert(
        got.is_err()
            || held & MAP != 0
                && got.is_ok_and(|asked| {
                    asked.allow == Allow::ReadWrite
                        && asked.first == 0
                        && asked.pages == object_pages
                }),
        "the display is mapped whole, read and write, through a handle with map, or not at all",
    );
    kani::cover(
        got.is_ok() && held == MAP,
        "map alone gives the display's mapping",
    );
    kani::cover(
        got == Err(Error::AccessDenied) && held & (READ | WRITE) == READ | WRITE,
        "read and write without map are refused",
    );
    kani::cover(
        got == Err(Error::InvalidArgs) && held == MAP && object_pages > 1,
        "a request for something else of the display is refused",
    );
}

/// `check` for every request on a sealed object, every size of it, every set of rights and every
/// answer of the Code Integrity Table: M5, exactly.
#[kani::proof]
fn check_every_request_on_a_sealed_object() {
    let request = Request {
        access: kani::any(),
        flags: kani::any(),
        offset: kani::any(),
        length: kani::any(),
        address: kani::any(),
    };
    let object_pages: u64 = kani::any();
    let held: u32 = kani::any();
    let executable: Option<(u64, u64)> = kani::any();
    let kind = Kind::Sealed { executable };
    let got = check(kind, &request, object_pages, held);
    kani::assert(
        got == expected_check(kind, &request, object_pages, held),
        "check on a sealed object is exactly what K6 allows, in the module's order",
    );
    if let Ok(asked) = got {
        kani::assert(
            asked.allow != Allow::ReadWrite,
            "nothing of a sealed object is writable",
        );
        kani::assert(
            asked.allow != Allow::ReadExecute || held & EXECUTE != 0 && executable.is_some(),
            "execute needs the right and a listed image",
        );
        kani::cover(
            asked.allow == Allow::ReadExecute && asked.pages > 1 && asked.pages < object_pages,
            "some pages of a listed image are executable",
        );
        kani::cover(
            executable.is_none() && asked.allow == Allow::Read,
            "an image the table does not list is read",
        );
    }
    kani::cover(
        got == Err(Error::AccessDenied) && held & (READ | EXECUTE) == READ | EXECUTE,
        "every right does not make every page executable",
    );
}

// ---- TASKS item 168: pages, places and prices ----

fn any_allow() -> Allow {
    match kani::any::<u8>() {
        0 => Allow::ReadWrite,
        1 => Allow::ReadExecute,
        _ => Allow::Read,
    }
}

fn any_error() -> Error {
    Error::ALL[kani::any_where(|&i: &usize| i < Error::ALL.len())]
}

/// F1: `frames` names exactly the asked pages, for any `Asked`.
#[kani::proof]
fn frames_names_the_pages_asked() {
    let asked = Asked {
        allow: any_allow(),
        first: kani::any(),
        pages: kani::any(),
        place: if kani::any() {
            Place::Anywhere
        } else {
            Place::At(kani::any())
        },
    };
    let end = asked.first as u128 + asked.pages as u128;
    let want = if end <= usize::MAX as u128 {
        Some(asked.first as usize..end as usize)
    } else {
        None
    };
    kani::assert(
        frames(&asked) == want,
        "frames names exactly the pages asked",
    );
    kani::cover(want.is_none(), "pages that cannot be counted");
    kani::cover(want.is_some(), "pages that can");
}

/// F2: for every request `check` accepts, `frames` is the object's pages it names.
#[kani::proof]
fn a_checked_request_maps_its_own_pages() {
    let request = Request {
        access: kani::any(),
        flags: kani::any(),
        offset: kani::any(),
        length: kani::any(),
        address: kani::any(),
    };
    let object_pages: u64 = kani::any();
    let held: u32 = kani::any();
    if let Ok(asked) = check(Kind::Frames, &request, object_pages, held) {
        let (first, pages) = (request.offset / PAGE, request.length / PAGE);
        let got = frames(&asked);
        kani::assert(
            got == Some(first as usize..(first + pages) as usize),
            "a request maps the object's pages its offset and length name",
        );
        kani::assert(
            got.is_some_and(|r| r.start < r.end && (r.end as u64) <= object_pages),
            "at least one page, all inside the object",
        );
        kani::cover(
            first + pages == object_pages,
            "up to the object's last page",
        );
    }
}

/// The pages of the placement region.
const SLOTS: u64 = (PLACE_HIGH - PLACE_LOW) / PAGE;

/// P1's property of a place of `pages` pages that fit (`1 <= pages <= SLOTS`): a page of the
/// region, with the whole run inside it.
fn in_region(base: u64, pages: u64) -> bool {
    base.is_multiple_of(PAGE) && base >= PLACE_LOW && base <= PLACE_HIGH - pages * PAGE
}

/// A run of at least one page inside the user half: what `check` (through `user_run`) and
/// `place` give `Mappings::reserve`, and all it takes (TASKS item 202).
fn a_user_run(base: u64, pages: u64) -> bool {
    pages >= 1
        && base.is_multiple_of(PAGE)
        && base >= USER_START
        && (base as u128 + pages as u128 * PAGE as u128) <= USER_END as u128
}

/// U1: `user_run` is exactly a user run, given back as asked, for every base and count.
#[kani::proof]
fn user_run_is_exactly_a_user_run() {
    let (base, pages): (u64, u64) = (kani::any(), kani::any());
    let got = user_run(base, pages);
    kani::assert(
        got == a_user_run(base, pages).then_some((base, pages)),
        "user_run: exactly a user run, as given",
    );
    kani::cover(got.is_some(), "a user run");
    kani::cover(
        pages == 0 && base.is_multiple_of(PAGE) && base >= USER_START && base < USER_END,
        "no pages at a user address",
    );
}

/// P1: a place is a whole run of the region, for one page or more that fit; none for no pages
/// or pages that do not fit (TASKS item 202).
#[kani::proof]
fn a_place_is_a_run_inside_the_region() {
    let random: u64 = kani::any();
    let pages: u64 = kani::any();
    let got = place(random, pages);
    if pages == 0 || pages > SLOTS {
        kani::assert(
            got.is_none(),
            "no pages, and pages that fit nowhere, have no place",
        );
        kani::cover(pages == 0, "no pages");
    } else {
        kani::assert(got.is_some(), "pages that fit have a place");
        let base = got.unwrap_or(0);
        kani::assert(
            in_region(base, pages),
            "the place is a page, and the run lies in the region",
        );
        kani::assert(a_user_run(base, pages), "a place is a run of the user half");
        kani::cover(pages == SLOTS, "the whole region");
        kani::cover(base + pages * PAGE == PLACE_HIGH, "up to the region's end");
    }
}

/// P2: every place of the region is some draw's.
#[kani::proof]
fn every_place_can_be_drawn() {
    let pages: u64 = kani::any_where(|&p: &u64| (1..=SLOTS).contains(&p));
    let slot: u64 = kani::any_where(|&s: &u64| s <= SLOTS - pages);
    kani::assert(
        place(slot, pages) == Some(PLACE_LOW + slot * PAGE),
        "the draw of a slot's number places the pages at that slot",
    );
    kani::cover(slot == SLOTS - pages, "the last place pages fit");
}

/// How many times [`any_place`] was called.
static PLACE_CALLS: AtomicUsize = AtomicUsize::new(0);
/// The number and the pages each call of [`any_place`] was given, in order.
static PLACE_RANDOM: [AtomicU64; 8] = [const { AtomicU64::new(0) }; 8];
static PLACE_PAGES: [AtomicU64; 8] = [const { AtomicU64::new(0) }; 8];
/// What each call answered: a place, or [`NO_PLACE`].
static PLACE_ANSWER: [AtomicU64; 8] = [const { AtomicU64::new(0) }; 8];
/// An answer of `None`. No place is `u64::MAX`, which is not a page's address.
const NO_PLACE: u64 = u64::MAX;

/// A stand-in for `place` in P3: at each call, any answer with P1's property, chosen by Kani: a
/// place in the region ([`in_region`]) exactly for one page or more that fit, and `None` for no
/// pages or pages that do not fit. It records its arguments and its answer. `place` is one of
/// the functions it answers for (P1), and so is every other function with P1's property. Used
/// only through `#[kani::stub]`.
#[allow(dead_code)]
fn any_place(random: u64, pages: u64) -> Option<u64> {
    let answer = if pages == 0 || pages > SLOTS {
        None
    } else {
        let base: u64 = kani::any();
        kani::assume(in_region(base, pages));
        Some(base)
    };
    let call = PLACE_CALLS.fetch_add(1, Relaxed);
    PLACE_RANDOM[call].store(random, Relaxed);
    PLACE_PAGES[call].store(pages, Relaxed);
    PLACE_ANSWER[call].store(answer.unwrap_or(NO_PLACE), Relaxed);
    answer
}

fn any_draw() -> Option<u64> {
    if kani::any() { Some(kani::any()) } else { None }
}

fn any_take() -> Result<bool, Error> {
    if kani::any() {
        Ok(kani::any())
    } else {
        Err(any_error())
    }
}

/// P3: `place_at_random` is its eight draws, each tried at its own draw's place, for every
/// `place` with P1's property.
#[kani::proof]
#[kani::unwind(10)]
#[kani::stub(crate::mapping::place, any_place)]
fn place_at_random_takes_the_first_free_of_eight() {
    let pages: u64 = kani::any();
    let draws = [
        any_draw(),
        any_draw(),
        any_draw(),
        any_draw(),
        any_draw(),
        any_draw(),
        any_draw(),
        any_draw(),
    ];
    let takes = [
        any_take(),
        any_take(),
        any_take(),
        any_take(),
        any_take(),
        any_take(),
        any_take(),
        any_take(),
    ];
    let (mut drawn, mut tried) = (0usize, 0usize);
    let mut bases = [0u64; 8];
    let got = place_at_random(
        pages,
        || {
            let d = draws[drawn];
            drawn += 1;
            d
        },
        |base| {
            bases[tried] = base;
            let t = takes[tried];
            tried += 1;
            t
        },
    );
    // What the loop must do, from the draws, the takes and what `place` answered for each.
    let (mut want, mut want_drawn, mut want_placed, mut want_tried) = (Err(Error::Limit), 8, 8, 8);
    let mut i = 0;
    while i < 8 {
        let answer = PLACE_ANSWER[i].load(Relaxed);
        let stop = match draws[i] {
            None => Some((Err(Error::NotSupported), i, i)),
            Some(_) if answer == NO_PLACE => Some((Err(Error::InvalidArgs), i + 1, i)),
            Some(_) => match takes[i] {
                Ok(true) => Some((Ok(answer), i + 1, i + 1)),
                Ok(false) => None,
                Err(e) => Some((Err(e), i + 1, i + 1)),
            },
        };
        if let Some((w, placed, t)) = stop {
            (want, want_drawn, want_placed, want_tried) = (w, i + 1, placed, t);
            break;
        }
        i += 1;
    }
    let placed = PLACE_CALLS.load(Relaxed);
    kani::assert(PLACEMENT_TRIES == 8, "eight draws");
    kani::assert(
        got == want,
        "the first place that took the pages, or why there is none",
    );
    kani::assert(
        drawn == want_drawn && placed == want_placed && tried == want_tried,
        "it draws, places and tries exactly as often as that",
    );
    let mut j = 0;
    while j < 8 {
        if j < placed {
            kani::assert(
                draws[j] == Some(PLACE_RANDOM[j].load(Relaxed))
                    && PLACE_PAGES[j].load(Relaxed) == pages,
                "each place is asked with its own draw's number and the pages",
            );
        }
        if j < tried {
            kani::assert(
                bases[j] == PLACE_ANSWER[j].load(Relaxed),
                "each try is at its own draw's place",
            );
        }
        j += 1;
    }
    kani::cover(
        got == Err(Error::Limit) && tried == 8 && takes[7] == Ok(false),
        "eight places taken",
    );
    kani::cover(matches!(got, Ok(_)) && tried == 8, "the eighth place free");
    kani::cover(
        got == Err(Error::NotSupported) && drawn > 1 && tried < drawn,
        "no number after a taken place",
    );
    kani::cover(
        got == Err(Error::InvalidArgs) && pages > SLOTS,
        "pages that fit nowhere",
    );
}

/// C1: the price of a change.
#[kani::proof]
fn price_is_its_rounds_times_its_processors() {
    let pages: u64 = kani::any();
    let loaded: u32 = kani::any();
    let unconfirmed: bool = kani::any();
    let got = price(pages, loaded, unconfirmed);
    let rounds = (pages as u128).div_ceil(128) + unconfirmed as u128;
    let want = (rounds * (1 + loaded as u128)).min(u64::MAX as u128) as u64;
    kani::assert(
        got == want,
        "a unit per round and per processor it may interrupt, saturated",
    );
    kani::assert(
        pages == 0 || got > loaded as u64,
        "a change of a page or more is never free",
    );
    kani::cover(got == u64::MAX, "saturated");
}

// ---- TASKS item 168: the budget ----

const SECOND: u64 = 1_000_000_000;

fn any_rate() -> Rate {
    Rate {
        burst: kani::any(),
        per_second: kani::any(),
    }
}

/// B1a: a new budget has spent nothing, and a unit costs from a nanosecond to a second.
#[kani::proof]
fn a_new_budget_is_full_and_costs_a_nanosecond_to_a_second() {
    let b = Budget::new(any_rate());
    kani::assert(b.earned_at == 0, "a new budget has spent nothing");
    kani::assert(
        b.interval >= 1 && b.interval <= SECOND,
        "a nanosecond to a second a unit",
    );
    kani::cover(b.interval == 1, "a unit a nanosecond");
    kani::cover(b.interval == SECOND, "a unit a second");
}

/// B1b: a new budget's credit is its burst's, exactly.
#[kani::proof]
fn a_new_budgets_credit_is_its_burst_exactly() {
    let rate = any_rate();
    let b = Budget::new(rate);
    kani::assert(
        b.tau as u128 == rate.burst as u128 * b.interval as u128,
        "the burst's credit, never saturated",
    );
    kani::cover(rate.burst == u32::MAX, "the largest burst");
}

/// B1c: a new budget's interval is the whole nanoseconds of a second over its rate, the rate
/// clamped to 1 to 10⁹ a second. The quotient is stated by its definition, `interval × rate ≤
/// 10⁹ < (interval + 1) × rate`, so the solver has no second division to match with `new`'s.
#[kani::proof]
fn a_new_budgets_interval_is_its_rate() {
    let rate = any_rate();
    let b = Budget::new(rate);
    let per = (rate.per_second as u64).clamp(1, SECOND) as u128;
    let spent = b.interval as u128 * per;
    kani::assert(
        spent <= SECOND as u128 && SECOND as u128 - spent < per,
        "a unit costs the whole nanoseconds of a second over its rate",
    );
    kani::cover(rate.per_second == 0, "no rate");
}

/// Any state of a budget at all: every one `new` and the calls can make, and more.
fn any_state() -> Budget {
    Budget {
        interval: kani::any(),
        tau: kani::any(),
        earned_at: kani::any(),
    }
}

/// The cell rate: where the spending ends if `units` are allowed at `now`, or `None` if they
/// are not. They are allowed when the cost and the end can both be counted in a `u64`, and the
/// end is at most `tau` past now; a cost or an end past `u64::MAX` is refused.
fn spends(before: Budget, now: u64, units: u64) -> Option<u64> {
    let after = units
        .checked_mul(before.interval)
        .map(|cost| before.earned_at.max(now) as u128 + cost as u128)?;
    (after <= u64::MAX as u128 && after - (now as u128) <= before.tau as u128)
        .then_some(after as u64)
}

/// B2: `try_spend` is the cell rate, exactly, from any state. B5's argument rests on it (the
/// module's documentation).
#[kani::proof]
fn try_spend_is_the_cell_rate() {
    let mut b = any_state();
    let before = b;
    let (now, units): (u64, u64) = (kani::any(), kani::any());
    let ok = b.try_spend(now, units);
    let want = spends(before, now, units);
    kani::assert(
        ok == want.is_some(),
        "try_spend allows exactly what the cell rate allows",
    );
    kani::assert(
        b == match want {
            Some(e) => Budget {
                earned_at: e,
                ..before
            },
            None => before,
        },
        "it spends what it allows, and nothing otherwise",
    );
    kani::cover(ok && units > 0, "units allowed");
    kani::cover(
        !ok && units.checked_mul(before.interval).is_some(),
        "units refused",
    );
    kani::cover(
        units.checked_mul(before.interval).is_none(),
        "a cost past counting",
    );
}

/// B3: `charge` spends whatever it is told, saturating, from any state.
#[kani::proof]
fn charge_spends_whatever_it_is_told() {
    let mut b = any_state();
    let before = b;
    let (now, units): (u64, u64) = (kani::any(), kani::any());
    b.charge(now, units);
    let after = before.earned_at.max(now) as u128 + units as u128 * before.interval as u128;
    kani::assert(
        b == Budget {
            earned_at: after.min(u64::MAX as u128) as u64,
            ..before
        },
        "charge spends the units, saturating",
    );
    kani::cover(after > u64::MAX as u128, "saturated");
}

/// B4: in any window, a budget allows at most its burst and what its rate earns. The induction
/// step over the calls in the window, from any state: `credit` is the window's start plus the
/// cost of every unit allowed in it so far.
#[kani::proof]
fn a_window_allows_its_burst_and_its_rate() {
    let mut b = any_state();
    let before = b;
    let start: u64 = kani::any();
    let now: u64 = kani::any_where(|&n: &u64| n >= start);
    let credit: u128 = kani::any();
    let window = |e: u64| (e.max(start)) as u128;
    kani::assume(credit >= start as u128 && credit <= window(before.earned_at));
    let units: u64 = kani::any();
    let spend: bool = kani::any();
    let mut credit_after = credit;
    if spend {
        if b.try_spend(now, units) {
            credit_after = credit + units.checked_mul(before.interval).unwrap_or(0) as u128;
            kani::assert(
                credit_after <= now as u128 + b.tau as u128,
                "what the window allowed costs at most its length and the burst",
            );
            kani::cover(units > 0, "a spend in the window");
        }
    } else {
        b.charge(now, units);
    }
    kani::assert(
        credit_after <= window(b.earned_at),
        "the window's credit stays behind",
    );
}

// ---- TASKS item 168: the records ----

/// The bound on records before each operation (the module's documentation says why three).
const K: usize = 3;

/// Whether the `ap` pages from `a` and the `bp` pages from `b` share a page, exactly, for runs
/// of at least one page (R1 reads it only once the new run is a user run).
fn share(a: u64, ap: u64, b: u64, bp: u64) -> bool {
    (a as u128) < b as u128 + bp as u128 * PAGE as u128
        && (b as u128) < a as u128 + ap as u128 * PAGE as u128
}

/// One record, as plain values: base, pages, what it allows, busy, object.
type Shot = (u64, u64, Allow, bool, u8);

/// The mappings, as plain values: how many records, each record, closed, the limit.
type Shots = (usize, [Shot; K + 1], bool, usize);

/// The mappings as plain values, to compare before and after.
fn shot(m: &Mappings<u8>) -> Shots {
    let mut out = [(0, 0, Allow::Read, false, 0); K + 1];
    let mut i = 0;
    while i < K + 1 {
        if i < m.records.len() {
            let r = &m.records[i];
            out[i] = (r.base, r.pages, r.allow, r.busy, r.object);
        }
        i += 1;
    }
    (m.records.len(), out, m.closed, m.limit)
}

/// The invariant: within the limit, none once closed, and every record a user run that shares
/// no page with another.
fn whole(m: &Mappings<u8>) -> bool {
    let n = m.records.len();
    let mut ok = n <= m.limit && (!m.closed || n == 0);
    let mut i = 0;
    while i < K + 1 {
        if i < n {
            let a = &m.records[i];
            ok &= a_user_run(a.base, a.pages);
            let mut j = 0;
            while j < K + 1 {
                if j < n && j != i {
                    let b = &m.records[j];
                    ok &= !share(a.base, a.pages, b.base, b.pages);
                }
                j += 1;
            }
        }
        i += 1;
    }
    ok
}

/// Any whole mappings of at most `K` records, objects 0 to `K - 1`, in one allocation with room
/// for one more record (Kani's allocator never fails). The records are filled and then cut to
/// the count Kani chooses: one allocation of a fixed size, so every record has a known place.
fn any_mappings() -> Mappings<u8> {
    let limit: usize = kani::any();
    let n: usize = kani::any_where(|&n: &usize| n <= K && n <= limit);
    let mut records = Vec::with_capacity(K + 1);
    let mut i = 0;
    while i < K {
        let (base, pages): (u64, u64) = (kani::any(), kani::any());
        kani::assume(i >= n || a_user_run(base, pages));
        records.push(Record {
            base,
            pages,
            allow: any_allow(),
            busy: kani::any(),
            object: i as u8,
        });
        i += 1;
    }
    records.truncate(n);
    let m = Mappings {
        records,
        limit,
        closed: kani::any(),
    };
    kani::assume(whole(&m));
    m
}

/// Any whole mappings of exactly `n` records, objects 0 to `n - 1`, as [`any_mappings`]. `n` is
/// the harness's own, so `reserve`'s push writes at a known place and the records never grow:
/// with a count Kani chose, `reserve`'s harness took 17 to 20 GB.
fn any_mappings_of(n: usize) -> Mappings<u8> {
    let limit: usize = kani::any_where(|&l: &usize| l >= n);
    let mut records = Vec::with_capacity(K + 1);
    let mut i = 0;
    while i < n {
        let (base, pages): (u64, u64) = (kani::any(), kani::any());
        kani::assume(a_user_run(base, pages));
        records.push(Record {
            base,
            pages,
            allow: any_allow(),
            busy: kani::any(),
            object: i as u8,
        });
        i += 1;
    }
    let m = Mappings {
        records,
        limit,
        closed: kani::any(),
    };
    kani::assume(whole(&m));
    m
}

/// The first record at `base`, if any.
fn at(s: &Shots, base: u64) -> Option<usize> {
    let mut i = 0;
    let mut hit = None;
    while i < K + 1 {
        if i < s.0 && s.1[i].0 == base && hit.is_none() {
            hit = Some(i);
        }
        i += 1;
    }
    hit
}

/// R1 for `n` records before: `reserve`, in D5's order, keeps the mappings whole, for every run
/// (TASKS item 202). Returns, for the harness's covers, whether the run was over another record
/// with room for it, the process had ended, the records were at the limit, the run was taken,
/// and whether it was refused as no user run with no pages at a record's base, or with pages
/// past the user half.
fn reserve_beside(n: usize) -> (bool, bool, bool, bool, bool, bool) {
    let mut m = any_mappings_of(n);
    let before = shot(&m);
    let (base, pages): (u64, u64) = (kani::any(), kani::any());
    let user = a_user_run(base, pages);
    let allow = any_allow();
    let mut over = false;
    let mut i = 0;
    while i < n {
        let r = before.1[i];
        over |= share(r.0, r.1, base, pages);
        i += 1;
    }
    // A run that is not a user run, then an ended process: the same error, so one arm.
    let want = if !user || before.2 {
        Err(Error::InvalidArgs)
    } else if n >= before.3 {
        Err(Error::Limit)
    } else if over {
        Err(Error::InvalidArgs)
    } else {
        Ok(())
    };
    let got = m.reserve(base, pages, allow, 9);
    // First, so that a control shows this assertion can fail: every later one implies it.
    kani::assert(whole(&m), "the mappings stay whole");
    kani::assert(
        got.map_err(|(e, _)| e) == want,
        "reserve: no user run, an ended process, the limit, then another mapping",
    );
    let ok = got.is_ok();
    match got {
        Err((_, back)) => {
            kani::assert(back == 9, "the object comes back with the refusal");
            kani::assert(shot(&m) == before, "a refusal changes nothing");
        }
        Ok(()) => {
            let after = shot(&m);
            let mut same = after.0 == n + 1;
            let mut i = 0;
            while i < n {
                same &= after.1[i] == before.1[i];
                i += 1;
            }
            kani::assert(same, "the others are as they were");
            kani::assert(
                after.1[n] == (base, pages, allow, true, 9),
                "the new one is busy",
            );
        }
    }
    let past = pages >= 1
        && base.is_multiple_of(PAGE)
        && base >= USER_START
        && base as u128 + pages as u128 * PAGE as u128 > USER_END as u128;
    (
        user && over && !before.2 && n < before.3,
        user && before.2,
        user && !before.2 && n >= before.3,
        ok,
        pages == 0 && at(&before, base).is_some() && !ok,
        past && !ok,
    )
}

/// R0: `new` makes mappings with no records, open, at its limit, which keep the invariant: the
/// induction's base.
#[kani::proof]
#[kani::unwind(5)]
fn new_mappings_are_empty_open_and_whole() {
    let limit: usize = kani::any();
    let m: Mappings<u8> = Mappings::new(limit);
    kani::assert(
        m.records.is_empty() && !m.closed && m.limit == limit,
        "new: no records, open, at its limit",
    );
    kani::assert(whole(&m), "new mappings are whole");
    kani::assert(
        m.room()
            == if limit == 0 {
                Err(Error::Limit)
            } else {
                Ok(())
            },
        "new: room for a first record unless the limit is 0",
    );
    kani::cover(limit > 0, "room for a first record");
}

/// R1 with no records before.
#[kani::proof]
#[kani::unwind(5)]
fn reserve_beside_none() {
    let (_, ended, full, ok, _, past) = reserve_beside(0);
    kani::cover(ended, "an ended process");
    kani::cover(full, "a limit of none");
    kani::cover(ok, "the first");
    kani::cover(past, "a run past the user half, refused");
}

/// R1 with one record before.
#[kani::proof]
#[kani::unwind(5)]
fn reserve_beside_one() {
    let (over, _, full, ok, empty, _) = reserve_beside(1);
    kani::cover(over, "over the other");
    kani::cover(full, "at the limit");
    kani::cover(ok, "a second beside one");
    kani::cover(empty, "no pages at the other's base, refused");
}

/// R1 with two records before.
#[kani::proof]
#[kani::unwind(5)]
fn reserve_beside_two() {
    let (over, _, full, ok, _, _) = reserve_beside(2);
    kani::cover(over, "over another");
    kani::cover(full, "at the limit");
    kani::cover(ok, "a third beside two");
}

/// R1 with three records before.
#[kani::proof]
#[kani::unwind(5)]
fn reserve_beside_three() {
    let (over, _, full, ok, _, _) = reserve_beside(3);
    kani::cover(over, "over another");
    kani::cover(full, "at the limit");
    kani::cover(ok, "a fourth beside three");
}

/// R2: `begin` takes exactly a whole mapping that no other call holds.
#[kani::proof]
#[kani::unwind(5)]
fn begin_takes_exactly_a_whole_idle_mapping() {
    let mut m = any_mappings();
    let before = shot(&m);
    let (base, pages): (u64, u64) = (kani::any(), kani::any());
    let hit = at(&before, base).filter(|&i| before.1[i].1 == pages);
    let got = m.begin(base, pages);
    let want = match hit {
        None => Err(Error::InvalidArgs),
        Some(i) if before.1[i].3 => Err(Error::ShouldWait),
        Some(i) => Ok(before.1[i].2),
    };
    kani::assert(
        got == want,
        "begin: exactly a whole mapping, and should_wait while another holds it",
    );
    let mut want_after = before;
    if let (Ok(_), Some(i)) = (got, hit) {
        want_after.1[i].3 = true;
    }
    kani::assert(
        shot(&m) == want_after,
        "it takes that one and changes nothing else",
    );
    kani::assert(whole(&m), "the mappings stay whole");
    kani::cover(matches!(got, Ok(_)), "taken");
    kani::cover(got == Err(Error::ShouldWait), "busy");
    kani::cover(
        got == Err(Error::InvalidArgs) && at(&before, base).is_some(),
        "part of a mapping",
    );
}

/// R3: `made`, `end` and `remove` act on the record at `base`, and on no other.
#[kani::proof]
#[kani::unwind(5)]
fn made_end_and_remove_act_on_their_own_record() {
    let mut m = any_mappings();
    let before = shot(&m);
    let base: u64 = kani::any();
    let hit = at(&before, base);
    let allow = any_allow();
    let mut want_after = before;
    match kani::any_where(|&op: &u8| op < 3) {
        0 => {
            m.made(base);
            if let Some(i) = hit {
                want_after.1[i].3 = false;
            }
            kani::assert(
                shot(&m) == want_after,
                "made: that record idle, nothing else",
            );
            kani::cover(
                hit.is_some_and(|i| before.1[i].3 && i > 0),
                "a busy record after another made",
            );
        }
        1 => {
            m.end(base, allow);
            if let Some(i) = hit {
                want_after.1[i].2 = allow;
                want_after.1[i].3 = false;
            }
            kani::assert(
                shot(&m) == want_after,
                "end: that record idle with what it now allows, nothing else",
            );
            kani::cover(
                hit.is_some_and(|i| before.1[i].3 && i > 0),
                "a busy record's change after another ended",
            );
        }
        _ => {
            let got = m.remove(base);
            kani::assert(
                got == hit.map(|i| before.1[i].4),
                "remove: that record's object",
            );
            let after = shot(&m);
            let mut kept = after.0 == before.0 - usize::from(hit.is_some());
            let mut i = 0;
            while i < K {
                if i < before.0 && Some(i) != hit {
                    kept &= at(&after, before.1[i].0).is_some_and(|j| after.1[j] == before.1[i]);
                }
                i += 1;
            }
            kani::assert(kept, "remove: every other record as it was");
            kani::cover(
                hit.is_some_and(|i| i < K - 1) && before.0 == K,
                "a record before the last of three removed",
            );
        }
    }
    kani::assert(whole(&m), "the mappings stay whole");
}

/// R4: `get`, `room`, `overlaps`, `len` and `is_empty` say what the records hold. For a run of
/// no pages, `overlaps` reports a base strictly inside a record, the formula below.
#[kani::proof]
#[kani::unwind(5)]
fn get_room_and_overlaps_read_the_records() {
    let m = any_mappings();
    let before = shot(&m);
    let (base, pages): (u64, u64) = (kani::any(), kani::any());
    kani::assert(
        m.get(base) == at(&before, base).map(|i| (before.1[i].1, before.1[i].2, before.1[i].3)),
        "get: the record at base",
    );
    kani::assert(
        m.room()
            == if before.2 {
                Err(Error::InvalidArgs)
            } else if before.0 >= before.3 {
                Err(Error::Limit)
            } else {
                Ok(())
            },
        "room: an ended process, then the limit",
    );
    kani::assert(
        m.len() == before.0 && m.is_empty() == (before.0 == 0),
        "len and is_empty: how many records",
    );
    let end = (base as u128 + pages as u128 * PAGE as u128).min(u64::MAX as u128);
    let mut over = false;
    let mut i = 0;
    while i < K {
        if i < before.0 {
            let r = before.1[i];
            over |=
                (r.0 as u128) < end && (base as u128) < r.0 as u128 + r.1 as u128 * PAGE as u128;
        }
        i += 1;
    }
    kani::assert(
        m.overlaps(base, pages) == over,
        "overlaps: a page of the run in a record",
    );
    kani::cover(before.0 == K && over, "over one of three records");
    kani::cover(
        end == u64::MAX as u128 && over,
        "a run past the address space's end",
    );
}

/// R5: `close` gives back every record's object and refuses any more.
#[kani::proof]
#[kani::unwind(5)]
fn close_gives_every_object_back_and_takes_no_more() {
    let mut m = any_mappings();
    let before = shot(&m);
    let objects = m.close();
    let mut same = objects.len() == before.0;
    let mut i = 0;
    while i < K {
        if i < before.0 {
            same &= objects[i] == before.1[i].4;
        }
        i += 1;
    }
    kani::assert(same, "close: every record's object, in order");
    kani::assert(
        m.records.is_empty() && m.closed,
        "close: none left, and none to come",
    );
    kani::assert(m.room() == Err(Error::InvalidArgs), "after close, no room");
    kani::assert(whole(&m), "the mappings stay whole");
    kani::cover(before.0 == K, "three records");
}
