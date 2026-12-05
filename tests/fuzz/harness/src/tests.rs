//! The writers' own tests: what each writes reaches acceptance often enough that its target
//! gets past the first checks (the contract's "its seeds reach acceptance"), the sealer
//! restores what a flipped byte broke, and every exerciser runs clean over the writers' output.
//! They run under plain `cargo test`, without libFuzzer, and `cargo xtask fuzz` runs them
//! before it fuzzes.

use arbitrary::Unstructured;
use onbf_format::signature::SignatureBlock;
use onbf_format::{
    ExeManifest, Image, Kind, KrnManifest, ParseOptions, Profile, ocbor, read_relocs,
};
use origin_aml::{Config, DefinitionBlock, IntegerWidth, Interpreter, Limits};
use origin_boot_uefi::{kernel, trust::STORE};

use crate::aml::FuzzHost;
use crate::fixed_bytes;

/// Inputs per test.
const RUNS: u64 = 300;
const DEVELOPER: ParseOptions = ParseOptions {
    nested_in_verified_parent: false,
    developer_mode: true,
};

#[test]
fn overflow_checks_are_on_in_this_build() {
    crate::require_overflow_checks();
}

#[test]
fn written_images_parse_and_verify() {
    let (mut parsed, mut verified) = (0u64, 0u64);
    for seed in 0..RUNS {
        let data = fixed_bytes(seed, 8192);
        let Ok(image) = crate::onbf::image(&mut Unstructured::new(&data)) else {
            continue;
        };
        parsed += u64::from(Image::parse(&image, DEVELOPER).is_ok());
        verified += u64::from(kernel::verify(&image, true, STORE).is_ok());
        crate::onbf::exercise(&image);
        crate::onbf::loader(&image);
    }
    println!(
        "ONBF writer: of {RUNS} images, {parsed} parsed and {verified} verified by the loader"
    );
    assert!(
        parsed * 2 >= RUNS,
        "the ONBF writer's images are mostly refused: {parsed} of {RUNS} parsed"
    );
    assert!(
        verified * 5 >= RUNS,
        "the loader verifies too few written images: {verified} of {RUNS}"
    );
}

/// The same writer's EXE images (TASKS item 238): mostly accepted, with a manifest that agrees
/// with the image, and with relocations that read.
#[test]
fn written_exe_images_read() {
    let (mut written, mut agreed, mut relocated, mut signed) = (0u64, 0u64, 0u64, 0u64);
    for seed in 0..RUNS * 20 {
        let data = fixed_bytes(seed, 8192);
        let Ok(bytes) = crate::onbf::image(&mut Unstructured::new(&data)) else {
            continue;
        };
        if bytes.get(12..14) != Some(&crate::onbf::EXE.to_le_bytes()[..]) {
            continue;
        }
        written += 1;
        crate::onbf::exercise(&bytes);
        crate::onbf::loader(&bytes);
        let Ok(image) = Image::parse(&bytes, DEVELOPER) else {
            continue;
        };
        assert_eq!(image.header().profile, Profile::Exe);
        agreed += u64::from(image.manifest().is_some_and(|m| {
            ExeManifest::decode(m.stored).is_ok_and(|m| m.check_against(&image).is_ok())
        }));
        relocated += u64::from(
            image
                .sections()
                .any(|s| read_relocs(&image, &s, |_| {}).is_ok_and(|n| n > 0)),
        );
        signed += u64::from(image.signature_block().is_some_and(|b| {
            SignatureBlock::parse(b).is_ok_and(|b| b.entries().any(|e| e.role as u64 == 6))
        }));
    }
    println!(
        "ONBF writer: {written} EXE images, {agreed} whose manifest agrees, {relocated} with relocations that read, {signed} signed in a program's role"
    );
    assert!(written >= 100, "too few EXE images are written: {written}");
    assert!(
        agreed * 3 >= written && relocated * 10 >= written && signed * 20 >= written,
        "the writer's EXE images are mostly refused"
    );
}

/// The images that `onbf-format`'s malicious corpus is made of, each breaking one rule of the
/// container, run through the targets' judge: what the parser wrongly took, the judge reports.
#[test]
fn the_malicious_corpus_is_judged() {
    let dir = crate::nversion_built_dir()
        .parent()
        .expect("the corpus is a directory above")
        .join("malicious");
    let mut read = 0;
    for file in std::fs::read_dir(&dir).expect("the malicious corpus can be listed") {
        let path = file.expect("a file of it").path();
        crate::onbf::exercise(&std::fs::read(&path).expect("a case can be read"));
        read += 1;
    }
    assert!(read >= 110, "only {read} cases in {}", dir.display());
}

#[test]
fn sealing_restores_what_a_flipped_byte_broke() {
    let mut checked = 0;
    for seed in 0..RUNS {
        let data = fixed_bytes(seed, 8192);
        let Ok(mut image) = crate::onbf::image(&mut Unstructured::new(&data)) else {
            continue;
        };
        // An unsigned image the loader accepts, and a section in it whose bytes mean nothing
        // to the loader but their digest: hash blocks, unwind tables, a debug link, exports.
        // (A flipped byte in the manifest or a segment is resealed too, but changes what the
        // loader reads, so the image may rightly stay refused.)
        let unsigned = image.get(32..40) == Some(&[0u8; 8][..]);
        let opaque = Image::parse(&image, DEVELOPER).ok().and_then(|p| {
            p.sections()
                .find(|s| {
                    matches!(
                        s.entry.kind(),
                        Kind::Merkle | Kind::Unwind | Kind::DebugLink | Kind::Exports
                    ) && !s.stored.is_empty()
                })
                .and_then(|s| usize::try_from(s.entry.file_offset).ok())
        });
        let Some(at) = opaque else { continue };
        if !unsigned || kernel::verify(&image, true, STORE).is_err() {
            continue;
        }
        image[at] ^= 0x55;
        assert!(
            kernel::verify(&image, true, STORE).is_err(),
            "a flipped content byte went unnoticed (seed {seed})"
        );
        crate::onbf::seal(&mut image);
        assert!(
            kernel::verify(&image, true, STORE).is_ok(),
            "sealing did not restore the digests a flipped byte broke (seed {seed})"
        );
        checked += 1;
    }
    println!("ONBF sealer: {checked} images flipped and resealed");
    assert!(checked >= 10, "too few images to test sealing: {checked}");
}

#[test]
fn written_documents_validate_and_manifests_decode() {
    let (mut valid, mut decoded) = (0u64, 0u64);
    for seed in 0..RUNS {
        let data = fixed_bytes(seed, 2048);
        let mut u = Unstructured::new(&data);
        let mut doc = Vec::new();
        if crate::ocbor::item(&mut u, &mut doc, 0).is_ok() {
            valid += u64::from(ocbor::validate(&doc).is_ok());
            crate::ocbor::exercise(&doc);
        }
        let mut u = Unstructured::new(&data);
        if let Ok(fields) = crate::ocbor::KrnFields::arbitrary_from(&mut u)
            && let Ok(m) = crate::ocbor::krn_manifest(&mut u, &fields)
        {
            decoded += u64::from(KrnManifest::decode(&m).is_ok());
            crate::ocbor::exercise(&m);
        }
    }
    println!("OCBOR-1 writer: of {RUNS}, {valid} items validated and {decoded} manifests decoded");
    // The writer breaks about a third of its choices on purpose, and nesting compounds it.
    assert!(
        valid * 3 >= RUNS,
        "the OCBOR-1 writer's items are mostly refused: {valid} of {RUNS}"
    );
    assert!(
        decoded * 3 >= RUNS,
        "too few written manifests decode: {decoded} of {RUNS}"
    );
}

#[test]
fn written_signature_blocks_parse() {
    let mut parsed = 0u64;
    for seed in 0..RUNS {
        let data = fixed_bytes(seed, 16384);
        let mut u = Unstructured::new(&data);
        let Ok(block) = crate::signature::block(&mut u, &crate::signature::RAW_DIGEST, 6) else {
            continue;
        };
        parsed += u64::from(SignatureBlock::parse(&block).is_ok());
        crate::signature::raw(&block);
    }
    println!("Signature writer: of {RUNS} blocks, {parsed} parsed");
    assert!(
        parsed * 4 >= RUNS,
        "the signature writer's blocks are mostly refused: {parsed} of {RUNS}"
    );
}

#[test]
fn written_aml_loads() {
    let mut loaded = 0u64;
    for seed in 0..RUNS {
        let data = fixed_bytes(seed, 4096);
        let Ok(aml) = crate::aml::definition_block(&mut Unstructured::new(&data)) else {
            continue;
        };
        let config = Config {
            limits: Limits::BOOT_PROOF,
        };
        let mut i = Interpreter::new(FuzzHost::new(&data[..64]), config, IntegerWidth::Bits64)
            .expect("the interpreter starts");
        let block = DefinitionBlock {
            signature: *b"DSDT",
            oem_id: *b"ORIGIN",
            oem_table_id: *b"FUZZ    ",
            aml: &aml,
        };
        loaded += u64::from(i.load(block).is_ok());
        crate::aml::exercise(&aml, &data[..64], IntegerWidth::Bits64);
    }
    println!("AML writer: of {RUNS} blocks, {loaded} loaded");
    assert!(
        loaded * 4 >= RUNS,
        "the AML writer's blocks are mostly refused: {loaded} of {RUNS}"
    );
}

/// ONBF's N-version corpus (TASKS item 164) holds exactly what the `*_built` writers make of
/// the committed seeds. Rerun `examples/seeds.rs` when this fails.
#[test]
fn the_nversion_built_inputs_are_current() {
    let want = crate::nversion_built(&crate::seeds_dir()).expect("the committed seeds are read");
    let dir = crate::nversion_built_dir();
    let mut found: Vec<String> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| {
            e.expect("a directory entry")
                .file_name()
                .into_string()
                .expect("a UTF-8 name")
        })
        .collect();
    found.sort();
    let mut names: Vec<String> = want.iter().map(|(n, _)| n.clone()).collect();
    names.sort();
    assert_eq!(
        found, names,
        "the written inputs are not the seeds': rerun examples/seeds.rs"
    );
    for (name, bytes) in &want {
        let on_disk = std::fs::read(dir.join(name)).expect("a written input is read");
        assert!(
            on_disk == *bytes,
            "{name} is stale: rerun examples/seeds.rs"
        );
    }
    assert_eq!(want.len(), 24, "each of the three writers has eight seeds");
}

// ------------------------------------------------------------------ mldsa65 (TASKS item 153)

/// T1: every committed ML-DSA-65 vector verifies through the target's own entry, and its oracle
/// passes it.
#[test]
fn every_committed_mldsa65_vector_verifies_through_the_target() {
    let v = crate::mldsa::vectors();
    for (i, vector) in v.signatures.iter().enumerate() {
        let data = crate::mldsa::seed(vector);
        assert_eq!(crate::mldsa::exercise(&data), Some(Ok(())), "vector {i}");
    }
    println!(
        "mldsa65: {} committed signatures verified",
        v.signatures.len()
    );
}

/// T2: a byte changed in c̃, in z and in the hint of each vector is refused through the target's
/// own entry, and its oracle passes the refusal.
#[test]
fn a_changed_mldsa65_signature_is_refused() {
    let v = crate::mldsa::vectors();
    let start = 2;
    for vector in &v.signatures {
        let data = crate::mldsa::seed(vector);
        let sig = start + vector.context.len();
        for at in [
            sig,
            sig + crate::mldsa::CHALLENGE_BYTES + 100,
            sig + origin_crypto::MLDSA65_SIGNATURE_BYTES - 1,
        ] {
            let mut t = data.clone();
            t[at] ^= 0x01;
            let verdict = crate::mldsa::exercise(&t);
            assert!(matches!(verdict, Some(Err(_))), "byte {at}: {verdict:?}");
        }
    }
}

/// T3: the oracle fails on an acceptance it does not know: with one vector left out of the
/// known set, that vector's own input is a finding.
#[test]
fn the_mldsa65_oracle_fails_on_an_acceptance_it_does_not_know() {
    let v = crate::mldsa::vectors();
    let data = crate::mldsa::seed(&v.signatures[0]);
    let caught = std::panic::catch_unwind(|| crate::mldsa::judge(&data, &v.signatures[1..]));
    assert!(caught.is_err(), "an unknown acceptance went unreported");
    // And it fails on a committed vector refused: here, the vector paired with another key.
    let mut other = v.signatures[0].clone();
    other.key = 1;
    let data = crate::mldsa::seed(&other);
    let mut known = v.signatures.clone();
    known.push(other);
    let caught = std::panic::catch_unwind(|| crate::mldsa::judge(&data, &known));
    assert!(
        caught.is_err(),
        "a refused committed vector went unreported"
    );
}

/// The control's plant is reachable: z changed in a vector, its c̃ kept, reaches the
/// verifier's last check and trips it; the target itself passes the same input.
#[test]
fn the_mldsa65_control_s_plant_is_reachable() {
    let v = crate::mldsa::vectors();
    let vector = &v.signatures[0];
    let mut data = crate::mldsa::seed(vector);
    let z = 2 + vector.context.len() + crate::mldsa::CHALLENGE_BYTES;
    data[z] ^= 0x01;
    assert_eq!(
        crate::mldsa::exercise(&data),
        Some(Err(origin_crypto::MlDsaError::ChallengeMismatch))
    );
    let caught = std::panic::catch_unwind(|| crate::mldsa::exercise_planted(&data));
    assert!(caught.is_err(), "the plant did not fire");
}

/// T4: the committed `mldsa65` seeds are the 52 vectors in the target's layout, in order.
#[test]
fn the_mldsa65_seeds_are_current() {
    let dir = crate::seeds_dir().join("mldsa65");
    let v = crate::mldsa::vectors();
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .expect("the mldsa65 seeds")
        .map(|e| {
            e.expect("an entry")
                .file_name()
                .into_string()
                .expect("a UTF-8 name")
        })
        .collect();
    names.sort();
    let want: Vec<String> = (0..v.signatures.len())
        .map(|i| format!("seed-{i:02}"))
        .collect();
    assert_eq!(names, want, "rerun examples/seeds.rs");
    for (i, vector) in v.signatures.iter().enumerate() {
        let on_disk = std::fs::read(dir.join(&want[i])).expect("a seed");
        assert!(
            on_disk == crate::mldsa::seed(vector),
            "seed {i} is stale: rerun examples/seeds.rs"
        );
        assert!(on_disk.len() <= crate::mldsa::LARGEST_SEED);
    }
}

/// T5: the signature targets verify a suite-1 entry against a real ML-DSA-65 key: through
/// `signature.rs`'s own check, a committed signature by key 0 is accepted, and with one byte of
/// its z changed it reaches the verifier's last check, the comparison of c̃.
#[test]
fn the_signature_targets_ml_dsa_65_key_is_real() {
    let v = crate::mldsa::vectors();
    let by_key_0: Vec<_> = v.signatures.iter().filter(|s| s.key == 0).collect();
    assert!(!by_key_0.is_empty(), "a signature by key 0");
    for s in by_key_0 {
        assert_eq!(
            crate::signature::suite1(&s.message, &s.context, &s.signature),
            Some(Ok(()))
        );
        let mut changed = s.signature;
        changed[crate::mldsa::CHALLENGE_BYTES] ^= 0x01;
        assert_eq!(
            crate::signature::suite1(&s.message, &s.context, &changed),
            Some(Err(origin_crypto::MlDsaError::ChallengeMismatch))
        );
    }
    assert_eq!(crate::signature::suite1(b"", b"", &[0; 64]), None);
}
