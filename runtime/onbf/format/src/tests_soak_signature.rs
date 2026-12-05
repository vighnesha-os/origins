//! Seeded multi-fault soak of the signature-block parser (ONBF §7.1, §13 item 3; S1–S4).
//!
//! The judge is a model of the block written from `docs/spec/ONBF-signature-encoding.md` and
//! Appendix A, on top of the OCBOR-1 oracle: it decides every block on its own, so the
//! parser must agree in both directions. An accepted block must also re-encode from the
//! parsed view to exactly its own bytes.
//!
//! A failure is reproduced by its seed and case number; `ORIGIN_MUTATION_SCALE` scales the
//! case counts.

use crate::signature::{MAGIC, MAX_ENTRIES, Role, SignatureBlock, SignatureError, Suite};
use crate::testing::{Reached, Rng, cases, mutate};
use crate::tests_soak_ocbor::{V, encoded, oracle, random_value};

// ------------------------------------------------------------------ a block, as data

type Fields = Vec<(u64, V)>;

fn suite_of(role: u64) -> u64 {
    if matches!(role, 4..=6) { 2 } else { 1 }
}

fn mldsa_len(suite: u64) -> usize {
    if suite == 2 { 4627 } else { 3309 }
}

fn statement(role: u64) -> V {
    V::M(vec![
        (0, V::U(1)),
        (1, V::U(6)),
        (2, V::B(vec![0xAB; 64])),
        (3, V::T("origin.framekernel".to_owned())),
        (4, V::T("0.1.0-dev".to_owned())),
        (5, V::U(role)),
        (6, V::U(1_794_000_000)),
    ])
}

fn certificate(rng: &mut Rng) -> V {
    V::M(vec![
        (0, V::U(1)),
        (1, V::B(vec![rng.byte(); 16])),
        (2, random_value(rng, 1)),
    ])
}

fn entry(role: u64, key: u8) -> Fields {
    let suite = suite_of(role);
    vec![
        (1, V::U(role)),
        (2, V::U(suite)),
        (3, V::B(vec![key; 32])),
        (4, V::A(Vec::new())),
        (5, statement(role)),
        (6, V::B(vec![0x22; 64])),
        (7, V::B(vec![0x33; mldsa_len(suite)])),
    ]
}

fn block_of(bodies: &[Vec<u8>]) -> Vec<u8> {
    let mut b = MAGIC.to_vec();
    b.extend(1u32.to_le_bytes());
    b.extend((bodies.len() as u32).to_le_bytes());
    for body in bodies {
        b.extend((body.len() as u32).to_le_bytes());
        b.extend(body);
    }
    b
}

// ------------------------------------------------------------------ faults

const VERSIONS: [&str; 14] = [
    "0.1.0-dev",
    "1.0.0",
    "1.2.3-alpha.1",
    "1.2.3+build.5",
    "1.2.3-rc.1+exp.sha.5114f85",
    "1",
    "1.2",
    "1.2.3.4",
    "01.2.3",
    "1.2.3-01",
    "1.2.3-",
    "1.2.3+",
    "a.b.c",
    "\u{0}.1.0",
];

fn set(fields: &mut Fields, key: u64, value: V) {
    match fields.iter_mut().find(|(k, _)| *k == key) {
        Some(slot) => slot.1 = value,
        None => fields.push((key, value)),
    }
}

/// One fault in an entry's fields. Keys stay sorted (except where disorder is the point) and
/// the sizes are rebuilt, so the checks behind the framing are what refuses the bad ones.
fn entry_fault(e: &mut Fields, rng: &mut Rng) {
    let wrong = random_value(rng, 1);
    let statement_key = rng.pick(&[0, 1, 2, 3, 4, 5, 6]);
    match rng.below(24) {
        // Keep the entry valid under another role, so accepted blocks stay varied.
        0 | 1 => {
            let role = 1 + rng.below(6) as u64;
            let suite = suite_of(role);
            set(e, 1, V::U(role));
            set(e, 2, V::U(suite));
            set(e, 7, V::B(vec![rng.byte(); mldsa_len(suite)]));
            if let Some((_, V::M(st))) = e.iter_mut().find(|(k, _)| *k == 5) {
                set(st, 5, V::U(role));
            }
        }
        2 => set(e, 1, V::U(rng.pick(&[0, 6, 7, u64::MAX]))),
        3 => set(e, 2, V::U(rng.pick(&[0, 1, 2, 3, u64::MAX]))),
        4 => set(e, 3, V::B(vec![rng.byte(); 32])),
        5 => set(e, 3, V::B(vec![0; rng.pick(&[0, 31, 33, 64])])),
        // The chain: good certificates, up to and over Appendix A's four, and hostile shapes. None
        // but the empty chain may be taken (errata A28).
        6 | 7 => {
            let chain = (0..rng.below(8)).map(|_| certificate(rng)).collect();
            set(e, 4, V::A(chain));
        }
        8 => set(e, 4, V::A(vec![V::U(1)])),
        9 => set(e, 4, wrong),
        10 => set(e, 6, V::B(vec![0; rng.pick(&[0, 63, 65])])),
        11 => set(e, 7, V::B(vec![0; rng.pick(&[3309, 4627, 0, 1])])),
        12 => set(e, 5, wrong),
        13 => set(e, 8, V::B(Vec::new())),
        14 if !e.is_empty() => {
            let i = rng.below(e.len());
            e.remove(i);
        }
        15 if e.len() >= 2 => {
            let (a, b) = (rng.below(e.len()), rng.below(e.len()));
            e.swap(a, b);
            return;
        }
        // Inside the statement.
        16 | 17 => {
            if let Some((_, V::M(st))) = e.iter_mut().find(|(k, _)| *k == 5) {
                let version = rng.pick(&VERSIONS);
                set(st, 4, V::T(version.to_owned()));
            }
        }
        18 => {
            if let Some((_, V::M(st))) = e.iter_mut().find(|(k, _)| *k == 5) {
                let value = match statement_key {
                    0 => V::U(rng.pick(&[0, 2, u64::MAX])),
                    2 => V::B(vec![0; rng.pick(&[32, 63, 65])]),
                    3 => V::T(String::new()),
                    4 => V::U(1),
                    5 => V::U(rng.pick(&[0, 6, 1, 4, 5])),
                    _ => V::T("x".to_owned()),
                };
                set(st, statement_key, value);
            }
        }
        19 => {
            if let Some((_, V::M(st))) = e.iter_mut().find(|(k, _)| *k == 5) {
                st.retain(|(k, _)| *k != statement_key);
            }
        }
        20 => {
            if let Some((_, V::M(st))) = e.iter_mut().find(|(k, _)| *k == 5) {
                set(st, 7, V::U(0));
            }
        }
        21 => {
            if let Some((_, V::M(st))) = e.iter_mut().find(|(k, _)| *k == 5) {
                set(st, 3, V::T(format!("origin.{}", rng.below(1000))));
                // Errata A30: each of the eight profiles, and what is none of them.
                let profile = if rng.chance(50) {
                    1 + rng.below(8) as u64
                } else {
                    rng.edge_u64()
                };
                set(st, 1, V::U(profile));
                set(st, 6, V::U(rng.edge_u64()));
            }
        }
        _ => {}
    }
    e.sort_by_key(|(k, _)| *k);
}

// ------------------------------------------------------------------ the model

/// An entry as S1–S4 and Appendix A define it.
#[derive(Debug, PartialEq, Eq)]
struct ModelEntry {
    role: u64,
    suite: u64,
    key_id: Vec<u8>,
    statement_bytes: Vec<u8>,
    profile: u64,
    digest: Vec<u8>,
    id: String,
    version: String,
    time: u64,
    sig_ed: Vec<u8>,
    sig_ml: Vec<u8>,
}

/// A statement's `id`: non-empty printable ASCII (errata O1).
fn id_model(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|b| (0x20..=0x7E).contains(&b))
}

/// SemVer 2.0.0 (the grammar at semver.org), which S3 requires of the statement's version.
fn semver_model(version: &str) -> bool {
    fn number(s: &str) -> bool {
        !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) && (s == "0" || !s.starts_with('0'))
    }
    fn identifier(s: &str) -> bool {
        !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    }
    let (main, build) = match version.split_once('+') {
        Some((m, b)) => (m, Some(b)),
        None => (version, None),
    };
    let (core, pre) = match main.split_once('-') {
        Some((c, p)) => (c, Some(p)),
        None => (main, None),
    };
    let parts: Vec<&str> = core.split('.').collect();
    parts.len() == 3
        && parts.iter().all(|p| number(p))
        && pre.is_none_or(|p| {
            p.split('.')
                .all(|id| identifier(id) && (!id.bytes().all(|b| b.is_ascii_digit()) || number(id)))
        })
        && build.is_none_or(|b| b.split('.').all(identifier))
}

fn model_entry(tree: &V) -> Option<ModelEntry> {
    let V::M(fields) = tree else { return None };
    let keys: Vec<u64> = fields.iter().map(|(k, _)| *k).collect();
    if keys != [1, 2, 3, 4, 5, 6, 7] {
        return None;
    }
    let (V::U(role), V::U(suite)) = (&fields[0].1, &fields[1].1) else {
        return None;
    };
    if !(1..=6).contains(role) || *suite != suite_of(*role) {
        return None;
    }
    let V::B(key_id) = &fields[2].1 else {
        return None;
    };
    // Errata A28: the chain is empty, in every role.
    if key_id.len() != 32 || fields[3].1 != V::A(Vec::new()) {
        return None;
    }
    let V::M(st) = &fields[4].1 else { return None };
    let st_keys: Vec<u64> = st.iter().map(|(k, _)| *k).collect();
    if st_keys != [0, 1, 2, 3, 4, 5, 6] || st[0].1 != V::U(1) || st[5].1 != V::U(*role) {
        return None;
    }
    let (V::U(profile), V::B(digest), V::T(id), V::T(version), V::U(time)) =
        (&st[1].1, &st[2].1, &st[3].1, &st[4].1, &st[6].1)
    else {
        return None;
    };
    // Errata A30: the statement's profile is one of §1's eight.
    if !(1..=8).contains(profile) || digest.len() != 64 || !id_model(id) || !semver_model(version) {
        return None;
    }
    let (V::B(sig_ed), V::B(sig_ml)) = (&fields[5].1, &fields[6].1) else {
        return None;
    };
    if sig_ed.len() != 64 || sig_ml.len() != mldsa_len(*suite) {
        return None;
    }
    Some(ModelEntry {
        role: *role,
        suite: *suite,
        key_id: key_id.clone(),
        statement_bytes: encoded(&fields[4].1),
        profile: *profile,
        digest: digest.clone(),
        id: id.clone(),
        version: version.clone(),
        time: *time,
        sig_ed: sig_ed.clone(),
        sig_ml: sig_ml.clone(),
    })
}

/// The whole block as §7.1 and Appendix A define it, or `None` if it is invalid.
fn model_block(b: &[u8]) -> Option<Vec<ModelEntry>> {
    if b.len() > 1 << 20 || b.get(..8)? != MAGIC {
        return None;
    }
    let word = |at: usize| Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?));
    if word(8)? != 1 {
        return None;
    }
    let n = usize::try_from(word(12)?).ok()?;
    if n == 0 || n > MAX_ENTRIES {
        return None;
    }
    let mut pos = 16;
    let mut entries: Vec<ModelEntry> = Vec::new();
    for _ in 0..n {
        let size = usize::try_from(word(pos)?).ok()?;
        pos += 4;
        let end = pos.checked_add(size)?;
        let body = b.get(pos..end)?;
        let model = model_entry(&oracle(body).ok()?)?;
        if entries
            .iter()
            .any(|e| e.role == model.role && e.key_id == model.key_id)
        {
            return None;
        }
        entries.push(model);
        pos = end;
    }
    (pos == b.len()).then_some(entries)
}

fn error_name(e: SignatureError) -> &'static str {
    match e {
        SignatureError::TooLarge => "TooLarge",
        SignatureError::Magic => "Magic",
        SignatureError::Version(_) => "Version",
        SignatureError::EntryCount(_) => "EntryCount",
        SignatureError::Truncated => "Truncated",
        SignatureError::TrailingData => "TrailingData",
        SignatureError::Ocbor { .. } => "Ocbor",
        SignatureError::Shape { .. } => "Shape",
        SignatureError::Field { .. } => "Field",
        SignatureError::ChainNotSupported { .. } => "ChainNotSupported",
        SignatureError::RoleSuite { .. } => "RoleSuite",
        SignatureError::RoleMismatch { .. } => "RoleMismatch",
        SignatureError::Duplicate { .. } => "Duplicate",
    }
}

const REFUSALS: [&str; 14] = [
    "TooLarge",
    "Magic",
    "Version",
    "EntryCount",
    "Truncated",
    "TrailingData",
    "Ocbor",
    "Shape",
    "Field",
    "ChainNotSupported",
    "RoleSuite",
    "RoleMismatch",
    "Duplicate",
    "accepted",
];

/// The block, written back from the parsed view: everything a signature does not cover is
/// taken from what the parser reports, so a misplaced field fails the comparison.
fn reencode(block: &SignatureBlock<'_>) -> Vec<u8> {
    let mut bodies = Vec::new();
    for e in block.entries() {
        let role = e.role as u64;
        let suite = e.suite as u64;
        let mut body = encoded(&V::M(vec![
            (1, V::U(role)),
            (2, V::U(suite)),
            (3, V::B(e.key_id.to_vec())),
        ]));
        // The map head says three entries: rewrite it as seven, then append the raw fields, with
        // the empty chain as key 4.
        assert_eq!(body[0], 0xA3);
        body[0] = 0xA7;
        body.extend([0x04, 0x80]);
        body.push(0x05);
        body.extend(e.statement.bytes);
        body.push(0x06);
        body.extend(encoded(&V::B(e.sig_ed25519.to_vec())));
        body.push(0x07);
        body.extend(encoded(&V::B(e.sig_mldsa.to_vec())));
        bodies.push(body);
    }
    block_of(&bodies)
}

// ------------------------------------------------------------------ the soak

/// `SIGNATURE_SEED`, case `n`, reproduces case `n` of the soak below.
const SIGNATURE_SEED: u64 = 0x4F4E_4246_5349_4731; // "ONBFSIG1"

#[test]
fn mutated_signature_blocks_get_the_models_verdict() {
    let mut reached = Reached::default();
    let total = cases(12_000);
    for case in 0..total {
        let mut rng = Rng::for_case(SIGNATURE_SEED, case);
        let count = match rng.below(16) {
            0 => 8,
            1 => 9,
            2 | 3 => 2 + rng.below(3),
            _ => 1,
        };
        let mut entries: Vec<Fields> = (0..count)
            .map(|i| {
                let role = 1 + rng.below(6) as u64;
                let key = if rng.chance(90) { 0x10 + i as u8 } else { 0x77 };
                entry(role, key)
            })
            .collect();

        let mode = rng.below(10);
        if mode <= 4 {
            for _ in 0..rng.below(4) {
                let i = rng.below(entries.len());
                entry_fault(&mut entries[i], &mut rng);
            }
        }
        let mut bodies: Vec<Vec<u8>> = entries.iter().map(|e| encoded(&V::M(e.clone()))).collect();
        // Raw faults inside one entry, with its size re-sealed, reach the OCBOR-1 checks.
        if (5..=7).contains(&mode) {
            let i = rng.below(bodies.len());
            mutate(&mut bodies[i], &mut rng);
        }
        let mut block = block_of(&bodies);
        match mode {
            8 => mutate(&mut block, &mut rng),
            // The block's own fields, with boundary values, and nothing re-sealed.
            9 => {
                let (at, width) = rng.pick(&[(8, 4), (12, 4), (16, 4)]);
                let value = rng.edge_u64().to_le_bytes();
                block[at..at + width].copy_from_slice(&value[..width]);
            }
            _ => {}
        }
        // Appendix A's 1 MiB, exactly at it and one byte over, in a form otherwise valid.
        if case % 2048 == 2047 {
            block = largest_block(case / 2048 % 2);
        }

        let model = model_block(&block);
        match SignatureBlock::parse(&block) {
            Err(e) => {
                reached.hit(error_name(e));
                assert!(
                    model.is_none(),
                    "case {case}: refused ({e:?}) a block S1–S4 allow"
                );
                // The one refusal that means "not supported" and not "malformed": it is given only
                // for an entry whose chain is an array that holds something.
                if let SignatureError::ChainNotSupported { entry } = e {
                    assert!(
                        chain_len(&block, entry).is_some_and(|n| n > 0),
                        "case {case}: entry {entry} carries no chain"
                    );
                }
            }
            Ok(parsed) => {
                reached.hit("accepted");
                let model = model.unwrap_or_else(|| {
                    panic!(
                        "case {case}: accepted a block S1–S4 and Appendix A refuse: {:02x?}",
                        block.get(..block.len().min(256))
                    )
                });
                assert_eq!(parsed.entries().count(), model.len(), "case {case}");
                assert!(
                    reencode(&parsed) == block,
                    "case {case}: does not re-encode"
                );
                for (e, m) in parsed.entries().zip(&model) {
                    assert_eq!(e.role as u64, m.role, "case {case}");
                    assert_eq!(e.suite as u64, m.suite, "case {case}");
                    assert_eq!(e.suite, e.role.suite(), "case {case}");
                    assert_eq!(e.key_id, m.key_id, "case {case}");
                    assert_eq!(e.statement.bytes, m.statement_bytes, "case {case}");
                    assert_eq!(e.statement.profile, m.profile, "case {case}");
                    assert_eq!(e.statement.content_digest, m.digest, "case {case}");
                    assert_eq!(e.statement.id, m.id, "case {case}");
                    assert_eq!(e.statement.version, m.version, "case {case}");
                    assert_eq!(e.statement.role as u64, m.role, "case {case}");
                    assert_eq!(e.statement.claimed_signing_time, m.time, "case {case}");
                    assert_eq!(e.sig_ed25519, m.sig_ed, "case {case}");
                    assert_eq!(e.sig_mldsa, m.sig_ml, "case {case}");
                    assert_eq!(
                        e.sig_mldsa.len(),
                        e.suite.mldsa_signature_len(),
                        "case {case}"
                    );
                }
            }
        }
    }
    reached.require("signature soak", &REFUSALS);
    assert!(
        reached.count("accepted") >= total as u64 / 8,
        "only {} accepted",
        reached.count("accepted")
    );
}

/// How many items the chain of the block's entry `index` holds, read by the oracle; `None` if its
/// key 4 is no array.
fn chain_len(block: &[u8], index: u8) -> Option<usize> {
    let mut at = 16;
    let mut body: &[u8] = &[];
    for _ in 0..=index {
        let size = u32::from_le_bytes(block.get(at..at + 4)?.try_into().ok()?) as usize;
        body = block.get(at + 4..at + 4 + size)?;
        at += 4 + size;
    }
    let V::M(fields) = oracle(body).ok()? else {
        return None;
    };
    match &fields.iter().find(|(k, _)| *k == 4)?.1 {
        V::A(chain) => Some(chain.len()),
        _ => None,
    }
}

/// A block `over` bytes over Appendix A's 1 MiB and valid in every other way: all eight entries,
/// whose statements' `id`s and `version`s are as long as OCBOR-1 lets a text be, the last one's
/// `version` cut to make the size exact.
fn largest_block(over: usize) -> Vec<u8> {
    const TEXT: usize = 64 * 1024;
    let with_last = |last: usize| {
        let bodies: Vec<Vec<u8>> = (0..MAX_ENTRIES)
            .map(|i| {
                let mut e = entry(4, 0x10 + i as u8);
                let version = if i + 1 == MAX_ENTRIES { last } else { TEXT };
                if let Some((_, V::M(st))) = e.iter_mut().find(|(k, _)| *k == 5) {
                    set(st, 3, V::T("i".repeat(TEXT)));
                    set(st, 4, V::T(format!("1.0.0+{}", "b".repeat(version - 6))));
                }
                encoded(&V::M(e))
            })
            .collect();
        block_of(&bodies)
    };
    // Measured from a `version` one byte shorter: CBOR gives a text of 64 KiB two bytes more of
    // length than one below it, and the one that makes the size exact is below it.
    let block = with_last(TEXT - 1 + over - (with_last(TEXT - 1).len() - (1 << 20)));
    assert_eq!(block.len(), (1 << 20) + over);
    block
}

#[test]
fn every_role_keeps_its_suite_and_context() {
    for role in 1..=6u64 {
        let parsed = Role::from_raw(role).expect("a defined role");
        assert_eq!(parsed.suite() as u64, suite_of(role));
        assert!(parsed.context().starts_with(b"origin/onbf/1/"));
        let suite = Suite::from_raw(suite_of(role)).unwrap();
        assert_eq!(suite.mldsa_signature_len(), mldsa_len(suite_of(role)));
    }
    assert!(Role::from_raw(0).is_none() && Role::from_raw(7).is_none());
}
