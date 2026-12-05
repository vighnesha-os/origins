//! What verifying a kernel's image ([`crate::kernel`]) and a program's ([`crate::program`]) have in
//! common.

use core::fmt;

use onbf_format::{Compression, Image, Integrity, Kind, NO_MERKLE, Section};
use onbf_verify::{BlockError, VerifyError};
use origin_crypto::{Sha256, Sha512};

/// Why a section's bytes are refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectionFault {
    /// The section is compressed; the loader has no decompressor.
    Compressed(u16),
    /// The section's content does not match its SHA-256 digest or Merkle root.
    Digest(u16),
    /// The MERKLE section is not the hash blocks of the section it serves.
    MerkleBlocks(u16),
}

impl fmt::Display for SectionFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Compressed(i) => write!(f, "section {i} is compressed"),
            Self::Digest(i) => write!(f, "section {i} does not match its digest"),
            Self::MerkleBlocks(i) => write!(
                f,
                "section {i} (MERKLE) is not the hash blocks of the section it serves"
            ),
        }
    }
}

/// The SHA-512 of the header and the section table, for [`Image::verify_content_digest`].
pub(crate) fn sha512(parts: &[&[u8]; 3]) -> [u8; 64] {
    let mut h = Sha512::new();
    for p in parts {
        h.update(p);
    }
    h.finalize()
}

/// Checks every section against its digest, so that every byte of the image is verified
/// before any of it is used (ONBF §4.5). A MERKLE section is not hashed on its own: it is
/// compared with the hash blocks of the section it serves, which `parse` has shown exists and
/// is unique (errata C9), in the pass that hashes that section.
pub(crate) fn check_sections(image: &Image<'_>) -> Result<(), SectionFault> {
    for s in image.sections() {
        if s.entry.kind() == Kind::Merkle {
            continue;
        }
        if s.entry.compression != Compression::None {
            return Err(SectionFault::Compressed(s.index));
        }
        match s.entry.integrity {
            Integrity::Sha256 if Sha256::digest(s.stored) == s.entry.digest => {}
            Integrity::Merkle if s.entry.merkle_index != NO_MERKLE => check_tree(image, &s)?,
            Integrity::Merkle if onbf_merkle::root(s.stored).is_ok_and(|r| r == s.entry.digest) => {
            }
            _ => return Err(SectionFault::Digest(s.index)),
        }
    }
    Ok(())
}

/// Checks section `s`, whose tree has hash blocks, and its MERKLE section together.
fn check_tree(image: &Image<'_>, s: &Section<'_>) -> Result<(), SectionFault> {
    let merkle = usize::try_from(s.entry.merkle_index)
        .ok()
        .and_then(|i| image.section(i))
        .ok_or(SectionFault::Digest(s.index))?;
    onbf_merkle::verify_tree(&s.entry.digest, s.stored, merkle.stored).map_err(|e| match e {
        onbf_merkle::Error::HashMismatch { .. } => SectionFault::MerkleBlocks(merkle.index),
        _ => SectionFault::Digest(s.index),
    })
}

/// Says why a signature block was refused: that of `image` ("a KRN image"), whose statement must
/// name `profile`, in the role `role`.
pub(crate) fn say_block_error(
    f: &mut fmt::Formatter<'_>,
    e: &BlockError,
    image: &str,
    profile: &str,
    role: &str,
) -> fmt::Result {
    match e {
        BlockError::StoreKey(at) => write!(
            f,
            "this loader's own trust store is wrong: key {at} does not fit its role's suite"
        ),
        BlockError::Malformed(e) => write!(f, "malformed signature block ({e:?})"),
        BlockError::EntryCount(n) => write!(
            f,
            "the signature block holds {n} entries; {image} has exactly one"
        ),
        BlockError::Role(found) => write!(f, "the signature's role ({found:?}) is not {role}"),
        BlockError::ChainNotSupported => f.write_str(
            "the signature carries a certificate chain, which this loader cannot verify yet",
        ),
        BlockError::UntrustedKey => f.write_str("signed by a key this loader does not trust"),
        BlockError::Entry(VerifyError::Digest) => f.write_str(
            "the signed statement does not name this image (its content digest differs)",
        ),
        BlockError::Entry(VerifyError::Profile) => write!(
            f,
            "the signed statement does not name this image (its profile is not {profile})"
        ),
        BlockError::Entry(VerifyError::Ed25519(e)) => write!(
            f,
            "the Ed25519 signature does not verify over the statement ({e:?}): the signature or the statement was altered"
        ),
        BlockError::Entry(VerifyError::MlDsa(e)) => write!(
            f,
            "the ML-DSA signature does not verify over the statement ({e:?}): the signature or the statement was altered"
        ),
        BlockError::Entry(VerifyError::KeyId | VerifyError::KeyLength) => {
            f.write_str("a trust-store key does not fit this signature's suite")
        }
    }
}
