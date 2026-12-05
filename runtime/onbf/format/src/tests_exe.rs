//! The EXE manifest, the sections an EXE may hold, and the RELOCS reader (errata EX2 to EX7, A24,
//! P5 and P7).
//!
//! "Not supported" is a refusal of its own here, apart from "unknown" and "not allowed": a system
//! that meets one can say that the image is newer than it is. The N-version comparison does not
//! compare reasons, so these tests are what holds the two apart.

use crate::testing::{Reached, Rng, cases};
use crate::tests::{Builder, R, RELRO, Sec, W, X, dev, sha256, sha512, strict};
use crate::tests_ocbor::{
    array, bytes, cbor_false, cbor_true, krn_entries, map, remove, set, sub, text, top, uint,
};
use crate::*;

const STRINGS: u32 = 0x0002;
const RESOURCES: u32 = 0x0003;
const SEGMENT: u32 = 0x0010;
const RELOCS: u32 = 0x0011;
const IMPORTS: u32 = 0x0012;
const EXPORTS: u32 = 0x0013;
const TLS: u32 = 0x0014;
const UNWIND: u32 = 0x0015;
const IMAGE_FS: u32 = 0x0020;
const PAYLOAD: u32 = 0x0030;
const FIRMWARE: u32 = 0x0040;
const DEBUG_LINK: u32 = 0x00F1;
const DWARF: u32 = 0x00F2;

// ------------------------------------------------------------------ the manifest

/// The EXE manifest entries used by the tests, in key order: KRN's keys 0 to 5, and EXE's own.
pub(crate) fn exe_entries() -> Vec<(u64, Vec<u8>)> {
    let mut e = krn_entries();
    remove(&mut e, 24);
    set(&mut e, 6, array(&[uint(1), uint(2)]));
    set(&mut e, 7, uint(0x6000));
    set(&mut e, 8, map(&[(0, uint(0x10_0000)), (1, uint(0x4000))]));
    e
}

/// Builds a manifest from the standard entries after `edit`, sorting by key.
fn exe_with(edit: impl FnOnce(&mut Vec<(u64, Vec<u8>)>)) -> Vec<u8> {
    let mut e = exe_entries();
    edit(&mut e);
    e.sort_by_key(|(k, _)| *k);
    map(&e)
}

/// Canonical OCBOR-1 encoding of a decoded EXE manifest (test-only; `onbf-pack` has the real one).
pub(crate) fn encode_exe(m: &ExeManifest<'_>) -> Vec<u8> {
    let b = |v: bool| if v { cbor_true() } else { cbor_false() };
    map(&[
        (0, uint(1)),
        (1, bytes(&m.build_id)),
        (
            2,
            map(&[
                (0, text(m.toolchain.rustc)),
                (1, text(m.toolchain.rustc_commit)),
                (2, text(m.toolchain.llvm)),
                (3, bytes(&m.toolchain.flags_digest)),
            ]),
        ),
        (3, uint(m.cpu_features.0)),
        (4, map(&[(0, b(m.cet.shstk)), (1, b(m.cet.ibt))])),
        (5, uint(m.entry)),
        (
            6,
            array(&[uint(u64::from(m.abi.0)), uint(u64::from(m.abi.1))]),
        ),
        (7, uint(m.image_span)),
        (
            8,
            map(&[(0, uint(m.stack.reserve)), (1, uint(m.stack.commit))]),
        ),
    ])
}

fn exe_err(doc: &[u8]) -> ManifestError {
    ExeManifest::decode(doc).expect_err("expected a manifest error")
}

#[test]
fn exe_manifest_decodes() {
    let doc = exe_with(|_| {});
    let m = ExeManifest::decode(&doc).unwrap();
    assert_eq!(m.build_id, [0x11; 32]);
    assert_eq!(m.toolchain.llvm, "23.1.1");
    assert_eq!(m.cpu_features, CpuFeatures(0));
    assert!(m.cet.shstk && !m.cet.ibt);
    assert_eq!(m.entry, 0x100);
    assert_eq!(m.abi, (1, 2));
    assert_eq!(m.image_span, 0x6000);
    assert_eq!(
        m.stack,
        Stack {
            reserve: 0x10_0000,
            commit: 0x4000
        }
    );
    assert_eq!(encode_exe(&m), doc);
}

/// Keys 0 to 8 are required; 9 to 11 are "not supported"; every other key below 1000 is unknown,
/// KRN's own included; extensions are skipped (errata EX3).
#[test]
fn exe_keys_are_the_registrys() {
    for key in 0..=8 {
        let doc = exe_with(|e| remove(e, key));
        assert_eq!(exe_err(&doc), ManifestError::MissingKey(top(key)), "{key}");
    }
    for key in 9..=11 {
        for content in [uint(0), map(&[]), array(&[text("origin.core")])] {
            let doc = exe_with(|e| set(e, key, content));
            assert_eq!(
                exe_err(&doc),
                ManifestError::KeyNotSupported(top(key)),
                "{key}"
            );
        }
    }
    for key in [12, 23, 24, 25, 999] {
        let doc = exe_with(|e| set(e, key, array(&[uint(1), uint(0)])));
        assert_eq!(exe_err(&doc), ManifestError::UnknownKey(top(key)), "{key}");
    }
    let nested = map(&[(1, array(&[uint(1), map(&[(2, text("x"))])]))]);
    for key in [1000, u64::MAX] {
        let doc = exe_with(|e| set(e, key, nested.clone()));
        assert!(ExeManifest::decode(&doc).is_ok(), "{key}");
    }
    // The same rules inside `stack`.
    let stack = |extra: &[(u64, Vec<u8>)]| {
        let entries = [&[(0, uint(0x4000)), (1, uint(0x1000))][..], extra].concat();
        exe_with(|e| set(e, 8, map(&entries)))
    };
    assert!(ExeManifest::decode(&stack(&[(1000, text("note"))])).is_ok());
    for key in [2, 9, 999] {
        assert_eq!(
            exe_err(&stack(&[(key, uint(0))])),
            ManifestError::UnknownKey(sub(8, key))
        );
    }
    // KRN knows none of the keys that only EXE has, and reserves none of them either.
    for key in 6..=11 {
        let mut e = krn_entries();
        set(&mut e, key, uint(0));
        e.sort_by_key(|(k, _)| *k);
        assert_eq!(
            KrnManifest::decode(&map(&e)).err(),
            Some(ManifestError::UnknownKey(top(key)))
        );
    }
}

/// `image_span` and the stack's two sizes: at least one page, whole pages, at most 2 GiB
/// (errata EX3).
#[test]
fn exe_sizes_are_bounded() {
    const GIB2: u64 = 1 << 31;
    let span = |v| exe_with(|e| set(e, 7, uint(v)));
    let stack = |r, c| exe_with(|e| set(e, 8, map(&[(0, uint(r)), (1, uint(c))])));
    for (bytes, ok) in [
        (0, false),
        (1, false),
        (4095, false),
        (4096, true),
        (4097, false),
        (8192, true),
        (GIB2 - 4096, true),
        (GIB2, true),
        (GIB2 + 1, false),
        (GIB2 + 4096, false),
        (!4095, false),
    ] {
        let outcome = |doc: &[u8], path| {
            let want = if ok {
                None
            } else {
                Some(ManifestError::InvalidValue(path))
            };
            assert_eq!(ExeManifest::decode(doc).err(), want, "{bytes:#x} {path:?}");
        };
        outcome(&span(bytes), top(7));
        outcome(&stack(bytes, 4096.min(bytes)), sub(8, 0));
        outcome(&stack(GIB2, bytes), sub(8, 1));
    }
    // Commit may be all of the reserve and no more.
    assert!(ExeManifest::decode(&stack(0x4000, 0x4000)).is_ok());
    assert_eq!(
        exe_err(&stack(0x4000, 0x5000)),
        ManifestError::InvalidValue(sub(8, 1))
    );
    for (key, rest) in [(0, 1), (1, 0)] {
        assert_eq!(
            exe_err(&exe_with(|e| set(e, 8, map(&[(rest, uint(4096))])))),
            ManifestError::MissingKey(sub(8, key))
        );
    }
}

#[test]
fn exe_field_types_are_checked() {
    for (key, value, want) in [
        (0, uint(2), ManifestError::UnsupportedSchema(2)),
        (6, uint(1), ManifestError::WrongType(top(6))),
        (6, array(&[uint(1)]), ManifestError::WrongType(top(6))),
        (
            6,
            array(&[uint(1), uint(1), uint(1)]),
            ManifestError::WrongType(top(6)),
        ),
        (
            6,
            array(&[uint(1), uint(0x1_0000)]),
            ManifestError::InvalidValue(top(6)),
        ),
        (7, text("1"), ManifestError::WrongType(top(7))),
        (8, uint(4096), ManifestError::WrongType(top(8))),
        (
            8,
            map(&[(0, text("x")), (1, uint(4096))]),
            ManifestError::WrongType(sub(8, 0)),
        ),
        (3, uint(1 << 6), ManifestError::ReservedFeatureBits(1 << 6)),
        (
            4,
            map(&[(0, cbor_true()), (1, cbor_true())]),
            ManifestError::IbtNotSupported,
        ),
    ] {
        assert_eq!(exe_err(&exe_with(|e| set(e, key, value))), want);
    }
    assert_eq!(exe_err(&array(&[])), ManifestError::NotAMap);
    let widest = exe_with(|e| set(e, 6, array(&[uint(0xFFFF), uint(0xFFFF)])));
    assert_eq!(ExeManifest::decode(&widest).unwrap().abi, (0xFFFF, 0xFFFF));
}

// ------------------------------------------------------------------ the image

/// A program: manifest, RX (one page and a bit), its MERKLE, RELOCS, RELRO, RW with bss after a
/// guard page, and the manifest `doc`.
///
/// RVAs: RX 0..0x2000 (content 5000), RELRO 0x2000..0x3000 (content 0x208), RW 0x4000..0x6000
/// (content 0x18).
fn program(doc: Vec<u8>) -> Builder {
    let mut b = Builder::kernel();
    b.profile = Profile::Exe as u16;
    b.sections[0].digest = sha256(&doc);
    b.sections[0].stored = doc;
    b.sections[3] = Sec::segment(R | W | RELRO, 0x208, 0x2000, 0x1000, NO_MERKLE);
    b.sections
        .push(Sec::segment(R | W, 0x18, 0x4000, 0x2000, NO_MERKLE));
    b.sections.push(Sec::plain(RELOCS, 8));
    b
}

fn build_id(b: &Builder) -> [u8; 32] {
    let mut h = origin_crypto::Sha256::new();
    for s in b.sections.iter().filter(|s| s.kind == SEGMENT) {
        h.update(&s.stored);
    }
    h.finalize()
}

#[test]
fn a_program_reads_and_checks_against_its_image() {
    let id = build_id(&program(Vec::new()));
    let img = program(exe_with(|e| set(e, 1, bytes(&id)))).build();
    let image = Image::parse(&img, strict()).expect("a program");
    assert_eq!(image.header().profile, Profile::Exe);
    assert_eq!(image.verify_content_digest(sha512), Ok(()));
    let manifest = image.manifest().unwrap();
    assert_eq!(manifest.verify_sha256(sha256), Ok(()));
    let exe = ExeManifest::decode(manifest.stored).unwrap();
    assert_eq!(exe.check_against(&image), Ok(()));
    let hash = |parts: &mut dyn Iterator<Item = &[u8]>| {
        let mut h = origin_crypto::Sha256::new();
        parts.for_each(|p| h.update(p));
        h.finalize()
    };
    assert_eq!(exe.check_build_id(&image, hash), Ok(()));
    // One byte of any SEGMENT, and nothing else, changes it.
    for (at, want) in [(1, false), (3, false), (4, false), (5, true)] {
        let mut b = program(exe_with(|e| set(e, 1, bytes(&id))));
        b.sections[at].stored[7] ^= 1;
        let img = b.build();
        let image = Image::parse(&img, strict()).unwrap();
        let outcome = exe.check_build_id(&image, hash);
        let want = if want {
            Ok(())
        } else {
            Err(ManifestError::BuildId)
        };
        assert_eq!(outcome, want, "section {at}");
    }
}

/// ADR-0002 Amendment 8, F4: the pages of the file that may be mapped executable hold one SEGMENT
/// and nothing else. Every image here parses: the rule is the boot loader's, and not the format's.
#[test]
fn the_executable_pages_are_one_segments_alone() {
    let pages = |sections: Vec<Sec>, signature: Option<Vec<u8>>| {
        let mut b = Builder::kernel();
        b.profile = Profile::Exe as u16;
        b.sections.truncate(1); // the manifest, in the file's second page
        b.sections.extend(sections);
        b.signature = signature;
        let img = b.build();
        executable_pages(&Image::parse(&img, dev()).expect("the image parses"))
    };
    let code = |len, at, mem| Sec::segment(R | X, len, at, mem, NO_MERKLE);
    let data = |at| Sec::segment(R | W, 100, at, 0x1000, NO_MERKLE);
    let signed = || Some(vec![0x5A; 64]);
    let shared = Err(ExecutableError::Shared);

    // A whole page of code: alone, before the signature, and before a section that is not mapped.
    let whole = || code(4096, 0, 0x1000);
    assert_eq!(pages(vec![whole()], None), Ok((0x2000, 0x1000)));
    assert_eq!(pages(vec![whole()], signed()), Ok((0x2000, 0x1000)));
    let relocs = || Sec::plain(RELOCS, 8);
    let behind = vec![data(0x1000), whole_at(0x2000), relocs()];
    assert_eq!(pages(behind, signed()), Ok((0x3000, 0x1000)));
    // Part of a page, where the next section is a segment, which starts on a page of its own.
    let part = vec![code(64, 0, 0x1000), data(0x1000)];
    assert_eq!(pages(part, signed()), Ok((0x2000, 0x1000)));
    // Two pages, with the hash blocks of their own tree behind them.
    let long = Sec::segment(R | X, 8192, 0, 0x2000, 2);
    let tree = vec![long, Sec::merkle(1)];
    assert_eq!(pages(tree, signed()), Ok((0x2000, 0x2000)));

    // Part of a page, where the next thing is the signature block, a section that is not mapped,
    // the segment's own hash blocks, or the file's end.
    assert_eq!(pages(vec![code(64, 0, 0x1000)], signed()), shared);
    let short = vec![data(0x1000), code(64, 0x2000, 0x1000), relocs()];
    assert_eq!(pages(short, signed()), shared);
    let long = Sec::segment(R | X, 5000, 0, 0x2000, 2);
    assert_eq!(pages(vec![long, Sec::merkle(1)], signed()), shared);
    assert_eq!(pages(vec![code(64, 0, 0x1000)], None), shared);
    // Code with no byte in the file.
    assert_eq!(pages(vec![code(0, 0, 0x1000)], signed()), shared);

    // None, and two.
    let none = Err(ExecutableError::Segments(0));
    assert_eq!(pages(vec![data(0)], signed()), none);
    let two = vec![whole(), whole_at(0x1000)];
    assert_eq!(pages(two, signed()), Err(ExecutableError::Segments(2)));
    // More memory than the file has pages for.
    let more = Err(ExecutableError::Memory {
        memory: 0x2000,
        pages: 0x1000,
    });
    assert_eq!(pages(vec![code(4096, 0, 0x2000)], signed()), more);
}

/// A whole page of code at `mem_offset`.
fn whole_at(mem_offset: u64) -> Sec {
    Sec::segment(R | X, 4096, mem_offset, 0x1000, NO_MERKLE)
}

#[test]
fn an_exe_manifest_belongs_to_an_exe_and_to_its_segments() {
    let check = |doc: &[u8], profile| {
        let mut b = program(doc.to_vec());
        b.profile = profile as u16;
        let img = b.build();
        let image = Image::parse(&img, strict()).unwrap();
        ExeManifest::decode(image.manifest().unwrap().stored)
            .unwrap()
            .check_against(&image)
    };
    let standard = exe_with(|_| {});
    assert_eq!(check(&standard, Profile::Exe), Ok(()));
    for other in [Profile::Krn, Profile::Lib] {
        assert_eq!(check(&standard, other), Err(ManifestError::NotExe));
    }
    for (entry, ok) in [
        (0, true),
        (4999, true),
        (5000, false),   // the zero-filled tail of the RX segment
        (0x2000, false), // RELRO
        (0x4000, false), // RW
        (u64::MAX, false),
    ] {
        let want = if ok {
            Ok(())
        } else {
            Err(ManifestError::EntryNotExecutable(entry))
        };
        let doc = exe_with(|e| set(e, 5, uint(entry)));
        assert_eq!(check(&doc, Profile::Exe), want, "{entry:#x}");
    }
    // The last SEGMENT ends at 0x6000, in memory and not in the file.
    for (span, ok) in [(0x5000, false), (0x6000, true), (0x7000, true)] {
        let want = if ok {
            Ok(())
        } else {
            Err(ManifestError::SegmentPastSpan { end: 0x6000, span })
        };
        let doc = exe_with(|e| set(e, 7, uint(span)));
        assert_eq!(check(&doc, Profile::Exe), want, "{span:#x}");
    }
}

/// Errata EX3: the sections of an EXE whose bytes are not defined yet are "not supported", and
/// so is EXPORTS, which EX3 names with them. What else §4.4 never gives an EXE is refused as
/// before, and so is a kind nobody knows.
#[test]
fn an_exe_holds_only_the_sections_that_are_defined() {
    let refusal = |kind| {
        let mut b = program(exe_with(|_| {}));
        b.sections[5].kind = kind;
        match Image::parse(&b.build(), strict()).err() {
            Some(Error::Section { index: 5, error }) => Some(error),
            None => None,
            other => panic!("{kind:#x}: {other:?}"),
        }
    };
    assert_eq!(refusal(RELOCS), None);
    for kind in [
        STRINGS, RESOURCES, IMPORTS, EXPORTS, TLS, UNWIND, DEBUG_LINK,
    ] {
        assert_eq!(refusal(kind), Some(SectionError::KindNotSupported(kind)));
    }
    for kind in [IMAGE_FS, PAYLOAD, FIRMWARE, DWARF] {
        assert_eq!(
            refusal(kind),
            Some(SectionError::KindNotAllowedInProfile(kind))
        );
    }
    assert_eq!(refusal(0x7777), Some(SectionError::UnknownKind(0x7777)));
    // A library keeps the kinds that only an EXE loses: LIB is not defined yet as a whole.
    let mut b = program(Vec::from([0xA0]));
    b.profile = Profile::Lib as u16;
    b.sections[5].kind = IMPORTS;
    assert!(Image::parse(&b.build(), strict()).is_ok());
}

// ------------------------------------------------------------------ RELOCS

/// Reads `words` as the RELOCS of the test program, whose writable contents are
/// 0x2000..0x2208 (RELRO) and 0x4000..0x4018 (RW).
fn relocs(words: &[u64]) -> Result<Vec<u64>, RelocsError> {
    relocs_bytes(
        &words
            .iter()
            .flat_map(|w| w.to_le_bytes())
            .collect::<Vec<_>>(),
    )
}

fn relocs_bytes(content: &[u8]) -> Result<Vec<u64>, RelocsError> {
    let mut b = program(exe_with(|_| {}));
    b.sections[5].stored = content.to_vec();
    let img = b.build();
    let image = Image::parse(&img, strict()).unwrap();
    let mut slots = Vec::new();
    let section = image.section(5).unwrap();
    let count = read_relocs(&image, &section, |at| slots.push(at))?;
    assert_eq!(count, slots.len() as u64);
    Ok(slots)
}

#[test]
fn relocs_slots_are_read_in_order() {
    assert_eq!(relocs(&[0x2000]), Ok(vec![0x2000]));
    // Bit k of a bitmap is the slot at base + 8 * (k - 1).
    assert_eq!(relocs(&[0x2000, 0b1011]), Ok(vec![0x2000, 0x2008, 0x2018]));
    assert_eq!(
        relocs(&[0x2000, 1 | 1 << 63]),
        Ok(vec![0x2000, 0x2008 + 62 * 8])
    );
    // The window after a bitmap starts 63 slots later, for a bitmap and for an address.
    assert_eq!(
        relocs(&[0x2000, 0b11, 0b11]),
        Ok(vec![0x2000, 0x2008, 0x2008 + 504])
    );
    assert_eq!(
        relocs(&[0x2000, 0b11, 0x4000, 0b101]),
        Ok(vec![0x2000, 0x2008, 0x4000, 0x4010])
    );
    // An address word exactly one window on, where no bitmap would reach.
    // It is one window, 63 words of 8 bytes, after 0x2008.
    assert_eq!(relocs(&[0x2000, 0x2200]), Ok(vec![0x2000, 0x2200]));
}

#[test]
fn relocs_rules_are_enforced() {
    use RelocsError as E;
    for (name, words, want) in [
        ("a bitmap first", &[0b11][..], E::BitmapFirst),
        ("an empty bitmap", &[0x2000, 1], E::EmptyBitmap),
        (
            "an address that is not aligned",
            &[0x2004],
            E::Misaligned(0x2004),
        ),
        (
            "the same slot twice",
            &[0x2000, 0x2000],
            E::NotAscending(0x2000),
        ),
        (
            "a descending address",
            &[0x4000, 0x2000],
            E::NotAscending(0x2000),
        ),
        (
            "an address inside the window a bitmap covered",
            &[0x2000, 0b11, 0x2100],
            E::NotAscending(0x2100),
        ),
        (
            "an address that a bitmap would cover",
            &[0x2000, 0x2008],
            E::NotGreedy(0x2008),
        ),
        (
            "the last slot that a bitmap would cover",
            &[0x2000, 0x2008 + 496],
            E::NotGreedy(0x21F8),
        ),
        ("code", &[0x100], E::Target(0x100)),
        (
            "the first byte past a segment's content",
            &[0x2208],
            E::Target(0x2208),
        ),
        (
            "a bitmap that runs past the content",
            &[0x2200, 0b11],
            E::Target(0x2208),
        ),
        ("the zero-filled tail", &[0x4018], E::Target(0x4018)),
        ("between two segments", &[0x3000], E::Target(0x3000)),
        (
            "the last address",
            &[u64::MAX - 7],
            E::Overflow(u64::MAX - 7),
        ),
    ] {
        assert_eq!(relocs(words), Err(want), "{name}");
    }
    assert_eq!(relocs_bytes(&[0; 9]), Err(E::Length(9)));
    assert_eq!(relocs_bytes(&[0; 7]), Err(E::Length(7)));
}

/// A slot's eight bytes lie in one segment: a content that ends in the middle of a slot does not
/// hold it, even where another writable segment follows.
#[test]
fn a_slot_does_not_cross_a_segments_content() {
    let mut b = program(exe_with(|_| {}));
    b.sections[3] = Sec::segment(R | W | RELRO, 0xFFC, 0x2000, 0x1000, NO_MERKLE);
    b.sections[4] = Sec::segment(R | W, 0x18, 0x3000, 0x3000, NO_MERKLE);
    let read = |word: u64| {
        let mut b = b.clone();
        b.sections[5].stored = word.to_le_bytes().to_vec();
        let img = b.build();
        let image = Image::parse(&img, strict()).unwrap();
        let section = image.section(5).unwrap();
        read_relocs(&image, &section, |_| {})
    };
    assert_eq!(read(0x2FF0), Ok(1));
    assert_eq!(read(0x2FF8), Err(RelocsError::Target(0x2FF8)));
    assert_eq!(read(0x3000), Ok(1));
}

#[test]
fn only_an_uncompressed_relocs_section_is_read() {
    let mut b = program(exe_with(|_| {}));
    b.sections[5].compression = 1;
    let img = b.build();
    let image = Image::parse(&img, strict()).unwrap();
    for at in [0, 1, 5] {
        let section = image.section(usize::from(at)).unwrap();
        assert_eq!(
            read_relocs(&image, &section, |_| panic!("section {at} has no slots")),
            Err(RelocsError::NotRelocs(at))
        );
    }
}

/// The greedy encoding of `slots`, which ascend and are multiples of 8 (errata P7), from the rule
/// and not from the reader.
fn greedy(slots: &[u64]) -> Vec<u64> {
    let mut words = Vec::new();
    let mut rest = slots;
    while let [first, tail @ ..] = rest {
        words.push(*first);
        rest = tail;
        let mut base = first + 8;
        loop {
            let inside = rest.iter().take_while(|s| **s < base + 504).count();
            if inside == 0 {
                break;
            }
            let bits = rest[..inside]
                .iter()
                .fold(1u64, |w, s| w | 1 << (1 + (s - base) / 8));
            words.push(bits);
            rest = &rest[inside..];
            base += 504;
        }
    }
    words
}

/// The slots `words` name under §6.1's decoding alone, with none of the rules; `None` where the
/// decoding itself has no meaning.
fn named(words: &[u64]) -> Option<Vec<u64>> {
    let (mut slots, mut base) = (Vec::new(), None);
    for &w in words {
        if w & 1 == 0 {
            slots.push(w);
            base = Some(w.checked_add(8)?);
        } else {
            let from: u64 = base?;
            for k in 1..64 {
                if w >> k & 1 == 1 {
                    slots.push(from.checked_add(8 * (k - 1))?);
                }
            }
            base = Some(from.checked_add(504)?);
        }
    }
    Some(slots)
}

const RELOCS_SEED: u64 = 0x5245_4C4F_4353_4558; // "RELOCSEX"

/// The reader accepts exactly the greedy encoding of ascending, aligned slots that are each inside
/// a writable segment's content, and gives those slots.
#[test]
fn mutated_relocs_are_accepted_only_as_the_greedy_encoding() {
    let inside = |at: u64| {
        [(0x2000, 0x2208), (0x4000, 0x4018)]
            .iter()
            .any(|(a, b)| at >= *a && at.checked_add(8).is_some_and(|end| end <= *b))
    };
    let all: Vec<u64> = (0x2000..0x2208)
        .step_by(8)
        .chain((0x4000..0x4018).step_by(8))
        .collect();
    let mut reached = Reached::default();
    for case in 0..cases(20_000) {
        let mut rng = Rng::for_case(RELOCS_SEED, case);
        let share = 1 + rng.below(100);
        let mut slots: Vec<u64> = all.iter().copied().filter(|_| rng.chance(share)).collect();
        if rng.chance(10) {
            slots.push(0x4018);
        }
        let mut words = greedy(&slots);
        for _ in 0..rng.below(3) {
            if words.is_empty() {
                break;
            }
            let at = rng.below(words.len());
            match rng.below(6) {
                0 => words[at] ^= 1 << rng.below(64),
                1 => words[at] = rng.edge_u64(),
                2 if rng.chance(20) => words[at] = !7,
                2 => words.insert(at, 1),
                3 => words.insert(at, words[at].wrapping_add(8)),
                4 => {
                    words.remove(at);
                }
                _ => words.swap(0, at),
            }
        }
        if words.is_empty() {
            continue;
        }
        let want = named(&words).filter(|s| {
            s.windows(2).all(|w| w[0] < w[1])
                && s.iter().all(|a| a % 8 == 0 && inside(*a))
                && greedy(s) == words
        });
        match relocs(&words) {
            Ok(slots) => {
                reached.hit("accepted");
                assert_eq!(Some(slots), want, "case {case}: {words:x?}");
            }
            Err(e) => {
                reached.hit(match e {
                    RelocsError::NotRelocs(_) => "NotRelocs",
                    RelocsError::Length(_) => "Length",
                    RelocsError::BitmapFirst => "BitmapFirst",
                    RelocsError::EmptyBitmap => "EmptyBitmap",
                    RelocsError::Misaligned(_) => "Misaligned",
                    RelocsError::NotAscending(_) => "NotAscending",
                    RelocsError::NotGreedy(_) => "NotGreedy",
                    RelocsError::Overflow(_) => "Overflow",
                    RelocsError::Target(_) => "Target",
                });
                assert_eq!(want, None, "case {case}: refused ({e:?}) {words:x?}");
            }
        }
    }
    reached.require(
        "RELOCS soak",
        &[
            "accepted",
            "BitmapFirst",
            "EmptyBitmap",
            "Misaligned",
            "NotAscending",
            "NotGreedy",
            "Overflow",
            "Target",
        ],
    );
}

/// No limit by span: a program of 2 GiB is read from its section table alone.
#[test]
fn relocs_of_the_widest_image_need_no_memory_for_it() {
    const LAST: u64 = (1 << 31) - 4096;
    let mut b = program(exe_with(|e| set(e, 7, uint(1 << 31))));
    b.sections[4] = Sec::segment(R | W, 16, LAST, 4096, NO_MERKLE);
    b.sections[5].stored = greedy(&[0x2000, LAST, LAST + 8])
        .iter()
        .flat_map(|w| w.to_le_bytes())
        .collect();
    let img = b.build();
    let image = Image::parse(&img, strict()).unwrap();
    let mut slots = Vec::new();
    let section = image.section(5).unwrap();
    assert_eq!(read_relocs(&image, &section, |at| slots.push(at)), Ok(3));
    assert_eq!(slots, [0x2000, LAST, LAST + 8]);
    assert!(img.len() < 64 << 10);
    // The flags a writable target needs are the SEGMENT's, not the section order's.
    let mut b = b.clone();
    b.sections[4].flags = (b.sections[4].flags & !W) | R;
    let img = b.build();
    let image = Image::parse(&img, strict()).unwrap();
    let section = image.section(5).unwrap();
    assert_eq!(
        read_relocs(&image, &section, |_| {}),
        Err(RelocsError::Target(LAST))
    );
}
