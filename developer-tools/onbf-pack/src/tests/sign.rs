//! Signing: the encoder against the independent Python one, the block's placement, the
//! self-check, the host key file's bytes, randomness that fails closed, and (when an OpenSSL
//! with ML-DSA is installed) OpenSSL verifying what this tool signed. The key file's checks as a
//! file (a symbolic link, not a regular file, its mode, never overwriting) are the command
//! line's, and its tests are in `tests/rustc_kernel.rs` (ADR-0011 Amendment 4, T1).

use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

use onbf_format::signature::{Role, SignatureBlock};
use onbf_format::{Image, ParseOptions};
use onbf_verify::{
    BlockError, PublicKey, TrustedKey, VerifyError, key_id, verify_entry, verify_krn_block,
    verify_program_block,
};
use origin_crypto::Sha512;

use super::elf_writer::TestElf;
use super::{exe, options};
use crate::krn;
use crate::sign::testing::{attach_block, block_bytes, statement_bytes};
use crate::sign::{
    HostKey, KEY_FILE_BYTES, NewKey, PublicKeys, Random, RandomError, SelfCheckError, SignError,
    SignOptions, Signatures, Signer, new_key, new_test_key, sign_krn, sign_program,
    sign_to_be_refused,
};

const OPTIONS: SignOptions = SignOptions {
    claimed_signing_time: 1_794_000_000,
};

/// The public texts of the two TEST-ONLY keys of `boot/uefi/trust`.
const KERNEL_TEST_KEY: &str = "TEST-ONLY origin-kernel key 1: the test trust store holds it";
const PROGRAM_TEST_KEY: &str = "TEST-ONLY origin-boot-program key 1: the test trust store holds it";

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

/// The block `runtime/onbf/verify/tools/make_fixture.py` built with its own CBOR encoder.
fn reference_block() -> Vec<u8> {
    let text = include_str!("../../../../runtime/onbf/verify/tests/vectors/kernel-block.txt");
    unhex(text.lines().find_map(|l| l.strip_prefix("block ")).unwrap())
}

/// The same encoder's block for an EXE (profile 1) signed in the role `origin-boot-program` (6).
fn reference_program_block() -> Vec<u8> {
    let text =
        include_str!("../../../../runtime/onbf/verify/tests/vectors/role-profile-blocks.txt");
    unhex(
        text.lines()
            .find_map(|l| l.strip_prefix("block 6 1 "))
            .unwrap(),
    )
}

fn unsigned_image() -> Vec<u8> {
    krn::pack(&TestElf::kernel().bytes(), &options())
        .expect("the ELF converts")
        .bytes
}

/// A signer that returns fixed bytes.
struct Stub {
    keys: PublicKeys,
    signatures: Signatures,
}

impl Stub {
    fn new(ed25519: usize, mldsa87: usize) -> Self {
        Self {
            keys: PublicKeys {
                ed25519: [9; 32],
                mldsa87: vec![7; 2592],
            },
            signatures: Signatures {
                ed25519: vec![0x22; ed25519],
                mldsa87: vec![0x33; mldsa87],
            },
        }
    }
}

impl Signer for Stub {
    fn public_keys(&self) -> &PublicKeys {
        &self.keys
    }
    fn sign(&self, _statement: &[u8], _context: &[u8]) -> Result<Signatures, SignError> {
        Ok(self.signatures.clone())
    }
}

/// A signer that must not be asked to sign.
struct NeverAsked(PublicKeys);

impl Signer for NeverAsked {
    fn public_keys(&self) -> &PublicKeys {
        &self.0
    }
    fn sign(&self, _statement: &[u8], _context: &[u8]) -> Result<Signatures, SignError> {
        panic!("this key was asked to sign");
    }
}

/// The statement and block encoders produce, byte for byte, what the independent Python
/// encoder wrote for the same fields: for a kernel, whose signed bytes no other profile's signing
/// may change, and for a program.
#[test]
fn the_encoders_match_the_reference_encoder() {
    matches_the_reference(Role::Kernel, &reference_block());
    matches_the_reference(Role::BootProgram, &reference_program_block());
}

fn matches_the_reference(role: Role, reference: &[u8]) {
    let parsed = SignatureBlock::parse(reference).unwrap();
    let entry = parsed.entries().next().unwrap();
    assert_eq!(entry.role, role);
    let digest: [u8; 64] = entry.statement.content_digest.try_into().unwrap();
    let time = entry.statement.claimed_signing_time;
    assert_eq!(
        statement_bytes(
            role,
            &digest,
            entry.statement.id,
            entry.statement.version,
            time
        ),
        entry.statement.bytes,
    );
    let id: [u8; 32] = entry.key_id.try_into().unwrap();
    let signatures = Signatures {
        ed25519: entry.sig_ed25519.to_vec(),
        mldsa87: entry.sig_mldsa.to_vec(),
    };
    assert_eq!(
        block_bytes(
            role,
            &id,
            &digest,
            entry.statement.id,
            entry.statement.version,
            time,
            &signatures
        ),
        reference
    );
}

/// The block lands at its canonical offset (errata C3), the padding is zero, the header says
/// where it is, and the content digest is untouched: a loader outside developer mode parses
/// the result and finds the block.
#[test]
fn attaching_a_block_gives_a_canonical_signed_image() {
    let image = unsigned_image();
    let block = reference_block();
    let signed = attach_block(&image, &block);
    let parsed = Image::parse(&signed, ParseOptions::default()).expect("a signed image parses");
    assert_eq!(parsed.signature_block(), Some(block.as_slice()));
    assert_eq!(signed[48..112], image[48..112]);
    let offset = u64::from_le_bytes(signed[32..40].try_into().unwrap());
    assert_eq!(
        offset,
        u64::try_from(image.len().next_multiple_of(8)).unwrap()
    );
    assert!(signed[image.len()..offset as usize].iter().all(|&b| b == 0));
    assert_eq!(
        u64::from_le_bytes(signed[40..48].try_into().unwrap()),
        block.len() as u64
    );
    parsed
        .verify_content_digest(|parts: &[&[u8]; 3]| {
            let mut h = Sha512::new();
            for p in parts {
                h.update(p);
            }
            h.finalize()
        })
        .expect("the header fields it wrote are outside the digest");
}

/// A signer whose output the loader would refuse: nothing is returned.
#[test]
fn the_self_check_refuses_a_signature_that_does_not_verify() {
    let result = sign_krn(&unsigned_image(), &Stub::new(64, 4627), &OPTIONS);
    match result {
        Err(SignError::SelfCheck(SelfCheckError::Block(BlockError::Entry(
            VerifyError::Ed25519(_),
        )))) => {}
        other => panic!("{other:?}"),
    }
}

#[test]
fn signatures_of_the_wrong_length_are_refused() {
    for (ed, ml, algorithm) in [(63, 4627, "Ed25519"), (64, 4626, "ML-DSA-87")] {
        let result = sign_krn(&unsigned_image(), &Stub::new(ed, ml), &OPTIONS);
        match result {
            Err(SignError::SignatureLength { algorithm: a, .. }) if a == algorithm => {}
            other => panic!("{algorithm}: {other:?}"),
        }
    }
}

#[test]
fn only_a_valid_unsigned_krn_image_can_be_signed() {
    let image = unsigned_image();
    let signed = attach_block(&image, &reference_block());
    assert_eq!(
        sign_krn(&signed, &Stub::new(64, 4627), &OPTIONS),
        Err(SignError::AlreadySigned)
    );
    assert!(matches!(
        sign_krn(b"not an image", &Stub::new(64, 4627), &OPTIONS),
        Err(SignError::Input(_))
    ));
    let mut tampered = image;
    tampered[60] ^= 1;
    assert!(matches!(
        sign_krn(&tampered, &Stub::new(64, 4627), &OPTIONS),
        Err(SignError::Input(_))
    ));
}

// ---------------------------------------------------------------- with the real signer

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("onbf-pack-sign-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn store(keys: &PublicKeys) -> [TrustedKey<'_>; 1] {
    store_for(Role::Kernel, keys)
}

fn store_for(role: Role, keys: &PublicKeys) -> [TrustedKey<'_>; 1] {
    [TrustedKey {
        role,
        key: PublicKey {
            ed25519: &keys.ed25519,
            mldsa: &keys.mldsa87,
        },
    }]
}

/// A `Random` from a counter run through SHA-256: different bytes each call, and never all
/// zero. Not a generator: what the tests need is fresh, filled bytes, not secret ones.
struct Counter(u64);

impl Random for Counter {
    fn fill(&mut self, out: &mut [u8]) -> Result<(), RandomError> {
        for chunk in out.chunks_mut(32) {
            self.0 += 1;
            let block = origin_crypto::Sha256::digest(&self.0.to_le_bytes());
            chunk.copy_from_slice(&block[..chunk.len()]);
        }
        Ok(())
    }
}

/// A `Random` that fails, counting how often it was asked.
struct Failing(Rc<Cell<usize>>);

impl Random for Failing {
    fn fill(&mut self, _out: &mut [u8]) -> Result<(), RandomError> {
        self.0.set(self.0.get() + 1);
        Err(RandomError("the test's generator is broken".into()))
    }
}

/// A `Random` that reports success and writes nothing.
struct Lazy;

impl Random for Lazy {
    fn fill(&mut self, _out: &mut [u8]) -> Result<(), RandomError> {
        Ok(())
    }
}

/// A fresh key from the counter `seed`, and its signer.
fn fresh(seed: u64) -> (NewKey, HostKey) {
    let new = new_key(&mut Counter(seed)).unwrap();
    let signer =
        HostKey::from_key_file(new.key_file.as_bytes(), Box::new(Counter(seed + 1000))).unwrap();
    (new, signer)
}

#[test]
fn host_key_signatures_verify_end_to_end() {
    let (new, signer) = fresh(1);
    let keys = new.public.clone();
    assert!(!new.is_test_key && !signer.is_test_key());
    assert_eq!(signer.public_keys(), &keys);
    assert_eq!(new.key_file.as_bytes().len(), KEY_FILE_BYTES);
    assert_eq!(&new.key_file.as_bytes()[..8], b"ONBFKEY1");
    assert_eq!(keys.key_id(), key_id(&store(&keys)[0].key));

    let image = unsigned_image();
    let signed = sign_krn(&image, &signer, &OPTIONS).unwrap();

    // Verify independently of `sign_krn`'s own self-check.
    let parsed = Image::parse(&signed, ParseOptions::default()).unwrap();
    let store = store(&keys);
    let block = parsed.signature_block().unwrap();
    let digest = parsed.header().content_digest;
    assert_eq!(digest, image[48..112]);
    assert_eq!(
        verify_krn_block(block, &store, &digest),
        Ok(key_id(&store[0].key))
    );
    // The statement says what `sign_krn` promises.
    let blocks = SignatureBlock::parse(block).unwrap();
    let entry = blocks.entries().next().unwrap();
    assert_eq!(entry.statement.id, crate::sign::KRN_ID);
    assert_eq!(entry.statement.version, origin_version::VERSION);
    assert_eq!(
        entry.statement.claimed_signing_time,
        OPTIONS.claimed_signing_time
    );

    // Hedged signing: a second signature over the same statement differs, and verifies.
    let again = sign_krn(&image, &signer, &OPTIONS).unwrap();
    assert_ne!(signed, again);
    let parsed = Image::parse(&again, ParseOptions::default()).unwrap();
    assert_eq!(
        verify_krn_block(parsed.signature_block().unwrap(), &store, &digest),
        Ok(key_id(&store[0].key))
    );

    // Another key's signature does not verify under this one.
    let (other, signer2) = fresh(2);
    let other_signed = sign_krn(&image, &signer2, &OPTIONS).unwrap();
    let parsed = Image::parse(&other_signed, ParseOptions::default()).unwrap();
    assert_eq!(
        verify_krn_block(parsed.signature_block().unwrap(), &store, &digest),
        Err(BlockError::UntrustedKey)
    );
    assert_ne!(other.public.ed25519, keys.ed25519);
}

/// A program is signed in its own role and profile, and no other function takes it for a kernel,
/// nor a kernel for a program, whatever the trust store says of the key.
#[test]
fn a_program_is_signed_in_its_own_role() {
    let (_, signer) = fresh(3);
    let keys = signer.public_keys().clone();
    let id = keys.key_id();
    let program = exe::unsigned();
    let kernel = unsigned_image();
    let signed = sign_program(&program, &signer, "origin-first", &OPTIONS).unwrap();
    exe::check_signed(&signed);
    assert_eq!(
        signed[48..112],
        program[48..112],
        "the digest is the image's"
    );

    let parsed = Image::parse(&signed, ParseOptions::default()).unwrap();
    let block = parsed.signature_block().unwrap();
    let digest = parsed.header().content_digest;
    let program_store = store_for(Role::BootProgram, &keys);
    let kernel_store = store_for(Role::Kernel, &keys);
    assert_eq!(verify_program_block(block, &program_store, &digest), Ok(id));
    // The statement says what `sign_program` promises.
    let blocks = SignatureBlock::parse(block).unwrap();
    let entry = blocks.entries().next().unwrap();
    assert_eq!(entry.statement.id, "origin-first");
    assert_eq!(entry.statement.version, origin_version::VERSION);
    assert_eq!(
        entry.statement.claimed_signing_time,
        OPTIONS.claimed_signing_time
    );
    // The same key, trusted for either role: the kernel's check refuses the program's block, and
    // the program's check the kernel's.
    let as_kernel = sign_krn(&kernel, &signer, &OPTIONS).unwrap();
    let parsed = Image::parse(&as_kernel, ParseOptions::default()).unwrap();
    let kernel_block = parsed.signature_block().unwrap();
    let kernel_digest = parsed.header().content_digest;
    for store in [&program_store, &kernel_store] {
        assert_eq!(
            verify_krn_block(block, store, &digest),
            Err(BlockError::Role(Role::BootProgram))
        );
        assert_eq!(
            verify_program_block(kernel_block, store, &kernel_digest),
            Err(BlockError::Role(Role::Kernel))
        );
    }
    // In its own role, a key that is trusted only in the other one is not trusted.
    assert_eq!(
        verify_program_block(block, &kernel_store, &digest),
        Err(BlockError::UntrustedKey)
    );
    assert_eq!(
        verify_krn_block(kernel_block, &program_store, &kernel_digest),
        Err(BlockError::UntrustedKey)
    );
    assert_eq!(
        verify_krn_block(kernel_block, &kernel_store, &kernel_digest),
        Ok(id)
    );

    // Neither signs the other's image.
    assert_eq!(
        sign_krn(&program, &signer, &OPTIONS),
        Err(SignError::Input(krn::VerifyError::NotKrn))
    );
    assert_eq!(
        sign_program(&kernel, &signer, "origin-first", &OPTIONS),
        Err(SignError::Input(krn::VerifyError::NotExe))
    );
    assert_eq!(
        sign_program(&signed, &signer, "origin-first", &OPTIONS),
        Err(SignError::AlreadySigned)
    );
}

#[test]
fn a_programs_id_is_printable_ascii() {
    let program = exe::unsigned();
    let (_, signer) = fresh(4);
    for id in ["", "caf\u{e9}", "a\nb", "a\u{7f}"] {
        assert_eq!(
            sign_program(&program, &signer, id, &OPTIONS),
            Err(SignError::Id),
            "{id:?}"
        );
    }
    for id in [" ", "~", "ORIGINS first program"] {
        exe::check_signed(&sign_program(&program, &signer, id, &OPTIONS).unwrap());
    }
}

#[test]
fn a_programs_signature_is_checked_before_it_is_returned() {
    assert!(matches!(
        sign_program(&exe::unsigned(), &Stub::new(64, 4627), "x", &OPTIONS),
        Err(SignError::SelfCheck(SelfCheckError::Block(
            BlockError::Entry(VerifyError::Ed25519(_))
        )))
    ));
}

/// A seed gives the same keys every time, and a different seed different ones. The boot
/// test's trusted key is the one whose public half is committed in `boot/uefi/trust`: it
/// was made by OpenSSL from the same seeds, so this also shows the two agree. The key file
/// says it holds a test key, and the signer made without a file is the same key.
#[test]
fn test_keys_come_from_their_seed_only() {
    let first = new_test_key("a label");
    let again = new_test_key("a label");
    let other = new_test_key("another label");
    assert_eq!(first.public, again.public);
    assert_eq!(first.key_file.as_bytes(), again.key_file.as_bytes());
    assert_ne!(first.public.ed25519, other.public.ed25519);
    assert_ne!(first.public.mldsa87, other.public.mldsa87);
    assert!(first.is_test_key);
    assert_eq!(&first.key_file.as_bytes()[..8], b"ONBFTKEY");

    let committed = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../boot/uefi/trust");
    let read = |name: String| fs::read(committed.join(name)).unwrap();
    for (label, name) in [
        (KERNEL_TEST_KEY, "TEST-ONLY-origin-kernel"),
        (PROGRAM_TEST_KEY, "TEST-ONLY-origin-boot-program"),
    ] {
        let public = new_test_key(label).public;
        assert_eq!(
            public.ed25519.as_slice(),
            read(format!("{name}.ed25519")),
            "{name}"
        );
        assert_eq!(public.mldsa87, read(format!("{name}.mldsa87")), "{name}");
    }

    let label = KERNEL_TEST_KEY;
    let trusted = new_test_key(label);

    let from_file =
        HostKey::from_key_file(trusted.key_file.as_bytes(), Box::new(Counter(5))).unwrap();
    let derived = HostKey::from_test_seed(label, Box::new(Counter(6)));
    assert!(from_file.is_test_key() && derived.is_test_key());
    assert_eq!(from_file.public_keys(), &trusted.public);
    assert_eq!(derived.public_keys(), &trusted.public);
    let signed = sign_krn(&unsigned_image(), &derived, &OPTIONS).unwrap();
    let parsed = Image::parse(&signed, ParseOptions::default()).unwrap();
    assert_eq!(
        verify_krn_block(
            parsed.signature_block().unwrap(),
            &store(&trusted.public),
            &parsed.header().content_digest
        ),
        Ok(trusted.public.key_id())
    );
}

/// An image that a loader must refuse is signed by the two TEST-ONLY keys and by no other, another
/// test key among them; and it is refused for its role, with signatures that are good.
#[test]
fn only_the_two_test_keys_sign_an_image_to_be_refused() {
    let program = exe::unsigned();
    let kernel = unsigned_image();
    let kernel_key = HostKey::from_test_seed(KERNEL_TEST_KEY, Box::new(Counter(7)));
    let program_key = HostKey::from_test_seed(PROGRAM_TEST_KEY, Box::new(Counter(8)));
    let trusted = |role, key: &HostKey| (role, key.public_keys().clone());
    let store = [
        trusted(Role::Kernel, &kernel_key),
        trusted(Role::BootProgram, &program_key),
    ];
    let store: Vec<TrustedKey<'_>> = store
        .iter()
        .map(|(role, keys)| store_for(*role, keys)[0])
        .collect();

    // Each image, in the other's role, by the key that is trusted in that role.
    for (image, role, key) in [
        (&program, Role::Kernel, &kernel_key),
        (&kernel, Role::BootProgram, &program_key),
    ] {
        let signed = sign_to_be_refused(image, key, role, &OPTIONS).unwrap();
        let parsed = Image::parse(&signed, ParseOptions::default()).unwrap();
        assert_eq!(
            parsed.header().content_digest[..],
            image[48..112],
            "the digest is the image's"
        );
        let profile = parsed.header().profile;
        let block = parsed.signature_block().unwrap();
        let digest = parsed.header().content_digest;
        // Both signatures are good, in this role and over this profile.
        let entries = SignatureBlock::parse(block).unwrap();
        let entry = entries.entries().next().unwrap();
        assert_eq!(entry.role, role);
        let trusted = store.iter().find(|trusted| trusted.role == role).unwrap();
        assert_eq!(
            verify_entry(entry, &trusted.key, &digest, profile as u64),
            Ok(())
        );
        // What the loader checks this image with names the role, and the other function the
        // profile.
        let of_the_image = Err(BlockError::Role(role));
        let of_the_role = Err(BlockError::Entry(VerifyError::Profile));
        let (as_kernel, as_program) = match role {
            Role::Kernel => (of_the_role, of_the_image),
            _ => (of_the_image, of_the_role),
        };
        assert_eq!(verify_krn_block(block, &store, &digest), as_kernel);
        assert_eq!(verify_program_block(block, &store, &digest), as_program);
        assert_eq!(
            sign_to_be_refused(&signed, key, role, &OPTIONS),
            Err(SignError::AlreadySigned)
        );
    }

    // Any other key is refused before anything is signed: a key of a person's, another test key,
    // and one that is a TEST-ONLY key in one half only.
    let (_, person) = fresh(9);
    let other = HostKey::from_test_seed("another label", Box::new(Counter(10)));
    let mut half = kernel_key.public_keys().clone();
    half.mldsa87 = program_key.public_keys().mldsa87.clone();
    let half = NeverAsked(half);
    for signer in [&person as &dyn Signer, &other, &half] {
        for role in [Role::Kernel, Role::BootProgram] {
            assert_eq!(
                sign_to_be_refused(&program, signer, role, &OPTIONS),
                Err(SignError::NotTestKey)
            );
        }
    }
}

/// The library's half of the key file's refusals: bytes that are not a key file, or a damaged
/// one. The file-system half (missing, a symbolic link, not a regular file, a group or other
/// permission bit) is the command line's, tested in `tests/rustc_kernel.rs`.
#[test]
fn a_damaged_or_foreign_key_file_is_refused() {
    let good = new_test_key("a label").key_file.as_bytes().to_vec();
    assert_eq!(good.len(), 104);
    let load_with = |bytes: &[u8]| HostKey::from_key_file(bytes, Box::new(Counter(9))).map(|_| ());
    let flipped = |at: usize| {
        let mut bytes = good.clone();
        bytes[at] ^= 1;
        bytes
    };
    // A real key's magic, for a second accepted form of the file.
    let real_key = [&b"ONBFKEY1"[..], &good[8..]].concat();
    assert_eq!(&good[..8], b"ONBFTKEY", "a key from a test seed says so");
    assert!(load_with(&real_key).is_ok());
    for (bytes, why) in [
        (good[..103].to_vec(), "not a key file: wrong length"),
        ([&good[..], &[0]].concat(), "not a key file: wrong length"),
        (Vec::new(), "not a key file: wrong length"),
        (
            [&b"NOTAKEY1"[..], &good[8..]].concat(),
            "not a key file: bad magic",
        ),
        (flipped(30), "damaged: its keys do not match its key ID"),
        (flipped(103), "damaged: its keys do not match its key ID"),
    ] {
        assert_eq!(load_with(&bytes), Err(SignError::KeyFile(why)));
    }
    assert!(load_with(&good).is_ok());
}

/// Randomness fails closed (ADR-0011 Amendment 4, T1; the coordinating session's ruling of
/// 2026-11-14): a `Random` that fails, or that reports success and fills nothing, stops key
/// generation and signing, and nothing is made or signed.
#[test]
fn randomness_that_fails_stops_keygen_and_signing() {
    let asked = Rc::new(Cell::new(0));
    let refused = new_key(&mut Failing(asked.clone())).map(|_| ());
    assert!(
        matches!(&refused, Err(SignError::Random(why)) if why.contains("broken")),
        "{refused:?}"
    );
    assert_eq!(asked.get(), 1, "it stops at the first failure");
    let refused = new_key(&mut Lazy).map(|_| ());
    assert!(
        matches!(&refused, Err(SignError::Random(why)) if why.contains("zero")),
        "{refused:?}"
    );

    let key = new_test_key("a label");
    let image = unsigned_image();
    let asked = Rc::new(Cell::new(0));
    let failing =
        HostKey::from_key_file(key.key_file.as_bytes(), Box::new(Failing(asked.clone()))).unwrap();
    let refused = sign_krn(&image, &failing, &OPTIONS);
    assert!(
        matches!(&refused, Err(SignError::Random(why)) if why.contains("broken")),
        "{refused:?}"
    );
    assert_eq!(asked.get(), 1);
    let lazy = HostKey::from_test_seed("a label", Box::new(Lazy));
    let refused = sign_krn(&image, &lazy, &OPTIONS);
    assert!(
        matches!(&refused, Err(SignError::Random(why)) if why.contains("zero")),
        "{refused:?}"
    );
    // The same key with randomness that works signs.
    let working = HostKey::from_test_seed("a label", Box::new(Counter(3)));
    assert!(sign_krn(&image, &working, &OPTIONS).is_ok());
}

// ---------------------------------------------------------------- OpenSSL, as an outside check

/// An OpenSSL with ML-DSA (3.5 or later), if one is installed. Signing does not use it; this is
/// an independent implementation checking what `onbf-sign` produced.
fn openssl() -> Option<PathBuf> {
    let path = PathBuf::from("openssl");
    let out = Command::new(&path).arg("version").output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let mut words = text.split_whitespace();
    let (name, version) = (words.next()?, words.next()?);
    let mut numbers = version.split('.');
    let major: u32 = numbers.next()?.parse().ok()?;
    let minor: u32 = numbers.next()?.parse().ok()?;
    if name == "OpenSSL" && (major, minor) >= (3, 5) {
        Some(path)
    } else {
        eprintln!("skipped: `openssl` is {text}: ML-DSA needs OpenSSL 3.5 or later");
        None
    }
}

/// Verifies with `openssl pkeyutl`, given the public key as DER.
fn openssl_accepts(
    openssl: &Path,
    dir: &Path,
    public_der: &[u8],
    message: &[u8],
    signature: &[u8],
    context: Option<&[u8]>,
) -> bool {
    let (der, msg, sig) = (
        dir.join("pub.der"),
        dir.join("msg.bin"),
        dir.join("sig.bin"),
    );
    fs::write(&der, public_der).unwrap();
    fs::write(&msg, message).unwrap();
    fs::write(&sig, signature).unwrap();
    let mut command = Command::new(openssl);
    command.args([
        "pkeyutl", "-verify", "-pubin", "-keyform", "DER", "-rawin", "-inkey",
    ]);
    command
        .arg(&der)
        .arg("-in")
        .arg(&msg)
        .arg("-sigfile")
        .arg(&sig);
    if let Some(context) = context {
        command
            .arg("-pkeyopt")
            .arg(format!("hexcontext-string:{}", crate::sign::hex(context)));
    }
    command.output().unwrap().status.success()
}

/// Everything an `onbf-pack sign` run produces, checked by OpenSSL: both signatures over the
/// exact statement, with the role's context string, under the raw public keys.
#[test]
fn openssl_accepts_these_signatures() {
    let Some(openssl) = openssl() else { return };
    let dir = TempDir::new("openssl-check");
    let keys = new_test_key("an OpenSSL cross-check").public;
    let signer = HostKey::from_test_seed("an OpenSSL cross-check", Box::new(Counter(7)));
    let signed = sign_krn(&unsigned_image(), &signer, &OPTIONS).unwrap();
    let parsed = Image::parse(&signed, ParseOptions::default()).unwrap();
    let blocks = SignatureBlock::parse(parsed.signature_block().unwrap()).unwrap();
    let entry = blocks.entries().next().unwrap();

    // SPKI encodings of the raw keys: fixed prefixes for these two algorithms.
    let ed_der = [
        &[
            0x30, 0x2A, 0x30, 0x05, 0x06, 0x03, 0x2B, 0x65, 0x70, 0x03, 0x21, 0x00,
        ][..],
        &keys.ed25519[..],
    ]
    .concat();
    let ml_der = [
        &[
            0x30, 0x82, 0x0A, 0x32, 0x30, 0x0B, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03,
            0x04, 0x03, 0x13, 0x03, 0x82, 0x0A, 0x21, 0x00,
        ][..],
        &keys.mldsa87[..],
    ]
    .concat();
    let context = Role::Kernel.context();
    let statement = entry.statement.bytes;
    assert!(openssl_accepts(
        &openssl,
        &dir.0,
        &ed_der,
        statement,
        entry.sig_ed25519,
        None
    ));
    assert!(openssl_accepts(
        &openssl,
        &dir.0,
        &ml_der,
        statement,
        entry.sig_mldsa,
        Some(context)
    ));
    // A flipped byte is refused by OpenSSL too, so the check above is a real one.
    let mut bad = entry.sig_mldsa.to_vec();
    bad[100] ^= 1;
    assert!(!openssl_accepts(
        &openssl,
        &dir.0,
        &ml_der,
        statement,
        &bad,
        Some(context)
    ));
}
