//! The first side's tests (TASKS item 164):
//! - every input renders in VERDICT's grammar, twice the same;
//! - `unimplemented` appears only in VERDICT §3.3's cases U1 to U3;
//! - each stage refuses a change planted for it, and every later stage is then `skipped`;
//! - the mode `merkle` reproduces `onbf-merkle`'s vectors;
//! - the corpus's Merkle inputs and INDEX are current.
//!
//! The regeneration commands, in order:
//! 1. `cargo test --package onbf-format --lib -- --ignored write_nversion_malicious_corpus`;
//! 2. `cargo run --manifest-path tests/fuzz/Cargo.toml -p origin-fuzz-harness --example seeds
//!    -- tests/fuzz/seeds` (the fuzz seeds, then the written inputs in `corpus/built`);
//! 3. `cargo test --package onbf-first -- --ignored write_corpus_index` (the Merkle inputs,
//!    `merkle-generated` and INDEX).

use super::*;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

mod exe;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn corpus() -> PathBuf {
    repo().join("tests/onbf-nversion/corpus")
}

// ------------------------------------------------------------------ inputs

/// The Merkle vectors' content of size `n`: byte `i` is `(i + n) mod 251`.
fn merkle_content(n: usize) -> Vec<u8> {
    (0..n).map(|i| ((i + n) % 251) as u8).collect()
}

/// One line of `runtime/onbf/merkle/tests/vectors/merkle.txt`.
struct Vector {
    size: usize,
    levels: u8,
    blocks: u64,
    root: String,
    store: String,
}

fn vectors() -> Vec<Vector> {
    let path = repo().join("runtime/onbf/merkle/tests/vectors/merkle.txt");
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(
        text.contains("Content n: byte i = (i + n) mod 251."),
        "merkle.txt no longer states the content rule this crate exports"
    );
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            assert_eq!(f.len(), 5, "{l}");
            Vector {
                size: f[0].parse().unwrap(),
                levels: f[1].parse().unwrap(),
                blocks: f[2].parse().unwrap(),
                root: f[3].to_string(),
                store: f[4].to_string(),
            }
        })
        .collect()
}

/// The largest Merkle input committed as a file (the coordinating session's ruling Q6); the
/// larger ones are listed in `merkle-generated`.
const COMMITTED_MERKLE: usize = 12_288;

/// The mode a committed corpus file is read in, from where it lies.
fn mode_of(path: &str) -> &'static str {
    match path.split_once('/') {
        Some(("malicious", _)) => "image",
        Some(("built", name)) if name.starts_with("image-") => "image",
        Some(("built", name)) if name.starts_with("manifest-") => "manifest-6",
        Some(("built", name)) if name.starts_with("sigblock-") => "sigblock",
        Some(("merkle", _)) => "merkle",
        Some(("made", name)) if name.starts_with("nested-") => "nested",
        Some(("made", _)) => "image",
        _ => panic!("{path} is in no corpus directory"),
    }
}

/// Every committed corpus file, as INDEX lists it: `(path, mode)`, sorted by path.
fn corpus_files() -> Vec<(String, &'static str)> {
    let mut out = Vec::new();
    for dir in ["built", "made", "malicious", "merkle"] {
        let Ok(entries) = std::fs::read_dir(corpus().join(dir)) else {
            continue;
        };
        for e in entries {
            let name = e.unwrap().file_name().into_string().unwrap();
            let path = format!("{dir}/{name}");
            let mode = mode_of(&path);
            out.push((path, mode));
        }
    }
    out.sort();
    out
}

/// The fuzz seeds VERDICT §7 names, with their modes.
const SEEDS: [(&str, &str); 4] = [
    ("onbf_image", "image"),
    ("ocbor", "manifest-6"),
    ("signature", "sigblock"),
    ("loader_place", "image"),
];

/// Every committed input the comparator reads, with its mode and a name for messages.
fn inputs() -> Vec<(String, &'static str, Vec<u8>)> {
    let mut out: Vec<_> = corpus_files()
        .into_iter()
        .map(|(path, mode)| {
            let bytes = std::fs::read(corpus().join(&path)).unwrap();
            (path, mode, bytes)
        })
        .collect();
    for (dir, mode) in SEEDS {
        let root = repo().join("tests/fuzz/seeds").join(dir);
        let mut names: Vec<_> = std::fs::read_dir(&root)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        for name in names {
            let bytes = std::fs::read(root.join(&name)).unwrap();
            out.push((format!("seeds/{dir}/{name}"), mode, bytes));
        }
    }
    assert!(out.len() > 150, "only {} inputs", out.len());
    out
}

/// Each input in its own mode, every image also as `nested`, and every manifest in every
/// `manifest-P`, so that each declared case and each other path is reached. This file's own EXE
/// images ([`exe::images`]) are inputs too.
fn renders() -> Vec<(String, String, Vec<u8>, String)> {
    let mut out = Vec::new();
    let own = exe::images().into_iter().map(|(n, b)| (n, "image", b));
    for (name, mode, bytes) in inputs().into_iter().chain(own) {
        let mut modes = vec![mode.to_string()];
        if mode == "image" {
            modes.push("nested".into());
        }
        if mode == "manifest-6" {
            modes = (1..=8).map(|p| format!("manifest-{p}")).collect();
        }
        for m in modes {
            let text = render(&bytes, &m);
            out.push((name.clone(), m, bytes.clone(), text));
        }
    }
    out
}

// ------------------------------------------------------------------ the grammar

#[derive(Clone, Copy)]
enum Value {
    /// Unsigned decimal, no leading zeros.
    Int,
    /// Lowercase hex of exactly this many bytes.
    Bytes(usize),
    /// Lowercase hex of one byte or more, or `-`.
    Hex,
    /// `-`, or lowercase hex of 32 bytes.
    Hash32OrNone,
    /// `<n>,<n>`.
    Pair,
}

fn is_int(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) && (s == "0" || !s.starts_with('0'))
}

fn is_hex(s: &str) -> bool {
    !s.is_empty()
        && s.len().is_multiple_of(2)
        && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn value_ok(v: Value, s: &str) -> bool {
    match v {
        Value::Int => is_int(s),
        Value::Bytes(n) => s.len() == 2 * n && is_hex(s),
        Value::Hex => s == "-" || is_hex(s),
        Value::Hash32OrNone => s == "-" || (s.len() == 64 && is_hex(s)),
        Value::Pair => s
            .split_once(',')
            .is_some_and(|(a, b)| is_int(a) && is_int(b)),
    }
}

/// `words` are `name=value` in exactly `spec`'s order. Returns the values by name.
fn fields<'a>(
    words: &[&'a str],
    spec: &[(&str, Value)],
) -> Result<BTreeMap<String, &'a str>, String> {
    if words.len() != spec.len() {
        return Err(format!("{} fields, want {}", words.len(), spec.len()));
    }
    let mut out = BTreeMap::new();
    for (w, (name, v)) in words.iter().zip(spec) {
        let Some((n, value)) = w.split_once('=') else {
            return Err(format!("`{w}` is not name=value"));
        };
        if n != *name || !value_ok(*v, value) {
            return Err(format!("`{w}`: want {name}= in its form"));
        }
        out.insert(n.to_string(), value);
    }
    Ok(out)
}

const STRUCTURE: &[(&str, Value)] = &[
    ("minor", Value::Int),
    ("profile", Value::Int),
    ("sections", Value::Int),
    ("sig_offset", Value::Int),
    ("sig_size", Value::Int),
    ("content_digest", Value::Bytes(64)),
];
const SECTION: &[(&str, Value)] = &[
    ("kind", Value::Int),
    ("flags", Value::Int),
    ("file_offset", Value::Int),
    ("stored_size", Value::Int),
    ("content_size", Value::Int),
    ("mem_offset", Value::Int),
    ("mem_size", Value::Int),
    ("compression", Value::Int),
    ("integrity", Value::Int),
    ("merkle_index", Value::Int),
    ("digest", Value::Bytes(32)),
];
const ENTRY: &[(&str, Value)] = &[
    ("role", Value::Int),
    ("suite", Value::Int),
    ("key_id", Value::Bytes(32)),
    ("profile", Value::Int),
    ("content_digest", Value::Bytes(64)),
    ("id", Value::Hex),
    ("version", Value::Hex),
    ("signing_time", Value::Int),
    ("statement", Value::Bytes(32)),
    ("sig_ed25519", Value::Bytes(64)),
    ("sig_mldsa", Value::Bytes(32)),
];
const EXE: &[(&str, Value)] = &[
    ("schema", Value::Int),
    ("build_id", Value::Bytes(32)),
    ("rustc", Value::Hex),
    ("rustc_commit", Value::Hex),
    ("llvm", Value::Hex),
    ("flags_digest", Value::Bytes(32)),
    ("cpu_features", Value::Int),
    ("shstk", Value::Int),
    ("ibt", Value::Int),
    ("entry", Value::Int),
    ("abi", Value::Pair),
    ("image_span", Value::Int),
    ("stack_reserve", Value::Int),
    ("stack_commit", Value::Int),
];
const KRN: &[(&str, Value)] = &[
    ("schema", Value::Int),
    ("build_id", Value::Bytes(32)),
    ("rustc", Value::Hex),
    ("rustc_commit", Value::Hex),
    ("llvm", Value::Hex),
    ("flags_digest", Value::Bytes(32)),
    ("cpu_features", Value::Int),
    ("shstk", Value::Int),
    ("ibt", Value::Int),
    ("entry", Value::Int),
    ("boot_info_abi", Value::Pair),
];
const RELOCS: &[(&str, Value)] = &[("slots", Value::Int), ("slots_sha256", Value::Bytes(32))];
const MERKLE: &[(&str, Value)] = &[
    ("content_size", Value::Int),
    ("levels", Value::Int),
    ("blocks", Value::Int),
    ("root", Value::Bytes(32)),
    ("store_sha256", Value::Hash32OrNone),
];

const IMAGE_STAGES: [&str; 8] = [
    "structure",
    "digest",
    "sigblock",
    "binding",
    "integrity",
    "ocbor",
    "manifest",
    "relocs",
];

fn stages_of(mode: &str) -> &'static [&'static str] {
    match mode {
        "image" | "nested" => &IMAGE_STAGES,
        "sigblock" => &["sigblock"],
        "merkle" => &["merkle"],
        _ if mode.starts_with("manifest-") => &["ocbor", "manifest"],
        _ => panic!("no such mode: {mode}"),
    }
}

/// One verdict read back: each stage's result word and `ok` fields, the profile and the span
/// of a KRN image's segments when `structure` was `ok`, and the result line.
#[derive(Default)]
struct Read {
    results: Vec<(String, String)>,
    profile: Option<u64>,
    span: u64,
    accepted: bool,
}

/// Checks `text` against VERDICT §3 to §5 for `mode`, and reads it back.
fn read(text: &str, mode: &str) -> Result<Read, String> {
    if !text.is_ascii() || !text.ends_with('\n') {
        return Err("not ASCII lines ending in LF".into());
    }
    let lines: Vec<&str> = text.lines().collect();
    for l in &lines {
        if l.is_empty() || l.ends_with(' ') || l.contains("  ") || l.contains('\t') {
            return Err(format!("badly spaced line `{l}`"));
        }
    }
    let mut it = lines.iter().copied().peekable();
    if it.next() != Some("onbf-verdict 1") || it.next() != Some(format!("mode {mode}").as_str()) {
        return Err("the two opening lines are wrong".into());
    }
    let mut r = Read::default();
    let mut sections = 0usize;
    let mut refused = false;
    for &stage in stages_of(mode) {
        let line = it.next().ok_or(format!("no `{stage}` line"))?;
        let words: Vec<&str> = line.split(' ').collect();
        if words.first() != Some(&stage) || words.len() < 2 {
            return Err(format!("want a `{stage}` line, found `{line}`"));
        }
        let result = words[1];
        let rest = &words[2..];
        if refused != (result == "skipped") {
            return Err(format!("`{line}`: `skipped` exactly after a refusal"));
        }
        let allowed = match result {
            "ok" | "refused" | "skipped" => true,
            "none" => matches!(stage, "sigblock" | "binding" | "relocs"),
            "unchecked" => stage == "relocs",
            "unimplemented" => matches!(stage, "binding" | "manifest" | "relocs"),
            _ => false,
        };
        if !allowed || (result != "ok" && !rest.is_empty()) {
            return Err(format!("`{line}`: no such result for `{stage}`"));
        }
        refused |= result == "refused";
        r.results.push((stage.to_string(), result.to_string()));
        if result != "ok" {
            continue;
        }
        match stage {
            "structure" => {
                let f = fields(rest, STRUCTURE)?;
                let profile: u64 = f["profile"].parse().unwrap();
                r.profile = Some(profile);
                let n: usize = f["sections"].parse().unwrap();
                for i in 0..n {
                    let l = it.next().ok_or("too few section lines")?;
                    let w: Vec<&str> = l.split(' ').collect();
                    if w.len() < 2 || w[0] != "section" || w[1] != i.to_string() {
                        return Err(format!("want `section {i}`, found `{l}`"));
                    }
                    let s = fields(&w[2..], SECTION)?;
                    if s["kind"] == "16" {
                        let end = s["mem_offset"].parse::<u64>().unwrap()
                            + s["mem_size"].parse::<u64>().unwrap();
                        r.span = r.span.max(end);
                    }
                }
                sections = n;
            }
            "sigblock" => {
                let f = fields(rest, &[("entries", Value::Int)])?;
                let n: usize = f["entries"].parse().unwrap();
                for i in 0..n {
                    let l = it.next().ok_or("too few entry lines")?;
                    let w: Vec<&str> = l.split(' ').collect();
                    if w.len() < 2 || w[0] != "entry" || w[1] != i.to_string() {
                        return Err(format!("want `entry {i}`, found `{l}`"));
                    }
                    fields(&w[2..], ENTRY)?;
                }
            }
            "integrity" => {
                fields(rest, &[])?;
                for i in 0..sections {
                    let l = it.next().ok_or("too few integrity lines")?;
                    let w: Vec<&str> = l.split(' ').collect();
                    let ok = w.len() >= 3
                        && w[0] == "integrity"
                        && w[1] == i.to_string()
                        && match w[2] {
                            "sha256" | "unchecked" | "store" | "parent" => w.len() == 3,
                            "merkle" => {
                                fields(&w[3..], &[("levels", Value::Int), ("blocks", Value::Int)])
                                    .is_ok()
                            }
                            _ => false,
                        };
                    if !ok {
                        return Err(format!("bad integrity line `{l}`"));
                    }
                }
            }
            "manifest" => {
                let exe = r.profile == Some(1) || mode == "manifest-1";
                fields(rest, if exe { EXE } else { KRN })?;
            }
            "relocs" => {
                fields(rest, RELOCS)?;
            }
            "merkle" => {
                fields(rest, MERKLE)?;
            }
            _ => {
                fields(rest, &[])?;
            }
        }
    }
    let want = if refused {
        "result refused"
    } else {
        "result accepted"
    };
    if it.next() != Some(want) || it.next() != Some("end") || it.next().is_some() {
        return Err(format!("want `{want}`, then `end`, then nothing"));
    }
    r.accepted = !refused;
    Ok(r)
}

/// VERDICT §3.3: the cases the first side may render `unimplemented`.
fn declared(stage: &str, mode: &str, r: &Read) -> bool {
    let image_mode = matches!(mode, "image" | "nested");
    match stage {
        // U1: every profile.
        "binding" => image_mode,
        // U2: every profile but EXE and KRN, and every `manifest-P` but P = 1 and 6.
        "manifest" if image_mode => !matches!(r.profile, Some(1 | 6)),
        "manifest" => !matches!(mode, "manifest-1" | "manifest-6"),
        // U3: LIB, and KRN images whose segments span more than 32 MiB.
        "relocs" => {
            image_mode
                && match r.profile {
                    Some(2) => true,
                    Some(6) => r.span > PLACEMENT_CAP,
                    _ => false,
                }
        }
        _ => false,
    }
}

// ------------------------------------------------------------------ the tests

#[test]
fn every_input_renders_in_the_grammar_twice_the_same() {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut accepted = 0;
    let all = renders();
    for (name, mode, bytes, text) in &all {
        let r = read(text, mode).unwrap_or_else(|e| panic!("{name} ({mode}): {e}\n{text}"));
        assert_eq!(
            &render(bytes, mode),
            text,
            "{name} ({mode}) rendered twice differs"
        );
        for (stage, result) in &r.results {
            *counts.entry(format!("{stage} {result}")).or_default() += 1;
        }
        accepted += usize::from(r.accepted);
    }
    println!("{} renders, {accepted} accepted", all.len());
    for (k, n) in &counts {
        println!("  {k}: {n}");
    }
}

#[test]
fn unimplemented_appears_only_in_the_declared_cases() {
    let mut seen = BTreeMap::<&str, usize>::new();
    for (name, mode, _, text) in renders() {
        let r = read(&text, &mode).unwrap();
        for (stage, result) in &r.results {
            if result == "unimplemented" {
                assert!(
                    declared(stage, &mode, &r),
                    "{name} ({mode}): `{stage} unimplemented` is in none of U1 to U3\n{text}"
                );
                *seen
                    .entry(match stage.as_str() {
                        "binding" => "U1",
                        "manifest" => "U2",
                        _ => "U3",
                    })
                    .or_default() += 1;
            }
        }
    }
    // Each declared case is reached, so the check above has something to judge.
    for case in ["U1", "U2", "U3"] {
        assert!(
            seen.get(case).copied().unwrap_or(0) > 0,
            "{case} never reached: {seen:?}"
        );
    }
}

/// An unknown mode is the single line VERDICT §2 gives.
#[test]
fn an_unknown_mode_is_one_line() {
    for mode in [
        "",
        "Image",
        "image ",
        "manifest",
        "manifest-0",
        "manifest-9",
        "manifest-06",
        "manifest-66",
        "merkle1",
        "sig",
    ] {
        assert_eq!(render(b"anything", mode), "mode unknown\n", "{mode:?}");
    }
}

// ------------------------------------------------------------------ one refusal per stage

/// The accepted KRN images among the committed inputs, and this file's EXE images.
fn accepted_images() -> Vec<(String, Vec<u8>)> {
    let mut all = accepted_kernels();
    all.extend(exe::images());
    all
}

fn accepted_kernels() -> Vec<(String, Vec<u8>)> {
    inputs()
        .into_iter()
        .filter(|(_, mode, bytes)| {
            *mode == "image"
                && bytes.get(12..14) == Some(&[6, 0][..])
                && render(bytes, "image").ends_with("result accepted\nend\n")
        })
        .map(|(name, _, bytes)| (name, bytes))
        .collect()
}

/// `img`, an accepted unsigned image, with `block` attached as its signature block: placed at
/// the next 8-byte boundary after the last section (C3), the header's offset and size set. The
/// two fields lie outside the content digest (§4.5), so nothing is resealed.
fn with_block(img: &[u8], block: &[u8]) -> Vec<u8> {
    let offset = img.len().next_multiple_of(8);
    let mut t = img.to_vec();
    t.resize(offset, 0);
    t.extend_from_slice(block);
    t[32..40].copy_from_slice(&(offset as u64).to_le_bytes());
    t[40..48].copy_from_slice(&(block.len() as u64).to_le_bytes());
    t
}

/// An OCBOR-1 head: major type `major` with argument `n`, in its shortest form.
fn head(out: &mut Vec<u8>, major: u8, n: u64) {
    let m = major << 5;
    match n {
        0..=23 => out.push(m | n as u8),
        24..=0xFF => out.extend([m | 24, n as u8]),
        0x100..=0xFFFF => {
            out.push(m | 25);
            out.extend((n as u16).to_be_bytes());
        }
        _ => {
            out.push(m | 26);
            out.extend((n as u32).to_be_bytes());
        }
    }
}

fn bytes(out: &mut Vec<u8>, b: &[u8]) {
    head(out, 2, b.len() as u64);
    out.extend_from_slice(b);
}

fn text(out: &mut Vec<u8>, t: &str) {
    head(out, 3, t.len() as u64);
    out.extend_from_slice(t.as_bytes());
}

/// One signature entry, as ONBF §7.1 and the signature encodings S1 to S3 lay it out: `role`,
/// the suite the role requires, a key ID of 32 bytes of `key`, a chain of `chain` empty maps,
/// and a statement naming the KRN profile and `content_digest`. Its signatures are filler:
/// neither side verifies one (VERDICT §4.3, B7).
fn sig_entry(role: u64, key: u8, chain: u64, content_digest: &[u8]) -> Vec<u8> {
    sig_entry_for(6, role, key, chain, content_digest)
}

/// The same entry, its statement naming `profile`.
fn sig_entry_for(profile: u64, role: u64, key: u8, chain: u64, content_digest: &[u8]) -> Vec<u8> {
    let suite = if role >= 4 { 2 } else { 1 };
    let mut e = Vec::new();
    head(&mut e, 5, 7);
    for (k, v) in [(1, role), (2, suite)] {
        head(&mut e, 0, k);
        head(&mut e, 0, v);
    }
    head(&mut e, 0, 3);
    bytes(&mut e, &[key; 32]);
    head(&mut e, 0, 4);
    head(&mut e, 4, chain);
    for _ in 0..chain {
        head(&mut e, 5, 0);
    }
    head(&mut e, 0, 5);
    head(&mut e, 5, 7);
    for (k, v) in [(0, 1), (1, profile)] {
        head(&mut e, 0, k);
        head(&mut e, 0, v);
    }
    head(&mut e, 0, 2);
    bytes(&mut e, content_digest);
    head(&mut e, 0, 3);
    text(&mut e, "origin-test");
    head(&mut e, 0, 4);
    text(&mut e, "1.0.0");
    for (k, v) in [(5, role), (6, 0)] {
        head(&mut e, 0, k);
        head(&mut e, 0, v);
    }
    head(&mut e, 0, 6);
    bytes(&mut e, &[0x22; 64]);
    head(&mut e, 0, 7);
    bytes(&mut e, &vec![0x33; if suite == 2 { 4627 } else { 3309 }]);
    e
}

/// A signature block of `entries`.
fn sig_block(entries: &[Vec<u8>]) -> Vec<u8> {
    let mut block = b"ONBFSIG1".to_vec();
    block.extend(1u32.to_le_bytes());
    block.extend((entries.len() as u32).to_le_bytes());
    for e in entries {
        block.extend((e.len() as u32).to_le_bytes());
        block.extend(e);
    }
    block
}

/// A block of one entry in the kernel role (4), with no chain.
fn krn_block(content_digest: &[u8]) -> Vec<u8> {
    sig_block(&[sig_entry(4, 0x11, 0, content_digest)])
}

/// The entry line [`krn_block`] renders as, at index 0, by VERDICT §4.3's fields.
fn krn_entry_line(content_digest: &[u8]) -> String {
    let e = sig_entry(4, 0x11, 0, content_digest);
    // The statement is the value under key 5: after the map's head, keys 1 to 4 and their
    // values, and key 5's own byte.
    let start = 1 + 2 + 2 + 1 + 2 + 32 + 1 + 1 + 1;
    let len = 1 + 2 + 2 + 1 + 2 + 64 + 1 + 1 + 11 + 1 + 1 + 5 + 2 + 2;
    format!(
        "entry 0 role=4 suite=2 key_id={} profile=6 content_digest={} id={} version={} signing_time=0 statement={} sig_ed25519={} sig_mldsa={}",
        hex(&[0x11; 32]),
        hex(content_digest),
        hex(b"origin-test"),
        hex(b"1.0.0"),
        sha256(&e[start..start + len]),
        hex(&[0x22; 64]),
        sha256(&[0x33; 4627])
    )
}

/// The committed KRN images the fuzz writers made that the first side accepts: the base of
/// the inputs [`made_files`] makes.
fn base_images() -> Vec<Vec<u8>> {
    corpus_files()
        .into_iter()
        .filter(|(path, _)| path.starts_with("built/image-"))
        .map(|(path, _)| std::fs::read(corpus().join(path)).unwrap())
        .filter(|b| b.get(12..14) == Some(&[6, 0][..]) && le64(b, 32) == 0)
        .filter(|b| render(b, "image").ends_with("result accepted\nend\n"))
        .collect()
}

/// An image of one MANIFEST section holding `{0: 1}`, in `profile`, unsigned: ONBF §4's
/// smallest layout.
fn manifest_only(profile: u16) -> Vec<u8> {
    let manifest = [0xA1, 0x00, 0x01];
    let mut img = vec![0u8; 4096 + manifest.len()];
    img[0..8].copy_from_slice(&onbf_format::MAGIC);
    img[8..10].copy_from_slice(&1u16.to_le_bytes());
    img[12..14].copy_from_slice(&profile.to_le_bytes());
    img[14..16].copy_from_slice(&128u16.to_le_bytes());
    img[20..24].copy_from_slice(&1u32.to_le_bytes());
    img[24..32].copy_from_slice(&128u64.to_le_bytes());
    img[112..114].copy_from_slice(&1u16.to_le_bytes());
    let e = 128;
    img[e..e + 4].copy_from_slice(&1u32.to_le_bytes());
    img[e + 4..e + 8].copy_from_slice(&1u32.to_le_bytes());
    img[e + 8..e + 16].copy_from_slice(&4096u64.to_le_bytes());
    for at in [e + 16, e + 24, e + 40] {
        img[at..at + 8].copy_from_slice(&(manifest.len() as u64).to_le_bytes());
    }
    img[e + 52..e + 56].copy_from_slice(&NO_MERKLE.to_le_bytes());
    img[e + 64..e + 96].copy_from_slice(&Sha256::digest(&manifest));
    img[4096..].copy_from_slice(&manifest);
    reseal_header(&mut img);
    img
}

/// `img` with the first SEGMENT that has no hash blocks covered by its parent instead
/// (integrity 3, a zero digest; C11), so only `nested` accepts it.
fn covered_by_parent(img: &[u8]) -> Option<Vec<u8>> {
    let i = (0..sections(img)).find(|&i| {
        let (kind, .., integrity, merkle_index) = entry(img, i);
        kind == 0x10 && integrity == 1 && merkle_index == NO_MERKLE
    })?;
    let mut t = img.to_vec();
    let at = 128 + 128 * i;
    t[at + 49] = 3;
    t[at + 64..at + 96].fill(0);
    reseal_header(&mut t);
    Some(t)
}

/// The inputs this crate makes for the corpus (`made/`), from the base images, so that the
/// comparison reaches what the fuzz writers' images do not (the review's finding M2):
/// - `signed-NNNN`: each base image with [`krn_block`] attached;
/// - `exe-NNNN` and `lib-NNNN`: each base image read as EXE and as LIB, the header resealed,
///   kept where `structure` accepts it;
/// - `profile-P`: [`manifest_only`] in every profile but KRN;
/// - `nested-NNNN`: [`covered_by_parent`] of each base image, read in the mode `nested`.
///
/// Each group but `profile-P` keeps its first [`MADE_PER_GROUP`], to keep the corpus small.
const MADE_PER_GROUP: usize = 2;

fn made_files() -> Vec<(String, Vec<u8>)> {
    let base: Vec<Vec<u8>> = base_images().into_iter().take(MADE_PER_GROUP).collect();
    let mut out = Vec::new();
    for (i, img) in base.iter().enumerate() {
        out.push((
            format!("signed-{:04}.onbf", i + 1),
            with_block(img, &krn_block(&img[48..112])),
        ));
    }
    for (stem, profile) in [("exe", 1u16), ("lib", 2)] {
        let mut n = 0;
        for img in base_images()
            .iter()
            .filter(|img| (0..sections(img)).any(|i| entry(img, i).0 == 0x11))
        {
            if n == MADE_PER_GROUP {
                break;
            }
            let mut t = img.clone();
            t[12..14].copy_from_slice(&profile.to_le_bytes());
            reseal_header(&mut t);
            if render(&t, "image").contains("\nstructure ok ") {
                n += 1;
                out.push((format!("{stem}-{n:04}.onbf"), t));
            }
        }
    }
    for profile in [1u16, 2, 3, 4, 5, 7, 8] {
        out.push((format!("profile-{profile}.onbf"), manifest_only(profile)));
    }
    for (i, t) in base_images()
        .iter()
        .filter_map(|img| covered_by_parent(img))
        .take(MADE_PER_GROUP)
        .enumerate()
    {
        out.push((format!("nested-{:04}.onbf", i + 1), t));
    }
    out.sort();
    out
}

fn le64(b: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(b[at..at + 8].try_into().unwrap())
}

/// One table entry's fields this file changes: (kind, file_offset, stored_size, mem_offset,
/// mem_size, integrity, merkle_index).
fn entry(img: &[u8], i: usize) -> (u32, usize, usize, u64, u64, u8, u32) {
    let at = 128 + 128 * i;
    (
        u32::from_le_bytes(img[at..at + 4].try_into().unwrap()),
        le64(img, at + 8) as usize,
        le64(img, at + 16) as usize,
        le64(img, at + 32),
        le64(img, at + 40),
        img[at + 49],
        u32::from_le_bytes(img[at + 52..at + 56].try_into().unwrap()),
    )
}

fn sections(img: &[u8]) -> usize {
    u32::from_le_bytes(img[20..24].try_into().unwrap()) as usize
}

/// Recomputes section `i`'s digest (integrity 0, or 1 with no hash blocks) and the content
/// digest, so that only the change a test plants is wrong. Returns false where that cannot be
/// done.
fn reseal(img: &mut [u8], i: usize) -> bool {
    let (_, off, size, _, _, integrity, merkle_index) = entry(img, i);
    let content = img[off..off + size].to_vec();
    let digest = match (integrity, merkle_index) {
        (0, _) => Sha256::digest(&content),
        (1, NO_MERKLE) => onbf_merkle::root(&content).unwrap(),
        _ => return false,
    };
    let at = 128 + 128 * i + 64;
    img[at..at + 32].copy_from_slice(&digest);
    reseal_header(img);
    true
}

fn reseal_header(img: &mut [u8]) {
    let table_end = 128 + 128 * sections(img);
    let digest = sha512(&[&img[0..32], &img[112..128], &img[128..table_end]]);
    img[48..112].copy_from_slice(&digest);
}

/// `stage` is `refused`, every stage before it passed, and every one after is `skipped`.
fn refused_at(img: &[u8], stage: &str) {
    let text = render(img, "image");
    let r = read(&text, "image").unwrap();
    let mut before = true;
    for (s, result) in &r.results {
        if s == stage {
            assert_eq!(result, "refused", "{stage}:\n{text}");
            before = false;
        } else if before {
            assert!(
                !matches!(result.as_str(), "refused" | "skipped"),
                "{s} before {stage}:\n{text}"
            );
        } else {
            assert_eq!(result, "skipped", "{s} after {stage}:\n{text}");
        }
    }
    assert!(!before, "no `{stage}` line");
    assert!(!r.accepted);
}

fn manifest_index(img: &[u8]) -> usize {
    (0..sections(img)).find(|&i| entry(img, i).0 == 1).unwrap()
}

/// The value under `key` in the top-level map of the OCBOR-1 document `doc`: its offset and
/// length, read with `onbf-format`'s own cursor (test code only).
fn map_value(doc: &[u8], key: u64) -> Option<(usize, usize)> {
    use onbf_format::ocbor::{Cursor, Item};
    let mut c = Cursor::new(doc);
    let Ok(Item::Map(n)) = c.next_item() else {
        return None;
    };
    for _ in 0..n {
        let Ok(Item::Unsigned(k)) = c.next_item() else {
            return None;
        };
        let start = c.position();
        let item = c.next_item().ok()?;
        c.skip_contents(item).ok()?;
        if k == key {
            return Some((start, c.position() - start));
        }
    }
    None
}

#[test]
fn each_stage_refuses_a_change_planted_for_it() {
    let images = accepted_images();
    assert!(images.len() >= 8, "only {} accepted images", images.len());
    let mut planted = BTreeMap::<&str, usize>::new();
    for (name, img) in &images {
        // structure: the magic.
        let mut t = img.clone();
        t[1] ^= 0x20;
        refused_at(&t, "structure");
        // digest: one byte of the content digest itself, which nothing else reads.
        let mut t = img.clone();
        t[48] ^= 1;
        refused_at(&t, "digest");
        // sigblock, in a signed image: the block's magic; then blocks that its parser refuses, in
        // the mode `sigblock` too: an entry with a chain (V1, reading A28), and a statement whose
        // profile does not exist (reading A30); then, for a KRN image, one that the block verifier
        // refuses: a second entry (V2).
        let sig_offset = le64(img, 32) as usize;
        if sig_offset != 0 {
            let mut t = img.clone();
            t[sig_offset] ^= 0x20;
            refused_at(&t, "sigblock");
            // The image without its block: up to the end of its last section.
            let end = (0..sections(img))
                .map(|i| entry(img, i))
                .map(|(_, off, size, ..)| off + size)
                .max()
                .unwrap();
            let unsigned = &img[..end];
            let digest = &img[48..112];
            let two = sig_block(&[sig_entry(4, 0x11, 0, digest), sig_entry(5, 0x12, 0, digest)]);
            let profile = u64::from(img[12]);
            let role = if profile == 6 { 4 } else { 6 };
            let good = sig_block(&[sig_entry_for(profile, role, 0x11, 0, digest)]);
            assert!(render(&good, "sigblock").contains("\nsigblock ok "));
            let text = render(&with_block(unsigned, &good), "image");
            assert!(text.contains("\nsigblock ok "), "{name}:\n{text}");
            let mut unparsed = vec![sig_block(&[sig_entry_for(profile, role, 0x11, 1, digest)])];
            for none in [0, 9, 0x1_0000 + profile] {
                unparsed.push(sig_block(&[sig_entry_for(none, role, 0x11, 0, digest)]));
            }
            for block in unparsed {
                let text = render(&block, "sigblock");
                assert!(text.contains("\nsigblock refused"), "{name}:\n{text}");
                refused_at(&with_block(unsigned, &block), "sigblock");
            }
            if profile == 6 {
                assert!(
                    render(&two, "sigblock").contains("\nsigblock ok "),
                    "{name}"
                );
                refused_at(&with_block(unsigned, &two), "sigblock");
            }
            *planted.entry("sigblock").or_default() += 1;
        }
        let m = manifest_index(img);
        let (_, off, size, ..) = entry(img, m);
        // integrity: one byte of the manifest's content, its digest left as it was.
        let mut t = img.clone();
        t[off + size - 1] ^= 1;
        refused_at(&t, "integrity");
        // integrity: one byte of each SEGMENT's content, checked against its Merkle root, and
        // one byte of each MERKLE section's store.
        for i in 0..sections(img) {
            let (kind, soff, ssize, ..) = entry(img, i);
            if matches!(kind, 0x10 | 0xF0) && ssize > 0 {
                let mut t = img.clone();
                t[soff + ssize / 2] ^= 1;
                refused_at(&t, "integrity");
                *planted
                    .entry(if kind == 0x10 { "segment" } else { "store" })
                    .or_default() += 1;
            }
        }
        // ocbor: the manifest's outer map made indefinite-length, resealed.
        let mut t = img.clone();
        t[off] = 0xBF;
        assert!(reseal(&mut t, m), "{name}");
        refused_at(&t, "ocbor");
        // manifest: `schema` (key 0, the first pair) made 2, resealed.
        let mut t = img.clone();
        assert_eq!(
            t[off + 1..off + 3],
            [0x00, 0x01],
            "{name}: schema is not the first pair"
        );
        t[off + 2] = 0x02;
        assert!(reseal(&mut t, m), "{name}");
        refused_at(&t, "manifest");
        // manifest: `entry` (key 5) moved past every segment, in the same width, resealed: the
        // cross-check X2.
        let doc = &img[off..off + size];
        let (at, len) = map_value(doc, 5).expect("a KRN manifest has `entry`");
        // The largest value of the same encoded width, so the manifest's length is kept.
        let (far, value): (Vec<u8>, u64) = match len {
            1 => (vec![0x17], 23),
            2 => (vec![0x18, 0xFF], 0xFF),
            3 => (vec![0x19, 0xFF, 0xFF], 0xFFFF),
            5 => (vec![0x1A, 0xFF, 0xFF, 0xFF, 0xFF], 0xFFFF_FFFF),
            _ => (
                vec![0x1B, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF],
                u64::MAX,
            ),
        };
        let in_code = (0..sections(img)).any(|i| {
            let (kind, _, _, mem_offset, ..) = entry(img, i);
            let e = 128 + 128 * i;
            let flags = u32::from_le_bytes(img[e + 4..e + 8].try_into().unwrap());
            let content = le64(img, e + 24);
            kind == 0x10
                && flags & 0x14 == 0x14
                && (mem_offset..mem_offset + content).contains(&value)
        });
        if !in_code {
            let mut t = img.clone();
            t[off + at..off + at + len].copy_from_slice(&far);
            assert!(reseal(&mut t, m), "{name}");
            refused_at(&t, "manifest");
            *planted.entry("entry").or_default() += 1;
        }
        // relocs: the first RELR word moved off its 8-byte alignment, resealed.
        if let Some(r) = (0..sections(img)).find(|&i| entry(img, i).0 == 0x11) {
            let (_, off, ..) = entry(img, r);
            let mut t = img.clone();
            t[off] ^= 0x04;
            if reseal(&mut t, r) {
                refused_at(&t, "relocs");
                *planted.entry("relocs").or_default() += 1;
            }
        }
    }
    println!("planted in {} images: {planted:?}", images.len());
    for what in ["sigblock", "segment", "store", "entry", "relocs"] {
        assert!(
            planted.get(what).copied().unwrap_or(0) > 0,
            "no image to plant {what} in"
        );
    }
}

/// A section covered by its parent (integrity 3) is accepted only in the mode `nested`.
#[test]
fn only_nested_accepts_a_section_its_parent_covers() {
    let mut checked = 0;
    for (name, img) in accepted_images() {
        let Some(t) = covered_by_parent(&img) else {
            continue;
        };
        refused_at(&t, "structure");
        let text = render(&t, "nested");
        assert!(text.ends_with("result accepted\nend\n"), "{name}:\n{text}");
        assert!(text.contains(" parent\n"), "{name}:\n{text}");
        checked += 1;
    }
    assert!(checked > 0, "no image has a SEGMENT without hash blocks");
}

// ------------------------------------------------------------------ values

/// The line of `text` that starts with `prefix`, if any.
fn line<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    text.lines().find(|l| l.starts_with(prefix))
}

/// The `structure` line and every `section` line carry the header's and the table's own
/// bytes, read here straight from the file by ONBF §4.2's and §4.3's offsets.
#[test]
fn structure_lines_carry_the_header_s_and_table_s_bytes() {
    let mut checked = 0;
    for (name, mode, bytes, text) in renders() {
        let Some(l) = line(&text, "structure ok ") else {
            continue;
        };
        let b = &bytes;
        let u16_at = |at: usize| u16::from_le_bytes(b[at..at + 2].try_into().unwrap());
        let u32_at = |at: usize| u32::from_le_bytes(b[at..at + 4].try_into().unwrap());
        let n = u32_at(20) as usize;
        let want = format!(
            "structure ok minor={} profile={} sections={n} sig_offset={} sig_size={} content_digest={}",
            u16_at(10),
            u16_at(12),
            le64(b, 32),
            le64(b, 40),
            hex(&b[48..112])
        );
        assert_eq!(l, want, "{name} ({mode})");
        for i in 0..n {
            let e = 128 + 128 * i;
            let want = format!(
                "section {i} kind={} flags={} file_offset={} stored_size={} content_size={} mem_offset={} mem_size={} compression={} integrity={} merkle_index={} digest={}",
                u32_at(e),
                u32_at(e + 4),
                le64(b, e + 8),
                le64(b, e + 16),
                le64(b, e + 24),
                le64(b, e + 32),
                le64(b, e + 40),
                b[e + 48],
                b[e + 49],
                u32_at(e + 52),
                hex(&b[e + 64..e + 96])
            );
            assert_eq!(
                line(&text, &format!("section {i} ")),
                Some(want.as_str()),
                "{name}"
            );
        }
        checked += 1;
    }
    assert!(checked > 50, "only {checked} accepted structures");
}

/// The signed inputs this crate makes render their block's entry as written.
#[test]
fn entry_lines_carry_the_block_s_values() {
    let mut checked = 0;
    for (path, _) in corpus_files() {
        if !path.starts_with("made/signed-") {
            continue;
        }
        let img = std::fs::read(corpus().join(&path)).unwrap();
        let text = render(&img, "image");
        let want = krn_entry_line(&img[48..112]);
        assert_eq!(line(&text, "entry 0 "), Some(want.as_str()), "{path}");
        assert!(line(&text, "entry 1 ").is_none(), "{path}");
        checked += 1;
    }
    assert!(checked > 0);
}

/// Every KRN `manifest ok` line carries the manifest's own values, in VERDICT §4.7's order:
/// decoded here with `onbf-format`'s own decoder, the one the stage runs, so this checks the
/// line's fields, not the decoding.
#[test]
fn manifest_lines_carry_the_manifest_s_values() {
    let mut checked = 0;
    for (name, mode, bytes, text) in renders() {
        let Some(l) = line(&text, "manifest ok ") else {
            continue;
        };
        let doc = if mode.starts_with("manifest-") {
            bytes.clone()
        } else {
            let (_, off, size, ..) = entry(&bytes, manifest_index(&bytes));
            bytes[off..off + size].to_vec()
        };
        if mode == "manifest-1"
            || line(&text, "structure ok ").is_some_and(|l| l.contains(" profile=1 "))
        {
            // `exe::the_line_is_verdict_s` has these, from values written down there.
            ExeManifest::decode(&doc).unwrap();
            continue;
        }
        let m = KrnManifest::decode(&doc).unwrap();
        let t = &m.toolchain;
        let want = format!(
            "manifest ok schema=1 build_id={} rustc={} rustc_commit={} llvm={} flags_digest={} cpu_features={} shstk={} ibt={} entry={} boot_info_abi={},{}",
            hex(&m.build_id),
            hex(t.rustc.as_bytes()),
            hex(t.rustc_commit.as_bytes()),
            hex(t.llvm.as_bytes()),
            hex(&t.flags_digest),
            m.cpu_features.0,
            u8::from(m.cet.shstk),
            u8::from(m.cet.ibt),
            m.entry,
            m.boot_info_abi.0,
            m.boot_info_abi.1
        );
        assert_eq!(l, want, "{name} ({mode})");
        // The fields are distinct, so a swap of two text fields shows: the toolchain's names
        // are each the tool's.
        assert_ne!(t.rustc, t.llvm, "{name}");
        checked += 1;
    }
    assert!(checked > 10, "only {checked} manifests");
}

/// Every `relocs ok` line names the slots that VERDICT §4.8's R2 reads from the RELOCS words,
/// read here by a decoder of this file's own.
#[test]
fn relocs_lines_carry_their_slots() {
    let mut checked = 0;
    for (name, mode, bytes, text) in renders() {
        let Some(l) = line(&text, "relocs ok ") else {
            continue;
        };
        let mut slots = Vec::new();
        for i in (0..sections(&bytes)).filter(|&i| entry(&bytes, i).0 == 0x11) {
            let (_, off, size, ..) = entry(&bytes, i);
            let mut base = 0u64;
            for w in bytes[off..off + size].as_chunks::<8>().0 {
                let w = u64::from_le_bytes(*w);
                if w & 1 == 0 {
                    slots.push(w);
                    base = w + 8;
                } else {
                    for k in 1..64 {
                        if w >> k & 1 == 1 {
                            slots.push(base + 8 * (k - 1));
                        }
                    }
                    base += 8 * 63;
                }
            }
        }
        slots.sort();
        let mut h = Sha256::new();
        for s in &slots {
            h.update(&s.to_le_bytes());
        }
        let want = format!(
            "relocs ok slots={} slots_sha256={}",
            slots.len(),
            hex(&h.finalize())
        );
        assert_eq!(l, want, "{name} ({mode})");
        checked += 1;
    }
    assert!(checked > 0);
}

/// U3's boundary: a KRN image whose segments span exactly 32 MiB is placed, and one page more
/// is `unimplemented`.
#[test]
fn the_placement_cap_is_case_u3_s_boundary() {
    let images = accepted_kernels();
    let (name, img) = images
        .iter()
        .find(|(_, img)| render(img, "image").contains("\nrelocs ok "))
        .expect("an accepted image with relocations");
    let last = (0..sections(img))
        .rev()
        .find(|&i| entry(img, i).0 == 0x10)
        .unwrap();
    let (_, _, _, mem_offset, ..) = entry(img, last);
    for (end, want) in [
        (PLACEMENT_CAP, "\nrelocs ok "),
        (PLACEMENT_CAP + 4096, "\nrelocs unimplemented\n"),
    ] {
        let mut t = img.clone();
        let at = 128 + 128 * last + 40;
        t[at..at + 8].copy_from_slice(&(end - mem_offset).to_le_bytes());
        reseal_header(&mut t);
        let text = render(&t, "image");
        assert!(text.contains(want), "{name}, span {end}:\n{text}");
        read(&text, "image").unwrap();
    }
}

// ------------------------------------------------------------------ sweeps

#[test]
fn truncations_and_header_changes_render_without_a_panic() {
    let images = accepted_images();
    let (_, img) = images.iter().min_by_key(|(_, i)| i.len()).unwrap();
    let mut texts = 0;
    for cut in 0..img.len() {
        let text = render(&img[..cut], "image");
        read(&text, "image").unwrap();
        texts += 1;
    }
    let table_end = 128 + 128 * sections(img);
    for at in 0..table_end {
        for value in [0x00, 0xFF, img[at] ^ 0x01, img[at] ^ 0x80] {
            let mut t = img.clone();
            t[at] = value;
            for mode in ["image", "nested"] {
                let text = render(&t, mode);
                let r = read(&text, mode).unwrap();
                for (stage, result) in &r.results {
                    if result == "unimplemented" {
                        assert!(declared(stage, mode, &r), "byte {at} = {value}:\n{text}");
                    }
                }
                texts += 1;
            }
        }
    }
    println!("{texts} renders of one image's truncations and header and table changes");
}

// ------------------------------------------------------------------ Merkle

#[test]
fn merkle_mode_reproduces_onbf_merkle_s_vectors() {
    for v in vectors() {
        let text = render(&merkle_content(v.size), "merkle");
        read(&text, "merkle").unwrap();
        let store = if v.blocks == 0 { "-" } else { v.store.as_str() };
        let want = format!(
            "merkle ok content_size={} levels={} blocks={} root={} store_sha256={store}\n",
            v.size, v.levels, v.blocks, v.root
        );
        assert!(text.contains(&want), "size {}:\n{text}", v.size);
    }
}

#[test]
fn the_merkle_inputs_are_merkle_txt_s() {
    let sizes: Vec<usize> = vectors().iter().map(|v| v.size).collect();
    let (small, large): (Vec<usize>, Vec<usize>) =
        sizes.iter().partition(|&&n| n <= COMMITTED_MERKLE);
    let mut committed: Vec<usize> = std::fs::read_dir(corpus().join("merkle"))
        .unwrap()
        .map(|e| {
            let name = e.unwrap().file_name().into_string().unwrap();
            name.strip_suffix(".bin").unwrap().parse().unwrap()
        })
        .collect();
    committed.sort();
    assert_eq!(committed, small, "rerun write_corpus_index");
    for n in &small {
        let bytes = std::fs::read(corpus().join(format!("merkle/{n}.bin"))).unwrap();
        assert!(bytes == merkle_content(*n), "merkle/{n}.bin is stale");
    }
    let listed = std::fs::read_to_string(corpus().join("merkle-generated")).unwrap();
    let want: String = large.iter().map(|n| format!("{n}\n")).collect();
    assert_eq!(
        listed, want,
        "merkle-generated is stale: rerun write_corpus_index"
    );
}

#[test]
fn the_made_inputs_are_current() {
    let want = made_files();
    let mut found: Vec<String> = std::fs::read_dir(corpus().join("made"))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    found.sort();
    let names: Vec<String> = want.iter().map(|(n, _)| n.clone()).collect();
    assert_eq!(found, names, "made/ is stale: rerun write_corpus_index");
    for (name, bytes) in &want {
        let on_disk = std::fs::read(corpus().join("made").join(name)).unwrap();
        assert!(
            on_disk == *bytes,
            "made/{name} is stale: rerun write_corpus_index"
        );
    }
}

#[test]
fn the_index_lists_every_corpus_file_with_its_mode() {
    let want: String = corpus_files()
        .iter()
        .map(|(path, mode)| format!("{mode} {path}\n"))
        .collect();
    let found = std::fs::read_to_string(corpus().join("INDEX")).unwrap();
    assert_eq!(found, want, "INDEX is stale: rerun write_corpus_index");
}

/// Writes the corpus's Merkle inputs, `merkle-generated` and INDEX: `cargo test --package
/// onbf-first -- --ignored write_corpus_index`, after the malicious corpus and the written
/// inputs (the module's documentation gives the order).
#[test]
#[ignore = "writes tests/onbf-nversion/corpus; run by hand"]
fn write_corpus_index() {
    let dir = corpus().join("merkle");
    if dir.exists() {
        std::fs::remove_dir_all(&dir).unwrap();
    }
    std::fs::create_dir_all(&dir).unwrap();
    let mut generated = String::new();
    for v in vectors() {
        if v.size <= COMMITTED_MERKLE {
            std::fs::write(dir.join(format!("{}.bin", v.size)), merkle_content(v.size)).unwrap();
        } else {
            generated.push_str(&format!("{}\n", v.size));
        }
    }
    std::fs::write(corpus().join("merkle-generated"), generated).unwrap();
    let made = corpus().join("made");
    if made.exists() {
        std::fs::remove_dir_all(&made).unwrap();
    }
    std::fs::create_dir_all(&made).unwrap();
    for (name, bytes) in made_files() {
        std::fs::write(made.join(name), bytes).unwrap();
    }
    let index: String = corpus_files()
        .iter()
        .map(|(path, mode)| format!("{mode} {path}\n"))
        .collect();
    std::fs::write(corpus().join("INDEX"), index).unwrap();
}
