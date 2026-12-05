//! Writes each fuzz target's first seeds (TASKS item 144; the coordinating session's ruling
//! Q9) into `<directory>/<target>/`: `cargo xtask fuzz seeds` runs it.
//!
//! It then writes what the `*_built` targets' writers make of those seeds into
//! `tests/onbf-nversion/corpus/built`, for ONBF's N-version check (TASKS item 164). After it,
//! `cargo test --package onbf-first -- --ignored write_corpus_index` rewrites the corpus's INDEX.
//!
//! The seeds come from the harness's own writers, driven by a fixed generator, so the same
//! files come out on every run. For a target that reads raw bytes, a seed is a writer's output
//! that its parser accepts. For a target that writes its own input (`*_built`), a seed is the
//! generator's bytes the writer read, whole (`arbitrary` reads some lengths from the end), when
//! what it wrote was accepted. Each target gets at most [`PER_TARGET`] seeds, and none larger
//! than [`LARGEST`] bytes.

use arbitrary::Unstructured;
use onbf_format::signature::SignatureBlock;
use onbf_format::{ExeManifest, Image, KrnManifest, ParseOptions};
use origin_aml::{Config, DefinitionBlock, IntegerWidth, Interpreter, Limits};
use origin_boot_uefi::{kernel, trust::STORE};
use origin_fuzz_harness::aml::{FuzzHost, RAW_PREFIX};
use origin_fuzz_harness::{aml, fixed_bytes, mldsa, ocbor, onbf, signature};
use std::path::{Path, PathBuf};

/// Seeds per target.
const PER_TARGET: usize = 8;
/// EXE images per target that has them, beside its other seeds (TASKS item 238).
const EXE_PER_TARGET: usize = 4;
/// The largest seed, in bytes.
const LARGEST: usize = 48 * 1024;
/// Generator starts tried per target.
const TRIES: u64 = 2000;
const DEVELOPER: ParseOptions = ParseOptions {
    nested_in_verified_parent: false,
    developer_mode: true,
};

/// The seeds of one target, gathered until there are enough.
struct Seeds {
    dir: PathBuf,
    written: usize,
}

impl Seeds {
    fn new(root: &Path, target: &str) -> Self {
        let dir = root.join(target);
        if dir.exists() {
            std::fs::remove_dir_all(&dir).expect("the old seeds can be removed");
        }
        std::fs::create_dir_all(&dir).expect("the seed directory can be made");
        Self { dir, written: 0 }
    }

    fn full(&self) -> bool {
        self.written >= PER_TARGET
    }

    fn keep(&mut self, bytes: &[u8]) {
        if self.full() || bytes.is_empty() || bytes.len() > LARGEST {
            return;
        }
        let path = self.dir.join(format!("seed-{:02}", self.written));
        std::fs::write(&path, bytes).expect("a seed can be written");
        self.written += 1;
    }
}

/// Whether `bytes` is an EXE image that its readers accept, with relocations.
fn exe_reads(bytes: &[u8]) -> bool {
    let Ok(image) = Image::parse(bytes, DEVELOPER) else {
        return false;
    };
    let manifest = image.manifest().is_some_and(|m| {
        ExeManifest::decode(m.stored).is_ok_and(|m| m.check_against(&image).is_ok())
    });
    let relocs = image
        .sections()
        .any(|s| onbf_format::read_relocs(&image, &s, |_| {}).is_ok());
    manifest && relocs
}

/// Whether `bytes` is in the EXE profile, by the header alone.
fn is_exe(bytes: &[u8]) -> bool {
    bytes.get(12..14) == Some(&onbf::EXE.to_le_bytes()[..])
}

fn aml_loads(aml: &[u8], answers: &[u8]) -> bool {
    let config = Config {
        limits: Limits::BOOT_PROOF,
    };
    let Ok(mut i) = Interpreter::new(FuzzHost::new(answers), config, IntegerWidth::Bits64) else {
        return false;
    };
    i.load(DefinitionBlock {
        signature: *b"DSDT",
        oem_id: *b"ORIGIN",
        oem_table_id: *b"FUZZ    ",
        aml,
    })
    .is_ok()
}

fn main() {
    let root = PathBuf::from(
        std::env::args()
            .nth(1)
            .expect("usage: seeds <directory for the seeds>"),
    );
    let mut image = Seeds::new(&root, "onbf_image");
    let mut image_built = Seeds::new(&root, "onbf_image_built");
    let mut loader = Seeds::new(&root, "loader_place");
    let mut doc = Seeds::new(&root, "ocbor");
    let mut doc_built = Seeds::new(&root, "ocbor_built");
    let mut sig = Seeds::new(&root, "signature");
    let mut sig_built = Seeds::new(&root, "signature_built");
    let mut aml_raw = Seeds::new(&root, "aml");
    let mut aml_built = Seeds::new(&root, "aml_built");
    let mut exes = 0;

    for seed in 0..TRIES {
        let data = fixed_bytes(seed, 8192);
        let mut u = Unstructured::new(&data);
        if let Ok(bytes) = onbf::image(&mut u) {
            if is_exe(&bytes) {
                if exes < EXE_PER_TARGET && bytes.len() <= LARGEST && exe_reads(&bytes) {
                    for (dir, seed) in [(&image.dir, &bytes), (&image_built.dir, &data)] {
                        std::fs::write(dir.join(format!("exe-{exes:02}")), seed)
                            .expect("a seed can be written");
                    }
                    exes += 1;
                }
            } else if Image::parse(&bytes, DEVELOPER).is_ok() {
                image.keep(&bytes);
            }
            if kernel::verify(&bytes, true, STORE).is_ok() {
                loader.keep(&bytes);
                image_built.keep(&data);
            }
        }

        let data = fixed_bytes(seed, 2048);
        let mut u = Unstructured::new(&data);
        if let Ok(fields) = ocbor::KrnFields::arbitrary_from(&mut u)
            && let Ok(m) = ocbor::krn_manifest(&mut u, &fields)
            && KrnManifest::decode(&m).is_ok()
        {
            doc.keep(&m);
            // `ocbor_built` takes the manifest branch when its first choice says so: one byte
            // that `ratio(1, 2)` reads as true, then the bytes the manifest writer read.
            let mut input = vec![0u8];
            input.extend_from_slice(&data);
            doc_built.keep(&input);
        }

        let data = fixed_bytes(seed, 16384);
        let mut u = Unstructured::new(&data);
        if let Ok(block) = signature::block(&mut u, &signature::RAW_DIGEST, 6)
            && SignatureBlock::parse(&block).is_ok()
        {
            sig.keep(&block);
        }
        // The target's own writer, so the seeds cannot drift from what it draws.
        if signature::written(&data).is_some_and(|(_, _, b)| SignatureBlock::parse(&b).is_ok()) {
            sig_built.keep(&data);
        }

        let data = fixed_bytes(seed, 4096);
        let mut u = Unstructured::new(&data);
        if let Ok(block) = aml::definition_block(&mut u)
            && aml_loads(&block, &data[..RAW_PREFIX])
        {
            let mut input = data[..RAW_PREFIX].to_vec();
            input.extend_from_slice(&block);
            aml_raw.keep(&input);
        }
        let mut u = Unstructured::new(&data);
        let built = (|| {
            let n = u.int_in_range(0..=512usize)?;
            let answers = u.bytes(n.min(u.len()))?.to_vec();
            Ok::<_, arbitrary::Error>((aml::definition_block(&mut u)?, answers))
        })();
        if built.is_ok_and(|(block, answers)| aml_loads(&block, &answers)) {
            aml_built.keep(&data);
        }
    }

    // `mldsa65` (TASKS item 153): every committed ML-DSA-65 signature, in the target's layout,
    // so the fuzzer starts at the end of the verifier. They are not written through `Seeds`,
    // whose count suits writers that draw: these are the 52 vectors themselves.
    let dir65 = root.join("mldsa65");
    if dir65.exists() {
        std::fs::remove_dir_all(&dir65).expect("the old seeds can be removed");
    }
    std::fs::create_dir_all(&dir65).expect("the seed directory can be made");
    for (i, v) in mldsa::vectors().signatures.iter().enumerate() {
        std::fs::write(dir65.join(format!("seed-{i:02}")), mldsa::seed(v))
            .expect("a seed can be written");
    }
    println!(
        "{}: {} seeds",
        dir65.display(),
        mldsa::vectors().signatures.len()
    );
    println!("{exes} EXE images beside each of the first two");
    for s in [
        &image,
        &image_built,
        &loader,
        &doc,
        &doc_built,
        &sig,
        &sig_built,
        &aml_raw,
        &aml_built,
    ] {
        println!("{}: {} seeds", s.dir.display(), s.written);
    }
    // ONBF's N-version corpus (TASKS item 164): what the `*_built` writers make of these seeds,
    // written only when they are the committed seeds, so seeds written elsewhere never replace
    // the corpus's inputs.
    let committed = origin_fuzz_harness::seeds_dir().canonicalize().ok();
    if root.canonicalize().ok() != committed {
        println!("not the committed seeds: tests/onbf-nversion/corpus/built is left as it is");
        return;
    }
    let built = origin_fuzz_harness::nversion_built(&root).expect("the seeds can be read");
    let dir = origin_fuzz_harness::nversion_built_dir();
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old written inputs can be removed");
    }
    std::fs::create_dir_all(&dir).expect("the written inputs' directory can be made");
    for (name, bytes) in &built {
        std::fs::write(dir.join(name), bytes).expect("a written input can be written");
    }
    println!("{}: {} written inputs", dir.display(), built.len());
}
