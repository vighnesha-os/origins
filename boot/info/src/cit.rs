//! What the loader hands the kernel for its Code Integrity Table: one [`CitRoot`] for each image it
//! has verified (boot info 0.9; ADR-0002 Amendment 8, F4).
//!
//! The kernel trusts who wrote an entry and still checks its shape, here, before it reads through
//! any address the entry names. An entry that fails is refused and the boot goes on (F3, F4).

use crate::{
    BOOT_SECRET_LEN, BootInfo, KernelSegment, MemoryRegion, RegionKind, clear_of_arrays, inside,
};

const PAGE: u64 = 4096;

/// Most entries [`BootInfo::cit_root_count`] may say.
pub const MAX_CIT_ROOTS: usize = 8;
/// Largest image an entry of kind [`CitRootKind::Program`] may name, in bytes (F1).
pub const MAX_PROGRAM_IMAGE: u64 = 16 << 20;
/// Bytes of one page hash.
pub const PAGE_HASH_LEN: u64 = 32;

/// What an entry's image is. The values cross the ABI as `u32`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum CitRootKind {
    /// One program's `.program`.
    Program = 1,
    /// The release manifest, SYS. No loader writes it yet, and [`check_cit_roots`] refuses it.
    Release = 2,
}

/// One image whose signature the loader has verified, and the root its pages are checked against.
/// Every address is physical. The image and its page hashes lie in loader data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct CitRoot {
    /// The SHA-256 Merkle root of VNBF §4.6 over the whole file as it is stored, its header,
    /// padding and signature block included.
    pub root: [u8; 32],
    /// A [`CitRootKind`] value.
    pub kind: u32,
    /// Zero.
    pub reserved: u32,
    /// Address of the file's first byte, 4 KiB aligned. The bytes from the file's end to its last
    /// page's end are zero.
    pub image: u64,
    /// The file's length in bytes.
    pub image_len: u64,
    /// Address of a `[[u8; 32]; page_hash_count]`, 4 KiB aligned: the tree's leaf hashes, in page
    /// order.
    pub page_hashes: u64,
    /// The file's length in pages, the last one counted whole.
    pub page_hash_count: u64,
    /// Offset in the file of the one range that may be mapped executable.
    pub execute_offset: u64,
    /// Length of that range: whole pages, at least one.
    pub execute_len: u64,
    /// Zero.
    pub reserved_tail: u64,
}

/// Why [`BootInfo::cit_roots`] names no array the kernel may read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CitArrayError {
    /// More than [`MAX_CIT_ROOTS`] entries.
    Count(u64),
    /// An address with no entries, or entries whose array is unaligned, not inside one region of
    /// kind [`RegionKind::BootInfo`], or over the header, the other arrays or the secret area.
    Address(u64),
}

/// Why an entry is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CitRootError {
    /// A kind this system does not know, or [`CitRootKind::Release`], which it does not have yet.
    Kind(u32),
    /// A reserved field that is not zero.
    Reserved,
    /// An image of no bytes, or of more than [`MAX_PROGRAM_IMAGE`].
    ImageLength(u64),
    /// The image is not at a page's start, or its pages are not all inside one region of kind
    /// [`RegionKind::LoaderReclaimable`].
    ImageMemory(u64),
    /// As many hashes as this, and not one for each page of the image.
    PageHashCount(u64),
    /// The page hashes are not at a page's start, or their pages are not all inside one region of
    /// kind [`RegionKind::LoaderReclaimable`].
    PageHashMemory(u64),
    /// The executable range is empty, not whole pages, or not inside the file.
    ExecuteRange,
    /// The image or the page hashes share a page with each other, with an entry before this one,
    /// or with memory the kernel keeps for something else.
    Overlap,
    /// An entry before this one has the same root.
    Duplicate,
}

/// A run of whole 4 KiB pages: the first one's address, and how many there are.
pub type Pages = (u64, u64);

/// The pages that hold the `len` bytes at `base`: `None` unless `base` is a page's start and not
/// zero, and the pages end inside the address space.
fn pages(base: u64, len: u64) -> Option<Pages> {
    let bytes = len.checked_next_multiple_of(PAGE)?;
    base.checked_add(bytes)?;
    (base != 0 && base.is_multiple_of(PAGE)).then_some((base, bytes / PAGE))
}

/// Whether two runs of pages that [`pages`] gave, or that the kernel keeps, share one.
fn share_a_page(a: Pages, b: Pages) -> bool {
    let end = |(base, count): Pages| base.saturating_add(count.saturating_mul(PAGE));
    a.0 < end(b) && b.0 < end(a)
}

/// The memory the kernel runs on, as the header says where it is: the kernel's image; its stack,
/// with the guard page below it; the header itself, at physical address `info_addr`, with the
/// region, segment and entry arrays; the secret area; and the root of the page tables. Each is every
/// page it touches, and of no pages if the header names none. The kernel hands these to
/// [`check_cit_roots`] with what it knows beside them.
pub fn own_memory(info: &BootInfo, info_addr: u64) -> [Pages; 8] {
    let touched = |base: u64, len: u64| {
        let first = base / PAGE;
        let end = base.saturating_add(len).div_ceil(PAGE);
        // `end` is never below `first`: the page past the last byte is past the first byte's page.
        // So the subtraction never clamps; it is written so because a release build checks for
        // overflow (TASKS item 22), and the compiler cannot see that it cannot happen.
        (
            first * PAGE,
            if len == 0 {
                0
            } else {
                end.saturating_sub(first)
            },
        )
    };
    let array = |base: u64, count: u64, entry: usize| {
        touched(
            base,
            count.saturating_mul(u64::try_from(entry).unwrap_or(u64::MAX)),
        )
    };
    let secret = if info.boot_seed == 0 {
        0
    } else {
        BOOT_SECRET_LEN
    };
    [
        touched(info.kernel_base, info.kernel_span),
        touched(
            info.stack_base.saturating_sub(PAGE),
            info.stack_size.saturating_add(PAGE),
        ),
        touched(info_addr, size_of::<BootInfo>() as u64),
        array(info.regions, info.region_count, size_of::<MemoryRegion>()),
        array(
            info.kernel_segments,
            info.kernel_segment_count,
            size_of::<KernelSegment>(),
        ),
        array(info.cit_roots, info.cit_root_count, size_of::<CitRoot>()),
        touched(info.boot_seed, secret),
        touched(info.page_table_root, PAGE),
    ]
}

impl CitRoot {
    /// The pages that hold the image and those that hold its page hashes: what must stay as the
    /// loader left it. `None` for an entry [`check_cit_roots`] refuses for its addresses.
    pub fn memory(&self) -> Option<[Pages; 2]> {
        Some([
            pages(self.image, self.image_len)?,
            pages(
                self.page_hashes,
                self.page_hash_count.checked_mul(PAGE_HASH_LEN)?,
            )?,
        ])
    }

    /// Checks everything that can be said of one entry alone, and returns its memory.
    fn check(&self, regions: &[MemoryRegion]) -> Result<[Pages; 2], CitRootError> {
        if self.kind != CitRootKind::Program as u32 {
            return Err(CitRootError::Kind(self.kind));
        }
        if self.reserved != 0 || self.reserved_tail != 0 {
            return Err(CitRootError::Reserved);
        }
        if self.image_len == 0 || self.image_len > MAX_PROGRAM_IMAGE {
            return Err(CitRootError::ImageLength(self.image_len));
        }
        let loader_data = |run: &Pages| {
            let end = run.0.saturating_add(run.1.saturating_mul(PAGE));
            inside(regions, RegionKind::LoaderReclaimable, run.0, end)
        };
        let image = pages(self.image, self.image_len)
            .filter(loader_data)
            .ok_or(CitRootError::ImageMemory(self.image))?;
        if self.page_hash_count != image.1 {
            return Err(CitRootError::PageHashCount(self.page_hash_count));
        }
        let hashes = pages(self.page_hashes, image.1.saturating_mul(PAGE_HASH_LEN))
            .filter(loader_data)
            .ok_or(CitRootError::PageHashMemory(self.page_hashes))?;
        let whole = |value: u64| value.is_multiple_of(PAGE);
        let execute = self.execute_offset.checked_add(self.execute_len);
        if !whole(self.execute_offset)
            || !whole(self.execute_len)
            || self.execute_len == 0
            || execute.is_none_or(|end| end > self.image_len)
        {
            return Err(CitRootError::ExecuteRange);
        }
        Ok([image, hashes])
    }
}

/// Checks the entries at [`BootInfo::cit_roots`], in order: the answer at an entry's position is
/// why it is refused, or `None` if the kernel may use it. `taken` is the memory the kernel keeps
/// for something else: [`own_memory`], and what else it knows of. An entry is compared with those
/// before it that were not refused. Entries after the first [`MAX_CIT_ROOTS`] are not looked at: the array
/// is [`cit_root_array`]'s, which has no more.
pub fn check_cit_roots(
    roots: &[CitRoot],
    regions: &[MemoryRegion],
    taken: &[Pages],
) -> [Option<CitRootError>; MAX_CIT_ROOTS] {
    let mut refused = [None; MAX_CIT_ROOTS];
    for (at, root) in roots.iter().enumerate().take(MAX_CIT_ROOTS) {
        let before = || {
            roots
                .iter()
                .zip(&refused)
                .take(at)
                .filter(|(_, refused)| refused.is_none())
                .map(|(root, _)| root)
        };
        let verdict = root.check(regions).and_then(|[image, hashes]| {
            let theirs = before().filter_map(CitRoot::memory).flatten();
            let shared = taken
                .iter()
                .copied()
                .chain(theirs)
                .any(|run| share_a_page(run, image) || share_a_page(run, hashes));
            if shared || share_a_page(image, hashes) {
                return Err(CitRootError::Overlap);
            }
            if before().any(|other| other.root == root.root) {
                return Err(CitRootError::Duplicate);
            }
            Ok(())
        });
        if let Some(slot) = refused.get_mut(at) {
            *slot = verdict.err();
        }
    }
    refused
}

/// Where the entries are, if `info` names any: `None` with a count and an address of zero.
/// Otherwise [`BootInfo::cit_root_count`] entries, at most [`MAX_CIT_ROOTS`], that lie aligned
/// inside one region of kind [`RegionKind::BootInfo`] and clear of the header at physical address
/// `info_addr`, of the region and segment arrays, and of the secret area, which the kernel
/// overwrites.
pub fn cit_root_array(
    info: &BootInfo,
    info_addr: u64,
    regions: &[MemoryRegion],
) -> Result<Option<u64>, CitArrayError> {
    let (at, count) = (info.cit_roots, info.cit_root_count);
    if count > MAX_CIT_ROOTS as u64 {
        return Err(CitArrayError::Count(count));
    }
    if (at, count) == (0, 0) {
        return Ok(None);
    }
    let bytes = count.saturating_mul(size_of::<CitRoot>() as u64);
    let secret = (
        info.boot_seed,
        info.boot_seed.saturating_add(BOOT_SECRET_LEN),
    );
    let good = |end: &u64| {
        at != 0
            && count != 0
            && at.is_multiple_of(align_of::<CitRoot>() as u64)
            && inside(regions, RegionKind::BootInfo, at, *end)
            && clear_of_arrays(info, info_addr, at, *end)
            && (info.boot_seed == 0 || *end <= secret.0 || secret.1 <= at)
    };
    at.checked_add(bytes)
        .filter(good)
        .map(|_| Some(at))
        .ok_or(CitArrayError::Address(at))
}

const _: () = {
    use core::mem::offset_of;
    assert!(offset_of!(CitRoot, root) == 0);
    assert!(offset_of!(CitRoot, kind) == 32);
    assert!(offset_of!(CitRoot, reserved) == 36);
    assert!(offset_of!(CitRoot, image) == 40);
    assert!(offset_of!(CitRoot, image_len) == 48);
    assert!(offset_of!(CitRoot, page_hashes) == 56);
    assert!(offset_of!(CitRoot, page_hash_count) == 64);
    assert!(offset_of!(CitRoot, execute_offset) == 72);
    assert!(offset_of!(CitRoot, execute_len) == 80);
    assert!(offset_of!(CitRoot, reserved_tail) == 88);
    assert!(size_of::<CitRoot>() == 96);
    assert!(align_of::<CitRoot>() == 8);
};

#[cfg(test)]
mod tests {
    use super::*;

    const LOADER: u64 = 0x100_0000;

    fn region(base: u64, pages: u64, kind: RegionKind) -> MemoryRegion {
        MemoryRegion {
            base,
            pages,
            kind: kind as u32,
            reserved: 0,
        }
    }

    /// Loader data of 8192 pages at [`LOADER`], and a kernel image directly after it.
    fn regions() -> [MemoryRegion; 4] {
        [
            region(0x1000, 0x10, RegionKind::Usable),
            region(0x8_0000, 2, RegionKind::BootInfo),
            region(LOADER, 0x2000, RegionKind::LoaderReclaimable),
            region(LOADER + 0x200_0000, 0x100, RegionKind::KernelImage),
        ]
    }

    /// An image of 5 pages and 100 bytes at the start of the loader data, its 6 hashes in the page
    /// after the gap behind it, and pages 2 to 4 executable.
    fn entry() -> CitRoot {
        CitRoot {
            root: [7; 32],
            kind: 1,
            reserved: 0,
            image: LOADER,
            image_len: 5 * PAGE + 100,
            page_hashes: LOADER + 0x8000,
            page_hash_count: 6,
            execute_offset: 2 * PAGE,
            execute_len: 2 * PAGE,
            reserved_tail: 0,
        }
    }

    /// A second good entry, beside [`entry`].
    fn second() -> CitRoot {
        CitRoot {
            root: [8; 32],
            image: LOADER + 0x1_0000,
            page_hashes: LOADER + 0x1_8000,
            ..entry()
        }
    }

    fn verdict(entry: CitRoot) -> Option<CitRootError> {
        check_cit_roots(&[entry], &regions(), &[])[0]
    }

    #[test]
    fn a_good_entry_is_taken_and_names_its_memory() {
        assert_eq!(verdict(entry()), None);
        assert_eq!(
            entry().memory(),
            Some([(LOADER, 6), (LOADER + 0x8000, 1)]),
            "the last page of each is whole"
        );
        // The bounds themselves: an image of the most bytes, which ends where the loader data
        // does, with all of it executable and its 128 KiB of hashes before it.
        let largest = CitRoot {
            image: LOADER + 0x100_0000,
            image_len: MAX_PROGRAM_IMAGE,
            page_hashes: LOADER,
            page_hash_count: MAX_PROGRAM_IMAGE / PAGE,
            execute_offset: 0,
            execute_len: MAX_PROGRAM_IMAGE,
            ..entry()
        };
        assert_eq!(verdict(largest), None);
        assert_eq!(largest.memory().unwrap()[1], (LOADER, 32));
    }

    /// One refusal for each rule, each from the good entry changed in one place.
    #[test]
    fn each_rule_refuses_an_entry_of_its_own() {
        use CitRootError::*;
        type Change = fn(&mut CitRoot);
        let cases: [(&str, Change, CitRootError); 25] = [
            ("kind zero", |e| e.kind = 0, Kind(0)),
            ("SYS, which there is none of yet", |e| e.kind = 2, Kind(2)),
            ("an unknown kind", |e| e.kind = 3, Kind(3)),
            ("reserved", |e| e.reserved = 1, Reserved),
            ("the reserved tail", |e| e.reserved_tail = 1, Reserved),
            ("no bytes", |e| e.image_len = 0, ImageLength(0)),
            (
                "one byte more than the most",
                |e| e.image_len = MAX_PROGRAM_IMAGE + 1,
                ImageLength(MAX_PROGRAM_IMAGE + 1),
            ),
            ("no image", |e| e.image = 0, ImageMemory(0)),
            (
                "an image that begins inside a page",
                |e| e.image += 8,
                ImageMemory(LOADER + 8),
            ),
            (
                "an image in usable memory",
                |e| e.image = 0x1000,
                ImageMemory(0x1000),
            ),
            (
                "an image that begins before the loader data",
                |e| e.image = LOADER - PAGE,
                ImageMemory(LOADER - PAGE),
            ),
            (
                "an image whose last page is the kernel's first",
                |e| e.image = LOADER + 0x1FF_B000,
                ImageMemory(LOADER + 0x1FF_B000),
            ),
            (
                "an image whose end overflows",
                |e| e.image = u64::MAX - 0x4FFF,
                ImageMemory(u64::MAX - 0x4FFF),
            ),
            (
                "one hash too few",
                |e| e.page_hash_count = 5,
                PageHashCount(5),
            ),
            (
                "one hash too many",
                |e| e.page_hash_count = 7,
                PageHashCount(7),
            ),
            (
                "a count whose length overflows",
                |e| e.page_hash_count = u64::MAX,
                PageHashCount(u64::MAX),
            ),
            ("no hashes", |e| e.page_hashes = 0, PageHashMemory(0)),
            (
                "hashes that begin inside a page",
                |e| e.page_hashes += 32,
                PageHashMemory(LOADER + 0x8020),
            ),
            (
                "hashes in the kernel's image",
                |e| e.page_hashes = LOADER + 0x200_0000,
                PageHashMemory(LOADER + 0x200_0000),
            ),
            (
                "hashes whose end overflows",
                |e| e.page_hashes = u64::MAX - 0xFFF,
                PageHashMemory(u64::MAX - 0xFFF),
            ),
            (
                "an executable range that begins inside a page",
                |e| e.execute_offset += 8,
                ExecuteRange,
            ),
            (
                "an executable range that ends inside a page",
                |e| e.execute_len -= 8,
                ExecuteRange,
            ),
            ("nothing executable", |e| e.execute_len = 0, ExecuteRange),
            (
                "an executable range past the file's whole pages",
                |e| e.execute_len = 4 * PAGE,
                ExecuteRange,
            ),
            (
                "an executable range whose end overflows",
                |e| e.execute_len = u64::MAX - 0xFFF,
                ExecuteRange,
            ),
        ];
        for (name, change, expected) in cases {
            let mut bad = entry();
            change(&mut bad);
            assert_eq!(verdict(bad), Some(expected), "{name}");
        }
    }

    #[test]
    fn no_two_things_share_a_page() {
        let overlap = Some(CitRootError::Overlap);
        // The hashes over the image's last page, and directly after it.
        let mut bad = entry();
        bad.page_hashes = LOADER + 5 * PAGE;
        assert_eq!(verdict(bad), overlap);
        bad.page_hashes = LOADER + 6 * PAGE;
        assert_eq!(verdict(bad), None);
        // Memory the kernel keeps: a page of the image, of the hashes, and the two beside them.
        for (page, expected) in [
            (LOADER - PAGE, None),
            (LOADER, overlap),
            (LOADER + 5 * PAGE, overlap),
            (LOADER + 6 * PAGE, None),
            (LOADER + 0x8000, overlap),
            (LOADER + 0x9000, None),
        ] {
            let taken = [(0x8000, 2), (page, 1)];
            let found = check_cit_roots(&[entry()], &regions(), &taken)[0];
            assert_eq!(found, expected, "{page:#x}");
        }
        // Another entry's image and its hashes, each way.
        for (image, page_hashes) in [
            (LOADER, LOADER + 0x1_8000),
            (LOADER + 0x8000, LOADER + 0x1_8000),
            (LOADER + 0x1_0000, LOADER + 5 * PAGE),
            (LOADER + 0x1_0000, LOADER + 0x8000),
        ] {
            let other = CitRoot {
                image,
                page_hashes,
                ..second()
            };
            let found = check_cit_roots(&[entry(), other], &regions(), &[]);
            assert_eq!(found[..2], [None, overlap], "{image:#x} {page_hashes:#x}");
        }
    }

    /// The good entry is refused as soon as any one thing the kernel runs on lies in its memory,
    /// whatever the memory map says of it.
    #[test]
    fn nothing_the_kernel_runs_on_is_an_images_memory() {
        /// Puts one thing into the image's pages, or takes everything out of them.
        type Place = fn(&mut BootInfo, &mut u64);
        let last = LOADER + 5 * PAGE;
        let clear = BootInfo {
            cit_roots: 0x8_0300,
            cit_root_count: 1,
            boot_seed: 0x8_1800,
            ..crate::tests::sample()
        };
        let found = |place: Place| {
            let (mut info, mut info_addr) = (clear, 0x8_0000);
            place(&mut info, &mut info_addr);
            check_cit_roots(&[entry()], &regions(), &own_memory(&info, info_addr))[0]
        };
        assert_eq!(found(|_, _| {}), None);
        let cases: [(&str, Place); 10] = [
            ("the kernel's image", |info, _| {
                info.kernel_base = LOADER - 0x2000;
                info.kernel_span = 0x2001;
            }),
            ("its stack", |info, _| {
                info.stack_base = LOADER - 0x2000;
                info.stack_size = 0x3000;
            }),
            ("the stack's guard page", |info, _| {
                info.stack_base = LOADER + 6 * PAGE;
                info.stack_size = PAGE;
            }),
            ("the header", |_, info_addr| *info_addr = LOADER - 8),
            ("the regions", |info, _| info.regions = LOADER - 8),
            ("the segments", |info, _| info.kernel_segments = LOADER - 8),
            ("the entries", |info, _| info.cit_roots = LOADER - 8),
            ("the secret area", |info, _| info.boot_seed = LOADER - 8),
            ("the page tables", |info, _| info.page_table_root = LOADER),
            ("the page tables, in the hashes", |info, _| {
                info.page_table_root = LOADER + 0x8000;
            }),
        ];
        for (name, place) in cases {
            assert_eq!(found(place), Some(CitRootError::Overlap), "{name}");
        }
        // Right beside the image, and nothing at all.
        assert_eq!(found(|info, _| info.page_table_root = LOADER - PAGE), None);
        let mut beside = clear;
        beside.page_table_root = last + PAGE;
        beside.boot_seed = 0;
        let runs = own_memory(&beside, 0x8_0000);
        assert_eq!(check_cit_roots(&[entry()], &regions(), &runs)[0], None);
        assert_eq!(runs[6], (0, 0), "there is no secret area");
        // A length that overflows takes everything above it.
        beside.kernel_base = 0x1000;
        beside.kernel_span = u64::MAX;
        let runs = own_memory(&beside, 0x8_0000);
        assert_eq!(
            check_cit_roots(&[entry()], &regions(), &runs)[0],
            Some(CitRootError::Overlap)
        );
    }

    #[test]
    fn an_entry_is_compared_with_those_before_it_that_were_taken() {
        let same = CitRoot {
            root: entry().root,
            ..second()
        };
        let found = check_cit_roots(&[entry(), second(), same], &regions(), &[]);
        // `same` lies where `second` does, so the overlap is found first.
        assert_eq!(found[..3], [None, None, Some(CitRootError::Overlap)]);
        let found = check_cit_roots(&[entry(), same, second()], &regions(), &[]);
        assert_eq!(
            found[..3],
            [None, Some(CitRootError::Duplicate), None],
            "the refused entry takes nothing"
        );
        let mut bad = entry();
        bad.reserved = 1;
        let found = check_cit_roots(&[bad, entry()], &regions(), &[]);
        assert_eq!(found[..2], [Some(CitRootError::Reserved), None]);
        assert_eq!(check_cit_roots(&[], &regions(), &[]), [None; MAX_CIT_ROOTS]);
    }

    #[test]
    fn the_array_is_taken_only_from_inside_the_boot_info_region() {
        // The header at 0x8_0000, 216 bytes; four regions at 0x8_0100; one segment at 0x8_0200;
        // the secret area at 0x8_1800; and the boot-info region is the two pages from 0x8_0000.
        let info = |cit_roots: u64, cit_root_count: u64| BootInfo {
            regions: 0x8_0100,
            region_count: 4,
            kernel_segments: 0x8_0200,
            kernel_segment_count: 1,
            boot_seed: 0x8_1800,
            cit_roots,
            cit_root_count,
            ..crate::tests::sample()
        };
        let at =
            |address: u64, count: u64| cit_root_array(&info(address, count), 0x8_0000, &regions());
        let wrong = |address: u64| Err(CitArrayError::Address(address));
        assert_eq!(at(0, 0), Ok(None));
        assert_eq!(at(0x8_1000, 8), Ok(Some(0x8_1000)));
        assert_eq!(at(0x8_1000, 9), Err(CitArrayError::Count(9)));
        assert_eq!(at(0x8_1000, u64::MAX), Err(CitArrayError::Count(u64::MAX)));
        assert_eq!(
            at(0x8_1000, 0),
            wrong(0x8_1000),
            "an address and no entries"
        );
        assert_eq!(at(0, 1), wrong(0), "an entry and no address");
        assert_eq!(at(0x8_1004, 1), wrong(0x8_1004), "unaligned");
        assert_eq!(
            at(u64::MAX - 7, 1),
            wrong(u64::MAX - 7),
            "its end overflows"
        );
        assert_eq!(
            at(0x8_1FA0, 1),
            Ok(Some(0x8_1FA0)),
            "the region's last 96 bytes"
        );
        assert_eq!(at(0x8_1FA0, 2), wrong(0x8_1FA0), "past the region's end");
        assert_eq!(at(0x7_FFF8, 1), wrong(0x7_FFF8), "begins before the region");
        assert_eq!(at(LOADER, 1), wrong(LOADER), "in loader data");
        assert_eq!(
            at(0x8_00D0, 1),
            wrong(0x8_00D0),
            "the header's last eight bytes"
        );
        assert_eq!(
            at(0x8_00A8, 1),
            wrong(0x8_00A8),
            "on the header and the regions"
        );
        assert_eq!(
            at(0x8_0158, 1),
            wrong(0x8_0158),
            "the regions' last eight bytes"
        );
        assert_eq!(
            at(0x8_0160, 1),
            Ok(Some(0x8_0160)),
            "right after the regions"
        );
        assert_eq!(
            at(0x8_01A8, 1),
            wrong(0x8_01A8),
            "its end is on the segments"
        );
        assert_eq!(
            at(0x8_0218, 1),
            Ok(Some(0x8_0218)),
            "right after the segment"
        );
        assert_eq!(
            at(0x8_17A0, 1),
            Ok(Some(0x8_17A0)),
            "right before the secret area"
        );
        assert_eq!(
            at(0x8_17A8, 1),
            wrong(0x8_17A8),
            "its end is on the secret area"
        );
        assert_eq!(
            at(0x8_1840, 1),
            wrong(0x8_1840),
            "the secret area's last eight bytes"
        );
        assert_eq!(at(0x8_1848, 1), Ok(Some(0x8_1848)), "right after it");
        let mut none = info(0x8_0218, 1);
        none.boot_seed = 0;
        assert_eq!(
            cit_root_array(&none, 0x8_0000, &regions()),
            Ok(Some(0x8_0218))
        );
    }
}
