//! The container (ONBF §4.1–§4.5): the `structure` and `digest` stages of `VERDICT.md` §4.1 and
//! §4.2. Everything here reads the header, the section table, the padding and the file's length,
//! and nothing else (ONBF-R1).

use crate::Refusal;
use crate::bytes::{align_up, array, le16, le32, le64, range, u8_at};
use crate::merkle;
use crate::sha2::sha512;

/// The profile IDs of §1.
pub mod profile {
    pub const EXE: u16 = 1;
    pub const LIB: u16 = 2;
    pub const APP: u16 = 3;
    pub const PKG: u16 = 4;
    pub const DRV: u16 = 5;
    pub const KRN: u16 = 6;
    pub const SYS: u16 = 7;
    pub const SYM: u16 = 8;
}

/// The section kinds of §4.4, with errata G1's DWARF.
pub mod kind {
    pub const MANIFEST: u32 = 0x0001;
    pub const STRINGS: u32 = 0x0002;
    pub const RESOURCES: u32 = 0x0003;
    pub const SEGMENT: u32 = 0x0010;
    pub const RELOCS: u32 = 0x0011;
    pub const IMPORTS: u32 = 0x0012;
    pub const EXPORTS: u32 = 0x0013;
    pub const TLS: u32 = 0x0014;
    pub const UNWIND: u32 = 0x0015;
    pub const IMAGE_FS: u32 = 0x0020;
    pub const PAYLOAD: u32 = 0x0030;
    pub const FIRMWARE: u32 = 0x0040;
    pub const MERKLE: u32 = 0x00F0;
    pub const DEBUG_LINK: u32 = 0x00F1;
    pub const DWARF: u32 = 0x00F2;
}

/// The section flags of §4.3.
pub mod flag {
    pub const REQUIRED: u32 = 1 << 0;
    pub const MAPPABLE: u32 = 1 << 1;
    pub const READ: u32 = 1 << 2;
    pub const WRITE: u32 = 1 << 3;
    pub const EXECUTE: u32 = 1 << 4;
    pub const RELRO: u32 = 1 << 5;
    pub const ALL: u32 = REQUIRED | MAPPABLE | READ | WRITE | EXECUTE | RELRO;
    pub const PERMISSIONS: u32 = READ | WRITE | EXECUTE | RELRO;
}

pub const MAGIC: [u8; 8] = [0x89, 0x4F, 0x4E, 0x42, 0x46, 0x0D, 0x0A, 0x1A];
pub const HEADER_SIZE: u64 = 128;
pub const ENTRY_SIZE: u64 = 128;
pub const PAGE: u64 = 4096;
/// `merkle_index` when no MERKLE section is named.
pub const NO_MERKLE: u32 = 0xFFFF_FFFF;
const MIB: u64 = 1 << 20;
/// Appendix A: a section's content is at most 1 TiB.
const MAX_CONTENT: u64 = 1 << 40;
/// The 2 GiB image span of EXE, LIB and KRN (§6.1; G4).
const SPAN: u64 = 1 << 31;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    pub minor: u16,
    pub profile: u16,
    pub section_count: u32,
    pub sig_offset: u64,
    pub sig_size: u64,
    pub content_digest: [u8; 64],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    pub kind: u32,
    pub flags: u32,
    pub file_offset: u64,
    pub stored_size: u64,
    pub content_size: u64,
    pub mem_offset: u64,
    pub mem_size: u64,
    pub compression: u8,
    pub integrity: u8,
    pub merkle_index: u32,
    pub digest: [u8; 32],
}

impl Section {
    pub fn has(&self, f: u32) -> bool {
        self.flags & f == f
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    pub header: Header,
    pub sections: Vec<Section>,
}

/// The kinds errata EX3 refuses in an EXE as "not supported": their bytes are not defined. EXPORTS
/// is one of them, though §4.4's Profiles column gives it to LIB and KRN alone (A12).
const NOT_YET_IN_EXE: [u32; 7] = [
    kind::STRINGS,
    kind::RESOURCES,
    kind::IMPORTS,
    kind::EXPORTS,
    kind::TLS,
    kind::UNWIND,
    kind::DEBUG_LINK,
];

/// Whether `kind` is a known kind, and if so whether §4.4's column lets `profile` hold it (E1;
/// reading A12). [`NOT_YET_IN_EXE`] is checked before it.
fn allowed(kind: u32, p: u16) -> Option<bool> {
    use profile::*;
    Some(match kind {
        kind::MANIFEST | kind::MERKLE => true,
        kind::STRINGS | kind::RESOURCES => matches!(p, EXE | APP | PKG | DRV),
        kind::SEGMENT | kind::RELOCS | kind::UNWIND | kind::DEBUG_LINK => {
            matches!(p, EXE | LIB | KRN)
        }
        kind::IMPORTS | kind::TLS => matches!(p, EXE | LIB),
        kind::EXPORTS => matches!(p, LIB | KRN),
        kind::IMAGE_FS => matches!(p, APP | DRV),
        kind::PAYLOAD => p == PKG,
        kind::FIRMWARE => p == DRV,
        kind::DWARF => p == SYM,
        _ => return None,
    })
}

/// Kinds a table may hold at most once (T3; reading A25). MANIFEST's "exactly one" is T1.
const SINGLE: [u32; 9] = [
    kind::STRINGS,
    kind::RESOURCES,
    kind::RELOCS,
    kind::IMPORTS,
    kind::EXPORTS,
    kind::TLS,
    kind::UNWIND,
    kind::IMAGE_FS,
    kind::DEBUG_LINK,
];

fn rule(ok: bool, r: &'static str) -> Result<(), Refusal> {
    if ok { Ok(()) } else { Err(Refusal(r)) }
}

/// The `structure` stage (VERDICT.md §4.1).
pub fn parse(file: &[u8], nested: bool) -> Result<Image, Refusal> {
    let header = header(file)?;
    let count = u64::from(header.section_count);
    let table_end = ENTRY_SIZE
        .checked_mul(count)
        .and_then(|t| t.checked_add(HEADER_SIZE))
        .ok_or(Refusal("H5"))?;
    rule(table_end <= file.len() as u64, "H5")?;

    let mut sections = Vec::new();
    for i in 0..count {
        let off = ENTRY_SIZE
            .checked_mul(i)
            .and_then(|o| o.checked_add(HEADER_SIZE))
            .ok_or(Refusal("H5"))?;
        let raw = range(file, off, ENTRY_SIZE, "H5")?;
        sections.push(entry(raw, header.profile, nested)?);
    }
    table(&header, &sections)?;
    layout(file, &header, &sections, table_end)?;
    Ok(Image { header, sections })
}

fn header(file: &[u8]) -> Result<Header, Refusal> {
    // H1
    let magic: [u8; 8] = array(file, 0, "H1")?;
    rule(file.len() >= 128 && magic == MAGIC, "H1")?;
    // H2: any minor under major 1 (C5).
    rule(le16(file, 8, "H1")? == 1, "H2")?;
    let minor = le16(file, 10, "H1")?;
    // H3
    let profile = le16(file, 12, "H1")?;
    rule((1..=8).contains(&profile), "H3")?;
    // H4
    rule(le16(file, 14, "H1")? == 128, "H4")?;
    rule(le32(file, 16, "H1")? == 0, "H4")?;
    rule(le64(file, 24, "H1")? == 128, "H4")?;
    rule(le16(file, 112, "H1")? == 1, "H4")?;
    let reserved: [u8; 14] = array(file, 114, "H1")?;
    rule(reserved == [0; 14], "H4")?;
    // H5
    let section_count = le32(file, 20, "H1")?;
    rule((1..=256).contains(&section_count), "H5")?;
    // H6 (C4)
    let sig_offset = le64(file, 32, "H1")?;
    let sig_size = le64(file, 40, "H1")?;
    if sig_offset == 0 {
        rule(sig_size == 0, "H6")?;
    } else {
        rule((1..=MIB).contains(&sig_size), "H6")?;
    }
    let content_digest: [u8; 64] = array(file, 48, "H1")?;
    Ok(Header {
        minor,
        profile,
        section_count,
        sig_offset,
        sig_size,
        content_digest,
    })
}

fn entry(raw: &[u8], p: u16, nested: bool) -> Result<Section, Refusal> {
    let s = Section {
        kind: le32(raw, 0, "H5")?,
        flags: le32(raw, 4, "H5")?,
        file_offset: le64(raw, 8, "H5")?,
        stored_size: le64(raw, 16, "H5")?,
        content_size: le64(raw, 24, "H5")?,
        mem_offset: le64(raw, 32, "H5")?,
        mem_size: le64(raw, 40, "H5")?,
        compression: u8_at(raw, 48, "H5")?,
        integrity: u8_at(raw, 49, "H5")?,
        merkle_index: le32(raw, 52, "H5")?,
        digest: array(raw, 64, "H5")?,
    };
    // E11
    rule(le16(raw, 50, "H5")? == 0, "E11")?;
    rule(le64(raw, 56, "H5")? == 0, "E11")?;
    let tail: [u8; 32] = array(raw, 96, "H5")?;
    rule(tail == [0; 32], "E11")?;
    // E1 (errata EX3; C13; reading A12)
    rule(
        p != profile::EXE || !NOT_YET_IN_EXE.contains(&s.kind),
        "E1-not-supported",
    )?;
    rule(allowed(s.kind, p).ok_or(Refusal("E1"))?, "E1")?;
    // E2 (G5)
    rule(s.flags & !flag::ALL == 0, "E2")?;
    rule(s.has(flag::REQUIRED), "E2")?;
    rule(!s.has(flag::WRITE | flag::EXECUTE), "E2")?;
    // E3 (C6, §6.1; reading A22)
    let perms = s.flags & flag::PERMISSIONS;
    let segment = s.kind == kind::SEGMENT;
    let mappable = s.has(flag::MAPPABLE);
    if segment {
        rule(mappable, "E3")?;
        let r = flag::READ;
        let rw = flag::READ | flag::WRITE;
        rule(
            [r, rw, rw | flag::RELRO, r | flag::EXECUTE].contains(&perms),
            "E3",
        )?;
    } else {
        rule(perms == 0, "E3")?;
    }
    // E4 (reading A21)
    rule(!mappable || segment || s.kind == kind::IMAGE_FS, "E4")?;
    // E5 (§4.3, C9, C12)
    match s.compression {
        0 => rule(s.stored_size == s.content_size, "E5")?,
        1 => {
            rule(
                !mappable && s.kind != kind::MANIFEST && s.kind != kind::MERKLE,
                "E5",
            )?;
            rule(s.stored_size >= 1, "E5")?;
        }
        _ => return Err(Refusal("E5")),
    }
    // E6 (C14)
    if s.content_size == 0 {
        rule(segment && s.mem_size > 0, "E6")?;
    }
    // E7 (Appendix A, C12)
    rule(s.content_size <= MAX_CONTENT, "E7")?;
    if s.kind == kind::MANIFEST {
        rule(s.content_size <= MIB, "E7")?;
    }
    // E8 (C7, G4; reading A20)
    if segment {
        rule(
            s.mem_offset.is_multiple_of(PAGE) && s.mem_size.is_multiple_of(PAGE),
            "E8",
        )?;
        rule(s.mem_size >= s.content_size, "E8")?;
        rule(s.mem_offset.checked_add(s.mem_size).is_some(), "E8")?;
    } else {
        rule(s.mem_offset == 0 && s.mem_size == s.content_size, "E8")?;
    }
    // E9 (C8, C9, C11, C12; reading A15)
    let zero_digest = s.digest == [0; 32];
    match s.integrity {
        0 | 1 => {}
        2 => rule(zero_digest, "E9")?,
        3 => rule(nested && zero_digest, "E9")?,
        _ => return Err(Refusal("E9")),
    }
    if mappable {
        rule(matches!(s.integrity, 1 | 3), "E9")?;
    }
    if s.kind == kind::MANIFEST {
        rule(s.integrity == 0, "E9")?;
    }
    rule((s.kind == kind::MERKLE) == (s.integrity == 2), "E9")?;
    // E10, the part this entry can check alone (reading A19); the rest is in `table`.
    if s.integrity != 1 {
        rule(s.merkle_index == NO_MERKLE, "E10")?;
    }
    Ok(s)
}

/// The rules across the table: E10's references, T1–T3.
fn table(header: &Header, sections: &[Section]) -> Result<(), Refusal> {
    // E10 (C9, C10; reading A13)
    let mut named = vec![0u32; sections.len()];
    for s in sections.iter().filter(|s| s.integrity == 1) {
        let (_, blocks) = merkle::shape(s.content_size);
        if blocks == 0 {
            rule(s.merkle_index == NO_MERKLE, "E10")?;
            continue;
        }
        let index = usize::try_from(s.merkle_index).map_err(|_| Refusal("E10"))?;
        let target = sections.get(index).ok_or(Refusal("E10"))?;
        rule(target.kind == kind::MERKLE, "E10")?;
        let size = blocks
            .checked_mul(merkle::BLOCK as u64)
            .ok_or(Refusal("E10"))?;
        rule(target.stored_size == size, "E10")?;
        if let Some(n) = named.get_mut(index) {
            *n = n.saturating_add(1);
        }
    }
    for (s, n) in sections.iter().zip(&named) {
        if s.kind == kind::MERKLE {
            rule(*n == 1, "E10")?;
        }
    }
    // T1
    rule(
        sections.iter().filter(|s| s.kind == kind::MANIFEST).count() == 1,
        "T1",
    )?;
    // T2 (G4, §6.1; reading A11)
    let p = header.profile;
    let mut segments = 0usize;
    let mut previous_end = 0u64;
    for s in sections.iter().filter(|s| s.kind == kind::SEGMENT) {
        let end = s.mem_offset.checked_add(s.mem_size).ok_or(Refusal("T2"))?;
        if segments > 0 {
            rule(s.mem_offset >= previous_end, "T2")?;
        }
        if matches!(p, profile::EXE | profile::LIB | profile::KRN) {
            rule(end <= SPAN, "T2")?;
        }
        previous_end = end;
        segments = segments.saturating_add(1);
    }
    match p {
        profile::EXE | profile::LIB => rule((1..=16).contains(&segments), "T2-count")?,
        // Named apart from EXE's and LIB's count: KRN's lower bound is reading A11, not a clause.
        profile::KRN => rule(segments >= 1, "T2-krn")?,
        _ => {}
    }
    // T3 (reading A25)
    for k in SINGLE {
        rule(sections.iter().filter(|s| s.kind == k).count() <= 1, "T3")?;
    }
    Ok(())
}

/// L1–L5 (C1–C3; reading A23).
fn layout(
    file: &[u8],
    header: &Header,
    sections: &[Section],
    table_end: u64,
) -> Result<(), Refusal> {
    let mut cursor = table_end;
    for (i, s) in sections.iter().enumerate() {
        let align = if i == 0 || s.has(flag::MAPPABLE) {
            PAGE
        } else {
            8
        };
        let expected = align_up(cursor, align).ok_or(Refusal("L2"))?;
        rule(s.file_offset == expected, if i == 0 { "L1" } else { "L2" })?;
        zeros(file, cursor, expected)?;
        cursor = s
            .file_offset
            .checked_add(s.stored_size)
            .ok_or(Refusal("L2"))?;
        rule(cursor <= file.len() as u64, "L2")?;
    }
    let len = file.len() as u64;
    if header.sig_offset == 0 {
        rule(cursor == len, "L4")?;
    } else {
        let expected = align_up(cursor, 8).ok_or(Refusal("L3"))?;
        rule(header.sig_offset == expected, "L3")?;
        rule(expected <= len, "L3")?;
        zeros(file, cursor, expected)?;
        rule(
            header.sig_offset.checked_add(header.sig_size) == Some(len),
            "L3",
        )?;
    }
    Ok(())
}

/// L5 (C2): every byte in `[from, to)` is zero.
fn zeros(file: &[u8], from: u64, to: u64) -> Result<(), Refusal> {
    let len = to.checked_sub(from).ok_or(Refusal("L5"))?;
    let gap = range(file, from, len, "L5")?;
    rule(gap.iter().all(|b| *b == 0), "L5")
}

/// The `digest` stage (VERDICT.md §4.2, ONBF §4.5).
pub fn digest_matches(file: &[u8], image: &Image) -> Result<bool, Refusal> {
    let count = u64::from(image.header.section_count);
    let table_len = ENTRY_SIZE.checked_mul(count).ok_or(Refusal("D1"))?;
    let first = range(file, 0, 32, "D1")?;
    let second = range(file, 112, 16, "D1")?;
    let table = range(file, HEADER_SIZE, table_len, "D1")?;
    Ok(sha512(&[first, second, table]) == image.header.content_digest)
}

/// A section's stored bytes.
pub fn stored<'a>(file: &'a [u8], s: &Section) -> Result<&'a [u8], Refusal> {
    range(file, s.file_offset, s.stored_size, "L2")
}
