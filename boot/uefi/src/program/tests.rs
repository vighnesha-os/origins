//! One good image and, for each reason a program is refused, an image that differs from it in one
//! place and is otherwise as good: signed over what it is, with the digests it needs. Reading the
//! file is tested in `file.rs`, and the whole path by the boot tests.

use std::collections::BTreeMap;

use onbf_format::signature::Role;
use onbf_format::{
    Error as FormatError, ExecutableError, Flags, MAGIC, ManifestError, NO_MERKLE, Profile,
    SectionError,
};
use onbf_pack::ocbor::Value;
use onbf_pack::sign::sign_to_be_refused;
use onbf_pack::{HostKey, Random, RandomError, SignOptions, Signer};
use onbf_verify::{BlockError, PublicKey, TrustedKey, VerifyError};
use origin_boot_info::CitRootKind;
use origin_crypto::{Sha256, Sha512};

use super::{MAX_FILE, ProgramError, verify};
use crate::file::FileError;
use crate::image::SectionFault;
use crate::uefi::Status;

/// The public texts of the two TEST-ONLY keys of `boot/uefi/trust`.
const KERNEL_KEY: &str = "TEST-ONLY origin-kernel key 1: the test trust store holds it";
const PROGRAM_KEY: &str = "TEST-ONLY origin-boot-program key 1: the test trust store holds it";

const MANIFEST: u32 = 0x0001;
const SEGMENT: u32 = 0x0010;
const RELOCS: u32 = 0x0011;
const IMPORTS: u32 = 0x0012;
const MERKLE: u32 = 0x00F0;

const SHA256: u8 = 0;
const TREE: u8 = 1;
const HASH_BLOCKS: u8 = 2;

const CODE: u32 = Flags::MAPPABLE | Flags::READ | Flags::EXECUTE;
const DATA: u32 = Flags::MAPPABLE | Flags::READ | Flags::WRITE;

/// Filled bytes that are not secret: what the tests' signatures need.
struct Counter(u64);

impl Random for Counter {
    fn fill(&mut self, out: &mut [u8]) -> Result<(), RandomError> {
        for chunk in out.chunks_mut(32) {
            self.0 += 1;
            chunk.copy_from_slice(&Sha256::digest(&self.0.to_le_bytes())[..chunk.len()]);
        }
        Ok(())
    }
}

fn key(text: &str) -> HostKey {
    HostKey::from_test_seed(text, Box::new(Counter(0)))
}

/// A section of the image under test.
#[derive(Clone)]
struct Section {
    kind: u32,
    flags: u32,
    content: Vec<u8>,
    /// The section's place in memory and its size there, in pages.
    memory: (u64, u64),
    compressed: bool,
    integrity: u8,
    merkle_index: u32,
    /// In place of the digest of `content`.
    digest: Option<[u8; 32]>,
}

impl Section {
    fn new(kind: u32, content: Vec<u8>) -> Self {
        Self {
            kind,
            flags: 0,
            content,
            memory: (0, 0),
            compressed: false,
            integrity: SHA256,
            merkle_index: NO_MERKLE,
            digest: None,
        }
    }

    fn segment(flags: u32, content: Vec<u8>, memory: (u64, u64)) -> Self {
        Self {
            flags,
            memory,
            integrity: TREE,
            ..Self::new(SEGMENT, content)
        }
    }

    fn digest(&self) -> [u8; 32] {
        self.digest.unwrap_or_else(|| match self.integrity {
            SHA256 => Sha256::digest(&self.content),
            TREE => onbf_merkle::root(&self.content).unwrap(),
            _ => [0; 32],
        })
    }
}

/// A program's image, before it is laid out.
#[derive(Clone)]
struct Program {
    profile: Profile,
    manifest: BTreeMap<u64, Value>,
    /// In place of the digest of the manifest.
    manifest_digest: Option<[u8; 32]>,
    /// The sections behind the manifest.
    sections: Vec<Section>,
}

fn map(entries: impl IntoIterator<Item = (u64, Value)>) -> Value {
    Value::Map(entries.into_iter().collect())
}

/// A page of code and half a page of data, which takes a whole page in memory.
fn good() -> Program {
    use Value::{Array, Bool, Bytes, Text, Unsigned};
    let sections = vec![
        Section::segment(CODE, vec![0xC3; 4096], (0, 1)),
        Section::segment(DATA, vec![0xDA; 2048], (1, 1)),
    ];
    let mut program = Program {
        profile: Profile::Exe,
        manifest: BTreeMap::from([
            (0, Unsigned(1)),
            (
                2,
                map([
                    (0, Text("1.100.0".into())),
                    (1, Text("ab".repeat(20))),
                    (2, Text("23.1.1".into())),
                    (3, Bytes(vec![0x22; 32])),
                ]),
            ),
            (3, Unsigned(0)),
            (4, map([(0, Bool(true)), (1, Bool(false))])),
            (5, Unsigned(0x10)),
            (6, Array(vec![Unsigned(1), Unsigned(2)])),
            (7, Unsigned(0x2000)),
            (8, map([(0, Unsigned(0x1_0000)), (1, Unsigned(0x1000))])),
        ]),
        manifest_digest: None,
        sections,
    };
    program.identify();
    program
}

impl Program {
    /// Sets the manifest's `build_id` to what the segments are.
    fn identify(&mut self) {
        let mut h = Sha256::new();
        for section in self.sections.iter().filter(|s| s.kind == SEGMENT) {
            h.update(&section.content);
        }
        let id = Value::Bytes(h.finalize().to_vec());
        self.manifest.insert(1, id);
    }

    /// The image without a signature, every offset where C1 has it.
    fn bytes(&self) -> Vec<u8> {
        let mut manifest = Section::new(MANIFEST, Value::Map(self.manifest.clone()).encode());
        manifest.digest = self.manifest_digest;
        let sections: Vec<&Section> = std::iter::once(&manifest).chain(&self.sections).collect();
        let table_end = 128 + 128 * sections.len();
        let mut out = vec![0; table_end.next_multiple_of(4096)];
        let put = |out: &mut Vec<u8>, at: usize, v: &[u8]| out[at..at + v.len()].copy_from_slice(v);
        put(&mut out, 0, &MAGIC);
        put(&mut out, 8, &1u16.to_le_bytes());
        put(&mut out, 12, &(self.profile as u16).to_le_bytes());
        put(&mut out, 14, &128u16.to_le_bytes());
        put(&mut out, 20, &(sections.len() as u32).to_le_bytes());
        put(&mut out, 24, &128u64.to_le_bytes());
        put(&mut out, 112, &1u16.to_le_bytes());
        for (i, s) in sections.iter().enumerate() {
            let mapped = s.flags & Flags::MAPPABLE != 0;
            let at = out.len().next_multiple_of(if mapped { 4096 } else { 8 });
            out.resize(at, 0);
            out.extend_from_slice(&s.content);
            let e = 128 + 128 * i;
            let stored = s.content.len() as u64;
            let content = if s.compressed { stored + 8 } else { stored };
            let memory = if s.kind == SEGMENT {
                [s.memory.0 * 4096, s.memory.1 * 4096]
            } else {
                [0, content]
            };
            put(&mut out, e, &s.kind.to_le_bytes());
            put(&mut out, e + 4, &(s.flags | Flags::REQUIRED).to_le_bytes());
            for (n, v) in [at as u64, stored, content, memory[0], memory[1]]
                .iter()
                .enumerate()
            {
                put(&mut out, e + 8 + 8 * n, &v.to_le_bytes());
            }
            put(&mut out, e + 48, &[u8::from(s.compressed), s.integrity]);
            put(&mut out, e + 52, &s.merkle_index.to_le_bytes());
            put(&mut out, e + 64, &s.digest());
        }
        let mut h = Sha512::new();
        for range in [0..32, 112..128, 128..table_end] {
            h.update(&out[range]);
        }
        let digest = h.finalize();
        put(&mut out, 48, &digest);
        out
    }

    /// The image, signed as a program by the key that is trusted for one.
    fn signed(&self) -> Vec<u8> {
        sign(&self.bytes(), Role::BootProgram, PROGRAM_KEY)
    }
}

fn sign(image: &[u8], role: Role, text: &str) -> Vec<u8> {
    let options = SignOptions {
        claimed_signing_time: 1_794_000_000,
    };
    sign_to_be_refused(image, &key(text), role, &options).unwrap()
}

/// Runs `test` with the trust store of a development build: each test key in its own role.
fn with_store<T>(test: impl FnOnce(&[TrustedKey<'_>]) -> T) -> T {
    let keys = [
        (Role::Kernel, key(KERNEL_KEY)),
        (Role::BootProgram, key(PROGRAM_KEY)),
    ];
    let store: Vec<TrustedKey<'_>> = keys
        .iter()
        .map(|(role, key)| TrustedKey {
            role: *role,
            key: PublicKey {
                ed25519: &key.public_keys().ed25519,
                mldsa: &key.public_keys().mldsa87,
            },
        })
        .collect();
    test(&store)
}

fn refusal(image: &[u8]) -> ProgramError {
    with_store(|store| verify(image, store).map(|_| ()).expect_err("it is refused"))
}

/// What the loader says of `image`.
fn said(image: &[u8]) -> String {
    refusal(image).to_string()
}

#[test]
fn a_good_program_is_verified_and_described() {
    let image = good().signed();
    with_store(|store| {
        let program = verify(&image, store).unwrap();
        assert_eq!(program.signer, key(PROGRAM_KEY).public_keys().key_id());
        assert_eq!(program.manifest.abi, (1, 2));
        // The table takes one page and the manifest starts the next, so the code is the third.
        assert_eq!(program.execute, (8192, 4096));

        assert_eq!(program.pages(), image.len().div_ceil(4096));
        assert!(
            !image.len().is_multiple_of(4096),
            "the image's last page is not whole"
        );
        let mut hashes = vec![[0; 32]; program.pages()];
        let entry = program.entry(0x10_0000, 0x20_0000, &mut hashes).unwrap();
        assert_eq!(entry.root, onbf_merkle::root(&image).unwrap());
        assert_eq!(entry.kind, CitRootKind::Program as u32);
        assert_eq!((entry.reserved, entry.reserved_tail), (0, 0));
        assert_eq!(
            (entry.image, entry.image_len),
            (0x10_0000, image.len() as u64)
        );
        assert_eq!(
            (entry.page_hashes, entry.page_hash_count),
            (0x20_0000, hashes.len() as u64)
        );
        assert_eq!((entry.execute_offset, entry.execute_len), (8192, 4096));
        // Each hash is that page's, the last one's with the zeros behind the file.
        let mut padded = image.clone();
        padded.resize(hashes.len() * 4096, 0);
        for (i, (page, hash)) in padded.chunks(4096).zip(&hashes).enumerate() {
            let mut h = Sha256::new();
            h.update(&[0]);
            h.update(&(i as u64).to_le_bytes());
            h.update(page);
            assert_eq!(*hash, h.finalize());
        }
        assert!(
            program
                .entry(0x10_0000, 0x20_0000, &mut hashes[1..])
                .is_err(),
            "a list that is too short"
        );
    });
}

/// The container, its profile and its digest, before any signature is looked at.
#[test]
fn a_file_that_is_not_a_programs_image_is_refused() {
    let image = good().signed();
    let mut bytes = image.clone();
    bytes[0] ^= 1;
    assert_eq!(refusal(&bytes), ProgramError::Parse(FormatError::BadMagic));
    assert_eq!(said(&bytes), "not parsable: BadMagic");
    assert_eq!(
        refusal(&image[..image.len() - 1]),
        ProgramError::Parse(FormatError::Truncated)
    );

    bytes = image.clone();
    bytes[8] = 2;
    assert_eq!(said(&bytes), "not supported: UnsupportedFormatMajor(2)");

    // A LIB of the same content, signed as a program.
    let mut other = good();
    other.profile = Profile::Lib;
    assert_eq!(refusal(&other.signed()), ProgramError::NotExe);
    assert_eq!(said(&other.signed()), "not a program's image (EXE)");

    bytes = image;
    bytes[48] ^= 1;
    assert_eq!(refusal(&bytes), ProgramError::ContentDigest);
    assert_eq!(said(&bytes), "content digest (SHA-512) mismatch");
}

/// F2: a signature, by a key trusted for a program, over this image, in the program's role.
#[test]
fn a_program_without_a_good_signature_is_refused() {
    let program = good();
    let unsigned = program.bytes();
    assert_eq!(refusal(&unsigned), ProgramError::Unsigned);
    assert!(
        said(&unsigned).starts_with("bad signature: none"),
        "{}",
        said(&unsigned)
    );

    // In the kernel's role, by the key that is trusted for the kernel.
    let as_kernel = sign(&unsigned, Role::Kernel, KERNEL_KEY);
    assert_eq!(
        refusal(&as_kernel),
        ProgramError::Signature(BlockError::Role(Role::Kernel))
    );
    assert_eq!(
        said(&as_kernel),
        "wrong role: the signature's role (Kernel) is not origin-boot-program"
    );
    // In the program's role, by that same key.
    let by_kernel = sign(&unsigned, Role::BootProgram, KERNEL_KEY);
    assert_eq!(
        refusal(&by_kernel),
        ProgramError::Signature(BlockError::UntrustedKey)
    );
    assert_eq!(
        said(&by_kernel),
        "bad signature: signed by a key this loader does not trust"
    );

    // The block of another program: every signature in it is good, over another image.
    let image = program.signed();
    let mut other = good();
    other.sections[0].content[0] = 0x90;
    other.identify();
    let other = other.signed();
    let block = u64::from_le_bytes(image[32..40].try_into().unwrap()) as usize;
    let moved = [&image[..block], &other[block..]].concat();
    assert_eq!(
        refusal(&moved),
        ProgramError::Signature(BlockError::Entry(VerifyError::Digest))
    );
    // One bit of the last signature.
    let mut bytes = image;
    *bytes.last_mut().unwrap() ^= 1;
    let error = refusal(&bytes);
    assert!(
        matches!(
            error,
            ProgramError::Signature(BlockError::Entry(VerifyError::MlDsa(_)))
        ),
        "{error:?}"
    );
    assert!(error.to_string().starts_with("bad signature: the ML-DSA"));

    // A loader that trusts nothing refuses every program.
    let image = program.signed();
    assert_eq!(
        verify(&image, &[]).map(|_| ()),
        Err(ProgramError::Signature(BlockError::UntrustedKey))
    );
}

#[test]
fn a_manifest_that_is_wrong_is_refused() {
    use Value::Unsigned;
    let mut program = good();
    program.manifest_digest = Some([1; 32]);
    assert_eq!(
        refusal(&program.signed()),
        ProgramError::ManifestDigest(FormatError::SectionDigestMismatch(0))
    );

    program = good();
    program.manifest.insert(0, Unsigned(2));
    assert_eq!(
        refusal(&program.signed()),
        ProgramError::Manifest(ManifestError::UnsupportedSchema(2))
    );
    assert_eq!(
        said(&program.signed()),
        "not supported: UnsupportedSchema(2)"
    );
    // Against the image: the entry point is in the data.
    program = good();
    program.manifest.insert(5, Unsigned(0x1010));
    assert_eq!(
        refusal(&program.signed()),
        ProgramError::Manifest(ManifestError::EntryNotExecutable(0x1010))
    );
    assert_eq!(
        said(&program.signed()),
        "invalid EXE manifest (EntryNotExecutable(4112))"
    );
    // And `build_id`, which says the segments are others.
    program = good();
    program.manifest.insert(1, Value::Bytes(vec![7; 32]));
    assert_eq!(
        refusal(&program.signed()),
        ProgramError::Manifest(ManifestError::BuildId)
    );
}

#[test]
fn a_section_that_is_not_what_its_digest_says_is_refused() {
    let mut program = good();
    program.sections[1].digest = Some([3; 32]);
    let image = program.signed();
    assert_eq!(
        refusal(&image),
        ProgramError::Section(SectionFault::Digest(2))
    );
    assert_eq!(said(&image), "section 2 does not match its digest");
    // One byte changed behind the signature, in the code and in the data.
    for at in [8192, 12288] {
        let mut image = good().signed();
        image[at] ^= 1;
        assert_eq!(
            refusal(&image),
            ProgramError::Section(SectionFault::Digest(if at == 8192 { 1 } else { 2 }))
        );
    }
    // Two pages of code, and hash blocks that are not theirs.
    let mut program = good();
    program.sections = vec![
        Section {
            merkle_index: 2,
            ..Section::segment(CODE, vec![0xC3; 8192], (0, 2))
        },
        Section {
            integrity: HASH_BLOCKS,
            ..Section::new(MERKLE, vec![0; 4096])
        },
    ];
    program.identify();
    assert_eq!(
        refusal(&program.signed()),
        ProgramError::Section(SectionFault::MerkleBlocks(2))
    );
}

/// An image that another release may be able to run says so, apart from one that is wrong.
#[test]
fn an_image_newer_than_this_system_is_not_supported() {
    let mut program = good();
    program
        .sections
        .push(Section::new(IMPORTS, b"origin.core".to_vec()));
    // The signer refuses it too, and the loader's parser comes before the signature.
    assert_eq!(
        refusal(&program.bytes()),
        ProgramError::Parse(FormatError::Section {
            index: 3,
            error: SectionError::KindNotSupported(IMPORTS)
        })
    );

    let mut manifests = [good(), good()];
    manifests[0].manifest.insert(9, Value::Unsigned(0));
    manifests[1]
        .manifest
        .insert(4, map([(0, Value::Bool(true)), (1, Value::Bool(true))]));
    let mut compressed = good();
    compressed.sections.push(Section {
        compressed: true,
        ..Section::new(RELOCS, vec![0; 16])
    });
    assert_eq!(
        refusal(&compressed.signed()),
        ProgramError::Section(SectionFault::Compressed(3))
    );

    // F4: two segments of code; the data behind the code, in the code's last page; and code that
    // takes a page of memory which is no page of the file.
    let mut two = good();
    two.sections
        .push(Section::segment(CODE, vec![0xC3; 4096], (2, 1)));
    two.manifest.insert(7, Value::Unsigned(0x3000));
    two.identify();
    assert_eq!(
        refusal(&two.signed()),
        ProgramError::Executable(ExecutableError::Segments(2))
    );
    let mut shared = good();
    shared.sections = vec![
        Section::segment(CODE, vec![0xC3; 4000], (0, 1)),
        Section::new(RELOCS, vec![0; 8]),
    ];
    shared.identify();
    assert_eq!(
        refusal(&shared.signed()),
        ProgramError::Executable(ExecutableError::Shared)
    );
    let mut memory = good();
    memory.sections = vec![Section::segment(CODE, vec![0xC3; 4096], (0, 2))];
    memory.identify();
    assert_eq!(
        refusal(&memory.signed()),
        ProgramError::Executable(ExecutableError::Memory {
            memory: 8192,
            pages: 4096
        })
    );

    let signed = manifests
        .iter()
        .chain([&compressed, &two, &shared, &memory])
        .map(Program::signed);
    for image in signed.chain([program.bytes()]) {
        let said = said(&image);
        assert!(said.starts_with("not supported: "), "{said}");
    }
}

/// F3's reasons for a file that was not read, and the limit in the one that is too large.
#[test]
fn a_file_that_was_not_read_is_named() {
    for (error, text) in [
        (FileError::Firmware(Status::NOT_FOUND), "absent"),
        (FileError::Size(0), "empty"),
        (FileError::Short, "the file ends before the size it states"),
    ] {
        assert_eq!(ProgramError::from(error).to_string(), text);
    }
    let text = ProgramError::File(FileError::Size(MAX_FILE + 1)).to_string();
    assert_eq!(
        text,
        "too large: 16777217 bytes, where 16777216 are the most; it was not read"
    );
    let text = ProgramError::File(FileError::Firmware(Status(0x8000_0000_0000_000F))).to_string();
    assert!(text.starts_with("the file cannot be read: "), "{text}");
}
