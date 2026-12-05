//! The signature block (ONBF §7.1) written from the fuzzer's choices, and its parser and
//! verifiers run.
//!
//! A fuzzed signature never verifies, so what is reached is everything before the arithmetic
//! succeeds: the block's framing, each entry's OCBOR-1 map and statement, the key and digest
//! checks of `onbf-verify`, and the signature verifiers' decoding of what they are given.
//! The verifiers are also called directly on each entry's signature bytes, because
//! `verify_entry` stops at the first signature that fails and so never hands a fuzzed ML-DSA
//! signature to its verifier: Ed25519 and ML-DSA-87 with the test kernel key, and ML-DSA-65 with
//! a real ML-DSA-65 test key (TASKS item 153). No committed ML-DSA-65 signature is over an ONBF
//! statement, so no input here passes ML-DSA-65's comparison of c̃ under that key either.

use arbitrary::{Result, Unstructured};
use onbf_format::signature::{Entry, Role, SignatureBlock, Suite};
use onbf_verify::{TrustedKey, key_id, verify_entry, verify_krn_block, verify_program_block};
use origin_boot_uefi::trust::STORE;
use origin_crypto::{
    MLDSA65_SIGNATURE_BYTES, MLDSA87_PUBLIC_KEY_BYTES, MLDSA87_SIGNATURE_BYTES, MlDsaError,
    ed25519_verify, mldsa65_verify, mldsa87_verify,
};

use crate::ocbor::{bytes, head, item, text, uint};

/// The block's magic (§7.1).
const MAGIC: &[u8; 8] = b"ONBFSIG1";
/// The kernel role and its suite (§7.2): what the test key in the loader's store signs as.
const ROLE_KERNEL: u64 = 4;
/// The role of a program that the boot loader reads (errata EX2), and the EXE profile's ID.
const ROLE_BOOT_PROGRAM: u64 = 6;
const EXE: u64 = 1;

/// Writes a signature block whose statements carry `content_digest` and `profile`, so that
/// the checks of `onbf-verify` before the signature arithmetic are reached. With probability
/// set by `u`, the framing or one field is broken.
pub fn block(u: &mut Unstructured<'_>, content_digest: &[u8; 64], profile: u64) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    if u.ratio(63, 64)? {
        out.extend_from_slice(MAGIC);
    } else {
        let m: [u8; 8] = u.arbitrary()?;
        out.extend_from_slice(&m);
    }
    let version: u32 = if u.ratio(63, 64)? { 1 } else { u.arbitrary()? };
    out.extend_from_slice(&version.to_le_bytes());
    let entries: u32 = u.int_in_range(1..=3)?;
    let declared: u32 = if u.ratio(31, 32)? {
        entries
    } else {
        u.arbitrary()?
    };
    out.extend_from_slice(&declared.to_le_bytes());
    for index in 0..entries {
        let body = entry(u, content_digest, profile, index)?;
        let size = u32::try_from(body.len()).unwrap_or(u32::MAX);
        let size = if u.ratio(31, 32)? {
            size
        } else {
            u.arbitrary()?
        };
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&body);
    }
    if u.ratio(1, 32)? {
        let n = u.int_in_range(1..=16)?;
        out.extend_from_slice(u.bytes(n.min(u.len()))?);
    }
    Ok(out)
}

/// One entry's OCBOR-1 map (§7.1): seven fields in key order, one of them perhaps replaced
/// by an arbitrary item. Entry `index` takes a role of its own (kernel, or for an EXE its program's,
/// then release, then publisher), since a block may not hold two entries of one role and one key.
fn entry(
    u: &mut Unstructured<'_>,
    content_digest: &[u8; 64],
    profile: u64,
    index: u32,
) -> Result<Vec<u8>> {
    let role: u64 = if u.ratio(31, 32)? {
        let first = if profile == EXE {
            ROLE_BOOT_PROGRAM
        } else {
            ROLE_KERNEL
        };
        [first, 5, 1][usize::try_from(index).unwrap_or(0).min(2)]
    } else {
        u.int_in_range(0..=6)?
    };
    // Kernel, release and boot-program keys use Ed25519 + ML-DSA-87 (suite 2; errata EX4), the
    // others ML-DSA-65.
    let suite: u64 = if u.ratio(31, 32)? {
        if role >= 4 { 2 } else { 1 }
    } else {
        u.int_in_range(0..=3)?
    };
    let spoil: u32 = if u.ratio(1, 16)? {
        u.int_in_range(1..=7)?
    } else {
        0
    };
    let mut out = Vec::new();
    head(&mut out, 5, 7);
    for key in 1..=7u32 {
        uint(&mut out, u64::from(key));
        if key == spoil {
            item(u, &mut out, 1)?;
            continue;
        }
        match key {
            1 => uint(&mut out, role),
            2 => uint(&mut out, suite),
            3 => {
                let id = match STORE.first() {
                    Some(trusted) if u.ratio(15, 16)? => key_id(&trusted.key),
                    _ => u.arbitrary()?,
                };
                bytes(&mut out, &id);
            }
            4 => {
                // The chain of certificates (§7.3) is empty in every block the parser takes (errata
                // A28), so it is mostly that. Now and then it holds maps, mostly valid OCBOR-1
                // bytes, or an arbitrary item.
                let n = if u.ratio(31, 32)? {
                    0
                } else {
                    u.int_in_range(1..=2)?
                };
                head(&mut out, 4, n);
                for _ in 0..n {
                    head(&mut out, 5, 1);
                    uint(&mut out, 1);
                    if u.ratio(15, 16)? {
                        let k: [u8; 32] = u.arbitrary()?;
                        bytes(&mut out, &k);
                    } else {
                        item(u, &mut out, 3)?;
                    }
                }
            }
            5 => statement(u, &mut out, role, content_digest, profile)?,
            6 => {
                let sig = signature_bytes(u, 64)?;
                bytes(&mut out, &sig);
            }
            _ => {
                let len = if suite == 2 {
                    MLDSA87_SIGNATURE_BYTES
                } else {
                    MLDSA65_SIGNATURE_BYTES
                };
                let sig = signature_bytes(u, len)?;
                bytes(&mut out, &sig);
            }
        }
    }
    Ok(out)
}

/// The signed statement (§7.1), a map of seven fields.
fn statement(
    u: &mut Unstructured<'_>,
    out: &mut Vec<u8>,
    role: u64,
    content_digest: &[u8; 64],
    profile: u64,
) -> Result<()> {
    head(out, 5, 7);
    uint(out, 0);
    uint(out, if u.ratio(63, 64)? { 1 } else { u.arbitrary()? });
    uint(out, 1);
    // Another profile, or no profile at all (errata A30).
    uint(
        out,
        if u.ratio(15, 16)? {
            profile
        } else {
            other_profile(u)?
        },
    );
    uint(out, 2);
    if u.ratio(15, 16)? {
        bytes(out, content_digest);
    } else {
        let d: [u8; 64] = u.arbitrary()?;
        bytes(out, &d);
    }
    uint(out, 3);
    if u.ratio(31, 32)? {
        text(out, "origin-kernel");
    } else {
        let t: &str = u.arbitrary()?;
        text(out, t);
    }
    uint(out, 4);
    // Mostly a version SemVer 2.0.0 allows, now and then one it does not. Each field is broken
    // rarely, since a block holds up to three entries and one broken field refuses it.
    let version = if u.ratio(31, 32)? {
        *u.choose(&["0.1.0", "1.0.0-rc.1+build.7", "2.10.300-alpha.beta"])?
    } else {
        *u.choose(&["01.0.0", "1.0", "1.0.0-", "1.0.0+", "1.0.0-01"])?
    };
    text(out, version);
    uint(out, 5);
    uint(
        out,
        if u.ratio(31, 32)? {
            role
        } else {
            u.int_in_range(0..=6)?
        },
    );
    uint(out, 6);
    uint(out, u.arbitrary()?);
    Ok(())
}

/// `len` signature bytes: the fuzzer's, then zeros.
fn signature_bytes(u: &mut Unstructured<'_>, len: usize) -> Result<Vec<u8>> {
    let mut sig = vec![0u8; len];
    let n = len.min(u.len());
    sig[..n].copy_from_slice(u.bytes(n)?);
    Ok(sig)
}

/// Parses `block`, judges what the parser accepts, and runs every verifier over it:
/// `verify_entry` against each trusted key, `verify_krn_block` against the loader's store,
/// `verify_program_block` against the same keys trusted for a program, and the Ed25519 and ML-DSA verifiers directly on each entry's signatures.
///
/// # Panics
///
/// On a finding: an accepted block that breaks a rule of §7.1 its parser promises, or one that
/// verifies both as a kernel's and as a program's.
pub fn exercise(block: &[u8], content_digest: &[u8; 64], profile: u64) {
    if let Ok(parsed) = SignatureBlock::parse(block) {
        let mut entries = 0usize;
        for e in parsed.entries() {
            entries += 1;
            assert_eq!(
                e.key_id.len(),
                32,
                "ONBF §7.1: an accepted key_id is 32 bytes"
            );
            assert_eq!(
                e.sig_ed25519.len(),
                64,
                "ONBF §7.1: an accepted Ed25519 signature is 64 bytes"
            );
            assert_eq!(
                e.sig_mldsa.len(),
                e.suite.mldsa_signature_len(),
                "ONBF §7.1: an accepted ML-DSA signature has its suite's length"
            );
            assert_eq!(
                e.suite,
                e.role.suite(),
                "ONBF §7.2: an accepted entry's suite is its role's"
            );
            assert_eq!(
                e.statement.role, e.role,
                "ONBF §7.1: an accepted statement names its entry's role"
            );
            assert_eq!(
                e.statement.content_digest.len(),
                64,
                "ONBF §7.1: an accepted statement's digest is 64 bytes"
            );
            let after_id = e.key_id.as_ptr() as usize - block.as_ptr() as usize + e.key_id.len();
            assert_eq!(
                block.get(after_id..after_id + 2),
                Some(&[0x04, 0x80][..]),
                "ONBF errata A28: an accepted entry's chain (key 4) is not the empty array"
            );
            assert!(
                (1..=8).contains(&e.statement.profile),
                "ONBF errata A30: an accepted statement names profile {}",
                e.statement.profile
            );
            for trusted in STORE {
                let _ = verify_entry(e, &trusted.key, content_digest, profile);
            }
            verifiers(e);
        }
        assert!(
            (1..=8).contains(&entries),
            "ONBF §7.1: an accepted block holds 1 to 8 entries, not {entries}"
        );
    }
    let programs: Vec<TrustedKey<'_>> = STORE
        .iter()
        .map(|trusted| TrustedKey {
            role: Role::BootProgram,
            key: trusted.key,
        })
        .collect();
    let krn = verify_krn_block(block, STORE, content_digest).is_ok();
    let program = verify_program_block(block, &programs, content_digest).is_ok();
    assert!(
        !(krn && program),
        "ONBF errata EX2: one block verified as a kernel's and as a program's"
    );
    for (store, what) in [(STORE, "kernel"), (&programs[..], "program")] {
        let wrong = if what == "kernel" {
            verify_program_block(block, store, content_digest)
        } else {
            verify_krn_block(block, store, content_digest)
        };
        assert!(
            wrong.is_err(),
            "ONBF errata EX2: a block verified under a key that is trusted for the {what} role only"
        );
    }
}

/// The signature verifiers on an entry's signatures: Ed25519 and ML-DSA-87 with the test kernel
/// key, and ML-DSA-65, which has no key in the loader's store, with a real ML-DSA-65 test key
/// (TASKS item 153: [`crate::mldsa::suite1_key`]).
fn verifiers(e: &Entry<'_>) {
    let Some(trusted) = STORE.first() else {
        return;
    };
    if let Ok(sig) = <&[u8; 64]>::try_from(e.sig_ed25519) {
        let _ = ed25519_verify(trusted.key.ed25519, e.statement.bytes, sig);
    }
    match e.suite {
        Suite::Oss1R => {
            if let (Ok(pk), Ok(sig)) = (
                <&[u8; MLDSA87_PUBLIC_KEY_BYTES]>::try_from(trusted.key.mldsa),
                <&[u8; MLDSA87_SIGNATURE_BYTES]>::try_from(e.sig_mldsa),
            ) {
                let _ = mldsa87_verify(pk, e.statement.bytes, e.role.context(), sig);
            }
        }
        Suite::Oss1 => {
            let _ = suite1(e.statement.bytes, e.role.context(), e.sig_mldsa);
        }
    }
}

/// A suite-1 entry's ML-DSA-65 check, as [`verifiers`] makes it: against the real test key
/// [`crate::mldsa::suite1_key`], or `None` if the signature is not 3,309 bytes.
pub(crate) fn suite1(
    statement: &[u8],
    context: &[u8],
    sig_mldsa: &[u8],
) -> Option<Result<(), MlDsaError>> {
    let sig = <&[u8; MLDSA65_SIGNATURE_BYTES]>::try_from(sig_mldsa).ok()?;
    Some(mldsa65_verify(
        crate::mldsa::suite1_key(),
        statement,
        context,
        sig,
    ))
}

/// The content digest the raw target's statements are checked against, and that the seeds'
/// statements carry, so that `verify_entry` gets past its digest check on them.
pub const RAW_DIGEST: [u8; 64] = [0x5A; 64];

/// One of §1's eight profiles in seven draws of eight, so that blocks for every profile get past
/// the parser, and any number in the eighth, which errata A30 almost always refuses.
fn other_profile(u: &mut Unstructured<'_>) -> Result<u64> {
    if u.ratio(7, 8)? {
        u.int_in_range(1..=8)
    } else {
        u.arbitrary()
    }
}

/// The `signature` target: `data` as a whole block, against [`RAW_DIGEST`] and the KRN profile.
pub fn raw(data: &[u8]) {
    exercise(data, &RAW_DIGEST, 6);
}

/// What the `signature_built` target writes from `data`'s choices: the content digest and
/// profile a block is written against, and the block, if the writer finishes. ONBF's
/// N-version corpus (TASKS item 164) exports the block.
pub fn written(data: &[u8]) -> Option<([u8; 64], u64, Vec<u8>)> {
    let mut u = Unstructured::new(data);
    let digest: [u8; 64] = u.arbitrary().ok()?;
    let profile = if u.ratio(7, 8).ok()? {
        6
    } else {
        other_profile(&mut u).ok()?
    };
    let b = block(&mut u, &digest, profile).ok()?;
    Some((digest, profile, b))
}

/// The `signature_built` target: a block written from `data`'s choices, then its readers.
pub fn built(data: &[u8]) {
    if let Some((digest, profile, b)) = written(data) {
        exercise(&b, &digest, profile);
    }
}
