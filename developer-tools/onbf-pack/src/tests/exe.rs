//! `exe`: a program as an EXE image (ONBF §6.1; errata EX3 to EX7; TASKS item 238). What an image
//! holds is read with `onbf-format` and checked here, apart from the packer's own checks: the
//! executable pages above all (ADR-0002 Amendment 8, F4).

use std::collections::BTreeMap;

use onbf_format::signature::Role;
use onbf_format::{
    ExeManifest, ExecutableError, Flags, Image, Kind, MAX_IMAGE_SPAN, ParseOptions, Profile,
    read_relocs,
};
use origin_crypto::Sha256;

use super::elf_writer::{Load, PT_GNU_RELRO, PT_LOAD, Phdr, R, RELATIVE, RW, RX, TestElf, text};
use super::imports;
use crate::carried::{CarriedError, CarriedImport};
use crate::elf::{ElfError, Permissions, SlotProblem};
use crate::exe::{
    self, ExeOptions, PackedExe, Stack, VerifiedExe, check_imports, check_matches, pack, verify,
};
use crate::image::{self, SegmentSpec};
use crate::krn::{self, VerifyError};
use crate::ocbor::Value;
use crate::{Error, relr};

const PAGE: u64 = 4096;
const STACK: Stack = Stack {
    reserve: 0x10_0000,
    commit: 0x4000,
};

pub(crate) fn options() -> ExeOptions<'static> {
    let krn = super::options();
    ExeOptions {
        cpu_features: 0,
        flags: krn.flags,
        toolchain: krn.toolchain,
        stack: STACK,
        core: None,
    }
}

/// Text at 0x1000 (the entry), read-only data at 0x2000, writable data at 0x3000 with bss, and two
/// relative relocations into the writable data. The writer adds a read-only table segment.
fn program() -> TestElf {
    let mut elf = TestElf::kernel();
    elf.rela = vec![(0x3000, RELATIVE, 0x2008), (0x3010, RELATIVE, 0x1004)];
    elf
}

fn packed(elf: &TestElf) -> PackedExe {
    pack(&elf.bytes(), &options()).expect("it packs")
}

fn parse(bytes: &[u8]) -> Image<'_> {
    let developer = ParseOptions {
        developer_mode: true,
        ..ParseOptions::default()
    };
    Image::parse(bytes, developer).expect("onbf-format accepts the image")
}

fn manifest<'a>(image: &Image<'a>) -> ExeManifest<'a> {
    let section = image.manifest().unwrap();
    section.verify_sha256(Sha256::digest).unwrap();
    let manifest = ExeManifest::decode(section.stored).unwrap();
    manifest.check_against(image).unwrap();
    manifest
}

fn slots(image: &Image<'_>) -> Vec<u64> {
    let mut slots = Vec::new();
    if let Some(relocs) = image.sections().find(|s| s.entry.kind() == Kind::Relocs) {
        relocs.verify_sha256(Sha256::digest).unwrap();
        let count = read_relocs(image, &relocs, |slot| slots.push(slot)).unwrap();
        assert_eq!(count, slots.len() as u64);
    }
    slots
}

/// Each byte of the file that lies in the pages of the executable segment's content, and no byte
/// of the segment itself, is a byte of nothing: no section's, not the table's, not the signature
/// block's. And those pages are all in the file. This is F4's rule, from the file's own numbers.
#[track_caller]
fn executable_pages_hold_nothing_else(file: &[u8]) {
    let developer = ParseOptions {
        developer_mode: true,
        ..ParseOptions::default()
    };
    let image = Image::parse(file, developer).unwrap();
    let code: Vec<_> = image
        .sections()
        .filter(|s| s.entry.flags.has(Flags::EXECUTE))
        .collect();
    assert_eq!(code.len(), 1);
    let (start, size) = (code[0].entry.file_offset, code[0].entry.stored_size);
    let end = (start + size).div_ceil(PAGE) * PAGE;
    assert_eq!(start % PAGE, 0);
    assert!(end <= file.len() as u64, "the last page is cut short");
    let table = 128 + 128 * image.sections().count() as u64;
    let h = image.header();
    let others = image
        .sections()
        .filter(|s| s.index != code[0].index)
        .map(|s| (s.entry.file_offset, s.entry.stored_size))
        .chain([
            (0, table),
            (h.signature_block_offset, h.signature_block_size),
        ]);
    for (at, size) in others {
        assert!(
            at + size <= start || at >= end || size == 0,
            "[{at:#x}, +{size:#x}) is in the executable pages [{start:#x}, {end:#x})"
        );
    }
}

// ------------------------------------------------------------------------ what is written

#[test]
fn a_program_becomes_an_exe_image() {
    let mut o = options();
    o.cpu_features = 0x21;
    let p = pack(&program().bytes(), &o).unwrap();
    let image = parse(&p.bytes);
    let h = image.header();
    assert_eq!(h.profile, Profile::Exe);
    assert_eq!((h.signature_block_offset, h.signature_block_size), (0, 0));
    assert!(
        Image::parse(&p.bytes, ParseOptions::default()).is_err(),
        "an unsigned image needs developer mode"
    );

    // The sections, in the packer's order. The table segment the writer adds is the fourth.
    let kinds: Vec<Kind> = image.sections().map(|s| s.entry.kind()).collect();
    assert_eq!(
        kinds,
        [
            Kind::Manifest,
            Kind::Segment,
            Kind::Segment,
            Kind::Segment,
            Kind::Segment,
            Kind::Relocs
        ]
    );
    let base = Flags::REQUIRED | Flags::MAPPABLE | Flags::READ;
    let segments: Vec<(u64, u64, u32, u64)> = image
        .sections()
        .filter(|s| s.entry.kind() == Kind::Segment)
        .map(|s| {
            let e = &s.entry;
            (e.mem_offset, e.mem_size, e.flags.0, e.content_size)
        })
        .collect();
    assert_eq!(
        segments[..3],
        [
            (0x1000, 0x1000, base | Flags::EXECUTE, PAGE),
            (0x2000, 0x1000, base, 21),
            (0x3000, 0x1000, base | Flags::WRITE, 64),
        ]
    );
    // The code, then zeros to the page's end.
    let code = image.section(1).unwrap().stored;
    assert_eq!(code[..64], text(64)[..]);
    assert!(code[64..].iter().all(|&b| b == 0));
    // The relocations' addends are in the data.
    assert_eq!(
        image.section(3).unwrap().stored[..8],
        0x2008u64.to_le_bytes()
    );
    assert_eq!(slots(&image), [0x3000, 0x3010]);

    // The manifest's nine keys.
    let m = manifest(&image);
    assert_eq!(m.entry, 0x1000);
    assert_eq!(m.cpu_features.0, 0x21);
    assert!(m.cet.shstk && !m.cet.ibt);
    assert_eq!(
        m.abi,
        (
            origin_version::USER_ABI_MAJOR,
            origin_version::USER_ABI_MINOR
        )
    );
    assert_eq!(
        (m.stack.reserve, m.stack.commit),
        (STACK.reserve, STACK.commit)
    );
    assert_eq!(m.toolchain.rustc, o.toolchain.rustc);
    assert_eq!(m.toolchain.rustc_commit, o.toolchain.rustc_commit);
    assert_eq!(m.toolchain.llvm, o.toolchain.llvm);
    assert_eq!(m.toolchain.flags_digest, Sha256::digest(o.flags.as_bytes()));
    let last = segments.last().unwrap();
    assert_eq!(m.image_span, last.0 + last.1);
    let mut build_id = Sha256::new();
    for s in image.sections() {
        if s.entry.kind() == Kind::Segment {
            build_id.update(s.stored);
        }
    }
    assert_eq!(m.build_id, build_id.finalize());

    assert_eq!((p.sections, p.segments, p.relocations), (6, 4, 2));
    assert_eq!(p.imports.build_id, m.build_id);
    assert!(p.imports.core.is_none() && p.imports.slots.is_empty());
    executable_pages_hold_nothing_else(&p.bytes);
    let verified = verify(&p.bytes).unwrap();
    let e = image.section(1).unwrap().entry;
    assert_eq!(verified.executable, (e.file_offset, PAGE));
}

#[test]
fn a_program_with_no_relocations_has_no_relocs_section() {
    let p = packed(&TestElf::kernel());
    let image = parse(&p.bytes);
    assert!(image.sections().all(|s| s.entry.kind() != Kind::Relocs));
    assert_eq!(p.relocations, 0);
    assert!(verify(&p.bytes).unwrap().relocations.is_empty());
}

#[test]
fn the_linkers_relro_becomes_a_relro_segment() {
    let mut elf = program();
    elf.loads[2] = Load::new(RW, 0x3000, vec![0; 64]).mem(0x2000);
    elf.extra.push(Phdr::relro(0x3000, 0x1000));
    let p = packed(&elf);
    let image = parse(&p.bytes);
    let placed: Vec<(u64, bool)> = image
        .sections()
        .filter(|s| s.entry.kind() == Kind::Segment && s.entry.flags.has(Flags::WRITE))
        .map(|s| (s.entry.mem_offset, s.entry.flags.has(Flags::RELRO)))
        .collect();
    assert_eq!(placed, [(0x3000, true), (0x4000, false)]);
}

#[test]
fn the_same_program_gives_the_same_image_and_table() {
    let bytes = imports::program(|_, _| {});
    let listing = imports::listing();
    let o = ExeOptions {
        core: Some(&listing),
        ..options()
    };
    let a = pack(&bytes, &o).unwrap();
    let b = pack(&bytes.clone(), &o.clone()).unwrap();
    assert_eq!(a, b);
    assert_eq!(
        a.imports.rust("first").unwrap(),
        b.imports.rust("first").unwrap()
    );
    // Each option that reaches the manifest changes the image, so the comparison means something.
    let mut flags = o.clone();
    flags.flags.push(' ');
    let mut stack = o.clone();
    stack.stack.commit += PAGE;
    for other in [flags, stack] {
        assert_ne!(pack(&bytes, &other).unwrap().bytes, a.bytes);
    }
}

#[test]
fn changing_any_byte_of_an_image_is_detected() {
    let good = packed(&program()).bytes;
    verify(&good).unwrap();
    for i in 0..good.len() {
        let mut bad = good.clone();
        bad[i] ^= 0x10;
        assert!(verify(&bad).is_err(), "byte {i} flipped and still verified");
    }
}

// ------------------------------------------------------- the executable pages (F4) and padding

/// Every byte again, in an image that has a MERKLE section: one byte of each 64, and each byte of
/// the header, the section table and the hash blocks.
#[test]
fn changing_a_byte_of_a_longer_image_is_detected() {
    let good = packed(&only_text(5000)).bytes;
    let image = parse(&good);
    let merkle = image
        .sections()
        .find(|s| s.entry.kind() == Kind::Merkle)
        .expect("more than one page has hash blocks");
    let blocks = merkle.entry.file_offset..merkle.entry.file_offset + merkle.entry.stored_size;
    let table = 128 + 128 * image.sections().count();
    for i in 0..good.len() {
        if i >= table && !blocks.contains(&(i as u64)) && i % 64 != 0 {
            continue;
        }
        let mut bad = good.clone();
        bad[i] ^= 0x10;
        assert!(verify(&bad).is_err(), "byte {i} flipped and still verified");
    }
}

/// A program of one load: text, at `size` bytes, and nothing after it.
fn only_text(size: usize) -> TestElf {
    let mut elf = TestElf::kernel();
    elf.loads = vec![Load::new(RX, 0x1000, text(size))];
    elf
}

/// The baseline with its text after everything else, at 0x6000: what follows it in the image is
/// RELOCS, which is 8-byte aligned. `TestElf` puts its own table segment last, so this one is put
/// in by hand.
#[test]
fn relocs_after_the_executable_segment_start_on_a_new_page() {
    let mut elf = program();
    elf.entry = 0x6000;
    elf.loads.remove(0);
    let mut raw = elf.raw();
    let offset = raw.file.len().next_multiple_of(4096) as u64;
    raw.put(offset, &text(64));
    let loads = raw.phdrs.iter().filter(|p| p.p_type == PT_LOAD).count();
    raw.phdrs.insert(
        loads,
        Phdr {
            p_type: PT_LOAD,
            flags: RX,
            offset,
            vaddr: 0x6000,
            filesz: 64,
            memsz: 64,
            align: 4096,
        },
    );
    let p = pack(&raw.bytes(), &options()).unwrap();
    let image = parse(&p.bytes);
    let sections: Vec<_> = image.sections().collect();
    let code = sections
        .iter()
        .position(|s| s.entry.flags.has(Flags::EXECUTE))
        .unwrap();
    let next = &sections[code + 1];
    assert_eq!(next.entry.kind(), Kind::Relocs, "what follows the text");
    assert!(!next.entry.flags.has(Flags::MAPPABLE));
    assert_eq!(next.entry.file_offset % PAGE, 0);
    executable_pages_hold_nothing_else(&p.bytes);
}

#[test]
fn a_segment_after_the_executable_one_starts_on_a_new_page() {
    let p = packed(&program());
    let image = parse(&p.bytes);
    let next = image.section(2).unwrap();
    assert_eq!(next.entry.kind(), Kind::Segment);
    assert_eq!(next.entry.file_offset % PAGE, 0);
    executable_pages_hold_nothing_else(&p.bytes);
}

/// Executable memory that no page of the file holds: the linker's segment may take one page with
/// a tail, which the padding fills, and no page more. And an image that another writer made so is
/// refused as well.
#[test]
fn the_text_takes_no_more_memory_than_its_pages_of_the_file() {
    let with = |size: usize, memory: u64| {
        let mut elf = only_text(size);
        elf.loads[0].mem_size = memory;
        pack(&elf.bytes(), &options())
    };
    for (size, memory) in [(64, 64), (64, 4096), (4096, 4096), (4097, 8192)] {
        with(size, memory).unwrap_or_else(|e| panic!("{size} in {memory}: {e}"));
    }
    for (size, memory, takes, pages) in [
        (64, 4097, 0x2000, 0x1000),
        (4096, 4097, 0x2000, 0x1000),
        (4097, 0x5000, 0x5000, 0x2000),
    ] {
        assert_eq!(
            with(size, memory),
            Err(Error::ExecutableMemory {
                memory: takes,
                pages
            }),
            "{size} in {memory}"
        );
    }
    let mut tail = segment(CODE, 0x1000, text(4096));
    tail.mem_size += PAGE;
    assert_eq!(
        verify(&written(&[tail], &[], |_| {})),
        Err(VerifyError::Executable(ExecutableError::Memory {
            memory: 0x2000,
            pages: 0x1000
        }))
    );
}

#[test]
fn the_text_is_padded_to_whole_pages_whatever_its_length() {
    // With one block, and with more, which have a MERKLE section behind them.
    for size in [64, 4095, 4096, 4097, 8192, 8193] {
        let p = packed(&only_text(size));
        let image = parse(&p.bytes);
        let code = image.section(1).unwrap();
        assert_eq!(code.entry.content_size % PAGE, 0, "{size}");
        assert_eq!(code.entry.content_size, code.entry.mem_size, "{size}");
        assert_eq!(code.stored[..size], text(size)[..], "{size}");
        assert!(code.stored[size..].iter().all(|&b| b == 0), "{size}");
        executable_pages_hold_nothing_else(&p.bytes);
    }
}

/// An EXE image of `segments` as a writer other than the packer could lay it out: the packer's
/// parts below its own rules.
fn written(segments: &[SegmentSpec], relocations: &[u64], edit: impl Fn(&mut Keys)) -> Vec<u8> {
    let o = options();
    let code = segments.iter().find(|s| s.flags & Flags::EXECUTE != 0);
    let mut keys = image::shared_keys(
        image::build_id(segments),
        code.map_or(0x1000, |s| s.rva),
        &o.toolchain,
        &o.flags,
        o.cpu_features,
    );
    let span = segments.iter().map(|s| s.rva + s.mem_size).max().unwrap();
    keys.insert(6, Value::Array(vec![Value::Unsigned(0); 2]));
    keys.insert(7, Value::Unsigned(span));
    keys.insert(
        8,
        Value::Map(BTreeMap::from([
            (0, Value::Unsigned(STACK.reserve)),
            (1, Value::Unsigned(STACK.commit)),
        ])),
    );
    edit(&mut keys);
    let words = relr::encode(relocations).unwrap();
    image::write(Profile::Exe, Value::Map(keys).encode(), segments, &words)
        .unwrap()
        .bytes
}

type Keys = BTreeMap<u64, Value>;

const CODE: u32 = Flags::REQUIRED | Flags::MAPPABLE | Flags::READ | Flags::EXECUTE;
const DATA: u32 = Flags::REQUIRED | Flags::MAPPABLE | Flags::READ | Flags::WRITE;

fn segment(flags: u32, rva: u64, content: Vec<u8>) -> SegmentSpec {
    SegmentSpec {
        flags,
        rva,
        mem_size: (content.len() as u64).div_ceil(PAGE) * PAGE,
        content,
    }
}

/// The control of the padding: the same layouts with the text's own length are images that
/// `onbf-format` accepts, and the packer's check refuses each one where something else, or
/// nothing, is in the text's last page.
#[test]
fn without_the_padding_the_executable_pages_are_shared() {
    let pad = |mut content: Vec<u8>| {
        content.resize(content.len().next_multiple_of(4096), 0);
        content
    };
    let data = |rva| segment(DATA, rva, vec![0; 64]);
    let shared = Err(VerifyError::Executable(ExecutableError::Shared));

    // RELOCS behind the text.
    let image = |code| {
        let segments = [data(0x1000), segment(CODE, 0x8000, code)];
        written(&segments, &[0x1000], |_| {})
    };
    assert_eq!(verify(&image(text(64))), shared);
    verify(&image(pad(text(64)))).unwrap();
    // A MERKLE section behind it.
    let image = |code| written(&[segment(CODE, 0x1000, code)], &[], |_| {});
    assert_eq!(verify(&image(text(5000))), shared);
    verify(&image(pad(text(5000)))).unwrap();
    // Nothing behind it: the file ends inside the page.
    assert_eq!(verify(&image(text(64))), shared);
    verify(&image(pad(text(64)))).unwrap();
    // A segment behind it starts on a new page by itself, so that layout is right either way.
    let image = |code| {
        let segments = [segment(CODE, 0x1000, code), data(0x8000)];
        written(&segments, &[0x8000], |_| {})
    };
    verify(&image(text(64))).unwrap();
    // The test's own reading agrees with the packer's.
    executable_pages_hold_nothing_else(&image(text(64)));
}

#[test]
fn verify_refuses_what_the_packer_does_not_write() {
    let data = || segment(DATA, 0x8000, vec![0; 64]);
    let code = || segment(CODE, 0x1000, text(4096));
    let whole = [code(), data()];
    verify(&written(&whole, &[0x8000], |_| {})).expect("the baseline is good");

    // Two executable segments, and none. With none the entry is in no executable segment, which
    // the manifest's check sees first.
    let two = [code(), segment(CODE, 0x3000, text(4096)), data()];
    assert_eq!(
        verify(&written(&two, &[], |_| {})),
        Err(VerifyError::Executable(ExecutableError::Segments(2)))
    );
    assert!(matches!(
        verify(&written(&[data()], &[], |_| {})),
        Err(VerifyError::Manifest(_))
    ));
    // A relocation slot past the writable segment's content, and one in the text.
    for slot in [0x8040, 0x1000] {
        assert_eq!(
            verify(&written(&whole, &[slot], |_| {})),
            Err(VerifyError::RelocsContent(
                onbf_format::RelocsError::Target(slot)
            ))
        );
    }
    // Another build ID.
    let other = written(&whole, &[], |keys| {
        keys.insert(1, Value::Bytes(vec![1; 32]));
    });
    assert_eq!(verify(&other), Err(VerifyError::BuildId));
    // A key of a program that uses what is not supported yet.
    let tls = written(&whole, &[], |keys| {
        keys.insert(9, Value::Map(BTreeMap::new()));
    });
    assert!(matches!(verify(&tls), Err(VerifyError::Manifest(_))));
    // The kernel's profile, and an EXE read as a kernel.
    let kernel = krn::pack(&TestElf::kernel().bytes(), &super::options()).unwrap();
    assert_eq!(verify(&kernel.bytes), Err(VerifyError::NotExe));
    let exe = packed(&program());
    assert_eq!(krn::verify(&exe.bytes), Err(VerifyError::NotKrn));
}

// ------------------------------------------------------------------------ what is refused

#[track_caller]
fn refuses(elf: &TestElf, expected: &ElfError) {
    assert_eq!(pack(&elf.bytes(), &options()), Err(Error::Elf(*expected)));
}

/// ONBF §6.1.2's hard errors, through this command's path. `tests/carried.rs` and
/// `tests/reject.rs` hold the reader itself to each of them, with more shapes.
#[test]
fn the_linkers_hard_errors_are_refused() {
    type Edit = fn(&mut TestElf);
    let cases: [(Edit, ElfError); 10] = [
        (
            |e| e.loads[0].flags = RX | RW,
            ElfError::WriteAndExecute { header: 0 },
        ),
        (|e| e.extra.push(Phdr::other(3, R)), ElfError::Interp),
        (|e| e.extra.push(Phdr::other(7, R)), ElfError::Tls),
        (
            |e| e.extra = vec![Phdr::other(0x6474_E551, RW | RX)],
            ElfError::ExecutableStack,
        ),
        (
            |e| e.rela.push((0x1008, RELATIVE, 0)),
            ElfError::RelocationSlot {
                slot: 0x1008,
                problem: SlotProblem::NotWritable(Permissions::ReadExecute),
            },
        ),
        (
            |e| e.dynamic.push((25, 0x3020)),
            ElfError::StaticConstructors(25),
        ),
        (|e| e.dynamic.push((1, 1)), ElfError::Needed),
        (
            |e| e.rela.push((0x3020, (1 << 32) | 18, 0)),
            ElfError::UnsupportedRelocation {
                slot: 0x3020,
                r_type: 18,
            },
        ),
        (|e| e.loads[2].mem_size = 0x8000_0000, ElfError::ImageSpan),
        (|e| e.entry = 0x2000, ElfError::EntryNotExecutable(0x2000)),
    ];
    packed(&program());
    for (edit, expected) in cases {
        let mut elf = program();
        edit(&mut elf);
        refuses(&elf, &expected);
    }
}

#[test]
fn one_executable_segment_and_at_most_sixteen_in_all() {
    let mut two = program();
    two.loads.push(Load::new(RX, 0x4000, text(16)));
    assert_eq!(
        pack(&two.bytes(), &options()),
        Err(Error::Program(CarriedError::CodeSegments(2)))
    );
    // The baseline has four segments, one of them the writer's own.
    let with = |extra: u64| {
        let mut elf = program();
        for i in 0..extra {
            elf.loads
                .push(Load::new(R, 0x4000 + i * PAGE, vec![i as u8 + 1; 8]));
        }
        pack(&elf.bytes(), &options())
    };
    assert_eq!(with(12).unwrap().segments, 16);
    assert_eq!(with(13), Err(Error::TooManySegments(17)));
}

#[test]
fn a_stack_is_whole_pages_within_2_gib() {
    let elf = program().bytes();
    let with = |reserve, commit| {
        let o = ExeOptions {
            stack: Stack { reserve, commit },
            ..options()
        };
        pack(&elf, &o)
    };
    for (reserve, commit) in [(PAGE, PAGE), (MAX_IMAGE_SPAN, MAX_IMAGE_SPAN)] {
        let p = with(reserve, commit).unwrap();
        let v = verify(&p.bytes).unwrap();
        assert_eq!(v.stack, Stack { reserve, commit });
    }
    for (reserve, commit) in [
        (PAGE, 0),
        (0, 0),
        (PAGE, 2 * PAGE),
        (2 * PAGE, PAGE + 1),
        (2 * PAGE - 8, PAGE),
        (MAX_IMAGE_SPAN + PAGE, PAGE),
        (u64::MAX, PAGE),
    ] {
        assert_eq!(
            with(reserve, commit),
            Err(Error::Stack(Stack { reserve, commit }))
        );
    }
}

#[test]
fn the_other_options_are_checked_as_a_kernels_are() {
    let elf = program().bytes();
    let features = ExeOptions {
        cpu_features: 0x40,
        ..options()
    };
    assert_eq!(pack(&elf, &features), Err(Error::CpuFeatures(0x40)));
    let mut toolchain = options();
    toolchain.toolchain.rustc_commit = "not a commit".to_string();
    assert!(matches!(pack(&elf, &toolchain), Err(Error::Toolchain(_))));
}

// ------------------------------------------------------------------------ imports

#[test]
fn imports_are_a_table_beside_the_image() {
    let listing = imports::listing();
    let o = ExeOptions {
        core: Some(&listing),
        ..options()
    };
    let p = pack(&imports::program(|_, _| {}), &o).unwrap();
    assert_eq!(
        p.imports.slots,
        [
            CarriedImport {
                slot: 0x3010,
                export: 1,
                symbol: "origin_kernel_b".to_string()
            },
            CarriedImport {
                slot: 0x3018,
                export: 0,
                symbol: "origin_kernel_a".to_string()
            },
        ]
    );
    assert_eq!(p.imports.core, Some(listing.release));
    // In the image each slot is zero, in a segment that is read-only once relocated, and is no
    // relocation.
    let image = parse(&p.bytes);
    let relro = image
        .sections()
        .find(|s| s.entry.flags.has(Flags::RELRO))
        .unwrap();
    assert_eq!(relro.entry.mem_offset, 0x3000);
    assert_eq!(relro.stored[0x10..0x20], [0; 16]);
    assert_eq!(slots(&image), [0x3000]);
    assert_eq!(p.imports.build_id, manifest(&image).build_id);

    let mut id = String::new();
    for row in p.imports.build_id.chunks(8) {
        let bytes: Vec<String> = row.iter().map(|b| format!("{b:#04x},")).collect();
        id.push_str(&format!("        {}\n", bytes.join(" ")));
    }
    let hex: String = p
        .imports
        .build_id
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let expected = format!(
        "// @generated by `onbf-pack exe` from the linker output for `first`. Do not edit.\n\
         // The import slots of one EXE image, which has no section for them yet (errata EX3).\n\
         // The image's build_id: {hex}.\n\
         \n\
         /// Where `first` reaches `origin.core`.\n\
         pub(crate) static FIRST: ProgramImports = ProgramImports {{\n    \
             name: \"first\",\n    \
             build_id: [\n{id}    ],\n    \
             core: Some([\n        \
                 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77,\n        \
                 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff,\n        \
                 0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77,\n        \
                 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff,\n    \
             ]),\n    \
             imports: &[\n        \
                 Import {{ slot: 0x3010, export: 1, symbol: \"origin_kernel_b\" }},\n        \
                 Import {{ slot: 0x3018, export: 0, symbol: \"origin_kernel_a\" }},\n    \
             ],\n}};\n"
    );
    assert_eq!(p.imports.rust("first").unwrap(), expected);
}

/// The packer's last check, of the finished image against the table beside it. No input reaches a
/// refusal of it: it is there for a fault of the packer's own, so each case changes one of the two.
#[test]
fn the_table_is_checked_against_the_finished_image() {
    let listing = imports::listing();
    let o = ExeOptions {
        core: Some(&listing),
        ..options()
    };
    let p = pack(&imports::program(|_, _| {}), &o).unwrap();
    let image = verify(&p.bytes).unwrap();
    let good = &p.imports.slots;
    assert_eq!(check_imports(&image, good), Ok(()));
    assert_eq!(check_imports(&image, &[]), Ok(()));
    let mismatch = Err(VerifyError::Mismatch("import slots"));

    let at = |slots: &[u64]| -> Vec<CarriedImport> {
        let import = |slot: &u64| CarriedImport {
            slot: *slot,
            ..good[0].clone()
        };
        slots.iter().map(import).collect()
    };
    assert_eq!(check_imports(&image, &at(&[0x3010, 0x3018])), Ok(()));
    for (why, slots) in [
        ("the same slot twice", &[0x3010, 0x3010][..]),
        ("two slots that touch", &[0x3010, 0x3014]),
        ("descending", &[0x3018, 0x3010]),
        ("a relocation's slot", &[0x3000]),
        ("the text", &[0x1000]),
        ("before every segment", &[0]),
        ("past every segment", &[u64::MAX - 7]),
    ] {
        assert_eq!(check_imports(&image, &at(slots)), mismatch, "{why}");
    }
    // What the slot holds, and how its segment is mapped.
    let relro = image
        .segments
        .iter()
        .position(|s| s.rva == 0x3000)
        .expect("the segment of the slots");
    let mut held = image.clone();
    held.segments[relro].content[0x10] = 1;
    assert_eq!(check_imports(&held, good), mismatch);
    let mut writable = image.clone();
    writable.segments[relro].flags &= !Flags::RELRO;
    assert_eq!(check_imports(&writable, good), mismatch);
    let mut short = image.clone();
    short.segments[relro].content.truncate(0x1F);
    assert_eq!(check_imports(&short, good), mismatch);
    let mut relocated = image;
    relocated.relocations.push(0x3018);
    assert_eq!(check_imports(&relocated, good), mismatch);
}

/// And of the finished image against the program and the options it was made from.
#[test]
fn the_finished_image_is_checked_against_what_was_meant() {
    let o = options();
    let bytes = pack(&program().bytes(), &o).unwrap().bytes;
    let good = verify(&bytes).unwrap();
    let described = crate::carried::describe_program(&program().bytes(), None).unwrap();
    let meant: Vec<SegmentSpec> = good
        .segments
        .iter()
        .map(|s| SegmentSpec {
            flags: s.flags,
            rva: s.rva,
            mem_size: s.mem_size,
            content: s.content.clone(),
        })
        .collect();
    let check = |image: &VerifiedExe| check_matches(image, &described, &meant, &o);
    assert_eq!(check(&good), Ok(()));
    type Edit = fn(&mut VerifiedExe);
    let edits: [(Edit, &str); 13] = [
        (|v| v.entry += 1, "entry or span"),
        (|v| v.image_span += PAGE, "entry or span"),
        (|v| v.relocations.truncate(1), "relocation slots"),
        (|v| v.cpu_features = 1, "manifest options"),
        (|v| v.shadow_stack = false, "manifest options"),
        (|v| v.toolchain.llvm.push('1'), "manifest options"),
        (|v| v.stack.commit += PAGE, "manifest options"),
        (|v| v.abi.1 += 1, "userspace ABI"),
        (|v| v.flags_digest[0] ^= 1, "flags digest"),
        (
            |v| v.segments[1].rva += PAGE,
            "segment contents or placement",
        ),
        (
            |v| v.segments[0].flags = v.segments[1].flags,
            "segment contents or placement",
        ),
        (
            |v| v.segments[2].content[0] ^= 1,
            "segment contents or placement",
        ),
        (|v| v.segments.truncate(3), "segment contents or placement"),
    ];
    for (i, (edit, what)) in edits.into_iter().enumerate() {
        let mut image = good.clone();
        edit(&mut image);
        assert_eq!(check(&image), Err(VerifyError::Mismatch(what)), "edit {i}");
    }
}

#[test]
fn a_program_that_imports_nothing_has_an_empty_table() {
    let table = packed(&program()).imports.rust("plain").unwrap();
    assert!(
        table.ends_with("    core: None,\n    imports: &[\n    ],\n};\n"),
        "{table}"
    );
    for name in ["", "Plain", "9plain", "a-b", "../plain"] {
        assert_eq!(
            packed(&program()).imports.rust(name),
            Err(CarriedError::Name(name.to_string()))
        );
    }
}

#[test]
fn only_origin_core_may_be_needed_and_its_slots_are_relro() {
    let listing = imports::listing();
    let with = |elf: Vec<u8>| {
        let o = ExeOptions {
            core: Some(&listing),
            ..options()
        };
        pack(&elf, &o)
    };
    with(imports::program(|_, _| {})).unwrap();
    assert_eq!(
        with(imports::program(|_, elf| elf.dynamic.push((1, 1)))),
        Err(Error::Elf(ElfError::NeededOther))
    );
    let writable = imports::program(|_, elf| {
        elf.extra.retain(|h| h.p_type != PT_GNU_RELRO);
    });
    assert_eq!(
        with(writable),
        Err(Error::Program(CarriedError::ImportSlot(0x3010)))
    );
    // And a program that imports is refused when it is packed with no library.
    assert_eq!(
        pack(&imports::program(|_, _| {}), &options()),
        Err(Error::Elf(ElfError::Needed))
    );
}

// ------------------------------------------------------------------------ for the signing tests

/// An unsigned EXE image, whose text is last in the file.
pub(crate) fn unsigned() -> Vec<u8> {
    packed(&only_text(64)).bytes
}

/// F4's rule on a signed image: the block is behind the text's pages.
#[track_caller]
pub(crate) fn check_signed(bytes: &[u8]) {
    executable_pages_hold_nothing_else(bytes);
    let image = Image::parse(bytes, ParseOptions::default()).expect("it is signed");
    assert_eq!(image.header().profile, Profile::Exe);
    let block = image.signature_block().unwrap();
    let block = onbf_format::signature::SignatureBlock::parse(block).unwrap();
    let roles: Vec<Role> = block.entries().map(|e| e.role).collect();
    assert_eq!(roles, [Role::BootProgram]);
    exe::verify(bytes).unwrap();
}
