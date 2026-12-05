//! The manifest (ONBF §5, §6; the key registry, K1–K3; errata R4, R5, G1, EX3 and EX5 to EX7): the
//! `manifest` stage of `VERDICT.md` §4.7, its schema and its cross-checks X1–X4.

use crate::Refusal;
use crate::container::{Image, PAGE, flag, kind, profile, stored};
use crate::ocbor::{self, Fields, Item};
use crate::sha2::Sha256;

/// Errata G1's eleven DWARF section names.
const DWARF_NAMES: [&str; 11] = [
    ".debug_info",
    ".debug_abbrev",
    ".debug_line",
    ".debug_line_str",
    ".debug_str",
    ".debug_str_offsets",
    ".debug_addr",
    ".debug_rnglists",
    ".debug_loclists",
    ".debug_frame",
    ".debug_aranges",
];
/// K3: the CPU-feature bits the registry defines, 0–5.
const CPU_FEATURE_BITS: u64 = 0x3f;
/// Errata A32 for `boot_info_abi` and EX3 for `abi`: `major` and `minor` are each a u16.
const ABI_PART_MAX: u64 = 0xffff;
/// Errata EX3: `image_span`, and `stack`'s `reserve`, are at most 2 GiB.
const MAX_SPAN: u64 = 1 << 31;
/// Errata EX3: the program profile's keys `tls`, `deps` and `capabilities`, reserved and refused as
/// "not supported".
const RESERVED_IN_EXE: [u64; 3] = [9, 10, 11];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Toolchain {
    pub rustc: String,
    pub rustc_commit: String,
    pub llvm: String,
    pub flags_digest: Vec<u8>,
}

/// Keys 1 to 5, which KRN and EXE hold alike (errata EX7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    pub build_id: Vec<u8>,
    pub toolchain: Toolchain,
    pub cpu_features: u64,
    pub shstk: bool,
    pub ibt: bool,
    pub entry: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Krn {
    pub program: Program,
    pub boot_info_abi: (u64, u64),
}

/// Errata EX3's program profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exe {
    pub program: Program,
    pub abi: (u64, u64),
    pub image_span: u64,
    pub stack_reserve: u64,
    pub stack_commit: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sym {
    pub build_id: Vec<u8>,
    pub toolchain: Option<Toolchain>,
    pub dwarf: Vec<(u64, String)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Manifest {
    /// LIB, APP, PKG, DRV and SYS: `{0: 1}` and extensions (reading A1).
    Schema,
    Exe(Exe),
    Krn(Krn),
    Sym(Sym),
}

fn rule(ok: bool, r: &'static str) -> Result<(), Refusal> {
    if ok { Ok(()) } else { Err(Refusal(r)) }
}

/// R4: non-empty printable ASCII.
fn printable(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| (0x20..=0x7E).contains(&b))
}

fn bytes32(item: &Item) -> Result<Vec<u8>, Refusal> {
    let b = item.bytes().ok_or(Refusal("M"))?;
    rule(b.len() == 32, "M")?;
    Ok(b.to_vec())
}

fn toolchain(item: &Item) -> Result<Toolchain, Refusal> {
    // Reading A2: all four sub-keys.
    let f = Fields::check(item, &[0, 1, 2, 3], &[], "M")?;
    let rustc = f.req(0, "M")?.text().ok_or(Refusal("M"))?;
    let commit = f.req(1, "M")?.text().ok_or(Refusal("M"))?;
    let llvm = f.req(2, "M")?.text().ok_or(Refusal("M"))?;
    rule(printable(rustc) && printable(llvm), "M")?;
    rule(
        commit.len() == 40
            && commit
                .bytes()
                .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')),
        "M",
    )?;
    Ok(Toolchain {
        rustc: rustc.to_owned(),
        rustc_commit: commit.to_owned(),
        llvm: llvm.to_owned(),
        flags_digest: bytes32(f.req(3, "M")?)?,
    })
}

/// Keys 1 to 5 of a KRN's or an EXE's manifest, whose presence the caller has checked.
fn program(f: &Fields<'_>) -> Result<Program, Refusal> {
    let cpu_features = f.req(3, "M")?.uint().ok_or(Refusal("M"))?;
    rule(cpu_features & !CPU_FEATURE_BITS == 0, "M")?;
    // Reading A3: both sub-keys; `ibt` must be false.
    let cet = Fields::check(f.req(4, "M")?, &[0, 1], &[], "M")?;
    let shstk = cet.req(0, "M")?.boolean().ok_or(Refusal("M"))?;
    let ibt = cet.req(1, "M")?.boolean().ok_or(Refusal("M"))?;
    rule(!ibt, "M")?;
    Ok(Program {
        build_id: bytes32(f.req(1, "M")?)?,
        toolchain: toolchain(f.req(2, "M")?)?,
        cpu_features,
        shstk,
        ibt,
        entry: f.req(5, "M")?.uint().ok_or(Refusal("M"))?,
    })
}

/// `[major, minor]`, each a u16: KRN's key 24 (errata A32, owner item 407) and EXE's key 6 (EX3).
fn abi(item: &Item) -> Result<(u64, u64), Refusal> {
    let (major, minor) = match item.array().ok_or(Refusal("M"))? {
        [a, b] => (a.uint().ok_or(Refusal("M"))?, b.uint().ok_or(Refusal("M"))?),
        _ => return Err(Refusal("M")),
    };
    rule(major <= ABI_PART_MAX && minor <= ABI_PART_MAX, "M")?;
    Ok((major, minor))
}

/// A size of errata EX3: not zero, a multiple of 4096, and at most `max`.
fn pages(item: &Item, max: u64) -> Result<u64, Refusal> {
    let n = item.uint().ok_or(Refusal("M"))?;
    rule(n != 0 && n.is_multiple_of(PAGE) && n <= max, "M")?;
    Ok(n)
}

/// The program profile's schema (errata EX3).
fn exe(top: &Item) -> Result<Exe, Refusal> {
    // Refused apart from the unknown keys, which `check` refuses.
    let reserved = |key: &u64| RESERVED_IN_EXE.contains(key);
    let map = top.map().ok_or(Refusal("M"))?;
    rule(!map.iter().any(|(k, _)| reserved(k)), "M-not-supported")?;
    let f = Fields::check(top, &[0, 1, 2, 3, 4, 5, 6, 7, 8], &[], "M")?;
    rule(f.req(0, "M")?.uint() == Some(1), "M")?;
    // Errata EX6: as `toolchain` and `cet`, `stack` skips its keys from 1000 up.
    let stack = Fields::check(f.req(8, "M")?, &[0, 1], &[], "M")?;
    let stack_reserve = pages(stack.req(0, "M")?, MAX_SPAN)?;
    Ok(Exe {
        program: program(&f)?,
        abi: abi(f.req(6, "M")?)?,
        image_span: pages(f.req(7, "M")?, MAX_SPAN)?,
        stack_reserve,
        stack_commit: pages(stack.req(1, "M")?, stack_reserve)?,
    })
}

/// The largest manifest, in bytes (§5; VERDICT.md O9).
const MAX_MANIFEST: usize = 1 << 20;

/// The `ocbor` stage (VERDICT.md §4.6): a manifest of at most 1 MiB (O9), decoded under O1–O8.
pub(crate) fn decode(content: &[u8]) -> Result<Item, Refusal> {
    rule(content.len() <= MAX_MANIFEST, "O9")?;
    ocbor::decode(content)
}

/// The `manifest` stage's schema (VERDICT.md §4.7): the decoded manifest `top` of an image of
/// profile `p`, checked against its schema. The `ocbor` stage decoded it.
pub(crate) fn schema(top: &Item, p: u16) -> Result<Manifest, Refusal> {
    match p {
        profile::EXE => exe(top).map(Manifest::Exe),
        profile::KRN => {
            let f = Fields::check(top, &[0, 1, 2, 3, 4, 5, 24], &[], "M")?;
            rule(f.req(0, "M")?.uint() == Some(1), "M")?;
            Ok(Manifest::Krn(Krn {
                program: program(&f)?,
                boot_info_abi: abi(f.req(24, "M")?)?,
            }))
        }
        profile::SYM => {
            let f = Fields::check(top, &[0, 1, 25], &[2], "M")?;
            rule(f.req(0, "M")?.uint() == Some(1), "M")?;
            let toolchain = f.get(2).map(toolchain).transpose()?;
            let mut dwarf: Vec<(u64, String)> = Vec::new();
            for pair in f.req(25, "M")?.array().ok_or(Refusal("M"))? {
                let (index, name) = match pair.array().ok_or(Refusal("M"))? {
                    [i, n] => (i.uint().ok_or(Refusal("M"))?, n.text().ok_or(Refusal("M"))?),
                    _ => return Err(Refusal("M")),
                };
                rule(DWARF_NAMES.contains(&name), "M")?;
                if let Some((last, _)) = dwarf.last() {
                    rule(index > *last, "M")?;
                }
                rule(!dwarf.iter().any(|(_, n)| n == name), "M")?;
                dwarf.push((index, name.to_owned()));
            }
            Ok(Manifest::Sym(Sym {
                build_id: bytes32(f.req(1, "M")?)?,
                toolchain,
                dwarf,
            }))
        }
        _ => {
            let f = Fields::check(top, &[0], &[], "M")?;
            rule(f.req(0, "M")?.uint() == Some(1), "M")?;
            Ok(Manifest::Schema)
        }
    }
}

/// X1 and X2, which KRN and EXE share (readings A5 and A4; for EXE errata EX5).
fn program_cross(file: &[u8], image: &Image, program: &Program) -> Result<(), Refusal> {
    let mut h = Sha256::new();
    for s in image.sections.iter().filter(|s| s.kind == kind::SEGMENT) {
        h.update(stored(file, s)?);
    }
    rule(h.finish().as_slice() == program.build_id.as_slice(), "X1")?;
    let inside = image.sections.iter().any(|s| {
        s.kind == kind::SEGMENT
            && s.has(flag::READ | flag::EXECUTE)
            && program.entry >= s.mem_offset
            && s.mem_offset
                .checked_add(s.content_size)
                .is_some_and(|end| program.entry < end)
    });
    rule(inside, "X2")
}

/// X1–X4: the manifest checked against the section table.
pub fn cross(file: &[u8], image: &Image, manifest: &Manifest) -> Result<(), Refusal> {
    match manifest {
        Manifest::Krn(krn) => program_cross(file, image, &krn.program),
        Manifest::Exe(exe) => {
            program_cross(file, image, &exe.program)?;
            // X4 (errata EX3): the span may be larger than the last SEGMENT's end.
            let fits = image
                .sections
                .iter()
                .filter(|s| s.kind == kind::SEGMENT)
                .all(|s| {
                    s.mem_offset
                        .checked_add(s.mem_size)
                        .is_some_and(|end| end <= exe.image_span)
                });
            rule(fits, "X4")
        }
        Manifest::Sym(sym) => {
            // X3 (reading A26)
            let dwarf: Vec<u64> = image
                .sections
                .iter()
                .enumerate()
                .filter(|(_, s)| s.kind == kind::DWARF)
                .map(|(i, _)| i as u64)
                .collect();
            let named: Vec<u64> = sym.dwarf.iter().map(|(i, _)| *i).collect();
            rule(dwarf == named, "X3")
        }
        Manifest::Schema => Ok(()),
    }
}
