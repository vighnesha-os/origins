//! `vnbf-verify`: verification of one VNBF signature entry (VNBF §7.1–§7.2, encodings
//! S1–S4) against a public key the caller trusts.
//!
//! An entry verifies only if **all** of these hold, checked in this order:
//! 1. its key ID is SHA-256 of the key's canonical encoding (the VCBOR-1 `keys` map
//!    `{0: ed25519, 1: mldsa}`, S4), so the entry names this key;
//! 2. the key's ML-DSA length is the one the entry's suite requires;
//! 3. the statement's content digest equals the image's recomputed digest;
//! 4. the statement's profile equals the image header's profile;
//! 5. Ed25519 (RFC 8032, strict) verifies over the exact statement bytes;
//! 6. ML-DSA (FIPS 204, strict) verifies over the same bytes with the role's context string
//!    `vnbf/1/<role>`.
//!
//! [`verify_krn_block`] and [`verify_program_block`] add what an image needs that the boot loader
//! reads: which keys are trusted (a caller-supplied trust store, VNBF §8.1), and that the block
//! holds exactly one entry by a trusted key, in the role and for the profile that the function
//! stands for: `system-kernel` and KRN (§7.5), or `system-boot-program` and EXE (errata EX2).
//! **The caller decides what it verifies by the function it calls.** Neither the role nor the
//! profile is an argument, and neither is ever taken from the file. Certificate chains
//! (§7.3–§7.4) are not implemented yet: a block with an entry that carries one is refused, never
//! verified without it (errata V1, A28).
//!
//! Contract, as for the other freestanding libraries: `no_std`, no allocation, no `unsafe`,
//! no panics.
#![cfg_attr(not(test), no_std)]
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
        clippy::cast_possible_truncation
    )
)]

use intuence_crypto::{
    Ed25519Error, MlDsaError, Sha256, ed25519_verify, mldsa65_verify, mldsa87_verify,
};
use vnbf_format::Profile;
use vnbf_format::signature::{Entry, Role, SignatureBlock, SignatureError, Suite};

/// A signer's public keys.
#[derive(Clone, Copy, Debug)]
pub struct PublicKey<'a> {
    /// The Ed25519 key.
    pub ed25519: &'a [u8; 32],
    /// The ML-DSA key: 1,952 bytes (ML-DSA-65) or 2,592 bytes (ML-DSA-87).
    pub mldsa: &'a [u8],
}

/// Why an entry did not verify.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerifyError {
    /// The entry's key ID is not this key's.
    KeyId,
    /// The key's ML-DSA length does not fit the entry's suite.
    KeyLength,
    /// The statement's content digest is not the image's.
    Digest,
    /// The statement's profile is not the image's.
    Profile,
    /// The Ed25519 signature failed.
    Ed25519(Ed25519Error),
    /// The ML-DSA signature failed.
    MlDsa(MlDsaError),
}

/// VCBOR-1 head for a byte string of `len` bytes (lengths here are 32, 1,952 or 2,592; a
/// length beyond 16 bits yields an empty head, which no stored key ID can match).
fn bytes_head(len: usize, out: &mut [u8; 3]) -> &[u8] {
    match (u8::try_from(len), u16::try_from(len)) {
        (Ok(n), _) if n < 24 => {
            *out = [0x40 | n, 0, 0];
            out.get(..1).unwrap_or(&[])
        }
        (Ok(n), _) => {
            *out = [0x58, n, 0];
            out.get(..2).unwrap_or(&[])
        }
        (_, Ok(n)) => {
            let [hi, lo] = n.to_be_bytes();
            *out = [0x59, hi, lo];
            out.get(..3).unwrap_or(&[])
        }
        _ => &[],
    }
}

/// SHA-256 of the key's canonical encoding: the VCBOR-1 map `{0: ed25519, 1: mldsa}`.
pub fn key_id(key: &PublicKey<'_>) -> [u8; 32] {
    let mut h = Sha256::new();
    let mut head = [0u8; 3];
    h.update(&[0xA2, 0x00]);
    h.update(bytes_head(32, &mut head));
    h.update(key.ed25519);
    h.update(&[0x01]);
    h.update(bytes_head(key.mldsa.len(), &mut head));
    h.update(key.mldsa);
    h.finalize()
}

/// Verifies `entry` under `key` for an image whose content digest is `content_digest` and
/// whose header profile is `profile`.
pub fn verify_entry(
    entry: &Entry<'_>,
    key: &PublicKey<'_>,
    content_digest: &[u8; 64],
    profile: u64,
) -> Result<(), VerifyError> {
    if entry.key_id != key_id(key) {
        return Err(VerifyError::KeyId);
    }
    if key.mldsa.len() != entry.suite.mldsa_public_key_len() {
        return Err(VerifyError::KeyLength);
    }
    if entry.statement.content_digest != content_digest {
        return Err(VerifyError::Digest);
    }
    if entry.statement.profile != profile {
        return Err(VerifyError::Profile);
    }
    let message = entry.statement.bytes;
    let ed_sig: &[u8; 64] = entry
        .sig_ed25519
        .try_into()
        .map_err(|_| VerifyError::Ed25519(Ed25519Error::EquationFailed))?;
    ed25519_verify(key.ed25519, message, ed_sig).map_err(VerifyError::Ed25519)?;
    let context = entry.role.context();
    match entry.suite {
        Suite::Oss1 => {
            let (Ok(pk), Ok(sig)) = (key.mldsa.try_into(), entry.sig_mldsa.try_into()) else {
                return Err(VerifyError::KeyLength);
            };
            mldsa65_verify(pk, message, context, sig).map_err(VerifyError::MlDsa)
        }
        Suite::Oss1R => {
            let (Ok(pk), Ok(sig)) = (key.mldsa.try_into(), entry.sig_mldsa.try_into()) else {
                return Err(VerifyError::KeyLength);
            };
            mldsa87_verify(pk, message, context, sig).map_err(VerifyError::MlDsa)
        }
    }
}

/// A key a verifier trusts, and the one role it is trusted for (VNBF §7.4, §8.1).
#[derive(Clone, Copy, Debug)]
pub struct TrustedKey<'a> {
    /// The only role this key may sign in.
    pub role: Role,
    /// The public keys.
    pub key: PublicKey<'a>,
}

/// Why an image's signature block was refused (VNBF §7.1, §7.5; ADR-0002 B2 step 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockError {
    /// The trust store's key at this place is trusted for the role this image needs, and its
    /// ML-DSA key is not of the suite that role signs with (§7.2; errata EX4). The store is the
    /// verifier's own, so this says nothing about the image.
    StoreKey(usize),
    /// The block does not parse.
    Malformed(SignatureError),
    /// The block holds exactly one entry (errata V2); this one holds this many.
    EntryCount(usize),
    /// The entry's role is not the one this image needs (§7.5).
    Role(Role),
    /// An entry carries a certificate chain. VKC validation does not exist yet, so the chain
    /// cannot be honoured, and the parser refuses the block (errata V1, A28).
    ChainNotSupported,
    /// No key in the trust store has this entry's key ID and the role this image needs.
    UntrustedKey,
    /// The key was found, but the entry did not verify under it.
    Entry(VerifyError),
}

/// Verifies the signature block of a KRN image whose content digest is `content_digest`:
/// exactly one entry, in the role `system-kernel`, with no certificate chain, by a key in
/// `store`, with both signatures good over a statement that names a KRN image (VNBF §7.1, §7.5;
/// errata V1, V2). Returns the signer's key ID.
///
/// # Errors
///
/// [`BlockError`], at the first rule that does not hold.
pub fn verify_krn_block(
    block: &[u8],
    store: &[TrustedKey<'_>],
    content_digest: &[u8; 64],
) -> Result<[u8; 32], BlockError> {
    verify_block(block, store, content_digest, Role::Kernel, Profile::Krn)
}

/// Verifies the signature block of a program that the boot loader reads, an EXE image whose
/// content digest is `content_digest`: as [`verify_krn_block`], in the role `system-boot-program`
/// and over a statement that names an EXE image (errata EX2, EX4). No other role may sign one,
/// the kernel's included. Returns the signer's key ID.
///
/// **This reads the block and not the image's header.** The caller checks, as the boot loader does
/// for a kernel, that the header's profile is EXE and that `content_digest` is the header's and is
/// the image's.
///
/// # Errors
///
/// [`BlockError`], at the first rule that does not hold.
pub fn verify_program_block(
    block: &[u8],
    store: &[TrustedKey<'_>],
    content_digest: &[u8; 64],
) -> Result<[u8; 32], BlockError> {
    verify_block(
        block,
        store,
        content_digest,
        Role::BootProgram,
        Profile::Exe,
    )
}

/// What the two functions above share. `role` and `profile` are theirs to name, so this stays
/// private.
fn verify_block(
    block: &[u8],
    store: &[TrustedKey<'_>],
    content_digest: &[u8; 64],
    role: Role,
    profile: Profile,
) -> Result<[u8; 32], BlockError> {
    let key_len = role.suite().mldsa_public_key_len();
    let misfit = store
        .iter()
        .position(|trusted| trusted.role == role && trusted.key.mldsa.len() != key_len);
    if let Some(at) = misfit {
        return Err(BlockError::StoreKey(at));
    }
    let parsed = SignatureBlock::parse(block).map_err(|error| match error {
        // The parser's refusal, kept apart from a malformed block: it says "not supported".
        SignatureError::ChainNotSupported { .. } => BlockError::ChainNotSupported,
        other => BlockError::Malformed(other),
    })?;
    // Counted by a fold rather than by `count`, which a release build checks for overflow (TASKS
    // item 22). A block holds a handful of entries, so the count never clamps.
    let count = parsed.entries().fold(0usize, |n, _| n.saturating_add(1));
    let (Some(entry), 1) = (parsed.entries().next(), count) else {
        return Err(BlockError::EntryCount(count));
    };
    if entry.role != role {
        return Err(BlockError::Role(entry.role));
    }
    let found = store
        .iter()
        .filter(|trusted| trusted.role == role)
        .map(|trusted| (trusted, key_id(&trusted.key)))
        .find(|(_, id)| entry.key_id == id);
    let Some((trusted, id)) = found else {
        return Err(BlockError::UntrustedKey);
    };
    verify_entry(entry, &trusted.key, content_digest, profile as u64).map_err(BlockError::Entry)?;
    Ok(id)
}

#[cfg(test)]
#[path = "../../format/src/testing.rs"]
mod testing;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_soak;
