//! The second parser's own tests, from the specification: FIPS 180-4's known answers, then one
//! accepting image of each kind and, for every numbered rule of VERDICT.md, an input that breaks
//! that rule alone and must be refused under it.
//!
//! These prove the parser does what VERDICT.md says. Whether VERDICT.md reads the specification as
//! the first implementation does is the comparator's question, not these tests'.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    clippy::type_complexity
)]

use crate::build::{self, EntrySpec, Part, cbor, put};
use crate::container::{flag, kind, profile};
use crate::render;
use crate::sha2::{Sha256, Sha512, sha256, sha512};

fn hex(b: &[u8]) -> String {
    crate::bytes::hex(b)
}

// ---------------------------------------------------------------------------------------------
// SHA-2 (FIPS 180-4). The values were computed with the host's `shasum` (Perl's Digest::SHA) on
// 2026-11-28 and agree with FIPS 180-4's examples ("abc", the 448-bit and 896-bit messages, a
// million "a"); the lengths around each padding boundary use the bytes (7i + 3) mod 256.

const KAT_MESSAGES: [(&[u8], &str, &str); 4] = [
    (
        b"",
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "cf83e1357eefb8bdf1542850d66d8007d620e4050b5715dc83f4a921d36ce9ce47d0d13c5d85f2b0ff8318d2877eec2f63b931bd47417a81a538327af927da3e",
    ),
    (
        b"abc",
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f",
    ),
    (
        b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq",
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
        "204a8fc6dda82f0a0ced7beb8e08a41657c16ef468b228a8279be331a703c33596fd15c13b1b07f9aa1d3bea57789ca031ad85c7a71dd70354ec631238ca3445",
    ),
    (
        b"abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu",
        "cf5b16a778af8380036ce59e7b0492370b249b11e8f07a51afac45037afee9d1",
        "8e959b75dae313da8cf4f72814fc143f8f7779c6eb9f7fa17299aeadb6889018501d289e4900f7e4331b99dec4b5433ac7d329eeb6dd26545e96e55b874be909",
    ),
];

const KAT_LENGTHS: [(usize, &str, &str); 15] = [
    (
        1,
        "084fed08b978af4d7d196a7446a86b58009e636b611db16211b65a9aadff29c5",
        "e45bf5817ddf94aa2f7a407071f0eedc6beb98f768b4cd33d1176d44d1563a45a5d7212290eb7670c6786b13591aedac86478993895e8b24e612014abaa6ba04",
    ),
    (
        55,
        "e7313d333c272e639f790978283f9eb392e843d0f29b7016828bb1daa4aac70b",
        "14fd424b1fcadee624da946ab03f7e1def7c0d6e00f689594319881a26ff30b875ba4c622ac13100c8cc784c9c2eb23159aecbb4a02e3999062f551193e2b256",
    ),
    (
        56,
        "4324d65f3c103567f5589c710bc08f8523f929a9272e3af36fc968e52abc6c27",
        "480fa85be41ef55a41208ca28ffc8743c91cf7d24758defe6f95bfb16de614fc86b701034896b047dd571de4318853d80e0809df162f1752cb26da6ddb94a0dd",
    ),
    (
        63,
        "81c80242132f230c3bd41b3e63bbcff16107339549214a99614ff26664625055",
        "ecd42a703a4e93e163d60d55e3785b1a763838b0351bc2e6f7c94b4bfb24f9aa15da5d744ebcebe11f0fc4315d45ba3a047b6e60e07448357f2795bf34b73502",
    ),
    (
        64,
        "39e3d7b6b5d075d37d053ad89b24b41bef4f3c29760c84447cab3f3be1882241",
        "8f3cc30b3fb5bf963688a46488249248ac2c67f0f85a145233c6c1e3c16dcd1df634c07d1d31da02576f65b9cf64e1c3fdb318b689b8a14e2e9552bcf30fb133",
    ),
    (
        65,
        "aacca6ff74fdbb296d165a45cecfa04e5127bc008770fbbdd48006f2d2fae95e",
        "22050d1b2c5bd016c4b04c3e84f513ffbbbc057f83dc9ab196fee6684e5ee19d98b84c6538b3c5e1fc67dbc484e9d0a198254e41d0fa0cf5106991e106632419",
    ),
    (
        111,
        "67d9492e628fd376e0b2efec8ca2b99b123e202cf620deb270728df979b2f73e",
        "68cffa6d0d76f309c9ce0d35280939f8e25990c43b7b086ccdf709be35b07d4ddba599541ff2b1c19d34ea49aeafb9659adb7ac3c0b078bb30a22d57fc6687ef",
    ),
    (
        112,
        "96b928cff8528dbb99602c709a65b846cb6467acb8b722f0d758e4dc27bfc508",
        "d0865c524d1dddf7c23b799c413f5adcd7caefd3f66a9b49750ec81066012c25a8bcf94ddea6dc525691673097ca40e0101e897fc97218cfdb0704084e2bef4b",
    ),
    (
        119,
        "9ce7368e4daf32341631b492e80359dc9f594b48453cd0dd5bf0b19279cc177e",
        "236bdd7f38a611b5014b239245c381ae5d20a96f1e5b3178227c00056b7fa8c44ef54880085d82b7e20cd65f2bfda1326696c3f94a6a5bad0cb5ce289aa46167",
    ),
    (
        120,
        "7836b787757e95e58b3ca5aec90b1b004e8deba1e50e9675af9cabf1a13a04b5",
        "4bd16fefaa35cc2df9fbb8ff379ec04a4070ffd5d4992574af239fa175534df87cbedceeb96be08e15090a78b83a328a2900c5411683ab47bab914591048548f",
    ),
    (
        127,
        "a8d23e75d936f303d248888d9b165ee543f4cbafcad3c9dd2a79bd84faa11d07",
        "e0b6a20f1c0c88970a9340152cd5a1c1ecf3d3b8de55102741879438079473540133b812706e5dbec322c8c9523b6fc8c6d16ee626e87ad5fe3d2916afedc369",
    ),
    (
        128,
        "d2742f1f4ac6bb7ca2b239ee18402ba8b3f9f8e652d2a72973c2b9ba11c08cf6",
        "99b16f17aa0b969a5b8f08f367719d516e330ccd2660b6f0688ec031dbc783de50a1cd185a2568dba75070a2403d17d4741d163578515dfd2ff756ddfe4d47b1",
    ),
    (
        129,
        "307f8fc2c1622b92762e818d39a185d4d667ad49a4b07ceae1f4afa008a93ec4",
        "a1556e29185778aa5991e34b8884c840d589f0fbb4b8ed590e51e9ac4eb03a008125000db2671f8fe7f485b59a77b518670078ecb41a54b4cd02a7f1d2ca4c6d",
    ),
    (
        1000,
        "1e9bc38cbf860b9ec31918b065f9b52476c549a782e0e7990bed8ce3868d2371",
        "00e36fccf193e59697a92b5ab24666ce6326d7fa16bf10832d0991ddc591112e9dfa6a636950ed9c4d67344a760654c2ff7785e1d60094d651038735b5dccabd",
    ),
    (
        4097,
        "225270fa091dc75bf959a0e3bbcb897fc3ae8e7fa128ae1394cf5614e15505f5",
        "6ab0d4006246eac1d01876ab7337fa52cbe0b0f31708c15827feab8aaed85ec56f6839b9f155372bcdf0da5c0529bfe50deb836d4567a554af7d735513848518",
    ),
];

#[test]
fn sha2_known_answers() {
    for (m, h256, h512) in KAT_MESSAGES {
        assert_eq!(hex(&sha256(&[m])), h256);
        assert_eq!(hex(&sha512(&[m])), h512);
    }
    for (n, h256, h512) in KAT_LENGTHS {
        let m: Vec<u8> = (0..n).map(|i| ((i * 7 + 3) & 0xff) as u8).collect();
        assert_eq!(hex(&sha256(&[&m])), h256, "SHA-256, {n} bytes");
        assert_eq!(hex(&sha512(&[&m])), h512, "SHA-512, {n} bytes");
    }
}

#[test]
fn sha2_a_million_a() {
    let m = vec![b'a'; 1_000_000];
    assert_eq!(
        hex(&sha256(&[&m])),
        "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
    );
    assert_eq!(
        hex(&sha512(&[&m])),
        "e718483d0ce769644e2e42c7bc15b4638e1f98b13b2044285632a803afa973ebde0ff244877ea60a4cb0432ce577c31beb009c5c2c49aa2e4eadb217ad8cc09b"
    );
}

#[test]
fn sha2_in_pieces_equals_at_once() {
    let m: Vec<u8> = (0..1000u32).map(|i| (i % 251) as u8).collect();
    for split in [0, 1, 63, 64, 65, 127, 128, 129, 999, 1000] {
        let (a, b) = m.split_at(split);
        let mut s = Sha256::new();
        s.update(a);
        s.update(b);
        assert_eq!(s.finish(), sha256(&[&m]));
        let mut s = Sha512::new();
        s.update(a);
        s.update(b);
        assert_eq!(s.finish(), sha512(&[&m]));
    }
}

/// The task's rule: no dependencies of any kind.
#[test]
fn the_crate_has_no_dependencies() {
    let manifest = include_str!("../Cargo.toml");
    for line in manifest.lines() {
        let t = line.trim();
        assert!(
            !(t.starts_with('[') && t.contains("dependencies")),
            "a dependency table: {t}"
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Images.

fn pattern(n: usize, seed: u8) -> Vec<u8> {
    (0..n)
        .map(|i| (i as u8).wrapping_mul(31).wrapping_add(seed))
        .collect()
}

fn toolchain() -> cbor::Enc {
    cbor::map(&[
        (0, cbor::text("rustc 1.100.0")),
        (1, cbor::text("0123456789abcdef0123456789abcdef01234567")),
        (2, cbor::text("LLVM 22.1.0")),
        (3, cbor::bytes(&[7; 32])),
    ])
}

fn krn_manifest_with(build_id: &[u8; 32], entry: u64, extra: &[(u64, cbor::Enc)]) -> Vec<u8> {
    let mut pairs = vec![
        (0, cbor::uint(1)),
        (1, cbor::bytes(build_id)),
        (2, toolchain()),
        (3, cbor::uint(0)),
        (
            4,
            cbor::map(&[(0, cbor::boolean(true)), (1, cbor::boolean(false))]),
        ),
        (5, cbor::uint(entry)),
        (24, cbor::array(&[cbor::uint(0), cbor::uint(8)])),
    ];
    pairs.extend_from_slice(extra);
    pairs.sort_by_key(|p| p.0);
    cbor::map(&pairs).0
}

/// Keys 0 to 8 of an EXE's manifest (errata EX3), each with a value that [`exe_parts`] accepts.
fn exe_pairs(build_id: &[u8; 32], entry: u64) -> Vec<(u64, cbor::Enc)> {
    vec![
        (0, cbor::uint(1)),
        (1, cbor::bytes(build_id)),
        (2, toolchain()),
        (3, cbor::uint(5)),
        (
            4,
            cbor::map(&[(0, cbor::boolean(true)), (1, cbor::boolean(false))]),
        ),
        (5, cbor::uint(entry)),
        (6, cbor::array(&[cbor::uint(0), cbor::uint(3)])),
        (7, cbor::uint(12288)),
        (8, stack(65536, 8192)),
    ]
}

fn stack(reserve: u64, commit: u64) -> cbor::Enc {
    cbor::map(&[(0, cbor::uint(reserve)), (1, cbor::uint(commit))])
}

/// `pairs` with `key`'s value set, or the pair added, in key order.
fn with(mut pairs: Vec<(u64, cbor::Enc)>, key: u64, value: cbor::Enc) -> Vec<(u64, cbor::Enc)> {
    pairs.retain(|p| p.0 != key);
    pairs.push((key, value));
    pairs.sort_by_key(|p| p.0);
    pairs
}

/// An EXE's sections: 0 MANIFEST, 1 SEGMENT RX, 2 SEGMENT RW, 3 RELOCS, and the builder's 4 MERKLE.
/// The segments and the relocations are those of [`krn_parts_with`]: they end at 12,288.
fn exe_parts(edit: &dyn Fn(Vec<(u64, cbor::Enc)>) -> Vec<(u64, cbor::Enc)>) -> Vec<Part> {
    let mut parts = krn_parts_with(&[]);
    let build_id = sha256(&[&parts[1].stored, &parts[2].stored]);
    let pairs = edit(exe_pairs(&build_id, 16));
    parts[0] = Part::plain(kind::MANIFEST, cbor::map(&pairs).0);
    parts
}

fn exe_with(edit: &dyn Fn(Vec<(u64, cbor::Enc)>) -> Vec<(u64, cbor::Enc)>) -> Vec<u8> {
    build::image(profile::EXE, &exe_parts(edit), None)
}

/// The relocation words of the slots 8192, 8200 and 8320: an address, then one bitmap.
fn relocs() -> Vec<u8> {
    let bitmap: u64 = 1 | (1 << 1) | (1 << 16);
    [8192u64, bitmap]
        .iter()
        .flat_map(|w| w.to_le_bytes())
        .collect()
}

/// A valid KRN image's sections: 0 MANIFEST, 1 SEGMENT RX (two data blocks, so a MERKLE), 2
/// SEGMENT RW, 3 RELOCS, and the builder's 4 MERKLE. The RW segment's 1,020 file-backed bytes,
/// `[8192, 9212)`, end mid-word, so a slot can cross their end (R6; errata A24).
fn krn_parts_with(manifest_extra: &[(u64, cbor::Enc)]) -> Vec<Part> {
    let text = pattern(5000, 1);
    let data = pattern(1020, 2);
    let build_id = sha256(&[&text, &data]);
    vec![
        Part::plain(
            kind::MANIFEST,
            krn_manifest_with(&build_id, 16, manifest_extra),
        ),
        Part::segment(flag::READ | flag::EXECUTE, text, 0, 8192),
        Part::segment(flag::READ | flag::WRITE, data, 8192, 4096),
        Part::plain(kind::RELOCS, relocs()),
    ]
}

fn krn() -> Vec<u8> {
    build::image(profile::KRN, &krn_parts_with(&[]), None)
}

fn kernel_entry(digest: &[u8; 64]) -> EntrySpec {
    EntrySpec {
        role: 4,
        suite: 2,
        key_id: [9; 32],
        profile: u64::from(profile::KRN),
        content_digest: *digest,
        id: "origin.framekernel".to_owned(),
        version: "0.1.0-dev.3+build.7".to_owned(),
        signing_time: 1_800_000_000,
        sig_ed25519: vec![1; 64],
        sig_mldsa: vec![2; 4627],
    }
}

fn signed_krn_with(edit: &dyn Fn(&mut EntrySpec)) -> Vec<u8> {
    let sign = |d: &[u8; 64]| {
        let mut e = kernel_entry(d);
        edit(&mut e);
        build::sig_block(&[e.encode()])
    };
    build::image(profile::KRN, &krn_parts_with(&[]), Some(&sign))
}

fn line<'a>(verdict: &'a str, stage: &str) -> &'a str {
    verdict
        .lines()
        .find(|l| l.split(' ').next() == Some(stage))
        .unwrap_or_else(|| panic!("no {stage} line in\n{verdict}"))
}

fn assert_ok(file: &[u8], mode: &str) -> String {
    let v = render(file, mode);
    assert!(!v.contains(" refused"), "refused:\n{v}");
    assert!(v.ends_with("\nresult accepted\nend\n"), "{v}");
    v
}

fn assert_refused(file: &[u8], mode: &str, stage: &str, rule: &str) {
    let v = render(file, mode);
    assert_eq!(
        line(&v, stage),
        format!("{stage} refused # {rule}"),
        "\n{v}"
    );
    assert!(v.ends_with("\nresult refused\nend\n"), "{v}");
}

#[test]
fn every_verdict_ends_with_its_result() {
    for (input, mode) in [
        (&krn()[..], "image"),
        (&[][..], "merkle"),
        (&[0xa1, 0x00, 0x01][..], "manifest-2"),
    ] {
        assert!(render(input, mode).ends_with("\nresult accepted\nend\n"));
    }
    let v = render(&[0xa1, 0x00, 0x18, 0x01], "manifest-6");
    assert!(
        v.ends_with("ocbor refused # O3\nmanifest skipped\nresult refused\nend\n"),
        "{v}"
    );
    // A compressed RELOCS is not checked, and refuses nothing (VERDICT.md §3.1, §3.2).
    let mut parts = krn_parts_with(&[]);
    let mut p = Part::plain(kind::RELOCS, relocs());
    p.compression = 1;
    p.content_size = 64;
    p.mem_size = 64;
    parts[3] = p;
    let v = render(&build::image(profile::KRN, &parts, None), "image");
    assert!(
        v.ends_with("relocs unchecked\nresult accepted\nend\n"),
        "{v}"
    );
}

/// The content digest recomputed after an edit of the header or table, so that the edit is
/// judged by the rule it breaks and not by D1.
fn reseal(file: &mut [u8]) {
    let d = build::content_digest(file);
    put(file, 48, &d);
}

fn entry_at(i: usize) -> usize {
    128 + 128 * i
}

fn set32(file: &mut [u8], at: usize, v: u32) {
    put(file, at, &v.to_le_bytes());
}

fn set64(file: &mut [u8], at: usize, v: u64) {
    put(file, at, &v.to_le_bytes());
}

#[test]
fn a_valid_kernel_image_is_accepted_whole() {
    let v = assert_ok(&krn(), "image");
    assert!(
        line(&v, "structure")
            .starts_with("structure ok minor=0 profile=6 sections=5 sig_offset=0 sig_size=0 ")
    );
    assert_eq!(line(&v, "digest"), "digest ok");
    assert_eq!(line(&v, "sigblock"), "sigblock none");
    assert_eq!(line(&v, "binding"), "binding none");
    assert_eq!(line(&v, "integrity"), "integrity ok");
    assert_eq!(line(&v, "ocbor"), "ocbor ok");
    assert!(v.contains("integrity 0 sha256\nintegrity 1 merkle levels=1 blocks=1\nintegrity 2 merkle levels=0 blocks=0\nintegrity 3 sha256\nintegrity 4 store\n"));
    assert!(line(&v, "manifest").starts_with("manifest ok schema=1 build_id="));
    assert!(
        line(&v, "manifest").ends_with("cpu_features=0 shstk=1 ibt=0 entry=16 boot_info_abi=0,8")
    );
    assert!(line(&v, "relocs").starts_with("relocs ok slots=3 slots_sha256="));
    assert!(v.starts_with("onbf-verdict 1\nmode image\nstructure ok"));
}

#[test]
fn a_signed_kernel_image_is_accepted_whole() {
    let file = signed_krn_with(&|_| {});
    let v = assert_ok(&file, "image");
    assert_eq!(line(&v, "sigblock"), "sigblock ok entries=1");
    assert!(line(&v, "entry").starts_with("entry 0 role=4 suite=2 key_id="));
    assert_eq!(line(&v, "binding"), "binding ok");
}

#[test]
fn later_stages_are_skipped_after_a_refusal() {
    let mut file = krn();
    file[0] = 0;
    let v = render(&file, "image");
    assert_eq!(
        v,
        "onbf-verdict 1\nmode image\nstructure refused # H1\ndigest skipped\nsigblock skipped\nbinding skipped\nintegrity skipped\nocbor skipped\nmanifest skipped\nrelocs skipped\nresult refused\nend\n"
    );
}

#[test]
fn modes() {
    assert_eq!(render(b"", "manifest-0"), "mode unknown\n");
    assert_eq!(render(b"", "manifest-9"), "mode unknown\n");
    assert_eq!(render(b"", "manifest-06"), "mode unknown\n");
    assert_eq!(render(b"", "Image"), "mode unknown\n");
    assert!(render(b"", "image").starts_with("onbf-verdict 1\nmode image\nstructure refused"));
}

// The header (§4.2).

#[test]
fn h1_length_and_magic() {
    assert_refused(&krn()[..100], "image", "structure", "H1");
    let mut f = krn();
    f[1] = b'X';
    assert_refused(&f, "image", "structure", "H1");
}

#[test]
fn h2_major_and_any_minor() {
    let mut f = krn();
    put(&mut f, 8, &2u16.to_le_bytes());
    reseal(&mut f);
    assert_refused(&f, "image", "structure", "H2");
    let mut f = krn();
    put(&mut f, 10, &7u16.to_le_bytes());
    reseal(&mut f);
    assert!(line(&assert_ok(&f, "image"), "structure").starts_with("structure ok minor=7 "));
}

#[test]
fn h3_profile() {
    for p in [0u16, 9, 0xffff] {
        let mut f = krn();
        put(&mut f, 12, &p.to_le_bytes());
        reseal(&mut f);
        assert_refused(&f, "image", "structure", "H3");
    }
}

#[test]
fn h4_fixed_fields_and_reserved_bytes() {
    let edits: [(usize, &[u8]); 5] = [
        (14, &[129, 0]),
        (16, &[1]),
        (24, &[0, 1]),
        (112, &[2, 0]),
        (127, &[1]),
    ];
    for (at, bytes) in edits {
        let mut f = krn();
        put(&mut f, at, bytes);
        reseal(&mut f);
        assert_refused(&f, "image", "structure", "H4");
    }
}

#[test]
fn h5_section_count_and_table() {
    for n in [0u32, 257, 256] {
        let mut f = krn();
        set32(&mut f, 20, n);
        if n == 256 {
            f.truncate(128 + 128 * 200);
        }
        assert_refused(&f, "image", "structure", "H5");
    }
}

#[test]
fn h6_signature_block_location() {
    let mut f = krn();
    set64(&mut f, 40, 5);
    assert_refused(&f, "image", "structure", "H6");
    let mut f = krn();
    set64(&mut f, 32, 8192);
    set64(&mut f, 40, (1 << 20) + 1);
    assert_refused(&f, "image", "structure", "H6");
}

// The section entries (§4.3, §4.4).

#[test]
fn e1_kinds_and_profiles() {
    let mut f = krn();
    set32(&mut f, entry_at(3), 0x99);
    reseal(&mut f);
    assert_refused(&f, "image", "structure", "E1");
    // STRINGS is not a KRN kind (reading A12).
    let mut f = krn();
    set32(&mut f, entry_at(3), kind::STRINGS);
    reseal(&mut f);
    assert_refused(&f, "image", "structure", "E1");
    // DWARF only in SYM (G1).
    let mut f = krn();
    set32(&mut f, entry_at(3), kind::DWARF);
    reseal(&mut f);
    assert_refused(&f, "image", "structure", "E1");
}

/// Errata EX3: an EXE holds MANIFEST, SEGMENT, RELOCS and MERKLE only. The six kinds whose bytes are
/// not defined are refused as "not supported", EXPORTS too, and any other kind as before.
#[test]
fn e1_an_exe_holds_four_kinds_of_section() {
    assert_ok(&exe_with(&|p| p), "image");
    let held = |k: u32, p: u16| {
        let mut parts = exe_parts(&|p| p);
        parts.push(Part::plain(k, pattern(40, 5)));
        let v = render(&build::image(p, &parts, None), "image");
        line(&v, "structure").to_owned()
    };
    for k in [
        kind::STRINGS,
        kind::RESOURCES,
        kind::IMPORTS,
        kind::EXPORTS,
        kind::TLS,
        kind::UNWIND,
        kind::DEBUG_LINK,
    ] {
        assert_eq!(
            held(k, profile::EXE),
            "structure refused # E1-not-supported"
        );
    }
    for k in [
        kind::IMAGE_FS,
        kind::PAYLOAD,
        kind::FIRMWARE,
        kind::DWARF,
        0x99,
    ] {
        assert_eq!(held(k, profile::EXE), "structure refused # E1");
    }
    // EX3 is EXE's alone: the same kinds stay LIB's and KRN's.
    for k in [kind::IMPORTS, kind::TLS, kind::UNWIND, kind::DEBUG_LINK] {
        assert!(held(k, profile::LIB).starts_with("structure ok "));
    }
    for k in [kind::UNWIND, kind::DEBUG_LINK] {
        assert!(held(k, profile::KRN).starts_with("structure ok "));
    }
}

#[test]
fn e2_flags() {
    for flags in [
        flag::REQUIRED | 1 << 6,
        0,
        flag::REQUIRED | flag::MAPPABLE | flag::READ | flag::WRITE | flag::EXECUTE,
    ] {
        let mut f = krn();
        set32(&mut f, entry_at(1) + 4, flags);
        reseal(&mut f);
        assert_refused(&f, "image", "structure", "E2");
    }
}

#[test]
fn e3_permissions() {
    let cases = [
        (0, flag::REQUIRED | flag::READ),
        (1, flag::REQUIRED | flag::READ | flag::EXECUTE),
        (2, flag::REQUIRED | flag::MAPPABLE | flag::WRITE),
        (
            2,
            flag::REQUIRED | flag::MAPPABLE | flag::READ | flag::RELRO,
        ),
        (
            1,
            flag::REQUIRED | flag::MAPPABLE | flag::READ | flag::EXECUTE | flag::RELRO,
        ),
    ];
    for (i, flags) in cases {
        let mut f = krn();
        set32(&mut f, entry_at(i) + 4, flags);
        reseal(&mut f);
        assert_refused(&f, "image", "structure", "E3");
    }
}

#[test]
fn e4_mappable_kinds() {
    let mut f = krn();
    set32(&mut f, entry_at(3) + 4, flag::REQUIRED | flag::MAPPABLE);
    reseal(&mut f);
    assert_refused(&f, "image", "structure", "E4");
}

#[test]
fn e5_compression() {
    let mut f = krn();
    f[entry_at(3) + 48] = 2;
    reseal(&mut f);
    assert_refused(&f, "image", "structure", "E5");
    for i in [0, 1, 4] {
        let mut f = krn();
        f[entry_at(i) + 48] = 1;
        reseal(&mut f);
        assert_refused(&f, "image", "structure", "E5");
    }
    let mut f = krn();
    set64(&mut f, entry_at(3) + 24, 15);
    reseal(&mut f);
    assert_refused(&f, "image", "structure", "E5");
}

#[test]
fn e6_empty_sections() {
    let mut parts = krn_parts_with(&[]);
    parts.push(Part::plain(kind::UNWIND, Vec::new()));
    assert_refused(
        &build::image(profile::KRN, &parts, None),
        "image",
        "structure",
        "E6",
    );
    // An empty SEGMENT is bss, which needs memory.
    let mut parts = krn_parts_with(&[]);
    parts.push(Part::segment(
        flag::READ | flag::WRITE,
        Vec::new(),
        1 << 20,
        0,
    ));
    assert_refused(
        &build::image(profile::KRN, &parts, None),
        "image",
        "structure",
        "E6",
    );
    let mut parts = krn_parts_with(&[]);
    parts.push(Part::segment(
        flag::READ | flag::WRITE,
        Vec::new(),
        1 << 20,
        4096,
    ));
    assert_ok(&build::image(profile::KRN, &parts, None), "image");
}

#[test]
fn e7_sizes() {
    let mut f = krn();
    let big = (1u64 << 20) + 1;
    set64(&mut f, entry_at(0) + 16, big);
    set64(&mut f, entry_at(0) + 24, big);
    set64(&mut f, entry_at(0) + 40, big);
    reseal(&mut f);
    assert_refused(&f, "image", "structure", "E7");
}

#[test]
fn e8_memory() {
    let cases = [(3, 32, 4096u64), (1, 32, 100), (2, 40, 0), (2, 40, 4097)];
    for (i, field, v) in cases {
        let mut f = krn();
        set64(&mut f, entry_at(i) + field, v);
        reseal(&mut f);
        assert_refused(&f, "image", "structure", "E8");
    }
}

#[test]
fn e9_integrity() {
    let cases = [(3, 4u8), (1, 0), (0, 1), (4, 0), (2, 3)];
    for (i, v) in cases {
        let mut f = krn();
        f[entry_at(i) + 49] = v;
        if v != 1 {
            set32(&mut f, entry_at(i) + 52, u32::MAX);
        }
        reseal(&mut f);
        let v = render(&f, "image");
        assert!(
            line(&v, "structure").starts_with("structure refused # E"),
            "{v}"
        );
    }
    // Integrity 3 is a nested image's alone (C11), and its digest is zero.
    let mut parts = krn_parts_with(&[]);
    parts[2].integrity = 3;
    let f = build::image(profile::KRN, &parts, None);
    assert_refused(&f, "image", "structure", "E9");
    assert_ok(&f, "nested");
}

#[test]
fn e10_merkle_index() {
    let mut f = krn();
    set32(&mut f, entry_at(1) + 52, 3);
    reseal(&mut f);
    assert_refused(&f, "image", "structure", "E10");
    let mut f = krn();
    set32(&mut f, entry_at(2) + 52, 4);
    reseal(&mut f);
    assert_refused(&f, "image", "structure", "E10");
    let mut f = krn();
    set32(&mut f, entry_at(3) + 52, 4);
    reseal(&mut f);
    assert_refused(&f, "image", "structure", "E10");
    // A MERKLE section nobody names.
    let mut f = krn();
    set32(&mut f, entry_at(1) + 52, u32::MAX);
    reseal(&mut f);
    assert_refused(&f, "image", "structure", "E10");
}

#[test]
fn e11_reserved_entry_bytes() {
    for at in [50, 57, 96, 127] {
        let mut f = krn();
        f[entry_at(2) + at] = 1;
        reseal(&mut f);
        assert_refused(&f, "image", "structure", "E11");
    }
}

// Across the table (§4.4, G4, reading A25).

#[test]
fn t1_one_manifest() {
    let mut f = krn();
    set32(&mut f, entry_at(3), kind::MANIFEST);
    reseal(&mut f);
    assert_refused(&f, "image", "structure", "T1");
}

#[test]
fn t2_segments() {
    let mut f = krn();
    set64(&mut f, entry_at(2) + 32, 4096);
    reseal(&mut f);
    assert_refused(&f, "image", "structure", "T2");
    let mut f = krn();
    set64(&mut f, entry_at(2) + 32, (1 << 31) - 4096);
    set64(&mut f, entry_at(2) + 40, 8192);
    reseal(&mut f);
    assert_refused(&f, "image", "structure", "T2");
    let parts: Vec<Part> = std::iter::once(Part::plain(
        kind::MANIFEST,
        cbor::map(&[(0, cbor::uint(1))]).0,
    ))
    .chain((0..17).map(|i| Part::segment(flag::READ, vec![1; 10], 4096 * i, 4096)))
    .collect();
    assert_refused(
        &build::image(profile::EXE, &parts, None),
        "image",
        "structure",
        "T2-count",
    );
    assert_ok(&build::image(profile::LIB, &parts[..17], None), "image");
    // Sixteen are within an EXE's count too: this manifest is refused, and nothing before it.
    let v = render(&build::image(profile::EXE, &parts[..17], None), "image");
    assert_eq!(line(&v, "ocbor"), "ocbor ok");
    assert_eq!(line(&v, "manifest"), "manifest refused # M");
    // EXE and LIB hold at least one SEGMENT (§6.1).
    for p in [profile::EXE, profile::LIB] {
        assert_refused(
            &build::image(p, &parts[..1], None),
            "image",
            "structure",
            "T2-count",
        );
    }
    // KRN's lower bound is reading A11, and named apart.
    let parts = vec![Part::plain(
        kind::MANIFEST,
        krn_manifest_with(&[0; 32], 0, &[]),
    )];
    assert_refused(
        &build::image(profile::KRN, &parts, None),
        "image",
        "structure",
        "T2-krn",
    );
}

#[test]
fn t3_single_kinds() {
    let mut parts = krn_parts_with(&[]);
    parts.push(Part::plain(kind::RELOCS, relocs()));
    assert_refused(
        &build::image(profile::KRN, &parts, None),
        "image",
        "structure",
        "T3",
    );
}

// Layout and padding (C1–C3).

#[test]
fn l1_to_l5_layout() {
    let mut f = krn();
    set64(&mut f, entry_at(0) + 8, 8192);
    reseal(&mut f);
    assert_refused(&f, "image", "structure", "L1");
    let mut f = krn();
    let at = u64::from_le_bytes(f[entry_at(3) + 8..entry_at(3) + 16].try_into().unwrap());
    set64(&mut f, entry_at(3) + 8, at + 8);
    reseal(&mut f);
    assert_refused(&f, "image", "structure", "L2");
    let mut f = krn();
    f.push(0);
    assert_refused(&f, "image", "structure", "L4");
    let mut f = krn();
    f[3000] = 1;
    assert_refused(&f, "image", "structure", "L5");
    let mut f = signed_krn_with(&|_| {});
    let at = u64::from_le_bytes(f[32..40].try_into().unwrap());
    set64(&mut f, 32, at + 8);
    assert_refused(&f, "image", "structure", "L3");
    let mut f = signed_krn_with(&|_| {});
    f.push(0);
    assert_refused(&f, "image", "structure", "L3");
}

// The content digest (§4.5).

#[test]
fn d1_content_digest() {
    let mut f = krn();
    f[60] ^= 1;
    assert_refused(&f, "image", "digest", "D1");
    // An edit of the table that breaks no rule is still caught here.
    let mut f = krn();
    f[entry_at(2) + 64] ^= 1;
    assert_refused(&f, "image", "digest", "D1");
    // The signature location is outside the digest (§4.5).
    let f = signed_krn_with(&|_| {});
    assert_eq!(build::content_digest(&f).as_slice(), &f[48..112]);
}

// Integrity (§4.3, §4.6).

#[test]
fn i0_and_i1_section_digests() {
    let base = krn();
    let manifest_at =
        u64::from_le_bytes(base[entry_at(0) + 8..entry_at(0) + 16].try_into().unwrap()) as usize;
    let mut f = base.clone();
    f[entry_at(0) + 64] ^= 1;
    reseal(&mut f);
    assert_refused(&f, "image", "integrity", "I0");
    let mut f = base.clone();
    f[manifest_at + 3] ^= 1;
    assert_refused(&f, "image", "integrity", "I0");
    let mut f = base.clone();
    f[8192 + 10] ^= 1;
    assert_refused(&f, "image", "integrity", "I1");
    let merkle_at =
        u64::from_le_bytes(base[entry_at(4) + 8..entry_at(4) + 16].try_into().unwrap()) as usize;
    let mut f = base;
    f[merkle_at + 40] ^= 1;
    assert_refused(&f, "image", "integrity", "I1");
}

#[test]
fn merkle_shapes_follow_g3() {
    use crate::merkle::{shape, tree};
    let cases = [
        (0, 0, 0),
        (1, 0, 0),
        (4096, 0, 0),
        (4097, 1, 1),
        (128 * 4096, 1, 1),
        (128 * 4096 + 1, 2, 3),
    ];
    for (n, levels, blocks) in cases {
        assert_eq!(shape(n), (levels, blocks), "{n} bytes");
        let t = tree(&pattern(n as usize, 5));
        assert_eq!((t.levels, t.blocks), (levels, blocks));
        assert_eq!(t.store.len() as u64, blocks * 4096);
    }
    // §4.6 step 3 for empty content: the top is 32 zero bytes.
    let empty = tree(&[]);
    assert_eq!(
        empty.root,
        sha256(&[b"ONBF-MERKLE-1", &0u64.to_le_bytes(), &[0], &[0; 32]])
    );
    // One block: the top is the leaf hash itself.
    let one = tree(b"x");
    let mut block = [0u8; 4096];
    block[0] = b'x';
    let leaf = sha256(&[&[0], &0u64.to_le_bytes(), &block]);
    assert_eq!(
        one.root,
        sha256(&[b"ONBF-MERKLE-1", &1u64.to_le_bytes(), &[0], &leaf])
    );
    // Two levels: the store starts with the one level-2 block (R3).
    let two = tree(&pattern(128 * 4096 + 1, 5));
    assert_eq!(two.store.len(), 3 * 4096);
    let top_block = &two.store[..4096];
    let top = sha256(&[&[1], &[2], &0u64.to_le_bytes(), top_block]);
    assert_eq!(
        two.root,
        sha256(&[
            b"ONBF-MERKLE-1",
            &((128 * 4096 + 1) as u64).to_le_bytes(),
            &[2],
            &top
        ])
    );
}

#[test]
fn merkle_mode() {
    let v = render(&[], "merkle");
    assert!(
        v.contains("merkle ok content_size=0 levels=0 blocks=0 root="),
        "{v}"
    );
    assert!(v.contains(" store_sha256=-\n"));
    let v = render(&pattern(4097, 1), "merkle");
    assert!(
        v.contains("merkle ok content_size=4097 levels=1 blocks=1 root="),
        "{v}"
    );
}

// The signature block (§7.1; S1–S3; O1, V1, V2).

#[test]
fn b_rules_in_an_image() {
    let cases: [(&str, &dyn Fn(&mut EntrySpec)); 13] = [
        ("B4", &|e| e.role = 7),
        ("B4", &|e| e.suite = 1),
        ("B4", &|e| e.sig_mldsa = vec![2; 3309]),
        ("B4", &|e| e.sig_ed25519 = vec![1; 63]),
        ("B5", &|e| e.id = String::new()),
        ("B5", &|e| e.id = "tab\there".to_owned()),
        ("B5", &|e| e.version = "1.02.3".to_owned()),
        ("B5", &|e| e.version = "1.2".to_owned()),
        ("B5", &|e| e.version = "1.2.3-01".to_owned()),
        ("N1", &|e| e.profile = 2),
        ("N2", &|e| e.content_digest[0] ^= 1),
        // V2: a KRN block's one entry is origin-kernel's.
        ("B6", &|e| {
            e.role = 5;
        }),
        ("B6", &|e| {
            e.role = 6;
        }),
    ];
    for (rule, edit) in cases {
        let f = signed_krn_with(edit);
        // N1 and N2 are the `binding` stage's (VERDICT.md §4.4).
        let stage = if rule.starts_with('N') {
            "binding"
        } else {
            "sigblock"
        };
        assert_refused(&f, "image", stage, rule);
    }
    for ok in [
        "1.0.0",
        "0.0.0-alpha",
        "1.2.3-x.7.z.92+exp.sha.5114f85",
        "10.20.30+001",
    ] {
        let v = ok.to_owned();
        assert_ok(&signed_krn_with(&move |e| e.version = v.clone()), "image");
    }
}

/// Errata EX2 and EX4: role 6, `origin-boot-program`, is a role of suite 2. No stage ties it to a
/// profile, and none ties an EXE to it: KRN alone is tied to a role (V2), above.
#[test]
fn b4_role_6_is_the_boot_program_s() {
    let signed = |p: u16, parts: &[Part], edit: &dyn Fn(&mut EntrySpec)| {
        let sign = |d: &[u8; 64]| {
            let mut e = kernel_entry(d);
            e.role = 6;
            e.profile = u64::from(p);
            edit(&mut e);
            build::sig_block(&[e.encode()])
        };
        build::image(p, parts, Some(&sign))
    };
    let exe = exe_parts(&|p| p);
    let v = assert_ok(&signed(profile::EXE, &exe, &|_| {}), "image");
    assert!(line(&v, "entry").starts_with("entry 0 role=6 suite=2 key_id="));
    // Its suite is 2 alone (EX4), whatever the length of the signature says.
    let suite_1 = |e: &mut EntrySpec| e.suite = 1;
    let whole_suite_1 = |e: &mut EntrySpec| {
        e.suite = 1;
        e.sig_mldsa = vec![2; 3309];
    };
    let short = |e: &mut EntrySpec| e.sig_mldsa = vec![2; 3309];
    let edits: [&dyn Fn(&mut EntrySpec); 3] = [&suite_1, &whole_suite_1, &short];
    for edit in edits {
        assert_refused(&signed(profile::EXE, &exe, edit), "image", "sigblock", "B4");
    }
    // There is no role 7, and none of 0.
    for role in [0, 7, 255, u64::MAX] {
        let f = signed(profile::EXE, &exe, &move |e| e.role = role);
        assert_refused(&f, "image", "sigblock", "B4");
    }
    // An EXE may hold any role's entry, and role 6 may stand in any profile but KRN.
    for role in 1..=5 {
        let f = signed(profile::EXE, &exe, &move |e| {
            e.role = role;
            if role <= 3 {
                e.suite = 1;
                e.sig_mldsa = vec![2; 3309];
            }
        });
        assert_ok(&f, "image");
    }
    let mut lib = exe.clone();
    lib[0] = Part::plain(kind::MANIFEST, cbor::map(&[(0, cbor::uint(1))]).0);
    assert_ok(&signed(profile::LIB, &lib, &|_| {}), "image");
    // A statement of another role than its entry's is refused (B5).
    let b = standalone_block(&|p| p[0].1 = cbor::uint(6));
    assert_refused(&b, "sigblock", "sigblock", "B5");
}

fn standalone_statement(profile: u64) -> cbor::Enc {
    let e = kernel_entry(&[3; 64]);
    cbor::map(&[
        (0, cbor::uint(1)),
        (1, cbor::uint(profile)),
        (2, cbor::bytes(&e.content_digest)),
        (3, cbor::text(&e.id)),
        (4, cbor::text(&e.version)),
        (5, cbor::uint(4)),
        (6, cbor::uint(1)),
    ])
}

fn standalone_block(edit: &dyn Fn(&mut Vec<(u64, cbor::Enc)>)) -> Vec<u8> {
    let mut pairs = vec![
        (1, cbor::uint(4)),
        (2, cbor::uint(2)),
        (3, cbor::bytes(&[9; 32])),
        (4, cbor::array(&[])),
        (5, standalone_statement(6)),
        (6, cbor::bytes(&[1; 64])),
        (7, cbor::bytes(&[2; 4627])),
    ];
    edit(&mut pairs);
    build::sig_block(&[cbor::map(&pairs)])
}

#[test]
fn b_rules_standalone() {
    assert_ok(&standalone_block(&|_| {}), "sigblock");
    let one = kernel_entry(&[3; 64]).encode();
    assert_refused(&build::sig_block(&[]), "sigblock", "sigblock", "B1");
    let nine: Vec<cbor::Enc> = (0..9).map(|_| one.clone()).collect();
    assert_refused(&build::sig_block(&nine), "sigblock", "sigblock", "B1");
    let mut b = standalone_block(&|_| {});
    b.push(0);
    assert_refused(&b, "sigblock", "sigblock", "B2");
    let mut b = standalone_block(&|_| {});
    b[16] = b[16].wrapping_add(1);
    assert_refused(&b, "sigblock", "sigblock", "B2");
    // V1: a non-empty chain is refused, never ignored.
    let b = standalone_block(&|p| p[3].1 = cbor::array(&[cbor::map(&[])]));
    assert_refused(&b, "sigblock", "sigblock", "B4-chain");
    // S3 key 1: a statement's profile is one of §1's eight, with or without an image.
    for bad in [0, 9, 14] {
        let b = standalone_block(&|p| p[4].1 = standalone_statement(bad));
        assert_refused(&b, "sigblock", "sigblock", "B5-profile");
    }
    for good in 1..=8 {
        assert_ok(
            &standalone_block(&|p| p[4].1 = standalone_statement(good)),
            "sigblock",
        );
    }
    // Reading A7: key 8 is absent; reading A8: every key 1–7 is present.
    let b = standalone_block(&|p| p.push((8, cbor::bytes(&[]))));
    assert_refused(&b, "sigblock", "sigblock", "B3");
    let b = standalone_block(&|p| {
        p.remove(3);
    });
    assert_refused(&b, "sigblock", "sigblock", "B3");
}

/// Errata A31 (owner item 406), in the entry's map: strict in v1, so a key of 1000 or above is
/// refused, not skipped. Before TASKS item 191 such a key was skipped (B3, the registry's policy).
#[test]
fn b3_an_entry_holds_exactly_its_listed_keys() {
    for key in [9, 999, 1000, 1001, 65_535, u64::MAX] {
        let b = standalone_block(&|p| p.push((key, cbor::text("later"))));
        assert_refused(&b, "sigblock", "sigblock", "B3");
    }
}

/// Errata A31 (owner item 406), in the statement's map: strict in v1, as in the entry. Before
/// TASKS item 191 a key of 1000 or above was skipped (B5).
#[test]
fn b5_a_statement_holds_exactly_its_listed_keys() {
    for key in [7, 999, 1000, 1001, u64::MAX] {
        let b = standalone_block(&|p| {
            let e = kernel_entry(&[3; 64]);
            p[4].1 = cbor::map(&[
                (0, cbor::uint(1)),
                (1, cbor::uint(6)),
                (2, cbor::bytes(&e.content_digest)),
                (3, cbor::text(&e.id)),
                (4, cbor::text(&e.version)),
                (5, cbor::uint(4)),
                (6, cbor::uint(1)),
                (key, cbor::uint(1)),
            ]);
        });
        assert_refused(&b, "sigblock", "sigblock", "B5");
    }
}

/// Errata A29 (owner item 404, an addition): no two entries of a block share both role and key
/// ID (B8). Before TASKS item 191 two such entries were accepted outside a KRN image.
#[test]
fn b8_no_two_entries_share_role_and_key_id() {
    let entry = |role: u64, key: u8| {
        let mut e = kernel_entry(&[3; 64]);
        e.role = role;
        e.key_id = [key; 32];
        e.encode()
    };
    let refused = |entries: &[cbor::Enc]| {
        assert_refused(&build::sig_block(entries), "sigblock", "sigblock", "B8");
    };
    refused(&[entry(4, 9), entry(4, 9)]);
    refused(&[entry(4, 9), entry(5, 9), entry(4, 9)]);
    refused(&vec![entry(4, 9); 8]);
    // The same key in another role, and another key in the same role, are other entries.
    assert_ok(&build::sig_block(&[entry(4, 9), entry(5, 9)]), "sigblock");
    assert_ok(&build::sig_block(&[entry(4, 9), entry(4, 8)]), "sigblock");
    // B1's upper end, with eight different entries.
    let eight: Vec<cbor::Enc> = (0..8).map(|k| entry(4, k)).collect();
    assert_ok(&build::sig_block(&eight), "sigblock");
    // B8 comes before B6: a KRN block holding two copies of origin-kernel's entry is refused as
    // copies, not as a KRN block with more than one entry.
    let sign =
        |d: &[u8; 64]| build::sig_block(&[kernel_entry(d).encode(), kernel_entry(d).encode()]);
    let f = build::image(profile::KRN, &krn_parts_with(&[]), Some(&sign));
    assert_refused(&f, "image", "sigblock", "B8");
}

// The manifest (§5; the key registry; R4, R5; G1).

fn krn_with_manifest(manifest: Vec<u8>) -> Vec<u8> {
    let mut parts = krn_parts_with(&[]);
    parts[0] = Part::plain(kind::MANIFEST, manifest);
    build::image(profile::KRN, &parts, None)
}

#[test]
fn krn_manifest_schema() {
    let parts = krn_parts_with(&[]);
    let build_id = sha256(&[&parts[1].stored, &parts[2].stored]);
    let good = |extra: &[(u64, cbor::Enc)]| krn_manifest_with(&build_id, 16, extra);
    assert_ok(
        &krn_with_manifest(good(&[(1000, cbor::map(&[(5, cbor::uint(1))]))])),
        "image",
    );
    assert_refused(
        &krn_with_manifest(good(&[(7, cbor::uint(1))])),
        "image",
        "manifest",
        "M",
    );
    let edits: [(u64, cbor::Enc); 9] = [
        (0, cbor::uint(2)),
        (3, cbor::uint(1 << 6)),
        (
            4,
            cbor::map(&[(0, cbor::boolean(true)), (1, cbor::boolean(true))]),
        ),
        (4, cbor::map(&[(0, cbor::boolean(true))])),
        (
            24,
            cbor::array(&[cbor::uint(0), cbor::uint(8), cbor::uint(1)]),
        ),
        (
            2,
            cbor::map(&[
                (0, cbor::text("rustc")),
                (1, cbor::text("0123456789ABCDEF0123456789abcdef01234567")),
                (2, cbor::text("LLVM")),
                (3, cbor::bytes(&[0; 32])),
            ]),
        ),
        (
            2,
            cbor::map(&[
                (0, cbor::text("")),
                (1, cbor::text("0123456789abcdef0123456789abcdef01234567")),
                (2, cbor::text("LLVM")),
                (3, cbor::bytes(&[0; 32])),
            ]),
        ),
        (
            2,
            cbor::map(&[
                (0, cbor::text("rustc")),
                (1, cbor::text("0123456789abcdef0123456789abcdef01234567")),
                (2, cbor::text("LLVM")),
            ]),
        ),
        (1, cbor::bytes(&[0; 31])),
    ];
    for (key, value) in edits {
        let mut pairs = vec![
            (0, cbor::uint(1)),
            (1, cbor::bytes(&build_id)),
            (2, toolchain()),
            (3, cbor::uint(0)),
            (
                4,
                cbor::map(&[(0, cbor::boolean(true)), (1, cbor::boolean(false))]),
            ),
            (5, cbor::uint(16)),
            (24, cbor::array(&[cbor::uint(0), cbor::uint(8)])),
        ];
        for p in &mut pairs {
            if p.0 == key {
                p.1 = value.clone();
            }
        }
        assert_refused(
            &krn_with_manifest(cbor::map(&pairs).0),
            "image",
            "manifest",
            "M",
        );
    }
    // `shstk` may be false (reading A3).
    let mut pairs = vec![
        (0, cbor::uint(1)),
        (1, cbor::bytes(&build_id)),
        (2, toolchain()),
        (3, cbor::uint(0)),
    ];
    pairs.push((
        4,
        cbor::map(&[(0, cbor::boolean(false)), (1, cbor::boolean(false))]),
    ));
    pairs.push((5, cbor::uint(16)));
    pairs.push((24, cbor::array(&[cbor::uint(0), cbor::uint(8)])));
    assert!(
        line(
            &assert_ok(&krn_with_manifest(cbor::map(&pairs).0), "image"),
            "manifest"
        )
        .contains(" shstk=0 ")
    );
}

/// Errata A32 (owner item 407): `boot_info_abi`'s `major` and `minor` are each a u16. Before
/// TASKS item 191 any unsigned integer was accepted.
#[test]
fn a32_boot_info_abi_parts_are_u16() {
    let parts = krn_parts_with(&[]);
    let build_id = sha256(&[&parts[1].stored, &parts[2].stored]);
    let with_abi = |major: u64, minor: u64| {
        krn_with_manifest(
            cbor::map(&[
                (0, cbor::uint(1)),
                (1, cbor::bytes(&build_id)),
                (2, toolchain()),
                (3, cbor::uint(0)),
                (
                    4,
                    cbor::map(&[(0, cbor::boolean(true)), (1, cbor::boolean(false))]),
                ),
                (5, cbor::uint(16)),
                (24, cbor::array(&[cbor::uint(major), cbor::uint(minor)])),
            ])
            .0,
        )
    };
    let v = assert_ok(&with_abi(65_535, 65_535), "image");
    assert!(
        line(&v, "manifest").ends_with(" boot_info_abi=65535,65535"),
        "{v}"
    );
    for (major, minor) in [(65_536, 8), (0, 65_536), (u64::MAX, 0), (0, u64::MAX)] {
        assert_refused(&with_abi(major, minor), "image", "manifest", "M");
    }
}

#[test]
fn x1_x2_kernel_cross_checks() {
    let parts = krn_parts_with(&[]);
    let build_id = sha256(&[&parts[1].stored, &parts[2].stored]);
    assert_refused(
        &krn_with_manifest(krn_manifest_with(&[0; 32], 16, &[])),
        "image",
        "manifest",
        "X1",
    );
    // Reading A4: the entry lies in the RX segment's file-backed bytes, not its bss.
    assert_ok(
        &krn_with_manifest(krn_manifest_with(&build_id, 4999, &[])),
        "image",
    );
    assert_refused(
        &krn_with_manifest(krn_manifest_with(&build_id, 5000, &[])),
        "image",
        "manifest",
        "X2",
    );
    assert_refused(
        &krn_with_manifest(krn_manifest_with(&build_id, 8192, &[])),
        "image",
        "manifest",
        "X2",
    );
}

#[test]
fn the_manifest_mode_has_no_cross_checks() {
    let m = krn_manifest_with(&[0; 32], 1 << 40, &[]);
    let v = assert_ok(&m, "manifest-6");
    assert_eq!(v.lines().count(), 6, "{v}");
    assert_refused(&m, "manifest-1", "manifest", "M");
}

fn sym(dwarf: &[(u64, &str)], sections: &[u32]) -> Vec<u8> {
    let pairs: Vec<cbor::Enc> = dwarf
        .iter()
        .map(|(i, n)| cbor::array(&[cbor::uint(*i), cbor::text(n)]))
        .collect();
    let manifest = cbor::map(&[
        (0, cbor::uint(1)),
        (1, cbor::bytes(&[4; 32])),
        (25, cbor::array(&pairs)),
    ]);
    let mut parts = vec![Part::plain(kind::MANIFEST, manifest.0)];
    for (i, k) in sections.iter().enumerate() {
        parts.push(Part::plain(*k, pattern(50 + i, 3)));
    }
    build::image(profile::SYM, &parts, None)
}

#[test]
fn sym_images() {
    let v = assert_ok(
        &sym(
            &[(1, ".debug_info"), (2, ".debug_line")],
            &[kind::DWARF, kind::DWARF],
        ),
        "image",
    );
    assert!(v.contains("manifest ok schema=1 build_id="));
    assert!(v.contains(" toolchain=none\ndwarf 1 2e64656275675f696e666f\ndwarf 2 "));
    // X3 (reading A26): every DWARF section named, and only those.
    let f = sym(&[(1, ".debug_info")], &[kind::DWARF, kind::DWARF]);
    assert_refused(&f, "image", "manifest", "X3");
    let f = sym(&[(0, ".debug_info")], &[kind::DWARF]);
    assert_refused(&f, "image", "manifest", "X3");
    for bad in [
        &[(1, ".debug_info"), (2, ".debug_info")][..],
        &[(2, ".debug_info"), (1, ".debug_line")],
        &[(1, ".debug_types")],
    ] {
        let f = sym(bad, &[kind::DWARF, kind::DWARF]);
        assert_refused(&f, "image", "manifest", "M");
    }
}

/// Errata EX3 and EX7: an EXE's manifest, keys 0 to 8.
#[test]
fn a_valid_program_image_is_accepted_whole() {
    let v = assert_ok(&exe_with(&|p| p), "image");
    assert!(
        line(&v, "structure")
            .starts_with("structure ok minor=0 profile=1 sections=5 sig_offset=0 sig_size=0 ")
    );
    let m = line(&v, "manifest");
    assert!(m.starts_with("manifest ok schema=1 build_id="), "{m}");
    assert!(
        m.ends_with(
            " cpu_features=5 shstk=1 ibt=0 entry=16 abi=0,3 image_span=12288 stack_reserve=65536 stack_commit=8192"
        ),
        "{m}"
    );
    // The fields and their order are VERDICT.md §4.7's.
    let names: Vec<&str> = m
        .split(' ')
        .filter_map(|f| f.split_once('=').map(|(name, _)| name))
        .collect();
    assert_eq!(
        names,
        [
            "schema",
            "build_id",
            "rustc",
            "rustc_commit",
            "llvm",
            "flags_digest",
            "cpu_features",
            "shstk",
            "ibt",
            "entry",
            "abi",
            "image_span",
            "stack_reserve",
            "stack_commit"
        ]
    );
    assert!(line(&v, "relocs").starts_with("relocs ok slots=3 slots_sha256="));
}

fn exe_manifest(key: u64, value: cbor::Enc) -> Vec<u8> {
    cbor::map(&with(exe_pairs(&[4; 32], 0), key, value)).0
}

/// Errata EX3: keys 0 to 8 are required, and no other key below 1000 is allowed. The three reserved
/// ones are refused as "not supported", apart from the unknown ones.
#[test]
fn ex3_an_exe_s_keys() {
    assert_ok(&cbor::map(&exe_pairs(&[4; 32], 0)).0, "manifest-1");
    for missing in 0..=8 {
        let mut pairs = exe_pairs(&[4; 32], 0);
        pairs.retain(|p| p.0 != missing);
        assert_refused(&cbor::map(&pairs).0, "manifest-1", "manifest", "M");
    }
    for reserved in [9, 10, 11] {
        let m = exe_manifest(reserved, cbor::map(&[]));
        assert_refused(&m, "manifest-1", "manifest", "M-not-supported");
    }
    for unknown in [12, 23, 24, 25, 26, 999] {
        let m = exe_manifest(unknown, cbor::map(&[]));
        assert_refused(&m, "manifest-1", "manifest", "M");
    }
    // KRN's keys are not EXE's: `boot_info_abi` in its own shape is refused too.
    let m = exe_manifest(24, cbor::array(&[cbor::uint(0), cbor::uint(8)]));
    assert_refused(&m, "manifest-1", "manifest", "M");
    let extended = exe_manifest(1000, cbor::map(&[(5, cbor::uint(1))]));
    assert_eq!(
        render(&extended, "manifest-1"),
        render(&cbor::map(&exe_pairs(&[4; 32], 0)).0, "manifest-1")
    );
    assert_refused(&cbor::uint(1).0, "manifest-1", "manifest", "M");
}

/// Errata EX7: keys 1 to 5 are checked as KRN's are.
#[test]
fn ex7_an_exe_s_first_keys_are_checked_as_a_kernel_s() {
    let toolchain_of = |commit: &str, rustc: &str| {
        cbor::map(&[
            (0, cbor::text(rustc)),
            (1, cbor::text(commit)),
            (2, cbor::text("LLVM")),
            (3, cbor::bytes(&[0; 32])),
        ])
    };
    let commit = "0123456789abcdef0123456789abcdef01234567";
    assert_ok(
        &exe_manifest(2, toolchain_of(commit, "rustc")),
        "manifest-1",
    );
    let refused: [(u64, cbor::Enc); 13] = [
        (0, cbor::uint(2)),
        (0, cbor::text("1")),
        (1, cbor::bytes(&[0; 31])),
        (1, cbor::uint(1)),
        (2, cbor::map(&[])),
        (2, toolchain_of(commit, "")),
        (
            2,
            toolchain_of("0123456789ABCDEF0123456789abcdef01234567", "rustc"),
        ),
        (3, cbor::uint(1 << 6)),
        (3, cbor::boolean(true)),
        (
            4,
            cbor::map(&[(0, cbor::boolean(true)), (1, cbor::boolean(true))]),
        ),
        (4, cbor::map(&[(0, cbor::boolean(true))])),
        (5, cbor::bytes(&[0; 8])),
        (5, cbor::boolean(false)),
    ];
    for (key, value) in refused {
        assert_refused(&exe_manifest(key, value), "manifest-1", "manifest", "M");
    }
    // `toolchain`'s texts and digest, one at a time.
    for (rustc, commit, llvm, digest, ok) in [
        ("rustc", commit, "LLVM", 32, true),
        ("rustc\u{7f}", commit, "LLVM", 32, false),
        ("rustc", &commit[1..], "LLVM", 32, false),
        ("rustc", &format!("{commit}0"), "LLVM", 32, false),
        ("rustc", commit, "", 32, false),
        ("rustc", commit, "LL\u{1f}VM", 32, false),
        ("rustc", commit, "LLVM", 31, false),
        ("rustc", commit, "LLVM", 33, false),
    ] {
        let t = cbor::map(&[
            (0, cbor::text(rustc)),
            (1, cbor::text(commit)),
            (2, cbor::text(llvm)),
            (3, cbor::bytes(&vec![0; digest])),
        ]);
        let v = render(&exe_manifest(2, t), "manifest-1");
        assert_eq!(line(&v, "manifest").starts_with("manifest ok "), ok, "{v}");
    }
}

/// Errata EX6: in each nested map an unknown key below 1000 is refused, and one from 1000 up is
/// skipped.
#[test]
fn ex6_the_nested_maps_of_an_exe() {
    let two = |a: cbor::Enc, b: cbor::Enc| vec![(0, a), (1, b)];
    let (yes, no) = (cbor::boolean(true), cbor::boolean(false));
    let mut tools = two(
        cbor::text("rustc"),
        cbor::text("0123456789abcdef0123456789abcdef01234567"),
    );
    tools.extend([(2, cbor::text("LLVM")), (3, cbor::bytes(&[0; 32]))]);
    let sizes = two(cbor::uint(8192), cbor::uint(4096));
    for (key, map) in [(2, tools), (4, two(yes, no)), (8, sizes)] {
        for (unknown, ok) in [(4, false), (999, false), (1000, true), (70_000, true)] {
            let m = exe_manifest(key, cbor::map(&with(map.clone(), unknown, cbor::uint(1))));
            let v = render(&m, "manifest-1");
            assert_eq!(line(&v, "manifest").starts_with("manifest ok "), ok, "{v}");
        }
    }
}

/// Errata EX3: `abi`, `image_span` and `stack`, each shape and each bound.
#[test]
fn ex3_abi_image_span_and_stack() {
    const SPAN: u64 = 1 << 31;
    let pair = |a: u64, b: u64| cbor::array(&[cbor::uint(a), cbor::uint(b)]);
    let with_keys = |items: &[(u64, cbor::Enc)]| cbor::map(items);
    let accepted: [(u64, cbor::Enc, &str); 8] = [
        (6, pair(65_535, 65_535), " abi=65535,65535 "),
        (6, pair(0, 0), " abi=0,0 "),
        (7, cbor::uint(4096), " image_span=4096 "),
        (7, cbor::uint(SPAN), " image_span=2147483648 "),
        (
            8,
            stack(4096, 4096),
            " stack_reserve=4096 stack_commit=4096",
        ),
        (
            8,
            stack(SPAN, SPAN),
            " stack_reserve=2147483648 stack_commit=2147483648",
        ),
        (
            8,
            stack(SPAN, 4096),
            " stack_reserve=2147483648 stack_commit=4096",
        ),
        // Errata EX6: a key from 1000 up in `stack` is skipped.
        (
            8,
            with_keys(&[
                (0, cbor::uint(8192)),
                (1, cbor::uint(4096)),
                (1000, cbor::text("later")),
            ]),
            " stack_reserve=8192 stack_commit=4096",
        ),
    ];
    for (key, value, shown) in accepted {
        let v = assert_ok(&exe_manifest(key, value), "manifest-1");
        let m = format!("{} ", line(&v, "manifest"));
        assert!(m.contains(shown.trim_end()), "{m}");
    }
    let refused: Vec<(u64, cbor::Enc)> = vec![
        (6, cbor::array(&[])),
        (6, cbor::array(&[cbor::uint(0)])),
        (
            6,
            cbor::array(&[cbor::uint(0), cbor::uint(8), cbor::uint(1)]),
        ),
        (6, pair(65_536, 0)),
        (6, pair(0, 65_536)),
        (6, pair(u64::MAX, 0)),
        (6, cbor::array(&[cbor::text("0"), cbor::uint(0)])),
        (6, cbor::array(&[cbor::uint(0), cbor::boolean(true)])),
        (6, cbor::uint(0)),
        (7, cbor::uint(0)),
        (7, cbor::uint(4095)),
        (7, cbor::uint(4097)),
        (7, cbor::uint(12288 + 8)),
        (7, cbor::uint(SPAN + 4096)),
        (7, cbor::uint(u64::MAX - 4095)),
        (7, cbor::bytes(&[0; 8])),
        (8, stack(0, 0)),
        (8, stack(4096, 0)),
        (8, stack(0, 4096)),
        (8, stack(4096, 8192)),
        (8, stack(65_537, 4096)),
        (8, stack(65_536, 4097)),
        (8, stack(65_536, 2048)),
        (8, stack(SPAN + 4096, 4096)),
        (8, cbor::map(&[])),
        (8, with_keys(&[(0, cbor::uint(8192))])),
        (8, with_keys(&[(1, cbor::uint(8192))])),
        (
            8,
            with_keys(&[
                (0, cbor::uint(8192)),
                (1, cbor::uint(4096)),
                (2, cbor::uint(0)),
            ]),
        ),
        (
            8,
            with_keys(&[
                (0, cbor::uint(8192)),
                (1, cbor::uint(4096)),
                (999, cbor::uint(0)),
            ]),
        ),
        (
            8,
            with_keys(&[(0, cbor::text("8192")), (1, cbor::uint(4096))]),
        ),
        (8, pair(8192, 4096)),
        (8, cbor::uint(8192)),
    ];
    for (key, value) in refused {
        assert_refused(&exe_manifest(key, value), "manifest-1", "manifest", "M");
    }
}

/// X1, X2 and X4 on an EXE (errata EX5 and EX3; reading A4).
#[test]
fn x1_x2_x4_program_cross_checks() {
    assert_refused(
        &exe_with(&|p| with(p, 1, cbor::bytes(&[0; 32]))),
        "image",
        "manifest",
        "X1",
    );
    // The executable segment's file-backed bytes are [0, 5000), and its memory [0, 8192).
    for (entry, ok) in [(0, true), (4999, true), (5000, false), (8192, false)] {
        let f = exe_with(&|p| with(p, 5, cbor::uint(entry)));
        if ok {
            assert_ok(&f, "image");
        } else {
            assert_refused(&f, "image", "manifest", "X2");
        }
    }
    // The last segment ends at 12,288. A larger span is allowed, and a smaller one is not.
    for (span, ok) in [
        (12288, true),
        (16384, true),
        (1 << 31, true),
        (8192, false),
        (4096, false),
    ] {
        let f = exe_with(&|p| with(p, 7, cbor::uint(span)));
        if ok {
            assert_ok(&f, "image");
        } else {
            assert_refused(&f, "image", "manifest", "X4");
        }
    }
    // The zero-filled tail counts: a segment whose bytes fit in the span and whose memory does not.
    let text = pattern(100, 1);
    let mut pairs = exe_pairs(&sha256(&[&text]), 0);
    pairs = with(pairs, 7, cbor::uint(4096));
    let one = |mem_size: u64| {
        build::image(
            profile::EXE,
            &[
                Part::plain(kind::MANIFEST, cbor::map(&pairs).0),
                Part::segment(flag::READ | flag::EXECUTE, text.clone(), 0, mem_size),
            ],
            None,
        )
    };
    assert_ok(&one(4096), "image");
    assert_refused(&one(8192), "image", "manifest", "X4");
    // A bare manifest has no table to check against.
    let m = exe_manifest(5, cbor::uint(1 << 40));
    assert_ok(&m, "manifest-1");
}

/// The contract's two forms of an executable segment: its content ends on a page boundary, as a
/// packer that pads it leaves it, or it does not. Both are valid.
#[test]
fn an_executable_segment_may_end_on_a_page_boundary_or_not() {
    for len in [4096, 8192, 4095, 4097, 1] {
        let text = pattern(len, 7);
        let mem = text.len().next_multiple_of(4096) as u64;
        let pairs = with(
            exe_pairs(&sha256(&[&text]), text.len() as u64 - 1),
            7,
            cbor::uint(mem),
        );
        let parts = [
            Part::plain(kind::MANIFEST, cbor::map(&pairs).0),
            Part::segment(flag::READ | flag::EXECUTE, text, 0, mem),
        ];
        let v = assert_ok(&build::image(profile::EXE, &parts, None), "image");
        assert_eq!(line(&v, "relocs"), "relocs none");
    }
}

/// An EXE's relocations are read whatever its segments span, up to 2 GiB (errata A24): the last
/// slot of a segment that ends at 2^31 exactly.
#[test]
fn an_exe_s_relocations_are_read_up_to_2_gib() {
    const SPAN: u64 = 1 << 31;
    let (text, data) = (pattern(64, 1), pattern(4096, 2));
    let build_id = sha256(&[&text, &data]);
    let pairs = with(exe_pairs(&build_id, 0), 7, cbor::uint(SPAN));
    let image = |slot: u64| {
        let parts = [
            Part::plain(kind::MANIFEST, cbor::map(&pairs).0),
            Part::segment(flag::READ | flag::EXECUTE, text.clone(), 0, 4096),
            Part::segment(flag::READ | flag::WRITE, data.clone(), SPAN - 4096, 4096),
            Part::plain(kind::RELOCS, slot.to_le_bytes().to_vec()),
        ];
        build::image(profile::EXE, &parts, None)
    };
    let v = assert_ok(&image(SPAN - 8), "image");
    assert!(line(&v, "relocs").starts_with("relocs ok slots=1 slots_sha256="));
    for outside in [SPAN, SPAN - 4096 - 8, 0] {
        assert_refused(&image(outside), "image", "relocs", "R6");
    }
}

#[test]
fn a1_a_lib_has_only_the_schema() {
    let seg = Part::segment(flag::READ | flag::EXECUTE, vec![0x90; 20], 0, 4096);
    let lib = |extra: &[(u64, cbor::Enc)]| {
        let mut pairs = vec![(0, cbor::uint(1))];
        pairs.extend_from_slice(extra);
        let manifest = Part::plain(kind::MANIFEST, cbor::map(&pairs).0);
        build::image(profile::LIB, &[manifest, seg.clone()], None)
    };
    assert_ok(&lib(&[]), "image");
    assert_refused(
        &lib(&[(1, cbor::bytes(&[0; 32]))]),
        "image",
        "manifest",
        "M",
    );
    // EXE's keys are EXE's alone (errata EX3).
    for key in [6, 7, 8] {
        assert_refused(&lib(&[(key, cbor::uint(4096))]), "image", "manifest", "M");
    }
    for p in [profile::APP, profile::PKG, profile::DRV, profile::SYS] {
        let plain = Part::plain(
            kind::MANIFEST,
            cbor::map(&[(0, cbor::uint(1)), (1000, cbor::uint(5))]).0,
        );
        assert_ok(&build::image(p, &[plain], None), "image");
    }
}

// OCBOR-1 (§5, R5), through the manifest mode.

#[test]
fn ocbor_rules() {
    let m = |b: &[u8]| render(b, "manifest-7");
    assert!(m(&[0xa1, 0x00, 0x01]).contains("manifest ok schema=1"));
    let refused: [(&[u8], &str); 13] = [
        (&[0xa1, 0x00, 0x18, 0x01], "O3"),
        (&[0xa1, 0x18, 0x00, 0x01], "O3"),
        (&[0xa1, 0x00, 0x01, 0x00], "O1"),
        (&[0xa1, 0x00], "O1"),
        (&[0xa1, 0x00, 0xf9, 0x3c, 0x00], "O2"),
        (&[0xa1, 0x00, 0xc1, 0x01], "O2"),
        (&[0xa1, 0x00, 0xf7], "O2"),
        (&[0xa1, 0x00, 0xf8, 0x20], "O2"),
        (&[0xbf, 0x00, 0x01, 0xff], "O2"),
        (&[0xa1, 0x00, 0x5f, 0xff], "O2"),
        (&[0xa1, 0x20, 0x01], "O5"),
        (&[0xa1, 0x00, 0x63, 0xff, 0xfe, 0xfd], "O4"),
        (
            &[0xa2, 0x19, 0x03, 0xe9, 0x00, 0x19, 0x03, 0xe8, 0x00],
            "O5",
        ),
    ];
    for (bytes, rule) in refused {
        assert_eq!(
            line(&m(bytes), "ocbor"),
            format!("ocbor refused # {rule}"),
            "{bytes:02x?}"
        );
    }
    // Depth 16 is the limit, counting the outermost map as 1 (R5).
    let deep = |depth: usize| {
        let mut inner = cbor::array(&[]);
        for _ in 1..depth {
            inner = cbor::array(&[inner]);
        }
        cbor::map(&[(0, cbor::uint(1)), (1000, inner)]).0
    };
    assert_ok(&deep(15), "manifest-7");
    assert_refused(&deep(16), "manifest-7", "ocbor", "O6");
    // Text of 65,536 bytes passes; one more is refused (reading A18).
    let text = |n: usize| cbor::map(&[(0, cbor::uint(1)), (1000, cbor::text(&"a".repeat(n)))]).0;
    assert_ok(&text(65_536), "manifest-7");
    assert_refused(&text(65_537), "manifest-7", "ocbor", "O4");
    // 65,536 items in a container pass; one more is refused (R5).
    let items = |n: usize| {
        cbor::map(&[
            (0, cbor::uint(1)),
            (1000, cbor::array(&vec![cbor::uint(0); n])),
        ])
        .0
    };
    assert_ok(&items(65_536), "manifest-7");
    assert_refused(&items(65_537), "manifest-7", "ocbor", "O7");
}

// RELOCS (§6.1; P5, P7; reading A24).

fn krn_with_relocs(words: &[u64], raw_tail: &[u8]) -> Vec<u8> {
    let mut parts = krn_parts_with(&[]);
    let mut content: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    content.extend_from_slice(raw_tail);
    parts[3] = Part::plain(kind::RELOCS, content);
    build::image(profile::KRN, &parts, None)
}

#[test]
fn relocs_rules() {
    assert!(
        line(
            &assert_ok(&krn_with_relocs(&[8192], &[]), "image"),
            "relocs"
        )
        .starts_with("relocs ok slots=1 ")
    );
    assert_refused(&krn_with_relocs(&[8192], &[0]), "image", "relocs", "R1");
    assert_refused(&krn_with_relocs(&[0b11], &[]), "image", "relocs", "R2");
    assert_refused(&krn_with_relocs(&[8196], &[]), "image", "relocs", "R3");
    assert_refused(&krn_with_relocs(&[8192, 1], &[]), "image", "relocs", "R5");
    // After a bitmap, an address the next bitmap could have reached is not the greedy encoding:
    // the bitmap leaves the base at 8200 + 8 × 63 = 8704.
    assert_refused(
        &krn_with_relocs(&[8192, 1 | 1 << 1, 8712], &[]),
        "image",
        "relocs",
        "R5",
    );
    assert_ok(&krn_with_relocs(&[8192, 8192 + 8 + 63 * 8], &[]), "image");
    // A slot below the running base goes back, and is named R4 (P5), not R5.
    assert_refused(
        &krn_with_relocs(&[8192, 8192 + 8 + 63 * 8, 8400], &[]),
        "image",
        "relocs",
        "R4",
    );
    // Targets only in a writable segment (R6).
    assert_refused(&krn_with_relocs(&[16], &[]), "image", "relocs", "R6");
    assert_refused(&krn_with_relocs(&[12288 - 4], &[]), "image", "relocs", "R3");
    assert_refused(&krn_with_relocs(&[12288], &[]), "image", "relocs", "R6");
    // The last bit of a bitmap is slot base + 8 × 62.
    let v = assert_ok(&krn_with_relocs(&[8192, 1 | 1 << 63], &[]), "image");
    assert!(line(&v, "relocs").starts_with("relocs ok slots=2 "));
}

/// P7's greedy encoding, as ruled for TASKS item 191 (Q2): after an address word too, an address
/// a bitmap could have reached is refused (R5). The literal reading of A24's example, "the previous
/// bitmap", would accept these. Before TASKS item 191 the first two were asserted in
/// `relocs_rules`.
#[test]
fn r5_an_address_after_an_address_within_a_bitmaps_reach() {
    for words in [
        [8192, 8200],
        [8192, 8192 + 8 + 62 * 8],
        [8192, 8192 + 8 + 30 * 8],
    ] {
        assert_refused(&krn_with_relocs(&words, &[]), "image", "relocs", "R5");
    }
    assert_ok(&krn_with_relocs(&[8192, 8192 + 8 + 63 * 8], &[]), "image");
}

/// Errata A24 (owner item 400): a slot's eight bytes lie in a writable SEGMENT's file-backed
/// bytes, `[8192, 9212)` here, never in its zero-filled tail up to `mem_size` (R6). Before TASKS
/// item 191 the tail was allowed, and `relocs_rules` accepted the slot 12280.
#[test]
fn r6_a_slot_lies_in_the_file_backed_bytes() {
    assert_ok(&krn_with_relocs(&[9200], &[]), "image");
    for slot in [9208, 9216, 12288 - 8] {
        assert_refused(&krn_with_relocs(&[slot], &[]), "image", "relocs", "R6");
    }
    // An RW segment with RELRO is writable too.
    let mut parts = krn_parts_with(&[]);
    parts[2].flags |= flag::RELRO;
    parts[3] = Part::plain(kind::RELOCS, 9200u64.to_le_bytes().to_vec());
    assert_ok(&build::image(profile::KRN, &parts, None), "image");
    // With 1,024 file-backed bytes, `[8192, 9216)`, the last word's slot ends exactly at their
    // end, and is accepted; the next is in the tail.
    let mut parts = krn_parts_with(&[]);
    parts[2] = Part::segment(flag::READ | flag::WRITE, pattern(1024, 2), 8192, 4096);
    let build_id = sha256(&[&parts[1].stored, &parts[2].stored]);
    parts[0] = Part::plain(kind::MANIFEST, krn_manifest_with(&build_id, 16, &[]));
    let with_slot = |slot: u64| {
        let mut p = parts.clone();
        p[3] = Part::plain(kind::RELOCS, slot.to_le_bytes().to_vec());
        build::image(profile::KRN, &p, None)
    };
    assert_ok(&with_slot(9208), "image");
    assert_refused(&with_slot(9216), "image", "relocs", "R6");
}

// Robustness: nothing panics on any prefix of an image, or on any single-bit flip of its header,
// table and signature-block framing.

#[test]
fn every_prefix_and_flip_is_rendered() {
    let images = [
        krn(),
        signed_krn_with(&|_| {}),
        exe_with(&|p| p),
        sym(&[(1, ".debug_info")], &[kind::DWARF]),
    ];
    for f in &images {
        for n in 0..f.len().min(2048) {
            let v = render(&f[..n], "image");
            assert!(v.ends_with("end\n"));
        }
        let table_end = 128 + 128 * u32::from_le_bytes(f[20..24].try_into().unwrap()) as usize;
        for bit in 0..table_end * 8 {
            let mut g = f.clone();
            g[bit / 8] ^= 1 << (bit % 8);
            assert!(render(&g, "image").ends_with("end\n"));
            reseal(&mut g);
            assert!(render(&g, "image").ends_with("end\n"));
        }
    }
    let b = standalone_block(&|_| {});
    for bit in 0..200 * 8 {
        let mut g = b.clone();
        g[bit / 8] ^= 1 << (bit % 8);
        assert!(render(&g, "sigblock").ends_with("end\n"));
    }
}

// The 1 MiB caps of the bare modes (VERDICT.md O9 and B1; the review's R164-4).

#[test]
fn o9_and_b1_cap_the_bare_modes_at_one_mib() {
    // {0: 1, 1000: bytes(n)} is 11 + n bytes once n needs a four-byte length.
    let manifest = |total: usize| {
        cbor::map(&[
            (0, cbor::uint(1)),
            (1000, cbor::bytes(&vec![0; total - 11])),
        ])
        .0
    };
    assert_eq!(manifest(1 << 20).len(), 1 << 20);
    assert_ok(&manifest(1 << 20), "manifest-7");
    assert_refused(&manifest((1 << 20) + 1), "manifest-7", "ocbor", "O9");
    let big = standalone_block(&|p| p.push((1000, cbor::bytes(&vec![0; 1 << 20]))));
    assert!(big.len() > 1 << 20);
    assert_refused(&big, "sigblock", "sigblock", "B1");
}
