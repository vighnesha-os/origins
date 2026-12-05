//! ELF64 PIE → KRN image (profile 6; ONBF §6.1.2, §6.5), and the in-process verifier.
//!
//! Section table, in order:
//! 1. `[0]` MANIFEST: OCBOR-1, integrity 0 (SHA-256), never compressed (errata C12);
//! 2. one SEGMENT per `PT_LOAD`, ascending RVA: MAPPABLE plus R, R+X or R+W, and RELRO on the
//!    part of an R+W `PT_LOAD` that `PT_GNU_RELRO` covers, which is a segment of its own;
//!    `mem_offset = p_vaddr`; `mem_size = p_memsz` rounded up to 4 KiB (G4); content = the
//!    `p_filesz` file bytes with the RELA addends written in; integrity 1 (Merkle);
//! 3. RELOCS, if there are relocations: RELR words (ONBF §6.1), integrity 0. Omitted when
//!    there are none, because an empty section is not allowed (C14);
//! 4. one MERKLE section per segment whose tree has hash blocks, in segment order. A
//!    segment of at most 4 KiB has none and uses `merkle_index = NO_MERKLE` (C10).
//!
//! Every section has REQUIRED set (G5). The image is unsigned (developer mode); signatures
//! are added by a later tool.

use core::fmt;

use onbf_format::{ExecutableError, Flags, Kind, KrnManifest, ManifestError, Profile};
use origin_crypto::Sha256;

use crate::elf::{self, Elf, LoadSegment, Permissions};
pub use crate::image::kind;
use crate::image::{self, SegmentSpec};
use crate::ocbor::Value;
use crate::relr::{self, RelrError};
use crate::toolchain::Toolchain;
use crate::{Error, LayoutError};

/// Every CPU feature bit the registry defines (`docs/spec/ONBF-manifest-keys.md`, K3).
pub const KNOWN_CPU_FEATURES: u64 = onbf_format::CpuFeatures::KNOWN;

/// What the caller supplies besides the ELF file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KrnOptions {
    /// Required CPU features beyond `x86-64-v3` (manifest key 3). Only registry bits
    /// (`0x3F`) are accepted.
    pub cpu_features: u64,
    /// The canonical compiler and linker flags. `toolchain.flags_digest` is the SHA-256 of
    /// exactly these UTF-8 bytes; the build system is responsible for the canonical form.
    pub flags: String,
    /// Toolchain provenance (manifest key 2).
    pub toolchain: Toolchain,
}

/// A packed and verified image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Packed {
    /// The complete image.
    pub bytes: Vec<u8>,
    /// Number of sections.
    pub sections: usize,
    /// Number of SEGMENT sections.
    pub segments: usize,
    /// Number of relocation slots.
    pub relocations: usize,
}

/// Why a finished image failed verification. For an image `onbf-pack` itself wrote, any
/// of these is a bug in the packer, and nothing is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerifyError {
    /// `onbf-format` rejects the container, the content digest or a section digest.
    Container(onbf_format::Error),
    /// The profile is not KRN.
    NotKrn,
    /// The profile is not EXE.
    NotExe,
    /// An EXE has no pages that the boot loader would list as executable (ADR-0002 Amendment 8,
    /// F4).
    Executable(ExecutableError),
    /// `onbf-format` rejects an EXE's RELOCS.
    RelocsContent(onbf_format::RelocsError),
    /// The section order is not MANIFEST, SEGMENT…, RELOCS, MERKLE….
    Layout(&'static str),
    /// A section kind `onbf-pack` does not write.
    UnexpectedSection {
        /// Table index.
        index: u16,
        /// `kind`.
        kind: u32,
    },
    /// `onbf-format` rejects the manifest.
    Manifest(ManifestError),
    /// `onbf-merkle` cannot hash a segment.
    Merkle(onbf_merkle::Error),
    /// A segment's Merkle root differs from its entry's digest.
    SegmentRoot {
        /// Table index.
        index: u16,
    },
    /// A MERKLE section differs from the hash blocks of the segment it serves.
    MerkleBlocks {
        /// Table index of the segment.
        index: u16,
    },
    /// The manifest's `build_id` is not the SHA-256 of the segment contents.
    BuildId,
    /// RELOCS does not decode.
    Relocs(RelrError),
    /// RELOCS is not the canonical (greedy) RELR encoding of its slots.
    RelocsNotCanonical,
    /// A RELOCS slot is not 8-byte aligned inside the content of a writable segment.
    RelocationSlot {
        /// The slot's RVA.
        slot: u64,
    },
    /// The image is valid but differs from what the packer meant to write.
    Mismatch(&'static str),
}

impl fmt::Display for VerifyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Container(e) => write!(f, "onbf-format rejects the image: {e:?}"),
            Self::NotKrn => f.write_str("the profile is not KRN"),
            Self::NotExe => f.write_str("the profile is not EXE"),
            Self::Executable(ExecutableError::Segments(n)) => {
                write!(f, "{n} executable segments; a program has exactly one")
            }
            Self::Executable(ExecutableError::Shared) => f.write_str(
                "the file's pages of the executable segment are not that segment's alone",
            ),
            Self::Executable(ExecutableError::Memory { memory, pages }) => write!(
                f,
                "the executable segment takes {memory:#x} bytes of memory, and the file holds {pages:#x} of them"
            ),
            Self::RelocsContent(e) => write!(f, "onbf-format rejects RELOCS: {e:?}"),
            Self::Layout(why) => write!(f, "section layout: {why}"),
            Self::UnexpectedSection { index, kind } => {
                write!(
                    f,
                    "section {index} has kind {kind:#x}, which onbf-pack does not write"
                )
            }
            Self::Manifest(e) => write!(f, "onbf-format rejects the manifest: {e:?}"),
            Self::Merkle(e) => write!(f, "onbf-merkle: {e:?}"),
            Self::SegmentRoot { index } => {
                write!(
                    f,
                    "section {index}: the Merkle root does not match the digest"
                )
            }
            Self::MerkleBlocks { index } => {
                write!(
                    f,
                    "section {index}: the MERKLE section does not match its content"
                )
            }
            Self::BuildId => f.write_str("build_id is not the SHA-256 of the segments"),
            Self::Relocs(e) => write!(f, "RELOCS: {e}"),
            Self::RelocsNotCanonical => f.write_str("RELOCS is not the canonical RELR encoding"),
            Self::RelocationSlot { slot } => write!(
                f,
                "RELOCS slot {slot:#x} is not inside the content of a writable segment"
            ),
            Self::Mismatch(what) => write!(f, "the verified image differs from the input: {what}"),
        }
    }
}

impl std::error::Error for VerifyError {}

/// One SEGMENT of a verified image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedSegment {
    /// Table index.
    pub index: u16,
    /// `mem_offset`.
    pub rva: u64,
    /// `mem_size`.
    pub mem_size: u64,
    /// Section flags.
    pub flags: u32,
    /// The content (verified against its Merkle root).
    pub content: Vec<u8>,
}

/// A KRN image that passed [`verify`], with its decoded manifest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedKrn {
    /// Number of sections.
    pub sections: usize,
    /// Entry point RVA (key 5).
    pub entry: u64,
    /// Build ID (key 1).
    pub build_id: [u8; 32],
    /// Toolchain text fields (key 2, sub-keys 0–2).
    pub toolchain: Toolchain,
    /// `toolchain.flags_digest` (key 2, sub-key 3).
    pub flags_digest: [u8; 32],
    /// Required CPU features (key 3).
    pub cpu_features: u64,
    /// `cet.shstk` (key 4, sub-key 0).
    pub shadow_stack: bool,
    /// Boot-info ABI (key 24).
    pub boot_info_abi: (u16, u16),
    /// Segments in table order.
    pub segments: Vec<VerifiedSegment>,
    /// Relocation slots from RELOCS, ascending.
    pub relocations: Vec<u64>,
}

/// The section flags for a segment's permissions.
fn segment_flags(segment: &LoadSegment) -> u32 {
    let base = Flags::REQUIRED | Flags::MAPPABLE | Flags::READ;
    match segment.permissions {
        Permissions::Read => base,
        Permissions::ReadExecute => base | Flags::EXECUTE,
        Permissions::ReadWrite if segment.relro => base | Flags::WRITE | Flags::RELRO,
        Permissions::ReadWrite => base | Flags::WRITE,
    }
}

/// The KRN manifest (`docs/spec/ONBF-manifest-keys.md`).
fn manifest(build_id: [u8; 32], entry: u64, options: &KrnOptions) -> Value {
    let mut keys = image::shared_keys(
        build_id,
        entry,
        &options.toolchain,
        &options.flags,
        options.cpu_features,
    );
    keys.insert(
        24,
        Value::Array(vec![
            Value::Unsigned(u64::from(origin_version::BOOT_INFO_MAJOR)),
            Value::Unsigned(u64::from(origin_version::BOOT_INFO_MINOR)),
        ]),
    );
    Value::Map(keys)
}

/// Segment contents: the file bytes of each `PT_LOAD`, with each RELA addend written into
/// its slot as a little-endian `u64` (the implicit-addend form RELR needs).
///
/// The parser has already placed every segment inside the file and every slot in the
/// file-backed bytes of an RW segment, so the error paths here are unreachable in practice.
fn segment_contents(file: &[u8], elf: &Elf) -> Result<Vec<Vec<u8>>, Error> {
    let truncated = || Error::Elf(elf::ElfError::Truncated("file range of a PT_LOAD"));
    let mut contents = Vec::with_capacity(elf.segments.len());
    for s in &elf.segments {
        let start = usize::try_from(s.file_offset).map_err(|_| truncated())?;
        let len = usize::try_from(s.file_size).map_err(|_| truncated())?;
        let end = start.checked_add(len).ok_or_else(truncated)?;
        contents.push(file.get(start..end).ok_or_else(truncated)?.to_vec());
    }
    let misplaced = || Error::Verify(VerifyError::Mismatch("relocation slot outside its segment"));
    for r in &elf.relocations {
        let Some(addend) = r.addend else { continue };
        let i = elf.segment_containing(r.slot).ok_or_else(misplaced)?;
        let base = elf.segments.get(i).map(|s| s.vaddr).ok_or_else(misplaced)?;
        let at = r
            .slot
            .checked_sub(base)
            .and_then(|d| usize::try_from(d).ok())
            .ok_or_else(misplaced)?;
        let end = at.checked_add(8).ok_or_else(misplaced)?;
        contents
            .get_mut(i)
            .and_then(|c| c.get_mut(at..end))
            .ok_or_else(misplaced)?
            .copy_from_slice(&addend.to_le_bytes());
    }
    Ok(contents)
}

/// Converts an ELF64 x86-64 PIE into a KRN image, verifies the result in-process, and
/// returns it. Nothing is returned on any error (no partial output).
pub fn pack(file: &[u8], options: &KrnOptions) -> Result<Packed, Error> {
    if options.cpu_features & !KNOWN_CPU_FEATURES != 0 {
        return Err(Error::CpuFeatures(
            options.cpu_features & !KNOWN_CPU_FEATURES,
        ));
    }
    options.toolchain.validate().map_err(Error::Toolchain)?;
    let elf = elf::parse(file).map_err(Error::Elf)?;
    let contents = segment_contents(file, &elf)?;
    let slots: Vec<u64> = elf.relocations.iter().map(|r| r.slot).collect();
    let words = relr::encode(&slots).map_err(|e| Error::Layout(LayoutError::Relr(e)))?;

    let segments: Vec<SegmentSpec> = elf
        .segments
        .iter()
        .zip(contents)
        .map(|(segment, content)| SegmentSpec {
            flags: segment_flags(segment),
            rva: segment.vaddr,
            mem_size: segment.mapped_size,
            content,
        })
        .collect();
    let manifest_bytes = manifest(image::build_id(&segments), elf.entry, options).encode();
    let written = image::write(Profile::Krn, manifest_bytes, &segments, &words)?;
    let verified = verify(&written.bytes).map_err(Error::Verify)?;
    check_matches(&verified, &elf, &segments, &slots, options).map_err(Error::Verify)?;
    Ok(Packed {
        bytes: written.bytes,
        sections: written.sections,
        segments: segments.len(),
        relocations: slots.len(),
    })
}

/// Checks that the verified image says exactly what the packer meant to write.
fn check_matches(
    v: &VerifiedKrn,
    elf: &Elf,
    segments: &[SegmentSpec],
    slots: &[u64],
    options: &KrnOptions,
) -> Result<(), VerifyError> {
    let mismatch = VerifyError::Mismatch;
    if v.entry != elf.entry {
        return Err(mismatch("entry"));
    }
    if v.relocations != slots {
        return Err(mismatch("relocation slots"));
    }
    if v.cpu_features != options.cpu_features || v.toolchain != options.toolchain {
        return Err(mismatch("manifest options"));
    }
    if v.flags_digest != Sha256::digest(options.flags.as_bytes()) {
        return Err(mismatch("flags digest"));
    }
    if v.segments.len() != elf.segments.len() || segments.len() != v.segments.len() {
        return Err(mismatch("segment count"));
    }
    for ((got, want), elf_segment) in v.segments.iter().zip(segments).zip(&elf.segments) {
        let same = got.rva == elf_segment.vaddr
            && got.mem_size == elf_segment.mapped_size
            && got.flags == segment_flags(elf_segment)
            && got.content == want.content;
        if !same {
            return Err(mismatch("segment contents or placement"));
        }
    }
    Ok(())
}

/// True if `[slot, slot + 8)` lies 8-byte aligned inside the content of a writable segment.
fn writable_slot(segments: &[VerifiedSegment], slot: u64) -> bool {
    slot & 7 == 0
        && segments.iter().any(|s| {
            let end = u64::try_from(s.content.len())
                .ok()
                .and_then(|len| s.rva.checked_add(len));
            s.flags & Flags::WRITE != 0
                && slot >= s.rva
                && slot
                    .checked_add(8)
                    .zip(end)
                    .is_some_and(|(slot_end, end)| slot_end <= end)
        })
}

/// Verifies a KRN image as the boot loader will, plus the layout rules of `onbf-pack`:
/// - `Image::parse` in developer mode (the image is unsigned);
/// - the content digest (SHA-512);
/// - the manifest's SHA-256, `KrnManifest::decode` and `check_against`;
/// - every segment's Merkle root, its MERKLE section, and the `build_id`;
/// - the RELOCS SHA-256, its decoding, its canonical encoding, and every slot.
pub fn verify(bytes: &[u8]) -> Result<VerifiedKrn, VerifyError> {
    use VerifyError as V;
    let opened = image::open(bytes)?;
    if opened.image.header().profile != Profile::Krn {
        return Err(V::NotKrn);
    }
    let manifest = KrnManifest::decode(opened.manifest()?).map_err(V::Manifest)?;
    manifest.check_against(&opened.image).map_err(V::Manifest)?;
    let (segments, build_id) = opened.segments()?;
    if build_id != manifest.build_id {
        return Err(V::BuildId);
    }

    let relocations = match opened
        .sections
        .iter()
        .find(|s| s.entry.kind() == Kind::Relocs)
    {
        None => Vec::new(),
        Some(r) => {
            r.verify_sha256(Sha256::digest).map_err(V::Container)?;
            let words = relr::words_from_bytes(r.stored).map_err(V::Relocs)?;
            let slots = relr::decode(&words).map_err(V::Relocs)?;
            if relr::encode(&slots).map_err(V::Relocs)? != words {
                return Err(V::RelocsNotCanonical);
            }
            if let Some(&slot) = slots.iter().find(|&&s| !writable_slot(&segments, s)) {
                return Err(V::RelocationSlot { slot });
            }
            slots
        }
    };

    let t = manifest.toolchain;
    Ok(VerifiedKrn {
        sections: opened.sections.len(),
        entry: manifest.entry,
        build_id: manifest.build_id,
        toolchain: Toolchain {
            rustc: t.rustc.to_string(),
            rustc_commit: t.rustc_commit.to_string(),
            llvm: t.llvm.to_string(),
        },
        flags_digest: t.flags_digest,
        cpu_features: manifest.cpu_features.0,
        shadow_stack: manifest.cet.shstk,
        boot_info_abi: manifest.boot_info_abi,
        segments,
        relocations,
    })
}
