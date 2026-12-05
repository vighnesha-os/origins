//! The first program's image: verifying it, and what the kernel is told of it (ADR-0002
//! Amendment 8, F1 to F4; ONBF errata EX1 to EX7).
//!
//! The image is untrusted until its signature verifies. Whatever is wrong with it, the boot goes
//! on without it (F3): the loader says why in one line, and the kernel is handed no entry for it.

use core::fmt;

use onbf_format::{
    Error as FormatError, ExeManifest, ExecutableError, Image, ManifestError, ParseOptions,
    Profile, SectionError, executable_pages,
};
use onbf_verify::{BlockError, TrustedKey, verify_program_block};
use origin_boot_info::{CitRoot, CitRootKind, MAX_PROGRAM_IMAGE};
use origin_crypto::Sha256;

use crate::file::FileError;
use crate::image::{self, SectionFault, check_sections, sha512};
use crate::uefi::Status;

/// Where the image is, on the volume the loader was loaded from (F1).
pub const PATH: &str = "\\EFI\\ORIGIN\\FIRST.OSE";
/// The most bytes it may have (F1).
pub const MAX_FILE: u64 = MAX_PROGRAM_IMAGE;

/// Why there is no program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgramError {
    /// The file was not read.
    File(FileError),
    /// The image carries no signature. Developer mode does not accept that of a program.
    Unsigned,
    /// The container is malformed, or newer than this loader.
    Parse(FormatError),
    /// The image is not an EXE.
    NotExe,
    /// The SHA-512 content digest does not match.
    ContentDigest,
    /// The signature block was refused.
    Signature(BlockError),
    /// The manifest section failed its SHA-256 check.
    ManifestDigest(FormatError),
    /// The manifest is invalid, does not fit the image, or is newer than this loader.
    Manifest(ManifestError),
    /// A section's bytes were refused.
    Section(SectionFault),
    /// The image has no pages that may be mapped executable.
    Executable(ExecutableError),
    /// The page hashes could not be made, for want of memory.
    Memory(Status),
}

impl From<FileError> for ProgramError {
    fn from(error: FileError) -> Self {
        Self::File(error)
    }
}

impl ProgramError {
    /// Whether the image may be a good one that this system cannot run yet, which is said apart
    /// from an image that is wrong.
    const fn not_supported(&self) -> bool {
        matches!(
            self,
            Self::Parse(
                FormatError::UnsupportedFormatMajor(_)
                    | FormatError::Section {
                        error: SectionError::KindNotSupported(_),
                        ..
                    }
            ) | Self::Manifest(
                ManifestError::UnsupportedSchema(_)
                    | ManifestError::KeyNotSupported(_)
                    | ManifestError::IbtNotSupported
            ) | Self::Section(SectionFault::Compressed(_))
                | Self::Signature(BlockError::ChainNotSupported)
                | Self::Executable(_)
        )
    }
}

impl fmt::Display for ProgramError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.not_supported() {
            f.write_str("not supported: ")?;
        }
        match self {
            Self::File(FileError::Firmware(Status::NOT_FOUND)) => f.write_str("absent"),
            Self::File(FileError::Size(0)) => f.write_str("empty"),
            Self::File(FileError::Size(size)) => write!(
                f,
                "too large: {size} bytes, where {MAX_FILE} are the most; it was not read"
            ),
            Self::File(FileError::Short) => f.write_str("the file ends before the size it states"),
            Self::File(FileError::Firmware(status)) => write!(f, "the file cannot be read: {status:?}"),
            Self::Unsigned => f.write_str(
                "bad signature: none, and a program needs one by an origin-boot-program key in every mode",
            ),
            Self::Parse(e) if self.not_supported() => write!(f, "{e:?}"),
            Self::Parse(e) => write!(f, "not parsable: {e:?}"),
            Self::NotExe => f.write_str("not a program's image (EXE)"),
            Self::ContentDigest => f.write_str("content digest (SHA-512) mismatch"),
            Self::Signature(e) => {
                f.write_str(match e {
                    BlockError::Role(_) => "wrong role: ",
                    BlockError::StoreKey(_) | BlockError::ChainNotSupported => "",
                    _ => "bad signature: ",
                })?;
                image::say_block_error(f, e, "an EXE image", "EXE", "origin-boot-program")
            }
            Self::ManifestDigest(e) => write!(f, "manifest digest mismatch ({e:?})"),
            Self::Manifest(e) if self.not_supported() => write!(f, "{e:?}"),
            Self::Manifest(e) => write!(f, "invalid EXE manifest ({e:?})"),
            Self::Section(e) => write!(f, "{e}"),
            Self::Executable(ExecutableError::Segments(n)) => {
                write!(f, "{n} executable segments, where a program has exactly one")
            }
            Self::Executable(ExecutableError::Shared) => f.write_str(
                "the file's pages of the executable segment are not that segment's alone",
            ),
            Self::Executable(ExecutableError::Memory { memory, pages }) => write!(
                f,
                "the executable segment takes {memory} bytes of memory and has {pages} in the file"
            ),
            Self::Memory(status) => write!(f, "no memory for its page hashes: {status:?}"),
        }
    }
}

/// A program's image that passed every check.
#[derive(Clone, Copy, Debug)]
pub struct Verified<'a> {
    file: &'a [u8],
    /// The decoded manifest.
    pub manifest: ExeManifest<'a>,
    /// The key ID of the verified signer.
    pub signer: [u8; 32],
    /// The range of the file that may be mapped executable, as an offset and a length.
    pub execute: (u64, u64),
}

/// Verifies `file`, in this order: the container, the profile, the content digest, the signature,
/// the manifest, every section's digest, the manifest's `build_id` (errata EX5), and the pages that
/// may be mapped executable. Nothing of the file beyond its header and section table is read before
/// its signature verifies, by a key that `store` ([`crate::trust::STORE`]) trusts for a program.
///
/// # Errors
///
/// [`ProgramError`], at the first check that fails.
pub fn verify<'a>(file: &'a [u8], store: &[TrustedKey<'_>]) -> Result<Verified<'a>, ProgramError> {
    let image = Image::parse(file, ParseOptions::default()).map_err(|e| match e {
        FormatError::UnsignedNotAllowed => ProgramError::Unsigned,
        other => ProgramError::Parse(other),
    })?;
    if image.header().profile != Profile::Exe {
        return Err(ProgramError::NotExe);
    }
    image
        .verify_content_digest(sha512)
        .map_err(|_| ProgramError::ContentDigest)?;
    let block = image.signature_block().ok_or(ProgramError::Unsigned)?;
    let signer = verify_program_block(block, store, &image.header().content_digest)
        .map_err(ProgramError::Signature)?;

    let section = image
        .manifest()
        .ok_or(ProgramError::Parse(FormatError::ManifestCount))?;
    section
        .verify_sha256(Sha256::digest)
        .map_err(ProgramError::ManifestDigest)?;
    let manifest = ExeManifest::decode(section.stored).map_err(ProgramError::Manifest)?;
    manifest
        .check_against(&image)
        .map_err(ProgramError::Manifest)?;
    check_sections(&image).map_err(ProgramError::Section)?;
    manifest
        .check_build_id(&image, |contents| {
            let mut h = Sha256::new();
            contents.for_each(|content| h.update(content));
            h.finalize()
        })
        .map_err(ProgramError::Manifest)?;
    let execute = executable_pages(&image).map_err(ProgramError::Executable)?;
    Ok(Verified {
        file,
        manifest,
        signer,
        execute,
    })
}

impl Verified<'_> {
    /// How many pages the file is, the last one counted whole: as many page hashes as
    /// [`Verified::entry`] writes.
    pub fn pages(&self) -> usize {
        self.file.len().div_ceil(4096)
    }

    /// Hashes the file, writes the hash of each of its pages into `hashes`, which must be
    /// [`Verified::pages`] of them, and returns the kernel's entry for it. `image` is the file's
    /// physical address, and `page_hashes` that of `hashes`.
    ///
    /// # Errors
    ///
    /// [`onbf_merkle::Error`], if `hashes` has another length.
    pub fn entry(
        &self,
        image: u64,
        page_hashes: u64,
        hashes: &mut [[u8; 32]],
    ) -> Result<CitRoot, onbf_merkle::Error> {
        let root = onbf_merkle::root_and_leaves(self.file, hashes)?;
        Ok(CitRoot {
            root,
            kind: CitRootKind::Program as u32,
            reserved: 0,
            image,
            image_len: self.file.len() as u64,
            page_hashes,
            page_hash_count: hashes.len() as u64,
            execute_offset: self.execute.0,
            execute_len: self.execute.1,
            reserved_tail: 0,
        })
    }
}

#[cfg(test)]
mod tests;
