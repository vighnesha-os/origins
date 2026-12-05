//! Signature-block parser tests (S1–S4).

use crate::signature::{MAGIC, Role, SignatureBlock, SignatureError, Suite};

/// An OCBOR map under construction: (key, encoded value) pairs.
type Fields = Vec<(u64, Vec<u8>)>;

fn head(major: u8, arg: u64) -> Vec<u8> {
    let m = major << 5;
    match arg {
        0..=23 => vec![m | arg as u8],
        24..=0xFF => vec![m | 24, arg as u8],
        0x100..=0xFFFF => [&[m | 25][..], &(arg as u16).to_be_bytes()].concat(),
        0x1_0000..=0xFFFF_FFFF => [&[m | 26][..], &(arg as u32).to_be_bytes()].concat(),
        _ => [&[m | 27][..], &arg.to_be_bytes()].concat(),
    }
}
fn uint(v: u64) -> Vec<u8> {
    head(0, v)
}
fn bytes(b: &[u8]) -> Vec<u8> {
    [head(2, b.len() as u64), b.to_vec()].concat()
}
fn text(t: &str) -> Vec<u8> {
    [head(3, t.len() as u64), t.as_bytes().to_vec()].concat()
}
fn map(entries: &[(u64, Vec<u8>)]) -> Vec<u8> {
    let mut out = head(5, entries.len() as u64);
    for (k, v) in entries {
        out.extend(uint(*k));
        out.extend_from_slice(v);
    }
    out
}

fn statement(role: u64) -> Fields {
    vec![
        (0, uint(1)),
        (1, uint(6)),
        (2, bytes(&[0xAB; 64])),
        (3, text("origin.framekernel")),
        (4, text("0.1.0-dev")),
        (5, uint(role)),
        (6, uint(1_794_000_000)),
    ]
}

fn entry(role: u64, suite: u64, mldsa_len: usize) -> Fields {
    vec![
        (1, uint(role)),
        (2, uint(suite)),
        (3, bytes(&[0x11; 32])),
        (4, head(4, 0)),
        (5, map(&statement(role))),
        (6, bytes(&[0x22; 64])),
        (7, bytes(&vec![0x33; mldsa_len])),
    ]
}

fn block(entries: &[Vec<u8>]) -> Vec<u8> {
    let mut b = MAGIC.to_vec();
    b.extend(1u32.to_le_bytes());
    b.extend((entries.len() as u32).to_le_bytes());
    for e in entries {
        b.extend((e.len() as u32).to_le_bytes());
        b.extend_from_slice(e);
    }
    b
}

fn kernel_entry() -> Vec<u8> {
    map(&entry(4, 2, 4627))
}

#[test]
fn a_valid_block_parses_with_the_exact_statement_bytes() {
    let publisher = map(&entry(1, 1, 3309));
    let b = block(&[kernel_entry(), publisher]);
    let parsed = SignatureBlock::parse(&b).unwrap();
    let entries: Vec<_> = parsed.entries().collect();
    assert_eq!(entries.len(), 2);
    let k = entries[0];
    assert_eq!((k.role, k.suite), (Role::Kernel, Suite::Oss1R));
    assert_eq!(k.statement.bytes, &map(&statement(4))[..]);
    assert_eq!(k.statement.profile, 6);
    assert_eq!(k.statement.id, "origin.framekernel");
    assert_eq!(k.sig_mldsa.len(), 4627);
    assert_eq!(entries[1].suite, Suite::Oss1);
    assert_eq!(Role::Kernel.context(), b"origin/onbf/1/origin-kernel");
    assert_eq!(
        Role::DriverAttest.context(),
        b"origin/onbf/1/origin-driver-attest"
    );
    assert_eq!(Suite::Oss1.mldsa_public_key_len(), 1952);
}

/// Errata EX2 and EX4: role 6, its context, and the suite of Origin's own keys.
#[test]
fn the_boot_program_role_parses_with_its_suite_and_context() {
    let b = block(&[map(&entry(6, 2, 4627))]);
    let parsed = SignatureBlock::parse(&b).unwrap();
    let e = parsed.entries().next().unwrap();
    assert_eq!((e.role, e.suite), (Role::BootProgram, Suite::Oss1R));
    assert_eq!(e.statement.role, Role::BootProgram);
    assert_eq!(e.role.context(), b"origin/onbf/1/origin-boot-program");
    // No two roles share a context, so a signature made for one verifies for no other.
    let contexts: std::collections::BTreeSet<_> = (1..=6)
        .map(|r| Role::from_raw(r).unwrap().context())
        .collect();
    assert_eq!(contexts.len(), 6);
}

#[test]
fn block_framing_is_strict() {
    let good = block(&[kernel_entry()]);
    let mut b = good.clone();
    b[0] = b'X';
    assert_eq!(
        SignatureBlock::parse(&b).unwrap_err(),
        SignatureError::Magic
    );
    let mut b = good.clone();
    b[8] = 2;
    assert_eq!(
        SignatureBlock::parse(&b).unwrap_err(),
        SignatureError::Version(2)
    );
    for count in [0u32, 9] {
        let mut b = good.clone();
        b[12..16].copy_from_slice(&count.to_le_bytes());
        assert_eq!(
            SignatureBlock::parse(&b).unwrap_err(),
            SignatureError::EntryCount(count)
        );
    }
    assert_eq!(
        SignatureBlock::parse(&good[..good.len() - 1]).unwrap_err(),
        SignatureError::Truncated
    );
    let mut b = good.clone();
    b.push(0);
    assert_eq!(
        SignatureBlock::parse(&b).unwrap_err(),
        SignatureError::TrailingData
    );
    // Every strict prefix is refused.
    for len in 0..good.len() {
        assert!(SignatureBlock::parse(&good[..len]).is_err(), "prefix {len}");
    }
}

#[test]
fn entry_rules_are_enforced() {
    let with = |edit: &dyn Fn(&mut Fields)| {
        let mut e = entry(4, 2, 4627);
        edit(&mut e);
        SignatureBlock::parse(&block(&[map(&e)])).unwrap_err()
    };
    let field = |key| SignatureError::Field { entry: 0, key };
    assert_eq!(with(&|e| e[0].1 = uint(0)), field(1), "role 0");
    assert_eq!(with(&|e| e[0].1 = uint(7)), field(1), "unknown role");
    assert_eq!(with(&|e| e[1].1 = uint(3)), field(2), "unknown suite");
    assert_eq!(
        with(&|e| e[1].1 = uint(1)),
        SignatureError::RoleSuite { entry: 0 },
        "the kernel role with OSS-1"
    );
    assert_eq!(
        with(&|e| {
            e[0].1 = uint(6);
            e[1].1 = uint(1);
        }),
        SignatureError::RoleSuite { entry: 0 },
        "the boot-program role with OSS-1 (errata EX4)"
    );
    assert_eq!(
        with(&|e| e[2].1 = bytes(&[0; 31])),
        field(3),
        "key_id length"
    );
    assert_eq!(
        with(&|e| e[3].1 = uint(0)),
        field(4),
        "a chain that is not an array"
    );
    assert_eq!(
        with(&|e| e[5].1 = bytes(&[0; 63])),
        field(6),
        "Ed25519 length"
    );
    assert_eq!(
        with(&|e| e[6].1 = bytes(&[0; 3309])),
        field(7),
        "ML-DSA length for the suite"
    );
    assert_eq!(
        with(&|e| e[4].1 = map(&statement(5))),
        SignatureError::RoleMismatch { entry: 0 }
    );
    assert_eq!(
        with(&|e| e.push((8, bytes(&[])))),
        SignatureError::Shape { entry: 0 },
        "key 8 is reserved in v1"
    );
    assert_eq!(
        with(&|e| {
            e.remove(5);
        }),
        SignatureError::Shape { entry: 0 }
    );
}

#[test]
fn statement_rules_are_enforced() {
    let with = |edit: &dyn Fn(&mut Fields)| {
        let mut s = statement(4);
        edit(&mut s);
        let mut e = entry(4, 2, 4627);
        e[4].1 = map(&s);
        SignatureBlock::parse(&block(&[map(&e)])).unwrap_err()
    };
    let field = |key: u64| SignatureError::Field {
        entry: 0,
        key: 50 + key,
    };
    assert_eq!(with(&|s| s[0].1 = uint(2)), field(0), "format");
    assert_eq!(
        with(&|s| s[2].1 = bytes(&[0; 32])),
        field(2),
        "digest length"
    );
    assert_eq!(with(&|s| s[3].1 = text("")), field(3), "empty id");
    assert_eq!(with(&|s| s[4].1 = uint(1)), field(4), "version as a number");
    assert_eq!(with(&|s| s[5].1 = uint(0)), field(5), "statement role 0");
    assert_eq!(
        with(&|s| {
            s.remove(6);
        }),
        SignatureError::Shape { entry: 0 }
    );
}

/// Errata O1: a statement's `id` is printable ASCII, so the parser needs no NFC tables.
#[test]
fn a_statement_id_must_be_printable_ascii() {
    let parse = |id: &str| {
        let mut s = statement(4);
        s[3].1 = text(id);
        let mut e = entry(4, 2, 4627);
        e[4].1 = map(&s);
        SignatureBlock::parse(&block(&[map(&e)])).map(|_| ())
    };
    for good in ["origin.framekernel", " ", "~", "a b"] {
        assert_eq!(parse(good), Ok(()), "{good:?}");
    }
    let refused = Err(SignatureError::Field { entry: 0, key: 53 });
    // Composed and decomposed forms of one letter, and the control characters on each side
    // of the printable range.
    for bad in ["\u{e9}", "e\u{301}", "\u{7f}", "\u{1f}", "\0", "a\nb"] {
        assert_eq!(parse(bad), refused, "{bad:?}");
    }
}

/// Errata A28: no entry may carry a certificate chain until OKC validation exists, whatever its
/// role, and whatever the chain holds. The refusal has a reason of its own, "not supported", in a
/// block whose every other field is good, and in a later entry as in the first.
#[test]
fn a_certificate_chain_is_refused_in_every_role() {
    let cert = || map(&[(0, uint(1))]);
    let chains = [
        ("one certificate", [head(4, 1), cert()].concat()),
        ("Appendix A's four", [head(4, 4), cert().repeat(4)].concat()),
        ("five", [head(4, 5), cert().repeat(5)].concat()),
        (
            "a certificate that is not a map",
            [head(4, 1), uint(1)].concat(),
        ),
    ];
    for (role, suite, mldsa) in [
        (1, 1, 3309),
        (2, 1, 3309),
        (3, 1, 3309),
        (4, 2, 4627),
        (5, 2, 4627),
        (6, 2, 4627),
    ] {
        let good = map(&entry(role, suite, mldsa));
        assert!(
            SignatureBlock::parse(&block(std::slice::from_ref(&good))).is_ok(),
            "role {role}"
        );
        for (name, chain) in &chains {
            let mut e = entry(role, suite, mldsa);
            e[2].1 = bytes(&[0x12; 32]); // another key, so that two entries are not one twice
            e[3].1 = chain.clone();
            let chained = map(&e);
            assert_eq!(
                SignatureBlock::parse(&block(std::slice::from_ref(&chained))).unwrap_err(),
                SignatureError::ChainNotSupported { entry: 0 },
                "role {role}: {name}"
            );
            assert_eq!(
                SignatureBlock::parse(&block(&[good.clone(), chained])).unwrap_err(),
                SignatureError::ChainNotSupported { entry: 1 },
                "role {role}, the second entry: {name}"
            );
        }
    }
}

/// Errata A30: a statement's profile is one of §1's, whatever the image's own is. The parser
/// answers for the number alone: that the two profiles agree is the verifier's check.
#[test]
fn a_statement_names_a_profile_that_exists() {
    let parse = |profile: u64| {
        let mut s = statement(4);
        s[1].1 = uint(profile);
        let mut e = entry(4, 2, 4627);
        e[4].1 = map(&s);
        let b = block(&[map(&e)]);
        SignatureBlock::parse(&b).map(|p| p.entries().next().unwrap().statement.profile)
    };
    for good in 1..=8 {
        assert_eq!(parse(good), Ok(good));
    }
    // The neighbours, numbers that are a profile's in their low 3 or 4 bits, in their low 8, 16 or
    // 32 bits alone (so a reader that cuts one short takes it), and the ends of each integer.
    for bad in [
        0,
        9,
        14,
        22,
        0xFF,
        0x0106,
        0xFFFF,
        0x1_0006,
        0xFFFF_FFFF,
        0x1_0000_0006,
        u64::MAX,
    ] {
        assert_eq!(
            parse(bad),
            Err(SignatureError::Field { entry: 0, key: 51 }),
            "{bad:#x}"
        );
    }
}

/// Found by the multi-fault soak: S3 requires a SemVer 2.0 version, not any text.
#[test]
fn the_statement_version_must_be_semver() {
    let parse = |version: &str| {
        let mut s = statement(4);
        s[4].1 = text(version);
        let mut e = entry(4, 2, 4627);
        e[4].1 = map(&s);
        SignatureBlock::parse(&block(&[map(&e)])).map(|_| ())
    };
    for good in [
        "0.1.0-dev",
        "1.0.0",
        "10.20.30",
        "0.0.0",
        "1.2.3-alpha.1",
        "1.2.3-0",
        "1.2.3-0a",
        "1.2.3--",
        "1.2.3+build",
        "1.2.3+001",
        "1.2.3-rc.1+exp.sha.5114f85",
        "99999999999999999999.0.0",
    ] {
        assert_eq!(parse(good), Ok(()), "{good}");
    }
    let refused = SignatureError::Field { entry: 0, key: 54 };
    for bad in [
        "1",
        "1.2",
        "1.2.3.4",
        "01.2.3",
        "1.02.3",
        "1.2.03",
        "1.2.3-",
        "1.2.3-01",
        "1.2.3-a..b",
        "1.2.3+",
        "1.2.3+a..b",
        "1.2.3+a+b",
        "a.b.c",
        "1.2.x",
        "1.2.3-\u{e9}",
        "1.2.3 ",
        "\u{0}.1.0",
        " 1.2.3",
    ] {
        assert_eq!(parse(bad), Err(refused), "{bad:?}");
    }
}

/// Found by the multi-fault soak: Appendix A limits the block to 1 MiB. `Image::parse`
/// applies that to the header's size; the block parser applies it to its own input.
#[test]
fn a_block_over_one_mebibyte_is_refused() {
    // No chain may hold anything (errata A28), so the bytes are the statements' `id`s and
    // `version`s. OCBOR-1 ends a text at 64 KiB, so it takes all eight entries to reach 1 MiB.
    const TEXT: usize = 64 * 1024;
    let with_texts = |key: u8, version: usize| {
        let mut s = statement(4);
        s[3].1 = text(&"i".repeat(TEXT));
        s[4].1 = text(&format!("1.0.0+{}", "b".repeat(version - 6)));
        let mut e = entry(4, 2, 4627);
        e[2].1 = bytes(&[key; 32]);
        e[4].1 = map(&s);
        map(&e)
    };
    let with_last = |version: usize| {
        let mut entries: Vec<_> = (1..8).map(|key| with_texts(key, TEXT)).collect();
        entries.push(with_texts(8, version));
        block(&entries)
    };
    // Measured from a `version` one byte shorter: CBOR gives a text of 64 KiB two bytes more of
    // length than one below it, and the one that makes the size exact is below it.
    let exact = TEXT - 1 - (with_last(TEXT - 1).len() - (1 << 20));
    let at_limit = with_last(exact);
    assert_eq!(at_limit.len(), 1 << 20);
    assert_eq!(SignatureBlock::parse(&at_limit).err(), None);
    let over = with_last(exact + 1);
    assert_eq!(over.len(), (1 << 20) + 1);
    assert_eq!(
        SignatureBlock::parse(&over).unwrap_err(),
        SignatureError::TooLarge
    );
}

#[test]
fn duplicates_and_non_canonical_entries_are_refused() {
    assert_eq!(
        SignatureBlock::parse(&block(&[kernel_entry(), kernel_entry()])).unwrap_err(),
        SignatureError::Duplicate { entry: 1 }
    );
    // A non-minimal integer head (role 4 written with a one-byte argument).
    let mut e = kernel_entry();
    let at = e.iter().position(|&b| b == 0x04).unwrap();
    e.splice(at..=at, [0x18, 0x04]);
    assert!(matches!(
        SignatureBlock::parse(&block(&[e])).unwrap_err(),
        SignatureError::Ocbor { entry: 0, .. }
    ));
}

#[test]
fn single_byte_flips_never_yield_a_different_valid_reading_unnoticed() {
    // Every flip either is refused or parses to a block whose fields differ; the parser
    // never panics.
    let good = block(&[kernel_entry()]);
    let reference = SignatureBlock::parse(&good).unwrap();
    let r = reference.entries().next().unwrap();
    for i in 0..good.len() {
        let mut b = good.clone();
        b[i] ^= 0x01;
        if let Ok(p) = SignatureBlock::parse(&b) {
            let e = p.entries().next().unwrap();
            assert_ne!(e, r, "flip at {i} read the same entry");
        }
    }
}
