//! The mutation sweeps (contract §4.3 item 6; the coordinating session's Q5 ruling): inputs
//! generated from the corpus, deterministically, so the comparison reaches past the readings a
//! corpus of valid images never tests.
//!
//! - images of every profile from the second side's writer, valid and with one reading probed;
//! - every bit of each image's header and table flipped, raw and **resealed** (the content digest
//!   recomputed, and a signed image's statement digest patched, so later stages are reached);
//! - boundary values of every header and table field, resealed;
//! - truncations at every section boundary, and bytes appended;
//! - one byte of each section's content flipped, raw and resealed (its digest or Merkle root
//!   recomputed);
//! - every bit of each image's manifest flipped, resealed;
//! - signature blocks attached to each unsigned image, valid and with one rule broken;
//! - every bit of each bare manifest and signature block flipped, and each byte deleted;
//! - the same bare manifests, as they are, read as every other profile's.
//!
//! Resealing uses the second side's SHA-2 and Merkle tree. If they were wrong, every resealed
//! input would disagree, which control C-b shows.

use onbf_second::build::{self, EntrySpec, Part, cbor, put};
use onbf_second::container::{self, flag, kind, profile};
use onbf_second::merkle;
use onbf_second::sha2::sha256;

use crate::Input;
use crate::program;

/// How much of the sweep to run: `Fast` in `cargo xtask check`, `Full` in CI (contract Q8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Fast,
    Full,
}

fn input(name: String, mode: &str, bytes: Vec<u8>) -> Input {
    Input {
        name,
        source: "sweep",
        mode: mode.to_owned(),
        bytes,
    }
}

fn le32(f: &[u8], at: usize) -> u32 {
    f.get(at..at + 4)
        .and_then(|b| <[u8; 4]>::try_from(b).ok())
        .map_or(0, u32::from_le_bytes)
}

fn le64(f: &[u8], at: usize) -> u64 {
    f.get(at..at + 8)
        .and_then(|b| <[u8; 8]>::try_from(b).ok())
        .map_or(0, u64::from_le_bytes)
}

/// The end of the section table as the header states it, clamped to the file.
fn table_end(f: &[u8]) -> usize {
    let n = le32(f, 20) as usize;
    128usize.saturating_add(n.saturating_mul(128)).min(f.len())
}

/// Recomputes the content digest (§4.5) and, in a signed image, replaces the old digest in the
/// signature block with the new one, wherever a statement holds it (§7.1).
pub fn reseal(f: &mut [u8]) {
    let old: Vec<u8> = f.get(48..112).map(<[u8]>::to_vec).unwrap_or_default();
    let new = build::content_digest(f);
    put(f, 48, &new);
    let sig = le64(f, 32) as usize;
    if sig == 0 || sig >= f.len() || old.len() != 64 || old == new {
        return;
    }
    let mut at = sig;
    while at + 64 <= f.len() {
        if f[at..at + 64] == old[..] {
            f[at..at + 64].copy_from_slice(&new);
            at += 64;
        } else {
            at += 1;
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Images from the second side's writer, of every profile, and the readings they probe.

pub(crate) fn pattern(n: usize, seed: u8) -> Vec<u8> {
    (0..n)
        .map(|i| (i as u8).wrapping_mul(37).wrapping_add(seed))
        .collect()
}

pub(crate) fn schema(extra: &[(u64, cbor::Enc)]) -> Vec<u8> {
    let mut pairs = vec![(0, cbor::uint(1))];
    pairs.extend_from_slice(extra);
    pairs.sort_by_key(|p| p.0);
    cbor::map(&pairs).0
}

pub(crate) fn toolchain(keys: usize) -> cbor::Enc {
    let all = [
        (0, cbor::text("rustc 1.100.0")),
        (1, cbor::text("db20806588c9eeb7c02f2367d9b85a522d8e44a0")),
        (2, cbor::text("LLVM 22.1.0")),
        (3, cbor::bytes(&[0x5a; 32])),
    ];
    cbor::map(&all[..keys.min(4)])
}

fn krn_manifest(
    build_id: &[u8; 32],
    entry: u64,
    toolchain_keys: usize,
    cet_keys: usize,
) -> Vec<u8> {
    krn_manifest_abi(build_id, entry, toolchain_keys, cet_keys, [0, 8])
}

/// `krn_manifest`, with `boot_info_abi`'s `major` and `minor` given (errata A32).
fn krn_manifest_abi(
    build_id: &[u8; 32],
    entry: u64,
    toolchain_keys: usize,
    cet_keys: usize,
    abi: [u64; 2],
) -> Vec<u8> {
    let cet = [(0, cbor::boolean(true)), (1, cbor::boolean(false))];
    cbor::map(&[
        (0, cbor::uint(1)),
        (1, cbor::bytes(build_id)),
        (2, toolchain(toolchain_keys)),
        (3, cbor::uint(0)),
        (4, cbor::map(&cet[..cet_keys.min(2)])),
        (5, cbor::uint(entry)),
        (24, cbor::array(&[cbor::uint(abi[0]), cbor::uint(abi[1])])),
    ])
    .0
}

pub(crate) fn words(w: &[u64]) -> Vec<u8> {
    w.iter().flat_map(|x| x.to_le_bytes()).collect()
}

fn mapped(kind: u32, content: Vec<u8>) -> Part {
    let mut p = Part::plain(kind, content);
    p.flags |= flag::MAPPABLE;
    p.integrity = 1;
    p
}

fn compressed(kind: u32, stored: Vec<u8>, content_size: u64) -> Part {
    let mut p = Part::plain(kind, stored);
    p.compression = 1;
    p.content_size = content_size;
    p.mem_size = content_size;
    p
}

/// A KRN image's sections: MANIFEST, SEGMENT RX, SEGMENT RW and RELOCS, with the manifest's
/// entry and build ID right; `entry` and `toolchain_keys`/`cet_keys` probe readings A2–A4.
fn krn_parts(entry: u64, build_id_ok: bool, toolchain_keys: usize, cet_keys: usize) -> Vec<Part> {
    let text = pattern(6000, 1);
    // 1,024 bytes, so every slot of the RELOCS below and of the A24 probes built from these parts
    // lies in the file-backed bytes, except `a24-relocs-in-bss`'s, which lies in the zero-filled
    // tail that errata A24 (owner item 400) refuses.
    let data = pattern(1024, 2);
    let id = if build_id_ok {
        sha256(&[&text, &data])
    } else {
        [0; 32]
    };
    vec![
        Part::plain(
            kind::MANIFEST,
            krn_manifest(&id, entry, toolchain_keys, cet_keys),
        ),
        Part::segment(flag::READ | flag::EXECUTE, text, 0, 8192),
        Part::segment(flag::READ | flag::WRITE, data, 8192, 8192),
        Part::plain(kind::RELOCS, words(&[8192, 1 | 1 << 1 | 1 << 40])),
    ]
}

/// The writer's images: one valid image of every profile, and images that each probe one reading.
pub fn made() -> Vec<Input> {
    let mut out: Vec<Input> = Vec::new();
    let mut img = |name: &str, mode: &str, p: u16, parts: &[Part]| {
        out.push(Input {
            name: format!("made/{name}"),
            source: "made",
            mode: mode.to_owned(),
            bytes: build::image(p, parts, None),
        });
    };
    let k = krn_parts(16, true, 4, 2);
    img("krn", "image", profile::KRN, &k);
    let mut more = k.clone();
    more.push(Part::plain(kind::EXPORTS, pattern(96, 3)));
    more.push(Part::plain(kind::DEBUG_LINK, pattern(40, 4)));
    more.push(compressed(kind::UNWIND, pattern(70, 5), 300));
    img("krn-exports-debug-unwind", "image", profile::KRN, &more);
    let mut nested = k.clone();
    nested[2].integrity = 3;
    img("krn-parent-covered", "nested", profile::KRN, &nested);
    img("krn-parent-covered-at-top", "image", profile::KRN, &nested);
    let mut r_only = k.clone();
    r_only.push(Part::segment(flag::READ, pattern(10, 6), 16384, 4096));
    r_only.push(Part::segment(
        flag::READ | flag::WRITE | flag::RELRO,
        pattern(10, 7),
        20480,
        4096,
    ));
    r_only.push(Part::segment(
        flag::READ | flag::WRITE,
        Vec::new(),
        24576,
        4096 * 3,
    ));
    let segments: Vec<&[u8]> = r_only
        .iter()
        .filter(|p| p.kind == kind::SEGMENT)
        .map(|p| p.stored.as_slice())
        .collect();
    r_only[0] = Part::plain(kind::MANIFEST, krn_manifest(&sha256(&segments), 16, 4, 2));
    img("krn-four-permission-sets", "image", profile::KRN, &r_only);
    // Readings A2–A5, A11, A12, A25.
    img(
        "a2-toolchain-three-keys",
        "image",
        profile::KRN,
        &krn_parts(16, true, 3, 2),
    );
    img(
        "a3-cet-one-key",
        "image",
        profile::KRN,
        &krn_parts(16, true, 4, 1),
    );
    img(
        "a4-entry-in-bss",
        "image",
        profile::KRN,
        &krn_parts(7000, true, 4, 2),
    );
    img(
        "a4-entry-last-byte",
        "image",
        profile::KRN,
        &krn_parts(5999, true, 4, 2),
    );
    img(
        "a5-build-id-zero",
        "image",
        profile::KRN,
        &krn_parts(16, false, 4, 2),
    );
    img(
        "a11-krn-no-segment",
        "image",
        profile::KRN,
        &[Part::plain(kind::MANIFEST, krn_manifest(&[0; 32], 0, 4, 2))],
    );
    let mut strings = k.clone();
    strings.push(Part::plain(kind::STRINGS, pattern(20, 8)));
    img("a12-strings-in-krn", "image", profile::KRN, &strings);
    let mut two = k.clone();
    two.push(Part::plain(kind::UNWIND, pattern(20, 9)));
    two.push(Part::plain(kind::UNWIND, pattern(21, 9)));
    img("a25-two-unwind", "image", profile::KRN, &two);
    // Errata A32 (owner item 407): `boot_info_abi`'s two parts at a u16's limit, then one past
    // it. No other input reaches the limit: the writers encode small values, and a flip of the
    // one-byte 8 makes no valid four-byte integer.
    for (name, abi) in [
        ("a32-boot-info-abi-max", [65_535, 65_535]),
        ("a32-boot-info-abi-major-65536", [65_536, 8]),
        ("a32-boot-info-abi-minor-65536", [0, 65_536]),
    ] {
        let mut p = k.clone();
        let id = sha256(&[p[1].stored.as_slice(), p[2].stored.as_slice()]);
        p[0] = Part::plain(kind::MANIFEST, krn_manifest_abi(&id, 16, 4, 2, abi));
        img(name, "image", profile::KRN, &p);
    }
    // RELOCS (reading A24).
    for (name, w) in [
        ("a24-relocs-not-greedy", vec![8192u64, 8200]),
        ("a24-relocs-empty-bitmap", vec![8192, 1]),
        ("a24-relocs-in-text", vec![16]),
        ("a24-relocs-in-bss", vec![8192 + 4096]),
        ("a24-relocs-last-word", vec![8192 + 1024 - 8]),
        ("a24-relocs-unaligned", vec![8196]),
        ("a24-relocs-last-bit", vec![8192, 1 | 1 << 63]),
        ("a24-relocs-far", vec![8192, 8192 + 8 + 63 * 8]),
        ("a24-relocs-back", vec![8192 + 800, 8192]),
        ("a24-relocs-twice", vec![8192, 8192]),
        ("relocs-bitmap-first", vec![3]),
    ] {
        let mut p = k.clone();
        p[3] = Part::plain(kind::RELOCS, words(&w));
        img(name, "image", profile::KRN, &p);
    }

    // LIB. The EXEs are `program`'s.
    let lib = vec![
        Part::plain(kind::MANIFEST, schema(&[(1000, cbor::text("extension"))])),
        Part::segment(flag::READ, pattern(100, 20), 0, 4096),
        Part::segment(flag::READ | flag::EXECUTE, pattern(9000, 21), 4096, 12288),
        Part::plain(kind::EXPORTS, pattern(64, 22)),
        Part::plain(kind::IMPORTS, pattern(8, 23)),
    ];
    img("lib", "image", profile::LIB, &lib);
    // The other kinds a LIB may hold, and the permission sets `lib` does not have. Until errata
    // EX3 an EXE held these, with STRINGS and RESOURCES, which `app` has.
    let more = vec![
        Part::plain(kind::MANIFEST, schema(&[])),
        Part::segment(flag::READ | flag::EXECUTE, pattern(6000, 10), 0, 8192),
        Part::segment(
            flag::READ | flag::WRITE | flag::RELRO,
            pattern(300, 11),
            8192,
            4096,
        ),
        Part::segment(flag::READ | flag::WRITE, pattern(50, 12), 12288, 8192),
        Part::plain(kind::RELOCS, words(&[8192, 1 | 1 << 3, 12288])),
        Part::plain(kind::IMPORTS, pattern(32, 13)),
        Part::plain(kind::TLS, pattern(16, 14)),
        Part::plain(kind::UNWIND, pattern(64, 15)),
        Part::plain(kind::DEBUG_LINK, pattern(40, 16)),
    ];
    img("lib-more-kinds", "image", profile::LIB, &more);
    let mut a1 = lib.clone();
    a1[0] = Part::plain(
        kind::MANIFEST,
        schema(&[
            (1, cbor::bytes(&[0; 32])),
            (2, toolchain(4)),
            (3, cbor::uint(0)),
            (5, cbor::uint(4096)),
        ]),
    );
    img("a1-lib-keys-1-to-5", "image", profile::LIB, &a1);

    // APP, PKG, DRV, SYS.
    let app = vec![
        Part::plain(kind::MANIFEST, schema(&[])),
        mapped(kind::IMAGE_FS, pattern(10000, 30)),
        Part::plain(kind::STRINGS, pattern(20, 31)),
        Part::plain(kind::RESOURCES, pattern(30, 32)),
    ];
    img("app", "image", profile::APP, &app);
    let mut plain_fs = app.clone();
    plain_fs[1] = Part::plain(kind::IMAGE_FS, pattern(10000, 30));
    img("app-image-fs-not-mapped", "image", profile::APP, &plain_fs);
    let mut a21 = app.clone();
    a21[3] = mapped(kind::RESOURCES, pattern(30, 32));
    img("a21-resources-mapped", "image", profile::APP, &a21);
    let payload = build::image(profile::LIB, &lib, None);
    out.push(input(
        "made/pkg-payload".to_owned(),
        "nested",
        payload.clone(),
    ));
    let pkg = vec![
        Part::plain(kind::MANIFEST, schema(&[])),
        Part::plain(kind::PAYLOAD, payload.clone()),
        {
            let mut p = Part::plain(kind::PAYLOAD, payload);
            p.integrity = 1;
            p
        },
        compressed(kind::STRINGS, pattern(40, 33), 400),
    ];
    let mut img = |name: &str, mode: &str, p: u16, parts: &[Part]| {
        out.push(Input {
            name: format!("made/{name}"),
            source: "made",
            mode: mode.to_owned(),
            bytes: build::image(p, parts, None),
        });
    };
    img("pkg", "image", profile::PKG, &pkg);
    let drv = vec![
        Part::plain(kind::MANIFEST, schema(&[])),
        mapped(kind::IMAGE_FS, pattern(5000, 40)),
        Part::plain(kind::FIRMWARE, pattern(100, 41)),
        Part::plain(kind::FIRMWARE, pattern(5000, 42)),
        Part::plain(kind::STRINGS, pattern(20, 43)),
        Part::plain(kind::RESOURCES, pattern(30, 44)),
    ];
    img("drv", "image", profile::DRV, &drv);
    img(
        "sys",
        "image",
        profile::SYS,
        &[Part::plain(
            kind::MANIFEST,
            schema(&[(1000, cbor::text("x"))]),
        )],
    );
    let mut two_strings = drv.clone();
    two_strings.push(Part::plain(kind::STRINGS, pattern(21, 45)));
    img("a25-two-strings", "image", profile::DRV, &two_strings);

    // SYM (G1), and reading A26.
    let dwarf = |pairs: &[(u64, &str)], toolchain_too: bool| {
        let list: Vec<cbor::Enc> = pairs
            .iter()
            .map(|(i, n)| cbor::array(&[cbor::uint(*i), cbor::text(n)]))
            .collect();
        let mut m = vec![
            (0, cbor::uint(1)),
            (1, cbor::bytes(&[0x77; 32])),
            (25, cbor::array(&list)),
        ];
        if toolchain_too {
            m.insert(2, (2, toolchain(4)));
        }
        cbor::map(&m).0
    };
    let sym_parts = |manifest: Vec<u8>| {
        vec![
            Part::plain(kind::MANIFEST, manifest),
            Part::plain(kind::DWARF, pattern(300, 50)),
            {
                let mut p = Part::plain(kind::DWARF, pattern(5000, 51));
                p.integrity = 1;
                p
            },
            compressed(kind::DWARF, pattern(100, 52), 400),
        ]
    };
    let names = [(1, ".debug_info"), (2, ".debug_line"), (3, ".debug_str")];
    img(
        "sym",
        "image",
        profile::SYM,
        &sym_parts(dwarf(&names, false)),
    );
    img(
        "sym-toolchain",
        "image",
        profile::SYM,
        &sym_parts(dwarf(&names, true)),
    );
    img(
        "a26-sym-unnamed-dwarf",
        "image",
        profile::SYM,
        &sym_parts(dwarf(&names[..2], false)),
    );
    img(
        "sym-unknown-name",
        "image",
        profile::SYM,
        &sym_parts(dwarf(
            &[(1, ".debug_info"), (2, ".debug_types"), (3, ".debug_str")],
            false,
        )),
    );

    // Bare manifests: readings A9 and A18, and the registry under every profile.
    let bare = |name: &str, mode: &str, bytes: Vec<u8>| Input {
        name: format!("made/{name}"),
        source: "made",
        mode: mode.to_owned(),
        bytes,
    };
    out.push(bare(
        "a9-extension-keys-descending",
        "manifest-7",
        vec![
            0xa2, 0x00, 0x01, 0x19, 0x03, 0xe8, 0xa2, 0x05, 0x00, 0x01, 0x00,
        ],
    ));
    out.push(bare(
        "a9-extension-text-not-utf8",
        "manifest-7",
        vec![0xa2, 0x00, 0x01, 0x19, 0x03, 0xe8, 0x61, 0xff],
    ));
    out.push(bare(
        "a9-extension-negative",
        "manifest-7",
        vec![0xa2, 0x00, 0x01, 0x19, 0x03, 0xe8, 0x38, 0x63],
    ));
    out.push(bare(
        "a9-extension-null",
        "manifest-7",
        vec![0xa2, 0x00, 0x01, 0x19, 0x03, 0xe8, 0xf6],
    ));
    let long = |n: usize| cbor::map(&[(0, cbor::uint(1)), (1000, cbor::text(&"t".repeat(n)))]).0;
    out.push(bare("a18-text-65536", "manifest-7", long(65_536)));
    out.push(bare("a18-text-65537", "manifest-7", long(65_537)));
    let deep = |d: usize| {
        let mut v = cbor::array(&[]);
        for _ in 1..d {
            v = cbor::array(&[v]);
        }
        cbor::map(&[(0, cbor::uint(1)), (1000, v)]).0
    };
    out.push(bare("r5-depth-16", "manifest-7", deep(15)));
    out.push(bare("r5-depth-17", "manifest-7", deep(16)));
    // The bare modes' 1 MiB caps, at and past them (VERDICT.md O9 and B1; review R164-4).
    let sized = |total: usize| {
        cbor::map(&[
            (0, cbor::uint(1)),
            (1000, cbor::bytes(&vec![0; total - 11])),
        ])
        .0
    };
    out.push(bare("o9-manifest-1-mib", "manifest-7", sized(1 << 20)));
    out.push(bare(
        "o9-manifest-1-mib-and-1",
        "manifest-7",
        sized((1 << 20) + 1),
    ));
    let mut entry = entry_pairs(
        &entry_for(profile::KRN, &[0; 64]),
        statement_pairs(&entry_for(profile::KRN, &[0; 64])),
    );
    entry.push((1000, cbor::bytes(&vec![0; 1 << 20])));
    out.push(bare(
        "b1-block-over-1-mib",
        "sigblock",
        build::sig_block(&[cbor::map(&entry)]),
    ));
    out.push(bare(
        "ex2-block-boot-program",
        "sigblock",
        build::sig_block(&[entry_bytes(profile::EXE, &[0; 64], boot_program)]),
    ));
    out.extend(program::probes().into_iter().map(|p| p.0));
    // Merkle trees of every shape up to two levels (G3), as VERDICT.md §7's "content n".
    for n in [
        0,
        1,
        4095,
        4096,
        4097,
        8192,
        128 * 4096,
        128 * 4096 + 1,
        129 * 4096,
        300 * 4096 + 7,
    ] {
        out.push(bare(
            &format!("merkle-{n}"),
            "merkle",
            crate::corpus::content(n),
        ));
    }
    out
}

// ---------------------------------------------------------------------------------------------
// Signature blocks (§7.1), attached to unsigned images.

fn entry_pairs(e: &EntrySpec, statement: Vec<(u64, cbor::Enc)>) -> Vec<(u64, cbor::Enc)> {
    vec![
        (1, cbor::uint(e.role)),
        (2, cbor::uint(e.suite)),
        (3, cbor::bytes(&e.key_id)),
        (4, cbor::array(&[])),
        (5, cbor::map(&statement)),
        (6, cbor::bytes(&e.sig_ed25519)),
        (7, cbor::bytes(&e.sig_mldsa)),
    ]
}

fn statement_pairs(e: &EntrySpec) -> Vec<(u64, cbor::Enc)> {
    vec![
        (0, cbor::uint(1)),
        (1, cbor::uint(e.profile)),
        (2, cbor::bytes(&e.content_digest)),
        (3, cbor::text(&e.id)),
        (4, cbor::text(&e.version)),
        (5, cbor::uint(e.role)),
        (6, cbor::uint(e.signing_time)),
    ]
}

/// The entry a valid block for `p` holds: origin-kernel's for KRN, a publisher's otherwise.
fn entry_for(p: u16, digest: &[u8; 64]) -> EntrySpec {
    let kernel = p == profile::KRN;
    EntrySpec {
        role: if kernel { 4 } else { 1 },
        suite: if kernel { 2 } else { 1 },
        key_id: [0x4b; 32],
        profile: u64::from(p),
        content_digest: *digest,
        id: if kernel {
            "origin.framekernel".to_owned()
        } else {
            "org.example.app".to_owned()
        },
        version: "1.4.0-rc.1+build.5".to_owned(),
        signing_time: 1_893_456_000,
        sig_ed25519: vec![0x11; 64],
        sig_mldsa: vec![0x22; if kernel { 4627 } else { 3309 }],
    }
}

type EntryEdit = fn(&mut EntrySpec, &mut Vec<(u64, cbor::Enc)>, &mut Vec<(u64, cbor::Enc)>);

/// Errata EX2's role, with the suite EX4 gives it. A parser takes it with every profile but KRN
/// (B6): which role an image must have is its verifier's to say.
fn boot_program(e: &mut EntrySpec, _: &mut Vec<(u64, cbor::Enc)>, _: &mut Vec<(u64, cbor::Enc)>) {
    e.role = 6;
    e.suite = 2;
    e.sig_mldsa = vec![0x22; 4627];
}

/// Each variant edits the entry's fields, its statement's pairs and its own pairs.
const SIGNED: [(&str, EntryEdit); 29] = [
    ("valid", |_, _, _| {}),
    ("role-release", |e, _, _| {
        e.role = 5;
        e.suite = 2;
        e.sig_mldsa = vec![0x22; 4627];
    }),
    ("role-zero", |e, _, _| e.role = 0),
    ("ex2-boot-program", boot_program),
    ("ex4-boot-program-suite-1", |e, _, _| {
        e.role = 6;
        e.suite = 1;
        e.sig_mldsa = vec![0x22; 3309];
    }),
    ("ex2-boot-program-statement-role-5", |e, s, p| {
        boot_program(e, s, p);
        s[5].1 = cbor::uint(5);
    }),
    ("ex2-role-7", |e, s, p| {
        boot_program(e, s, p);
        e.role = 7;
    }),
    // Reading A17 alone: the other suite, with that suite's signature length, so B4's length rule
    // passes and only the role-to-suite rule can refuse it (the review's R164-3).
    ("a17-suite-wrong-for-role", |e, _, _| {
        e.suite = if e.suite == 1 { 2 } else { 1 };
        e.sig_mldsa = vec![0x22; if e.suite == 1 { 3309 } else { 4627 }];
    }),
    ("mldsa-length", |e, _, _| e.sig_mldsa.push(0)),
    ("ed25519-length", |e, _, _| {
        e.sig_ed25519.pop();
    }),
    ("key-id-length", |_, _, p| p[2].1 = cbor::bytes(&[0; 31])),
    ("version-not-semver", |e, _, _| e.version = "1.0".to_owned()),
    ("version-leading-zero", |e, _, _| {
        e.version = "01.0.0".to_owned()
    }),
    ("version-build-leading-zero", |e, _, _| {
        e.version = "1.0.0+build.007".to_owned()
    }),
    ("version-prerelease-leading-zero", |e, _, _| {
        e.version = "1.0.0-alpha.007".to_owned()
    }),
    ("id-empty", |e, _, _| e.id = String::new()),
    ("id-not-printable", |e, _, _| {
        e.id = "org.example\u{7f}".to_owned()
    }),
    ("id-not-ascii", |e, _, _| {
        e.id = "org.ex\u{e4}mple".to_owned()
    }),
    ("statement-profile", |e, _, _| {
        e.profile = if e.profile == 2 { 1 } else { 2 }
    }),
    // A statement profile that is no §1 profile, below and above the eight, in every image mode
    // (the full form's two bare blocks, flipped to 14 and 22).
    ("statement-profile-0", |e, _, _| e.profile = 0),
    ("statement-profile-9", |e, _, _| e.profile = 9),
    ("statement-digest", |e, _, _| e.content_digest[7] ^= 1),
    ("a7-log-proof-present", |_, _, p| {
        p.push((8, cbor::bytes(&[])))
    }),
    ("key-9", |_, _, p| p.push((9, cbor::uint(0)))),
    // An extension key in the entry, then in the statement: B3 and B5 apart. Both are refused,
    // strict in v1 (errata A31, owner item 406).
    ("entry-extension-key-1000", |_, _, p| {
        p.push((1000, cbor::text("later")))
    }),
    ("statement-extension-key-1000", |_, s, _| {
        s.push((1000, cbor::uint(1)))
    }),
    ("statement-key-7", |_, s, _| s.push((7, cbor::uint(0)))),
    ("v1-chain-not-empty", |_, _, p| {
        p[3].1 = cbor::array(&[cbor::map(&[(0, cbor::uint(1))])])
    }),
    ("statement-time-negative", |_, s, _| {
        s[6].1 = cbor::Enc(vec![0x20])
    }),
];

/// One entry's map, with `edit` applied three times, each time to one part: the entry's fields
/// (which the pairs are built from), then the statement's pairs, then the entry's own pairs. The
/// other two parts of each call are scratch copies, so an edit may index or push freely.
fn entry_bytes(p: u16, digest: &[u8; 64], edit: EntryEdit) -> cbor::Enc {
    let mut e = entry_for(p, digest);
    let (mut s0, mut p0) = (statement_pairs(&e), entry_pairs(&e, statement_pairs(&e)));
    edit(&mut e, &mut s0, &mut p0);
    let mut st = statement_pairs(&e);
    edit(
        &mut e.clone(),
        &mut st,
        &mut entry_pairs(&e, statement_pairs(&e)),
    );
    st.sort_by_key(|x| x.0);
    let mut en = entry_pairs(&e, st);
    edit(&mut e.clone(), &mut statement_pairs(&e), &mut en);
    en.sort_by_key(|x| x.0);
    cbor::map(&en)
}

fn attach(base: &[u8], block: &[u8]) -> Vec<u8> {
    let mut f = base.to_vec();
    let at = f.len().div_ceil(8) * 8;
    f.resize(at, 0);
    put(&mut f, 32, &(at as u64).to_le_bytes());
    put(&mut f, 40, &(block.len() as u64).to_le_bytes());
    f.extend_from_slice(block);
    f
}

fn signed(base: &Input, out: &mut dyn FnMut(&Input)) {
    if le64(&base.bytes, 32) != 0 || base.bytes.len() < 128 {
        return;
    }
    let p = u16::from_le_bytes([base.bytes[12], base.bytes[13]]);
    let digest: [u8; 64] = base.bytes[48..112].try_into().unwrap_or([0; 64]);
    for (name, edit) in SIGNED {
        let block = build::sig_block(&[entry_bytes(p, &digest, edit)]);
        out(&input(
            format!("{}+signed:{name}", base.name),
            &base.mode,
            attach(&base.bytes, &block),
        ));
    }
    let one = entry_bytes(p, &digest, SIGNED[0].1);
    // A notary's entry beside the publisher's: two entries that differ, so a count rule and a
    // rule against copies show apart. Then the same key in another role, and another key in the
    // same role, which tell what makes two entries copies (errata A29, owner item 404). Eight
    // copies are copies; eight entries with eight keys keep B1's upper end accepted, except in a
    // KRN image, where B6 refuses any block of more than one entry.
    let notary = entry_bytes(p, &digest, |e, _, _| {
        e.role = 2;
        e.key_id = [0x4c; 32];
    });
    let same_key = entry_bytes(p, &digest, |e, _, _| e.role = 2);
    let same_role = entry_bytes(p, &digest, |e, _, _| e.key_id = [0x4c; 32]);
    let eight_keys: Vec<cbor::Enc> = (0..8u8)
        .map(|k| {
            let mut e = entry_for(p, &digest);
            e.key_id = [0x40 + k; 32];
            cbor::map(&entry_pairs(&e, statement_pairs(&e)))
        })
        .collect();
    let blocks: [(&str, Vec<u8>); 10] = [
        ("two-entries", build::sig_block(&[one.clone(), one.clone()])),
        (
            "two-different-entries",
            build::sig_block(&[one.clone(), notary]),
        ),
        (
            "two-entries-same-key",
            build::sig_block(&[one.clone(), same_key]),
        ),
        (
            "two-entries-same-role",
            build::sig_block(&[one.clone(), same_role]),
        ),
        ("eight-entries", build::sig_block(&vec![one.clone(); 8])),
        ("eight-different-entries", build::sig_block(&eight_keys)),
        ("nine-entries", build::sig_block(&vec![one.clone(); 9])),
        ("no-entries", build::sig_block(&[])),
        ("trailing-byte", {
            let mut b = build::sig_block(std::slice::from_ref(&one));
            b.push(0);
            b
        }),
        ("version-2", {
            let mut b = build::sig_block(std::slice::from_ref(&one));
            b[8] = 2;
            b
        }),
    ];
    for (name, block) in blocks {
        out(&input(
            format!("{}+signed:{name}", base.name),
            &base.mode,
            attach(&base.bytes, &block),
        ));
    }
}

// ---------------------------------------------------------------------------------------------
// Sweeps over images.

/// Every bit of the header and table flipped, raw; and, when `resealed`, each again with the
/// content digest recomputed. A raw flip is refused by `structure` or `digest` without a section
/// being hashed, so the raw flips are cheap enough for the fast form (control C-a). One working
/// copy is flipped and put back for each bit, so a large base is never copied per bit.
fn flips(base: &Input, out: &mut dyn FnMut(&Input), resealed: bool) {
    let end = table_end(&base.bytes);
    let mut work = input(String::new(), &base.mode, base.bytes.clone());
    let len = base.bytes.len();
    for bit in 0..end * 8 {
        let (at, mask) = (bit / 8, 1u8 << (bit % 8));
        work.bytes[at] ^= mask;
        work.name = format!("{}+flip:{bit}", base.name);
        out(&work);
        // The digest field itself is what a reseal rewrites.
        if resealed && !(48 * 8..112 * 8).contains(&bit) {
            // A reseal rewrites the digest, and patches the block the flipped header points at:
            // everything from there to the end goes back, with the header and table.
            let from = (le64(&work.bytes, 32) as usize)
                .min(le64(&base.bytes, 32) as usize)
                .min(len);
            reseal(&mut work.bytes);
            work.name = format!("{}+flip-resealed:{bit}", base.name);
            out(&work);
            work.bytes[..end].copy_from_slice(&base.bytes[..end]);
            if from > 0 {
                work.bytes[from..].copy_from_slice(&base.bytes[from..]);
            }
        } else {
            work.bytes[at] ^= mask;
        }
    }
    debug_assert_eq!(work.bytes, base.bytes);
}

/// Boundary values for a field of `width` bytes that holds `v`.
fn boundaries(v: u64, width: usize) -> Vec<u64> {
    let max = if width >= 8 {
        u64::MAX
    } else {
        (1u64 << (width * 8)) - 1
    };
    let mut c = vec![
        0,
        1,
        2,
        3,
        4,
        5,
        6,
        7,
        8,
        9,
        0x0f,
        0x10,
        0x11,
        0x12,
        0x13,
        0x14,
        0x15,
        0x20,
        0x30,
        0x40,
        0xf0,
        0xf1,
        0xf2,
        0xf3,
        0xff,
        127,
        128,
        129,
        255,
        256,
        257,
        4095,
        4096,
        4097,
        8192,
        1 << 20,
        (1 << 20) + 1,
        (1 << 31) - 4096,
        1 << 31,
        (1 << 31) + 4096,
        1 << 40,
        (1 << 40) + 1,
        0xffff_ffff,
        max,
        max - 1,
    ];
    for d in [1u64, 8, 4096] {
        c.push(v.wrapping_add(d));
        c.push(v.wrapping_sub(d));
    }
    c.push(v.wrapping_mul(2));
    c.push(v / 2);
    let mut c: Vec<u64> = c.into_iter().filter(|x| *x <= max && *x != v).collect();
    c.sort_unstable();
    c.dedup();
    c
}

const HEADER_FIELDS: [(&str, usize, usize); 9] = [
    ("minor", 10, 2),
    ("profile", 12, 2),
    ("header_size", 14, 2),
    ("header_flags", 16, 4),
    ("section_count", 20, 4),
    ("table_offset", 24, 8),
    ("sig_offset", 32, 8),
    ("sig_size", 40, 8),
    ("arch", 112, 2),
];

const ENTRY_FIELDS: [(&str, usize, usize); 10] = [
    ("kind", 0, 4),
    ("flags", 4, 4),
    ("file_offset", 8, 8),
    ("stored_size", 16, 8),
    ("content_size", 24, 8),
    ("mem_offset", 32, 8),
    ("mem_size", 40, 8),
    ("compression", 48, 1),
    ("integrity", 49, 1),
    ("merkle_index", 52, 4),
];

fn read(f: &[u8], at: usize, width: usize) -> u64 {
    let mut b = [0u8; 8];
    if let Some(s) = f.get(at..at + width) {
        b[..width].copy_from_slice(s);
    }
    u64::from_le_bytes(b)
}

fn fields(base: &Input, out: &mut dyn FnMut(&Input)) {
    let f = &base.bytes;
    let count = (table_end(f).saturating_sub(128)) / 128;
    let mut targets: Vec<(String, usize, usize)> = HEADER_FIELDS
        .iter()
        .map(|(n, at, w)| ((*n).to_owned(), *at, *w))
        .collect();
    for i in 0..count {
        for (n, at, w) in ENTRY_FIELDS {
            targets.push((format!("entry{i}.{n}"), 128 + 128 * i + at, w));
        }
    }
    for (name, at, width) in targets {
        for v in boundaries(read(f, at, width), width) {
            let mut g = f.clone();
            put(&mut g, at, &v.to_le_bytes()[..width]);
            reseal(&mut g);
            out(&input(
                format!("{}+field:{name}={v}", base.name),
                &base.mode,
                g,
            ));
        }
    }
}

fn cuts(base: &Input, out: &mut dyn FnMut(&Input)) {
    let f = &base.bytes;
    let len = f.len();
    let mut at: Vec<usize> = vec![0, 8, 127, 128, len.saturating_sub(1), len.saturating_sub(8)];
    let end = table_end(f);
    at.extend([end.saturating_sub(1), end, end + 1]);
    for i in 0..(end.saturating_sub(128)) / 128 {
        let e = 128 + 128 * i;
        // A corpus member's offsets may be anything, up to u64::MAX.
        let off = read(f, e + 8, 8) as usize;
        let stored = read(f, e + 16, 8) as usize;
        let stop = off.saturating_add(stored);
        for p in [
            off.saturating_sub(1),
            off,
            off.saturating_add(1),
            stop.saturating_sub(1),
            stop,
            stop.saturating_add(1),
            stop.saturating_add(8),
        ] {
            at.push(p);
        }
    }
    at.sort_unstable();
    at.dedup();
    for n in at.into_iter().filter(|n| *n < len) {
        out(&input(
            format!("{}+cut:{n}", base.name),
            &base.mode,
            f[..n].to_vec(),
        ));
    }
    for (name, tail) in [
        ("zero", vec![0u8]),
        ("eight-zeros", vec![0; 8]),
        ("page", vec![0; 4096]),
        ("one", vec![1]),
    ] {
        let mut g = f.clone();
        g.extend_from_slice(&tail);
        out(&input(
            format!("{}+append:{name}", base.name),
            &base.mode,
            g,
        ));
    }
}

/// One byte of each section's content flipped, raw and resealed; and every bit of the manifest.
fn contents(base: &Input, out: &mut dyn FnMut(&Input), level: Level) {
    let nested = base.mode == "nested";
    let Ok(img) = container::parse(&base.bytes, nested) else {
        return;
    };
    for (i, s) in img.sections.iter().enumerate() {
        if s.stored_size == 0 {
            continue;
        }
        let at = (s.file_offset + s.stored_size / 2) as usize;
        let mut raw = base.bytes.clone();
        raw[at] ^= 0x01;
        out(&input(
            format!("{}+content:{i}", base.name),
            &base.mode,
            raw.clone(),
        ));
        if s.compression == 0 && reseal_section(&mut raw, &img, i) {
            out(&input(
                format!("{}+content-resealed:{i}", base.name),
                &base.mode,
                raw,
            ));
        }
        if s.kind == kind::MANIFEST && level == Level::Full {
            for bit in 0..(s.stored_size as usize) * 8 {
                let mut g = base.bytes.clone();
                let at = s.file_offset as usize + bit / 8;
                g[at] ^= 1 << (bit % 8);
                if reseal_section(&mut g, &img, i) {
                    out(&input(
                        format!("{}+manifest-flip:{bit}", base.name),
                        &base.mode,
                        g,
                    ));
                }
            }
        }
    }
}

/// Recomputes section `i`'s digest or Merkle root (and its MERKLE store) from its bytes in `f`,
/// then the content digest. False when the section has nothing to recompute.
fn reseal_section(f: &mut [u8], img: &container::Image, i: usize) -> bool {
    let Some(s) = img.sections.get(i) else {
        return false;
    };
    let at = s.file_offset as usize;
    let content = f[at..at + s.stored_size as usize].to_vec();
    let digest_at = 128 + 128 * i + 64;
    match s.integrity {
        0 => put(f, digest_at, &sha256(&[&content])),
        1 => {
            let t = merkle::tree(&content);
            put(f, digest_at, &t.root);
            if t.blocks > 0
                && let Some(m) = img.sections.get(s.merkle_index as usize)
            {
                put(f, m.file_offset as usize, &t.store);
            }
        }
        _ => return false,
    }
    reseal(f);
    true
}

/// Every bit of a bare input flipped, and each of its first `deletions` bytes deleted.
fn bare(base: &Input, out: &mut dyn FnMut(&Input), bytes: usize, deletions: usize) {
    let n = base.bytes.len().min(bytes);
    for bit in 0..n * 8 {
        let mut g = base.bytes.clone();
        g[bit / 8] ^= 1 << (bit % 8);
        out(&input(format!("{}+flip:{bit}", base.name), &base.mode, g));
    }
    for at in 0..base.bytes.len().min(deletions) {
        let mut g = base.bytes.clone();
        g.remove(at);
        out(&input(format!("{}+delete:{at}", base.name), &base.mode, g));
    }
}

/// The sweep over `corpus` at `level`, the writer's images included. Each input is given to `out`
/// as it is made and never kept, so the sweep holds one mutant at a time, however large its bases
/// (the review of TASKS item 164, R164-1).
pub fn each(corpus: &[Input], level: Level, out: &mut dyn FnMut(&Input)) {
    let made = made();
    for base in corpus.iter().chain(&made) {
        match base.mode.as_str() {
            "image" | "nested" => {
                signed(base, &mut *out);
                cuts(base, &mut *out);
                contents(base, &mut *out, level);
                if level == Level::Full {
                    flips(base, &mut *out, true);
                    fields(base, &mut *out);
                } else if onbf_second::render(&base.bytes, &base.mode)
                    .ends_with("\nresult accepted\nend\n")
                {
                    // The fast form flips the header and table of each valid base, raw only, so
                    // that `check` catches a structure defect too (control C-a).
                    flips(base, &mut *out, false);
                }
            }
            own if base.source == "seed" && own == "manifest-6"
                || base.name == program::MANIFEST =>
            {
                for p in 1..=8 {
                    let mode = format!("manifest-{p}");
                    if mode != own {
                        out(&input(
                            format!("{}+as-profile:{p}", base.name),
                            &mode,
                            base.bytes.clone(),
                        ));
                    }
                }
                if level == Level::Full {
                    bare(base, &mut *out, usize::MAX, usize::MAX);
                }
            }
            "sigblock" if level == Level::Full => bare(base, &mut *out, 640, 200),
            _ => {}
        }
    }
    for m in &made {
        out(m);
    }
}
