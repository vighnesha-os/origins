//! A program's `rust-lld` output → EXE image (profile 1; ONBF §6.1, §6.1.2; errata EX3 to EX7),
//! the table of its import slots, and the in-process verifier.
//!
//! [`pack`] reads the program with the reader of the programs the kernel carries
//! ([`carried::describe_program`]): §6.1.2's hard errors, exactly one read-execute segment, and
//! every import a slot in a read-only-after-relocation segment that names an export of
//! `origin.core`. Then it lays out what `crate::image` describes, for EXE:
//!
//! - one SEGMENT per segment, with its file-backed bytes. **The executable one's content is padded
//!   with zeros to a whole page.** The Code Integrity Table's entry names the pages of the file
//!   that hold it as the ones that may be mapped executable, so nothing else may be in them
//!   (ADR-0002 Amendment 8, F4), and errata C1 leaves the writer no other way: it fixes where the
//!   next section starts, and RELOCS and MERKLE start 8-byte aligned. The padding is content: the
//!   segment's tree, `build_id` and the signature cover it, and the loader would have zeroed the
//!   same bytes in memory. A segment that takes more memory than that is refused: the rest would
//!   be executable pages that are in no file;
//! - no IMPORTS: that section has no byte layout yet (errata EX3). The slots and which export goes
//!   in each are [`Imports`], which the caller writes beside the image. Each slot holds zero in
//!   the image until a loader writes it.
//!
//! The same ELF and options give the same image and the same table, byte for byte (ONBF-R9). The
//! image is unsigned (developer mode); [`crate::sign::sign_program`] signs it.

use onbf_format::{
    ExeManifest, Flags, Kind, MAX_IMAGE_SPAN, MAX_SEGMENTS_EXE_LIB, PAGE_SIZE, Profile,
    executable_pages, read_relocs,
};
use origin_crypto::Sha256;
use std::collections::BTreeMap;

use crate::carried::{self, Access, Carried, CarriedError, CarriedImport};
use crate::corelib::Listing;
use crate::image::{self, SegmentSpec};
use crate::krn::{KNOWN_CPU_FEATURES, VerifiedSegment, VerifyError};
use crate::ocbor::Value;
use crate::relr;
use crate::sign::hex;
use crate::toolchain::Toolchain;
use crate::{Error, LayoutError};

/// The first thread's stack (manifest key 8), in bytes: each a whole number of pages and at most
/// 2 GiB, and `commit` at most `reserve`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stack {
    /// The address space it takes.
    pub reserve: u64,
    /// What is committed when the process is made.
    pub commit: u64,
}

impl Stack {
    /// Whether errata EX3 allows these sizes.
    fn is_valid(self) -> bool {
        let pages = |n: u64| n != 0 && n.is_multiple_of(PAGE_SIZE) && n <= MAX_IMAGE_SPAN;
        pages(self.reserve) && pages(self.commit) && self.commit <= self.reserve
    }
}

/// What the caller supplies besides the ELF file.
#[derive(Clone, Debug)]
pub struct ExeOptions<'a> {
    /// Required CPU features beyond `x86-64-v3` (manifest key 3). Only registry bits (`0x3F`)
    /// are accepted.
    pub cpu_features: u64,
    /// The canonical compiler and linker flags, as [`crate::KrnOptions::flags`].
    pub flags: String,
    /// Toolchain provenance (manifest key 2).
    pub toolchain: Toolchain,
    /// The first thread's stack (manifest key 8).
    pub stack: Stack,
    /// The exports of the `origin.core` the program is linked against. `None` for a program that
    /// imports nothing.
    pub core: Option<&'a Listing>,
}

/// The import slots of one EXE image, which the image itself has no section for yet (errata EX3).
/// A loader gives each slot its export's address before the program's first thread exists, on a
/// page the program can never write.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Imports {
    /// The image's `build_id` (manifest key 1), which signing does not change: which image this
    /// table is for.
    pub build_id: [u8; 32],
    /// The release fingerprint of the `origin.core` the imports were bound against. `None` for a
    /// program read with no library, which has no imports.
    pub core: Option<[u8; 32]>,
    /// Each import, strictly ascending by slot.
    pub slots: Vec<CarriedImport>,
}

/// A packed and verified EXE image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackedExe {
    /// The complete image.
    pub bytes: Vec<u8>,
    /// Number of sections.
    pub sections: usize,
    /// Number of SEGMENT sections.
    pub segments: usize,
    /// Number of relocation slots.
    pub relocations: usize,
    /// The table of its import slots.
    pub imports: Imports,
}

/// An EXE image that passed [`verify`], with its decoded manifest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedExe {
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
    /// The userspace ABI it was built against (key 6).
    pub abi: (u16, u16),
    /// The address space it takes (key 7).
    pub image_span: u64,
    /// The first thread's stack (key 8).
    pub stack: Stack,
    /// Segments in table order.
    pub segments: Vec<VerifiedSegment>,
    /// Relocation slots from RELOCS, ascending.
    pub relocations: Vec<u64>,
    /// The pages of the file that may be mapped executable: their offset and their length.
    pub executable: (u64, u64),
}

/// The section flags for a segment's access.
const fn segment_flags(access: Access) -> u32 {
    let base = Flags::REQUIRED | Flags::MAPPABLE | Flags::READ;
    match access {
        Access::Read => base,
        Access::ReadExecute => base | Flags::EXECUTE,
        Access::ReadWrite => base | Flags::WRITE,
        Access::ReadAfterRelocation => base | Flags::WRITE | Flags::RELRO,
    }
}

/// The EXE manifest (`docs/spec/ONBF-manifest-keys.md`; errata EX3).
fn manifest(build_id: [u8; 32], program: &Carried, options: &ExeOptions<'_>) -> Value {
    let mut keys = image::shared_keys(
        build_id,
        program.entry,
        &options.toolchain,
        &options.flags,
        options.cpu_features,
    );
    keys.insert(
        6,
        Value::Array(vec![
            Value::Unsigned(u64::from(origin_version::USER_ABI_MAJOR)),
            Value::Unsigned(u64::from(origin_version::USER_ABI_MINOR)),
        ]),
    );
    keys.insert(7, Value::Unsigned(program.span));
    keys.insert(
        8,
        Value::Map(BTreeMap::from([
            (0, Value::Unsigned(options.stack.reserve)),
            (1, Value::Unsigned(options.stack.commit)),
        ])),
    );
    Value::Map(keys)
}

/// Converts the `rust-lld` output of a program into an EXE image and the table of its import
/// slots, verifies the image in-process, and returns both. Nothing is returned on any error.
///
/// # Errors
///
/// [`Error`]: the ELF input breaks the contract, an option is out of range, or the finished image
/// failed its verification.
pub fn pack(file: &[u8], options: &ExeOptions<'_>) -> Result<PackedExe, Error> {
    if options.cpu_features & !KNOWN_CPU_FEATURES != 0 {
        return Err(Error::CpuFeatures(
            options.cpu_features & !KNOWN_CPU_FEATURES,
        ));
    }
    options.toolchain.validate().map_err(Error::Toolchain)?;
    if !options.stack.is_valid() {
        return Err(Error::Stack(options.stack));
    }
    let program = carried::describe_program(file, options.core).map_err(|e| match e {
        CarriedError::Elf(e) => Error::Elf(e),
        other => Error::Program(other),
    })?;
    let count = program.segments.len();
    if !u32::try_from(count).is_ok_and(|count| count <= MAX_SEGMENTS_EXE_LIB) {
        return Err(Error::TooManySegments(count));
    }
    let words =
        relr::encode(&program.relocations).map_err(|e| Error::Layout(LayoutError::Relr(e)))?;
    let segments = program
        .segments
        .iter()
        .map(|s| {
            let mut content = s.bytes.clone();
            if s.access == Access::ReadExecute {
                pad_to_page(&mut content)?;
                let pages = u64::try_from(content.len())
                    .map_err(|_| Error::Layout(LayoutError::TooLarge))?;
                if s.size != pages {
                    return Err(Error::ExecutableMemory {
                        memory: s.size,
                        pages,
                    });
                }
            }
            Ok(SegmentSpec {
                flags: segment_flags(s.access),
                rva: s.rva,
                mem_size: s.size,
                content,
            })
        })
        .collect::<Result<Vec<_>, Error>>()?;
    let build_id = image::build_id(&segments);
    let manifest_bytes = manifest(build_id, &program, options).encode();
    let written = image::write(Profile::Exe, manifest_bytes, &segments, &words)?;
    let verified = verify(&written.bytes).map_err(Error::Verify)?;
    check_matches(&verified, &program, &segments, options).map_err(Error::Verify)?;
    check_imports(&verified, &program.imports).map_err(Error::Verify)?;
    Ok(PackedExe {
        bytes: written.bytes,
        sections: written.sections,
        segments: count,
        relocations: program.relocations.len(),
        imports: Imports {
            build_id,
            core: program.core,
            slots: program.imports,
        },
    })
}

/// Pads `content` with zeros to a whole number of pages.
fn pad_to_page(content: &mut Vec<u8>) -> Result<(), Error> {
    let page = usize::try_from(PAGE_SIZE).map_err(|_| Error::Layout(LayoutError::TooLarge))?;
    let whole = content
        .len()
        .checked_next_multiple_of(page)
        .ok_or(Error::Layout(LayoutError::TooLarge))?;
    content.resize(whole, 0);
    Ok(())
}

/// Checks the table of import slots against the verified image it goes beside: each slot lies in
/// the content of a segment that is read-only once relocated, holds zero there, is no relocation,
/// and comes after the one before it without touching it.
pub(crate) fn check_imports(v: &VerifiedExe, slots: &[CarriedImport]) -> Result<(), VerifyError> {
    let relro = Flags::READ | Flags::WRITE | Flags::RELRO;
    let mut next = 0;
    for import in slots {
        let bytes = v
            .segments
            .iter()
            .filter(|s| s.flags & relro == relro)
            .find_map(|s| {
                let at = usize::try_from(import.slot.checked_sub(s.rva)?).ok()?;
                s.content.get(at..at.checked_add(8)?)
            });
        if import.slot < next || bytes != Some(&[0; 8][..]) || v.relocations.contains(&import.slot)
        {
            return Err(VerifyError::Mismatch("import slots"));
        }
        next = import.slot.saturating_add(8);
    }
    Ok(())
}

/// Checks that the verified image says exactly what the packer meant to write.
pub(crate) fn check_matches(
    v: &VerifiedExe,
    program: &Carried,
    segments: &[SegmentSpec],
    options: &ExeOptions<'_>,
) -> Result<(), VerifyError> {
    let mismatch = |what| Err(VerifyError::Mismatch(what));
    if v.entry != program.entry || v.image_span != program.span {
        return mismatch("entry or span");
    }
    if v.relocations != program.relocations {
        return mismatch("relocation slots");
    }
    // `cet.shstk` is true in every image this tool writes (`image::shared_keys`).
    if v.cpu_features != options.cpu_features
        || !v.shadow_stack
        || v.toolchain != options.toolchain
        || v.stack != options.stack
    {
        return mismatch("manifest options");
    }
    if v.abi
        != (
            origin_version::USER_ABI_MAJOR,
            origin_version::USER_ABI_MINOR,
        )
    {
        return mismatch("userspace ABI");
    }
    if v.flags_digest != Sha256::digest(options.flags.as_bytes()) {
        return mismatch("flags digest");
    }
    let same = v.segments.len() == segments.len()
        && v.segments.iter().zip(segments).all(|(got, want)| {
            got.rva == want.rva
                && got.mem_size == want.mem_size
                && got.flags == want.flags
                && got.content == want.content
        });
    if !same {
        return mismatch("segment contents or placement");
    }
    Ok(())
}

/// Verifies an EXE image as the boot loader and the Loader Service will, plus the layout rules of
/// `onbf-pack`:
/// - `Image::parse` in developer mode (the image may be unsigned), and the content digest
///   (SHA-512);
/// - the manifest's SHA-256, `ExeManifest::decode` and `check_against`;
/// - every segment's Merkle root and its MERKLE section, and the `build_id`;
/// - the pages of the file that may be mapped executable (ADR-0002 Amendment 8, F4);
/// - the RELOCS SHA-256 and every word and slot of it ([`read_relocs`]).
///
/// # Errors
///
/// [`VerifyError`], at the first check that fails.
pub fn verify(bytes: &[u8]) -> Result<VerifiedExe, VerifyError> {
    use VerifyError as V;
    let opened = image::open(bytes)?;
    if opened.image.header().profile != Profile::Exe {
        return Err(V::NotExe);
    }
    let manifest = ExeManifest::decode(opened.manifest()?).map_err(V::Manifest)?;
    manifest.check_against(&opened.image).map_err(V::Manifest)?;
    let (segments, build_id) = opened.segments()?;
    if build_id != manifest.build_id {
        return Err(V::BuildId);
    }
    let executable = executable_pages(&opened.image).map_err(V::Executable)?;
    let mut relocations = Vec::new();
    if let Some(section) = opened
        .sections
        .iter()
        .find(|s| s.entry.kind() == Kind::Relocs)
    {
        section
            .verify_sha256(Sha256::digest)
            .map_err(V::Container)?;
        read_relocs(&opened.image, section, |slot| relocations.push(slot))
            .map_err(V::RelocsContent)?;
    }
    let t = manifest.toolchain;
    Ok(VerifiedExe {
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
        abi: manifest.abi,
        image_span: manifest.image_span,
        stack: Stack {
            reserve: manifest.stack.reserve,
            commit: manifest.stack.commit,
        },
        segments,
        relocations,
        executable,
    })
}

/// The first line of the table [`Imports::rust`] writes for `name`.
#[must_use]
pub fn generated_line(name: &str) -> String {
    format!("// @generated by `onbf-pack exe` from the linker output for `{name}`. Do not edit.\n")
}

/// Whether the file `present`, where the table for `name` is to go, may be replaced: only an
/// earlier table of the same program may. A path given by mistake is then no file lost.
#[must_use]
pub fn may_replace(name: &str, present: &[u8]) -> bool {
    present.starts_with(generated_line(name).as_bytes())
}

impl Imports {
    /// The table as a Rust file, for the build of the loader that will start the image (TASKS item
    /// 247). It defines `pub(crate) static {NAME}: ProgramImports`, with the loader's
    /// `ProgramImports` and `Import` in scope where it is included. An import names its
    /// export by its place among `origin.core`'s exports in name order, as a carried program's
    /// does ([`Carried::rust`]), and `core` is the release fingerprint of that list, so a loader
    /// can refuse a table made against another `origin.core`.
    ///
    /// # Errors
    ///
    /// [`CarriedError::Name`] if `name` is not a lower-case Rust identifier of at most 64 bytes.
    pub fn rust(&self, name: &str) -> Result<String, CarriedError> {
        carried::check_name(name)?;
        let mut text = generated_line(name);
        text.push_str(&format!(
            "// The import slots of one EXE image, which has no section for them yet (errata EX3).\n\
             // The image's build_id: {}.\n\
             \n\
             /// Where `{name}` reaches `origin.core`.\n\
             pub(crate) static {}: ProgramImports = ProgramImports {{\n    \
             name: \"{name}\",\n    \
             build_id: [\n",
            hex(&self.build_id),
            name.to_ascii_uppercase(),
        ));
        text.push_str(&carried::digest_rows(&self.build_id));
        text.push_str("    ],\n");
        text.push_str(&carried::core_field(self.core.as_ref()));
        text.push_str("    imports: &[\n");
        text.push_str(&carried::import_rows(&self.slots));
        text.push_str("    ],\n};\n");
        Ok(text)
    }
}
