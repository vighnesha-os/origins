//! What the two profiles `onbf-pack` writes share: KRN ([`crate::krn`]) and EXE ([`crate::exe`]).
//!
//! The section table, in order:
//! 1. `[0]` MANIFEST: OCBOR-1, integrity 0 (SHA-256), never compressed (errata C12);
//! 2. the SEGMENTs, in the order given, integrity 1 (Merkle);
//! 3. RELOCS, if there are relocations: RELR words (ONBF §6.1), integrity 0. Omitted when
//!    there are none, because an empty section is not allowed (C14);
//! 4. one MERKLE section per segment whose tree has hash blocks, in segment order. A
//!    segment of at most 4 KiB has none and uses `merkle_index = NO_MERKLE` (C10).
//!
//! Every section has REQUIRED set (G5).

use std::collections::BTreeMap;

use onbf_format::{Flags, Image, Kind, NO_MERKLE, ParseOptions, Profile, Section};
use onbf_merkle::Shape;
use origin_crypto::{Sha256, Sha512};

use crate::container::{self, SectionSpec};
use crate::krn::{VerifiedSegment, VerifyError};
use crate::ocbor::Value;
use crate::relr;
use crate::toolchain::Toolchain;
use crate::{Error, LayoutError};

/// Section kinds `onbf-pack` writes (ONBF §4.4).
pub mod kind {
    /// MANIFEST.
    pub const MANIFEST: u32 = 0x0001;
    /// SEGMENT.
    pub const SEGMENT: u32 = 0x0010;
    /// RELOCS.
    pub const RELOCS: u32 = 0x0011;
    /// MERKLE.
    pub const MERKLE: u32 = 0x00F0;
}

const INTEGRITY_SHA256: u8 = 0;
const INTEGRITY_MERKLE: u8 = 1;
const INTEGRITY_HASH_BLOCKS: u8 = 2;

/// One SEGMENT to write.
#[derive(Clone, Debug)]
pub(crate) struct SegmentSpec {
    /// The section's flags.
    pub(crate) flags: u32,
    /// `mem_offset`.
    pub(crate) rva: u64,
    /// `mem_size`: whole pages (errata G4).
    pub(crate) mem_size: u64,
    /// The content.
    pub(crate) content: Vec<u8>,
}

/// SHA-256 of all SEGMENT contents in table order (manifest key 1).
pub(crate) fn build_id(segments: &[SegmentSpec]) -> [u8; 32] {
    let mut h = Sha256::new();
    for s in segments {
        h.update(&s.content);
    }
    h.finalize()
}

/// Manifest keys 0 to 5, which KRN and EXE share (`docs/spec/ONBF-manifest-keys.md`, K1; errata
/// EX3 and EX7). `cet.shstk` is true, as ONBF §6.1.3 has it for every native image, and `ibt`
/// false.
pub(crate) fn shared_keys(
    build_id: [u8; 32],
    entry: u64,
    toolchain: &Toolchain,
    flags: &str,
    cpu_features: u64,
) -> BTreeMap<u64, Value> {
    let toolchain = BTreeMap::from([
        (0, Value::Text(toolchain.rustc.clone())),
        (1, Value::Text(toolchain.rustc_commit.clone())),
        (2, Value::Text(toolchain.llvm.clone())),
        (3, Value::Bytes(Sha256::digest(flags.as_bytes()).to_vec())),
    ]);
    let cet = BTreeMap::from([(0, Value::Bool(true)), (1, Value::Bool(false))]);
    BTreeMap::from([
        (0, Value::Unsigned(1)),
        (1, Value::Bytes(build_id.to_vec())),
        (2, Value::Map(toolchain)),
        (3, Value::Unsigned(cpu_features)),
        (4, Value::Map(cet)),
        (5, Value::Unsigned(entry)),
    ])
}

/// A written image.
pub(crate) struct Written {
    /// The complete file.
    pub(crate) bytes: Vec<u8>,
    /// How many sections it has.
    pub(crate) sections: usize,
}

/// Lays an unsigned image out from its encoded manifest, its segments and its RELR words.
pub(crate) fn write(
    profile: Profile,
    manifest: Vec<u8>,
    segments: &[SegmentSpec],
    words: &[u64],
) -> Result<Written, Error> {
    // Table indices: MANIFEST, segments, RELOCS (if any), then the MERKLE sections.
    let has_relocs = !words.is_empty();
    let mut next_merkle = segments
        .len()
        .checked_add(1)
        .and_then(|n| n.checked_add(usize::from(has_relocs)))
        .ok_or(Error::Layout(LayoutError::TooManySections))?;
    // Non-segment sections have mem_offset 0 and mem_size = content_size (errata C7).
    let byte_len =
        |b: &[u8]| u64::try_from(b.len()).map_err(|_| Error::Layout(LayoutError::TooLarge));
    let mut sections = vec![SectionSpec {
        kind: kind::MANIFEST,
        flags: Flags::REQUIRED,
        digest: Sha256::digest(&manifest),
        mem_size: byte_len(&manifest)?,
        content: manifest,
        mem_offset: 0,
        integrity: INTEGRITY_SHA256,
        merkle_index: NO_MERKLE,
    }];
    let mut merkle_sections = Vec::new();
    for segment in segments {
        let merkle_err = |e| Error::Layout(LayoutError::Merkle(e));
        let shape = Shape::new(byte_len(&segment.content)?).map_err(merkle_err)?;
        let (root, merkle_index) = if shape.hash_blocks() == 0 {
            let root = onbf_merkle::root(&segment.content).map_err(merkle_err)?;
            (root, NO_MERKLE)
        } else {
            let size = usize::try_from(shape.hash_blocks_len())
                .map_err(|_| Error::Layout(LayoutError::TooLarge))?;
            let mut blocks = vec![0u8; size];
            let root = onbf_merkle::build(&segment.content, &mut blocks).map_err(merkle_err)?;
            merkle_sections.push(SectionSpec {
                kind: kind::MERKLE,
                flags: Flags::REQUIRED,
                content: blocks,
                mem_offset: 0,
                mem_size: shape.hash_blocks_len(),
                integrity: INTEGRITY_HASH_BLOCKS,
                merkle_index: NO_MERKLE,
                digest: [0; 32],
            });
            let index = u32::try_from(next_merkle)
                .map_err(|_| Error::Layout(LayoutError::TooManySections))?;
            next_merkle = next_merkle
                .checked_add(1)
                .ok_or(Error::Layout(LayoutError::TooManySections))?;
            (root, index)
        };
        sections.push(SectionSpec {
            kind: kind::SEGMENT,
            flags: segment.flags,
            content: segment.content.clone(),
            mem_offset: segment.rva,
            mem_size: segment.mem_size,
            integrity: INTEGRITY_MERKLE,
            merkle_index,
            digest: root,
        });
    }
    if has_relocs {
        let bytes = relr::words_to_bytes(words);
        sections.push(SectionSpec {
            kind: kind::RELOCS,
            flags: Flags::REQUIRED,
            digest: Sha256::digest(&bytes),
            mem_size: byte_len(&bytes)?,
            content: bytes,
            mem_offset: 0,
            integrity: INTEGRITY_SHA256,
            merkle_index: NO_MERKLE,
        });
    }
    sections.append(&mut merkle_sections);
    Ok(Written {
        bytes: container::write(profile, &sections).map_err(Error::Layout)?,
        sections: sections.len(),
    })
}

fn sha512_parts(parts: &[&[u8]; 3]) -> [u8; 64] {
    let mut h = Sha512::new();
    for part in parts {
        h.update(part);
    }
    h.finalize()
}

/// An image whose container and content digest are good, and whose sections are in the order
/// above.
pub(crate) struct Opened<'a> {
    /// The image.
    pub(crate) image: Image<'a>,
    /// Its sections, in table order.
    pub(crate) sections: Vec<Section<'a>>,
}

/// Reads `bytes` as far as [`Opened`] promises, in developer mode: the image may be unsigned.
pub(crate) fn open(bytes: &[u8]) -> Result<Opened<'_>, VerifyError> {
    let options = ParseOptions {
        developer_mode: true,
        ..ParseOptions::default()
    };
    let image = Image::parse(bytes, options).map_err(VerifyError::Container)?;
    image
        .verify_content_digest(sha512_parts)
        .map_err(VerifyError::Container)?;
    let sections: Vec<Section<'_>> = image.sections().collect();
    Ok(Opened { image, sections })
}

impl<'a> Opened<'a> {
    /// The manifest's bytes, once the order of the sections and the manifest's SHA-256 are good.
    pub(crate) fn manifest(&self) -> Result<&'a [u8], VerifyError> {
        check_order(&self.sections)?;
        let section = self
            .image
            .manifest()
            .ok_or(VerifyError::Layout("no MANIFEST"))?;
        section
            .verify_sha256(Sha256::digest)
            .map_err(VerifyError::Container)?;
        Ok(section.stored)
    }

    /// Every segment, its Merkle root and its MERKLE section checked, and the SHA-256 of their
    /// contents in table order.
    pub(crate) fn segments(&self) -> Result<(Vec<VerifiedSegment>, [u8; 32]), VerifyError> {
        use VerifyError as V;
        let mut build_id = Sha256::new();
        let mut segments = Vec::new();
        for s in &self.sections {
            if s.entry.kind() != Kind::Segment {
                continue;
            }
            let root = onbf_merkle::root(s.stored).map_err(V::Merkle)?;
            if root != s.entry.digest {
                return Err(V::SegmentRoot { index: s.index });
            }
            if s.entry.merkle_index != NO_MERKLE {
                let merkle = usize::try_from(s.entry.merkle_index)
                    .ok()
                    .and_then(|i| self.image.section(i))
                    .ok_or(V::MerkleBlocks { index: s.index })?;
                let shape = Shape::new(s.entry.content_size).map_err(V::Merkle)?;
                let len = usize::try_from(shape.hash_blocks_len())
                    .map_err(|_| V::MerkleBlocks { index: s.index })?;
                let mut expected = vec![0u8; len];
                onbf_merkle::build(s.stored, &mut expected).map_err(V::Merkle)?;
                if expected != merkle.stored {
                    return Err(V::MerkleBlocks { index: s.index });
                }
            }
            build_id.update(s.stored);
            segments.push(VerifiedSegment {
                index: s.index,
                rva: s.entry.mem_offset,
                mem_size: s.entry.mem_size,
                flags: s.entry.flags.0,
                content: s.stored.to_vec(),
            });
        }
        Ok((segments, build_id.finalize()))
    }
}

/// Checks the section order `onbf-pack` writes: MANIFEST, then at least one SEGMENT, then
/// RELOCS (optional), then MERKLE sections in the order of the segments they serve.
fn check_order(sections: &[Section<'_>]) -> Result<(), VerifyError> {
    // Phases: 0 MANIFEST, 1 SEGMENT, 2 RELOCS, 3 MERKLE. Only 1 and 3 repeat.
    let mut phase: Option<u8> = None;
    let mut last_merkle: Option<u32> = None;
    for s in sections {
        let p = match s.entry.kind() {
            Kind::Manifest => 0,
            Kind::Segment => 1,
            Kind::Relocs => 2,
            Kind::Merkle => 3,
            _ => {
                return Err(VerifyError::UnexpectedSection {
                    index: s.index,
                    kind: s.entry.kind,
                });
            }
        };
        let in_order = match phase {
            None => p == 0,
            // RELOCS and MERKLE need a SEGMENT before them.
            Some(prev) => (p > prev && (prev >= 1 || p == 1)) || (p == prev && (p == 1 || p == 3)),
        };
        if !in_order {
            return Err(VerifyError::Layout(
                "sections must be MANIFEST, SEGMENT..., RELOCS, MERKLE...",
            ));
        }
        phase = Some(p);
        if p == 1 && s.entry.merkle_index != NO_MERKLE {
            if last_merkle.is_some_and(|m| s.entry.merkle_index <= m) {
                return Err(VerifyError::Layout(
                    "MERKLE sections must follow the order of their segments",
                ));
            }
            last_merkle = Some(s.entry.merkle_index);
        }
    }
    if phase.is_none_or(|p| p == 0) {
        return Err(VerifyError::Layout("an image needs at least one SEGMENT"));
    }
    Ok(())
}
