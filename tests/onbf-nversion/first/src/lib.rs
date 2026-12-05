//! `onbf-first`: the first side of ONBF's N-version check (ONBF §13 item 6; TASKS item 164).
//!
//! [`render`] writes what the first implementation makes of an input, in the text that
//! `tests/onbf-nversion/VERDICT.md` defines. The first implementation is `onbf-format`, with
//! `onbf-merkle`, `onbf-verify` and `origin-crypto`, and for a KRN image's relocations the loader's
//! placement of them (`origin-boot-uefi`, host build). An EXE's are read by `onbf-format` itself.
//!
//! Each stage line comes only from the first implementation's own calls. This crate adds no
//! check and drops none. What it computes itself is the text, the SHA-256 and SHA-512 digests a
//! line names (with `origin-crypto`), and which stages are skipped after a refusal. A stage the
//! first implementation cannot judge apart from another is `unimplemented`, only in VERDICT
//! §3.3's cases U1 to U3.
//!
//! No reason for a refusal is ever written: the text carries no error of the first
//! implementation.
#![forbid(unsafe_code)]
#![cfg_attr(
    not(test),
    deny(
        clippy::panic,
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects,
        clippy::unreachable,
        clippy::todo,
        clippy::unimplemented,
        clippy::cast_possible_truncation
    )
)]

use core::fmt::Write as _;

use onbf_format::signature::{Entry, SignatureBlock};
use onbf_format::{
    Compression, ExeManifest, Image, Integrity, Kind, KrnManifest, NO_MERKLE, ParseOptions,
    Profile, Section, Toolchain, ocbor, read_relocs,
};
use onbf_verify::{BlockError, verify_krn_block};
use origin_boot_uefi::place;
use origin_crypto::{Sha256, Sha512};

/// A KRN image whose segments span more than this many bytes is not placed, so its `relocs`
/// stage is `unimplemented` (VERDICT §3.3, case U3): 32 MiB.
pub const PLACEMENT_CAP: u64 = 1 << 25;

/// The two bases the image is placed at. The loader adds the base to each slot, so a slot is
/// a word whose value differs by one between the two placements, and a word that differs by
/// `k` was relocated `k` times. The loader accepts any base: it only adds it.
const BASES: [u64; 2] = [0, 1];

/// Renders the first implementation's verdict on `input`, read in `mode` (VERDICT §2.1).
pub fn render(input: &[u8], mode: &str) -> String {
    let Some(parsed) = Mode::parse(mode) else {
        return String::from("mode unknown\n");
    };
    let mut v = Verdict::new(mode);
    match parsed {
        Mode::Image => image(&mut v, input, false),
        Mode::Nested => image(&mut v, input, true),
        Mode::Manifest(profile) => {
            v.stage("ocbor", || ocbor_stage(input));
            v.stage("manifest", || manifest_stage(input, profile, None));
        }
        Mode::Sigblock => v.stage("sigblock", || sigblock_stage(input, None)),
        Mode::Merkle => v.stage("merkle", || merkle_stage(input)),
    }
    v.finish()
}

#[derive(Clone, Copy)]
enum Mode {
    Image,
    Nested,
    /// `manifest-P`, with P from 1 to 8.
    Manifest(u16),
    Sigblock,
    Merkle,
}

impl Mode {
    fn parse(mode: &str) -> Option<Self> {
        Some(match mode {
            "image" => Self::Image,
            "nested" => Self::Nested,
            "sigblock" => Self::Sigblock,
            "merkle" => Self::Merkle,
            _ => {
                let p = mode.strip_prefix("manifest-")?;
                let digit = match p.as_bytes() {
                    [d @ b'1'..=b'8'] => *d,
                    _ => return None,
                };
                Self::Manifest(u16::from(digit.wrapping_sub(b'0')))
            }
        })
    }
}

/// What a stage found (VERDICT §3.1).
enum Outcome {
    /// Every check passed: the text after `ok` (each field with its leading space) and the
    /// stage's detail lines.
    Ok(String, Vec<String>),
    None,
    Unchecked,
    Refused,
    Unimplemented,
}

impl Outcome {
    fn ok() -> Self {
        Self::Ok(String::new(), Vec::new())
    }
}

/// The verdict being written, and whether an earlier stage refused.
struct Verdict {
    out: String,
    refused: bool,
}

impl Verdict {
    fn new(mode: &str) -> Self {
        let mut out = String::from("onbf-verdict 1\n");
        let _ = writeln!(out, "mode {mode}");
        Self {
            out,
            refused: false,
        }
    }

    /// Writes one stage's line and detail lines. After a refusal, a stage does not run and is
    /// `skipped`.
    fn stage(&mut self, name: &str, run: impl FnOnce() -> Outcome) {
        if self.refused {
            let _ = writeln!(self.out, "{name} skipped");
            return;
        }
        match run() {
            Outcome::Ok(fields, details) => {
                let _ = writeln!(self.out, "{name} ok{fields}");
                for line in details {
                    let _ = writeln!(self.out, "{line}");
                }
            }
            Outcome::None => {
                let _ = writeln!(self.out, "{name} none");
            }
            Outcome::Unchecked => {
                let _ = writeln!(self.out, "{name} unchecked");
            }
            Outcome::Unimplemented => {
                let _ = writeln!(self.out, "{name} unimplemented");
            }
            Outcome::Refused => {
                let _ = writeln!(self.out, "{name} refused");
                self.refused = true;
            }
        }
    }

    /// The `result` line, under the coordinating session's ruling Q9: `accepted` exactly when
    /// no stage was `refused`.
    fn finish(mut self) -> String {
        let result = if self.refused { "refused" } else { "accepted" };
        let _ = writeln!(self.out, "result {result}");
        self.out.push_str("end\n");
        self.out
    }
}

/// Lowercase hex, two digits a byte; `-` for no bytes (VERDICT §3).
fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return String::from("-");
    }
    let mut s = String::with_capacity(bytes.len().saturating_mul(2));
    for b in bytes {
        let _ = write!(s, "{b:02x}");
    }
    s
}

fn sha256(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

fn sha512(parts: &[&[u8]; 3]) -> [u8; 64] {
    let mut h = Sha512::new();
    for p in parts {
        h.update(p);
    }
    h.finalize()
}

fn profile_id(profile: Profile) -> u64 {
    profile as u64
}

/// The modes `image` and `nested`: VERDICT §4's eight stages, in order.
fn image(v: &mut Verdict, input: &[u8], nested: bool) {
    // The coordinating session's ruling Q1: `image` reads as developer mode does, so an
    // unsigned image is the caller's policy (reading A16); `nested` declares the parent verified.
    let options = ParseOptions {
        nested_in_verified_parent: nested,
        developer_mode: !nested,
    };
    let parsed = Image::parse(input, options).ok();
    v.stage("structure", || match parsed {
        Some(image) => structure_ok(&image),
        None => Outcome::Refused,
    });
    let Some(image) = parsed else {
        // `structure` refused, so each later stage is written `skipped` and its closure never runs.
        for name in [
            "digest",
            "sigblock",
            "binding",
            "integrity",
            "ocbor",
            "manifest",
            "relocs",
        ] {
            v.stage(name, || Outcome::Refused);
        }
        return;
    };
    v.stage("digest", || match image.verify_content_digest(sha512) {
        Ok(()) => Outcome::ok(),
        Err(_) => Outcome::Refused,
    });
    v.stage("sigblock", || match image.signature_block() {
        None => Outcome::None,
        Some(block) => sigblock_stage(block, Some(&image)),
    });
    // Case U1: the first implementation compares a statement's profile and content digest
    // with the header's only while it verifies the signatures, after a trusted key has matched
    // the entry, so the comparison cannot be separated from verification.
    v.stage("binding", || match image.signature_block() {
        None => Outcome::None,
        Some(_) => Outcome::Unimplemented,
    });
    v.stage("integrity", || integrity_stage(&image));
    let manifest = image.manifest().map(|s| s.stored);
    v.stage("ocbor", || match manifest {
        Some(bytes) => ocbor_stage(bytes),
        None => Outcome::Refused,
    });
    v.stage("manifest", || match manifest {
        Some(bytes) => manifest_stage(bytes, image.header().profile as u16, Some(&image)),
        None => Outcome::Refused,
    });
    v.stage("relocs", || relocs_stage(&image));
}

/// `structure ok` and its `section` lines (VERDICT §4.1).
fn structure_ok(image: &Image<'_>) -> Outcome {
    let h = image.header();
    let fields = format!(
        " minor={} profile={} sections={} sig_offset={} sig_size={} content_digest={}",
        h.format_minor,
        profile_id(h.profile),
        h.section_count,
        h.signature_block_offset,
        h.signature_block_size,
        hex(&h.content_digest)
    );
    let details = image
        .sections()
        .map(|s| {
            let e = &s.entry;
            let compression = match e.compression {
                Compression::None => 0,
                Compression::Zstd => 1,
            };
            format!(
                "section {} kind={} flags={} file_offset={} stored_size={} content_size={} mem_offset={} mem_size={} compression={} integrity={} merkle_index={} digest={}",
                s.index,
                e.kind,
                e.flags.0,
                e.file_offset,
                e.stored_size,
                e.content_size,
                e.mem_offset,
                e.mem_size,
                compression,
                e.integrity as u64,
                e.merkle_index,
                hex(&e.digest)
            )
        })
        .collect();
    Outcome::Ok(fields, details)
}

/// `sigblock` (VERDICT §4.3): the block's structure and encodings, no chain in any entry among them
/// (V1). In an image mode, a KRN image's block must also hold exactly one entry, in the kernel role
/// (V2): the first implementation's block verifier makes those checks before it looks for a trusted
/// key, so with no trusted key at all, reaching that lookup means they passed.
fn sigblock_stage(block: &[u8], image: Option<&Image<'_>>) -> Outcome {
    let Ok(parsed) = SignatureBlock::parse(block) else {
        return Outcome::Refused;
    };
    if let Some(image) = image
        && image.header().profile == Profile::Krn
    {
        match verify_krn_block(block, &[], &image.header().content_digest) {
            Ok(_) | Err(BlockError::UntrustedKey) => {}
            Err(_) => return Outcome::Refused,
        }
    }
    let entries: Vec<String> = parsed
        .entries()
        .enumerate()
        .map(|(i, e)| entry_line(i, e))
        .collect();
    Outcome::Ok(format!(" entries={}", entries.len()), entries)
}

fn entry_line(index: usize, e: &Entry<'_>) -> String {
    let s = &e.statement;
    format!(
        "entry {index} role={} suite={} key_id={} profile={} content_digest={} id={} version={} signing_time={} statement={} sig_ed25519={} sig_mldsa={}",
        e.role as u64,
        e.suite as u64,
        hex(e.key_id),
        s.profile,
        hex(s.content_digest),
        hex(s.id.as_bytes()),
        hex(s.version.as_bytes()),
        s.claimed_signing_time,
        sha256(s.bytes),
        hex(e.sig_ed25519),
        sha256(e.sig_mldsa)
    )
}

/// `integrity` (VERDICT §4.5): each section against its own digest or Merkle root.
fn integrity_stage(image: &Image<'_>) -> Outcome {
    let mut details = Vec::new();
    for s in image.sections() {
        let Some(what) = section_integrity(image, &s) else {
            return Outcome::Refused;
        };
        details.push(format!("integrity {} {what}", s.index));
    }
    Outcome::Ok(String::new(), details)
}

/// One section's `integrity` line after its index, or `None` when its check fails.
fn section_integrity(image: &Image<'_>, s: &Section<'_>) -> Option<String> {
    let e = &s.entry;
    Some(match (e.integrity, e.compression) {
        (Integrity::CoveredByParent, _) => String::from("parent"),
        // Hash blocks are never compressed (the first implementation refuses it in `structure`).
        (Integrity::MerkleHashBlocks, _) => String::from("store"),
        (Integrity::Sha256 | Integrity::Merkle, Compression::Zstd) => String::from("unchecked"),
        (Integrity::Sha256, Compression::None) => {
            s.verify_sha256(Sha256::digest).ok()?;
            String::from("sha256")
        }
        (Integrity::Merkle, Compression::None) => {
            let shape = onbf_merkle::Shape::new(e.content_size).ok()?;
            if e.merkle_index == NO_MERKLE {
                if onbf_merkle::root(s.stored).ok()? != e.digest {
                    return None;
                }
            } else {
                let store = usize::try_from(e.merkle_index)
                    .ok()
                    .and_then(|i| image.section(i))?;
                onbf_merkle::verify_tree(&e.digest, s.stored, store.stored).ok()?;
            }
            format!(
                "merkle levels={} blocks={}",
                shape.levels(),
                shape.hash_blocks()
            )
        }
    })
}

/// `ocbor` (VERDICT §4.6): the manifest's encoding.
fn ocbor_stage(bytes: &[u8]) -> Outcome {
    match ocbor::validate(bytes) {
        Ok(()) => Outcome::ok(),
        Err(_) => Outcome::Refused,
    }
}

/// `manifest` (VERDICT §4.7): the schema, then, in an image mode, the cross-checks. The first
/// implementation reads the schemas of EXE and KRN (case U2 covers the others).
fn manifest_stage(bytes: &[u8], profile: u16, image: Option<&Image<'_>>) -> Outcome {
    const EXE: u16 = Profile::Exe as u16;
    const KRN: u16 = Profile::Krn as u16;
    let line = match profile {
        EXE => exe_manifest(bytes, image),
        KRN => krn_manifest(bytes, image),
        _ => return Outcome::Unimplemented,
    };
    match line {
        Some(fields) => Outcome::Ok(fields, Vec::new()),
        None => Outcome::Refused,
    }
}

/// An EXE manifest's fields, or `None` when a check fails: the schema's, and for an image X1, X2
/// and X4.
fn exe_manifest(bytes: &[u8], image: Option<&Image<'_>>) -> Option<String> {
    let m = ExeManifest::decode(bytes).ok()?;
    if let Some(image) = image {
        m.check_against(image).ok()?;
        m.check_build_id(image, |contents| {
            let mut h = Sha256::new();
            for content in contents {
                h.update(content);
            }
            h.finalize()
        })
        .ok()?;
    }
    Some(format!(
        "{} abi={},{} image_span={} stack_reserve={} stack_commit={}",
        shared_fields(
            &m.build_id,
            &m.toolchain,
            m.cpu_features.0,
            (m.cet.shstk, m.cet.ibt),
            m.entry
        ),
        m.abi.0,
        m.abi.1,
        m.image_span,
        m.stack.reserve,
        m.stack.commit
    ))
}

/// A KRN manifest's fields, or `None` when a check fails.
fn krn_manifest(bytes: &[u8], image: Option<&Image<'_>>) -> Option<String> {
    let m = KrnManifest::decode(bytes).ok()?;
    if let Some(image) = image {
        m.check_against(image).ok()?;
    }
    Some(format!(
        "{} boot_info_abi={},{}",
        shared_fields(
            &m.build_id,
            &m.toolchain,
            m.cpu_features.0,
            (m.cet.shstk, m.cet.ibt),
            m.entry
        ),
        m.boot_info_abi.0,
        m.boot_info_abi.1
    ))
}

/// The fields that EXE's and KRN's lines share, with the leading space.
fn shared_fields(
    build_id: &[u8; 32],
    t: &Toolchain<'_>,
    cpu_features: u64,
    (shstk, ibt): (bool, bool),
    entry: u64,
) -> String {
    format!(
        " schema=1 build_id={} rustc={} rustc_commit={} llvm={} flags_digest={} cpu_features={cpu_features} shstk={} ibt={} entry={entry}",
        hex(build_id),
        hex(t.rustc.as_bytes()),
        hex(t.rustc_commit.as_bytes()),
        hex(t.llvm.as_bytes()),
        hex(&t.flags_digest),
        u8::from(shstk),
        u8::from(ibt)
    )
}

/// `relocs` (VERDICT §4.8). The first implementation reads an EXE's RELOCS with `onbf-format`,
/// against the section table alone, so whatever the image spans. A KRN image's it reads only where
/// the loader places the image (case U3 covers LIB, and a KRN image over the cap).
fn relocs_stage(image: &Image<'_>) -> Outcome {
    let relocs: Vec<Section<'_>> = image
        .sections()
        .filter(|s| s.entry.kind() == Kind::Relocs)
        .collect();
    if relocs.is_empty() {
        return Outcome::None;
    }
    if relocs
        .iter()
        .any(|s| s.entry.compression != Compression::None)
    {
        return Outcome::Unchecked;
    }
    match image.header().profile {
        Profile::Exe => return exe_relocs(image, &relocs),
        Profile::Krn => {}
        _ => return Outcome::Unimplemented,
    }
    // A KRN image with no SEGMENT has no span, and the placement refuses it.
    let span = place::span(image).ok();
    if span.is_some_and(|n| n > PLACEMENT_CAP) {
        return Outcome::Unimplemented;
    }
    let Some(len) = span.and_then(|n| usize::try_from(n).ok()) else {
        return Outcome::Refused;
    };
    let mut placed = [vec![0u8; len], vec![0u8; len]];
    for (dest, base) in placed.iter_mut().zip(BASES) {
        if place::place(image, dest, base).is_err() {
            return Outcome::Refused;
        }
    }
    let [low, high] = &placed;
    let mut slots = 0u64;
    let mut hash = Sha256::new();
    for (i, (a, b)) in low
        .as_chunks::<8>()
        .0
        .iter()
        .zip(high.as_chunks::<8>().0)
        .enumerate()
    {
        let times = u64::from_le_bytes(*b).wrapping_sub(u64::from_le_bytes(*a));
        if times == 0 {
            continue;
        }
        let Some(rva) = u64::try_from(i).ok().and_then(|i| i.checked_mul(8)) else {
            return Outcome::Refused;
        };
        for _ in 0..times {
            hash.update(&rva.to_le_bytes());
        }
        slots = slots.saturating_add(times);
    }
    relocs_ok(slots, hash)
}

/// An EXE's RELOCS, word by word. Its slots come in ascending order, as the line has them.
fn exe_relocs(image: &Image<'_>, relocs: &[Section<'_>]) -> Outcome {
    let mut slots = 0u64;
    let mut hash = Sha256::new();
    for section in relocs {
        match read_relocs(image, section, |slot| hash.update(&slot.to_le_bytes())) {
            Ok(count) => slots = slots.saturating_add(count),
            Err(_) => return Outcome::Refused,
        }
    }
    relocs_ok(slots, hash)
}

fn relocs_ok(slots: u64, hash: Sha256) -> Outcome {
    Outcome::Ok(
        format!(" slots={slots} slots_sha256={}", hex(&hash.finalize())),
        Vec::new(),
    )
}

/// The mode `merkle` (VERDICT §5): ONBF §4.6's tree over the input.
fn merkle_stage(content: &[u8]) -> Outcome {
    let Ok(n) = u64::try_from(content.len()) else {
        return Outcome::Refused;
    };
    let Ok(shape) = onbf_merkle::Shape::new(n) else {
        return Outcome::Refused;
    };
    let Some(len) = usize::try_from(shape.hash_blocks_len()).ok() else {
        return Outcome::Refused;
    };
    let mut store = vec![0u8; len];
    let Ok(root) = onbf_merkle::build(content, &mut store) else {
        return Outcome::Refused;
    };
    let store_sha256 = if shape.hash_blocks() == 0 {
        String::from("-")
    } else {
        sha256(&store)
    };
    Outcome::Ok(
        format!(
            " content_size={n} levels={} blocks={} root={} store_sha256={store_sha256}",
            shape.levels(),
            shape.hash_blocks(),
            hex(&root)
        ),
        Vec::new(),
    )
}

#[cfg(test)]
mod tests;
