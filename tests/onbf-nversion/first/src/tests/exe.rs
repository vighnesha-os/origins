//! EXE images, which VERDICT's version 2 compares (TASKS item 238): made here by ONBF §4's
//! offsets, apart from the packer. The other tests read them too.

use super::*;

/// A SEGMENT's flags with REQUIRED, MAPPABLE and READ.
const READ: u32 = 0x01 | 0x02 | 0x04;
pub(super) const RX: u32 = READ | 0x10;
pub(super) const RW: u32 = READ | 0x08;

/// One SEGMENT: its flags, `mem_offset`, `mem_size` and content.
type Segment = (u32, u64, u64, Vec<u8>);

/// An EXE image to write.
#[derive(Clone)]
pub(super) struct Exe {
    pub(super) segments: Vec<Segment>,
    /// RELOCS' content. No section for none.
    pub(super) relocs: Vec<u8>,
    /// The manifest's keys with their encoded values. Key 1 is the image's own build ID where it
    /// is not here.
    pub(super) keys: BTreeMap<u64, Vec<u8>>,
    /// A section of this kind at the end, with 8 bytes of content.
    pub(super) extra: Option<u32>,
}

/// An encoded unsigned integer.
pub(super) fn uint(n: u64) -> Vec<u8> {
    let mut out = Vec::new();
    head(&mut out, 0, n);
    out
}

/// An encoded map of `pairs`, whose keys ascend.
fn map<'a>(pairs: impl ExactSizeIterator<Item = (u64, &'a [u8])>) -> Vec<u8> {
    let mut out = Vec::new();
    head(&mut out, 5, pairs.len() as u64);
    for (key, value) in pairs {
        head(&mut out, 0, key);
        out.extend_from_slice(value);
    }
    out
}

fn stack(reserve: u64, commit: u64) -> Vec<u8> {
    let (reserve, commit) = (uint(reserve), uint(commit));
    map([(0, &reserve[..]), (1, &commit[..])].into_iter())
}

pub(super) fn words(words: &[u64]) -> Vec<u8> {
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

impl Exe {
    /// Code at 0x1000, where it starts, and data at 0x2000 with 64 bytes of content.
    pub(super) fn new() -> Self {
        let (mut rustc, mut commit, mut llvm, mut flags) = (vec![], vec![], vec![], vec![]);
        text(&mut rustc, "1.100.0");
        text(&mut commit, &"ab".repeat(20));
        text(&mut llvm, "23.1.2");
        bytes(&mut flags, &[0x44; 32]);
        let toolchain = [(0, &rustc), (1, &commit), (2, &llvm), (3, &flags)];
        let toolchain = map(toolchain.into_iter().map(|(k, v)| (k, &v[..])));
        Self {
            segments: vec![
                (RX, 0x1000, 0x1000, vec![0xCC; 4096]),
                (RW, 0x2000, 0x2000, vec![0; 64]),
            ],
            relocs: Vec::new(),
            keys: BTreeMap::from([
                (0, uint(1)),
                (2, toolchain),
                (3, uint(0x21)),
                (4, vec![0xA2, 0x00, 0xF5, 0x01, 0xF4]),
                (5, uint(0x1010)),
                (6, vec![0x82, 0x00, 0x07]),
                (7, uint(0x4000)),
                (8, stack(0x10_0000, 0x4000)),
            ]),
            extra: None,
        }
    }

    pub(super) fn relocs(mut self, relocs: &[u64]) -> Self {
        self.relocs = words(relocs);
        self
    }

    pub(super) fn key(mut self, key: u64, value: Vec<u8>) -> Self {
        self.keys.insert(key, value);
        self
    }

    /// The manifest's encoding.
    pub(super) fn manifest(&self) -> Vec<u8> {
        let mut h = Sha256::new();
        for (.., content) in &self.segments {
            h.update(content);
        }
        let mut keys = self.keys.clone();
        keys.entry(1).or_insert_with(|| {
            let mut id = Vec::new();
            bytes(&mut id, &h.finalize());
            id
        });
        map(keys.iter().map(|(k, v)| (*k, &v[..])))
    }

    /// The unsigned image: MANIFEST, the SEGMENTs, RELOCS, the extra section.
    pub(super) fn image(&self) -> Vec<u8> {
        // (kind, flags, mem_offset, mem_size, integrity, content)
        let mut sections = vec![(0x01u32, 0x01u32, 0, None, 0u8, self.manifest())];
        for (flags, rva, size, content) in &self.segments {
            sections.push((0x10, *flags, *rva, Some(*size), 1, content.clone()));
        }
        if !self.relocs.is_empty() {
            sections.push((0x11, 0x01, 0, None, 0, self.relocs.clone()));
        }
        if let Some(kind) = self.extra {
            sections.push((kind, 0x01, 0, None, 0, vec![0; 8]));
        }
        let table_end = 128 + 128 * sections.len();
        let mut img = vec![0u8; table_end];
        img[0..8].copy_from_slice(&onbf_format::MAGIC);
        img[8..10].copy_from_slice(&1u16.to_le_bytes());
        img[12..14].copy_from_slice(&1u16.to_le_bytes());
        img[14..16].copy_from_slice(&128u16.to_le_bytes());
        img[20..24].copy_from_slice(&(sections.len() as u32).to_le_bytes());
        img[24..32].copy_from_slice(&128u64.to_le_bytes());
        img[112..114].copy_from_slice(&1u16.to_le_bytes());
        for (i, (kind, flags, mem_offset, mem_size, integrity, content)) in
            sections.into_iter().enumerate()
        {
            let align = if i == 0 || kind == 0x10 { 4096 } else { 8 };
            let offset = img.len().next_multiple_of(align);
            img.resize(offset, 0);
            img.extend_from_slice(&content);
            let size = content.len() as u64;
            assert!(integrity == 0 || size <= 4096, "no hash blocks are written");
            let digest = match integrity {
                0 => Sha256::digest(&content),
                _ => onbf_merkle::root(&content).unwrap(),
            };
            let e = 128 + 128 * i;
            img[e..e + 4].copy_from_slice(&kind.to_le_bytes());
            img[e + 4..e + 8].copy_from_slice(&flags.to_le_bytes());
            for (at, value) in [
                (8, offset as u64),
                (16, size),
                (24, size),
                (32, mem_offset),
                (40, mem_size.unwrap_or(size)),
            ] {
                img[e + at..e + at + 8].copy_from_slice(&value.to_le_bytes());
            }
            img[e + 49] = integrity;
            img[e + 52..e + 56].copy_from_slice(&NO_MERKLE.to_le_bytes());
            img[e + 64..e + 96].copy_from_slice(&digest);
        }
        reseal_header(&mut img);
        img
    }
}

/// The EXE images that the other tests read with the committed inputs. All are accepted.
pub(super) fn images() -> Vec<(String, Vec<u8>)> {
    let plain = Exe::new();
    let relocs = plain.clone().relocs(&[0x2000, 0b1011]);
    let mut wide = plain.clone().relocs(&[0x7FFF_E000]);
    // Two gibibytes of address space, which no reader's memory holds.
    wide.segments.push((RW, 0x7FFF_E000, 0x2000, vec![0x55; 8]));
    let wide = wide.key(7, uint(1 << 31));
    let roomy = plain.clone().key(7, uint(0x10_0000));
    let extended = plain.clone().key(1000, uint(7));
    let mut out = Vec::new();
    for (name, exe) in [
        ("plain", &plain),
        ("relocs", &relocs),
        ("wide", &wide),
        ("roomy", &roomy),
        ("extended", &extended),
    ] {
        out.push((format!("exe/{name}"), exe.image()));
    }
    let signed = |roles: &[u64]| {
        let img = relocs.image();
        let entries: Vec<_> = roles
            .iter()
            .map(|&role| sig_entry_for(1, role, 0x11, 0, &img[48..112]))
            .collect();
        with_block(&img, &sig_block(&entries))
    };
    out.push(("exe/signed".into(), signed(&[6])));
    // No stage ties an EXE to a role: which one an image needs is its verifier's (VERDICT B6).
    out.push((
        "exe/signed-in-every-role".into(),
        signed(&[1, 2, 3, 4, 5, 6]),
    ));
    out
}

#[test]
fn the_images_are_accepted_and_every_stage_is_rendered() {
    for (name, img) in images() {
        let text = render(&img, "image");
        assert!(text.ends_with("result accepted\nend\n"), "{name}:\n{text}");
        for stage in ["manifest", "relocs"] {
            assert!(
                !text.contains(&format!("\n{stage} unimplemented\n")),
                "{name}:\n{text}"
            );
        }
        assert_eq!(
            line(&text, "relocs ok ").is_some(),
            !["exe/plain", "exe/roomy", "exe/extended"].contains(&name.as_str()),
            "{name}"
        );
    }
}

#[test]
fn the_line_is_verdict_s() {
    let exe = Exe::new();
    let mut h = Sha256::new();
    h.update(&[0xCC; 4096]);
    h.update(&[0; 64]);
    let want = format!(
        "manifest ok schema=1 build_id={} rustc={} rustc_commit={} llvm={} flags_digest={} cpu_features=33 shstk=1 ibt=0 entry=4112 abi=0,7 image_span=16384 stack_reserve=1048576 stack_commit=16384",
        hex(&h.finalize()),
        hex(b"1.100.0"),
        hex("ab".repeat(20).as_bytes()),
        hex(b"23.1.2"),
        hex(&[0x44; 32]),
    );
    let text = render(&exe.image(), "image");
    assert_eq!(line(&text, "manifest "), Some(want.as_str()));
    let text = render(&exe.manifest(), "manifest-1");
    assert_eq!(line(&text, "manifest "), Some(want.as_str()));
}

#[test]
fn the_cross_checks_refuse_at_the_manifest_stage() {
    let id = |byte| {
        let mut id = Vec::new();
        bytes(&mut id, &[byte; 32]);
        id
    };
    for (what, exe) in [
        ("X1: another build ID", Exe::new().key(1, id(7))),
        ("X2: the entry in data", Exe::new().key(5, uint(0x2000))),
        (
            "X2: the entry past the code",
            Exe::new().key(5, uint(0x2FFF)),
        ),
        (
            "X4: a segment past the span",
            Exe::new().key(7, uint(0x3000)),
        ),
    ] {
        refused_at(&exe.image(), "manifest");
        // Each is a check of the manifest against its image: alone, the manifest is good.
        let text = render(&exe.manifest(), "manifest-1");
        assert!(text.ends_with("result accepted\nend\n"), "{what}:\n{text}");
    }
    // X1 reads the contents in table order, not their sum: the same bytes the other way round.
    let mut swapped = Exe::new();
    swapped.segments[1].3 = vec![1; 64];
    let img = swapped.image();
    let own = map_value(&swapped.manifest(), 1).unwrap();
    let mut other = Exe::new();
    other.segments[1].3 = vec![2; 64];
    let value = swapped.manifest()[own.0..own.0 + own.1].to_vec();
    refused_at(&other.key(1, value).image(), "manifest");
    assert!(render(&img, "image").ends_with("result accepted\nend\n"));
}

#[test]
fn the_schema_refuses_at_the_manifest_stage() {
    let good = Exe::new();
    let refused = |exe: &Exe, what: &str| {
        refused_at(&exe.image(), "manifest");
        let text = render(&exe.manifest(), "manifest-1");
        assert!(text.contains("\nmanifest refused\n"), "{what}:\n{text}");
    };
    for key in 0..=8 {
        let mut exe = good.clone();
        if key == 1 {
            continue; // Written by `manifest` itself where it is missing.
        }
        exe.keys.remove(&key);
        refused(&exe, &format!("without key {key}"));
    }
    // Keys 9 to 11 are not supported yet, and the others are nothing's.
    for key in [9, 10, 11, 12, 23, 24, 25, 999] {
        refused(&good.clone().key(key, uint(1)), &format!("key {key}"));
    }
    for (what, key, value) in [
        ("abi of one", 6, vec![0x81, 0x00]),
        ("abi over 16 bits", 6, vec![0x82, 0x00, 0x1A, 0, 1, 0, 0]),
        ("a span of 0", 7, uint(0)),
        ("a span that is no page", 7, uint(0x4800)),
        ("a span over 2 GiB", 7, uint((1 << 31) + 4096)),
        ("more committed than reserved", 8, stack(0x4000, 0x5000)),
        ("nothing committed", 8, stack(0x4000, 0)),
        ("a stack that is no page", 8, stack(0x4001, 0x4000)),
        ("a stack over 2 GiB", 8, stack((1 << 31) + 4096, 4096)),
        ("ibt", 4, vec![0xA2, 0x00, 0xF5, 0x01, 0xF5]),
    ] {
        refused(&good.clone().key(key, value), what);
    }
}

#[test]
fn a_section_kind_with_no_layout_yet_is_refused_in_the_structure() {
    // STRINGS, RESOURCES, IMPORTS, TLS, UNWIND and DEBUG_LINK (errata EX3), and EXPORTS, which no
    // EXE has.
    for kind in [0x02, 0x03, 0x12, 0x14, 0x15, 0xF1, 0x13] {
        let mut exe = Exe::new();
        exe.extra = Some(kind);
        refused_at(&exe.image(), "structure");
    }
}

#[test]
fn a_program_s_role_has_its_own_suite_and_no_place_in_a_kernel() {
    let img = Exe::new().image();
    let digest = &img[48..112];
    let good = sig_entry_for(1, 6, 0x11, 0, digest);
    let text = render(&sig_block(std::slice::from_ref(&good)), "sigblock");
    assert!(text.contains("\nentry 0 role=6 suite=2 "), "{text}");
    // Suite 1 in role 6: the value under key 2, after the map's head, key 1 and its value.
    let mut wrong = good;
    assert_eq!(wrong[3..5], [0x02, 0x02]);
    wrong[4] = 0x01;
    refused_at(&with_block(&img, &sig_block(&[wrong])), "sigblock");
    // A role past the last.
    let past = sig_entry_for(1, 7, 0x11, 0, digest);
    refused_at(&with_block(&img, &sig_block(&[past])), "sigblock");
    // A kernel signed in a program's role (V2).
    let kernel = &base_images()[0];
    let block = sig_block(&[sig_entry(6, 0x11, 0, &kernel[48..112])]);
    refused_at(&with_block(kernel, &block), "sigblock");
}

/// VERDICT §4.8's rules, each broken alone in an EXE. The data has 64 bytes at 0x2000: eight slots.
#[test]
fn relocs_rules_refuse_at_the_relocs_stage() {
    let with = |list: &[u64]| Exe::new().relocs(list);
    for good in [&[0x2000][..], &[0x2000, 0b1111_1111], &[0x2038]] {
        let text = render(&with(good).image(), "image");
        assert!(line(&text, "relocs ok ").is_some(), "{good:x?}:\n{text}");
    }
    let mut short = with(&[0x2000]);
    short.relocs.truncate(7);
    refused_at(&short.image(), "relocs");
    for (rule, list) in [
        ("R2: a bitmap first", &[0b11][..]),
        ("R3: an address that is no multiple of 8", &[0x2004]),
        ("R4: going back", &[0x2008, 0x2000]),
        ("R4: the same slot twice", &[0x2000, 0x2000]),
        ("R5: an empty bitmap", &[0x2000, 1]),
        ("R5: an address a bitmap covers", &[0x2000, 0x2008]),
        ("R6: in the code", &[0x1000]),
        ("R6: in the zero-filled tail", &[0x2040]),
        ("R6: in no segment", &[0x9000]),
        ("R6: through a bitmap", &[0x2038, 0b11]),
        ("R3: past the last address", &[0xFFFF_FFFF_FFFF_FFF8, 0b11]),
    ] {
        println!("{rule}");
        refused_at(&with(list).image(), "relocs");
    }
}

/// U3 has no EXE in it: the same 32 MiB that stops a kernel's placement does not stop this.
#[test]
fn no_span_stops_an_exe_s_relocations() {
    for end in [PLACEMENT_CAP, PLACEMENT_CAP + 4096, 1 << 31] {
        let mut exe = Exe::new().relocs(&[0x2000]).key(7, uint(end));
        exe.segments[1].2 = end - 0x2000;
        let text = render(&exe.image(), "image");
        assert!(
            line(&text, "relocs ok slots=1 ").is_some(),
            "{end}:\n{text}"
        );
    }
}
