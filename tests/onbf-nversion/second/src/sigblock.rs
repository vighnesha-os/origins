//! The signature block (ONBF §7.1; signature encodings S1–S3; errata O1, V1, V2, EX2, EX4): the
//! `sigblock` stage of `VERDICT.md` §4.3. Nothing here verifies a signature (B7).

use crate::Refusal;
use crate::bytes::{array, le32, range};
use crate::container::profile;
use crate::ocbor::{self, Fields, Item};

const MAGIC: &[u8; 8] = b"ONBFSIG1";
/// §7.2: ML-DSA-65's and ML-DSA-87's signature lengths.
const MLDSA65_SIG: usize = 3309;
const MLDSA87_SIG: usize = 4627;
const ROLE_KERNEL: u64 = 4;
/// Appendix A: a signature block is at most 1 MiB.
const MAX_BLOCK: usize = 1 << 20;

/// What an image's header says, for the `binding` stage (N1, N2).
#[derive(Clone, Copy, Debug)]
pub struct Context<'a> {
    pub profile: u16,
    pub content_digest: &'a [u8; 64],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub role: u64,
    pub suite: u64,
    pub key_id: Vec<u8>,
    pub profile: u64,
    pub content_digest: Vec<u8>,
    pub id: String,
    pub version: String,
    pub signing_time: u64,
    /// The exact encoded bytes of the statement (S3: what both signatures cover).
    pub statement: Vec<u8>,
    pub sig_ed25519: Vec<u8>,
    pub sig_mldsa: Vec<u8>,
}

fn rule(ok: bool, r: &'static str) -> Result<(), Refusal> {
    if ok { Ok(()) } else { Err(Refusal(r)) }
}

/// The block's entries, or a refusal. `image_profile` is the header's profile in the image modes,
/// for B6; `None` for a bare block.
pub fn parse(block: &[u8], image_profile: Option<u16>) -> Result<Vec<Entry>, Refusal> {
    // B1: at most 1 MiB (Appendix A), then the framing.
    rule(block.len() <= MAX_BLOCK, "B1")?;
    let magic: [u8; 8] = array(block, 0, "B1")?;
    rule(&magic == MAGIC, "B1")?;
    rule(le32(block, 8, "B1")? == 1, "B1")?;
    let count = le32(block, 12, "B1")?;
    rule((1..=8).contains(&count), "B1")?;
    // B2 (reading A10)
    let mut pos: u64 = 16;
    let mut entries = Vec::new();
    for _ in 0..count {
        let at = usize::try_from(pos).map_err(|_| Refusal("B2"))?;
        let size = le32(block, at, "B2")?;
        pos = pos.checked_add(4).ok_or(Refusal("B2"))?;
        let raw = range(block, pos, u64::from(size), "B2")?;
        pos = pos.checked_add(u64::from(size)).ok_or(Refusal("B2"))?;
        let item = ocbor::decode(raw)?;
        entries.push(entry(raw, &item)?);
    }
    rule(pos == block.len() as u64, "B2")?;
    // B8 (errata A29, owner item 404, an addition): no two entries share both role and key ID.
    // At most eight entries (B1), so every pair is compared.
    for (i, later) in entries.iter().enumerate() {
        for earlier in entries.iter().take(i) {
            rule(
                earlier.role != later.role || earlier.key_id != later.key_id,
                "B8",
            )?;
        }
    }
    // B6 (V2)
    if image_profile == Some(profile::KRN) {
        rule(entries.len() == 1, "B6")?;
        rule(entries.iter().all(|e| e.role == ROLE_KERNEL), "B6")?;
    }
    Ok(entries)
}

/// The `binding` stage (VERDICT.md §4.4): every statement bound to the header.
pub fn binding(entries: &[Entry], ctx: Context<'_>) -> Result<(), Refusal> {
    for e in entries {
        // N1
        rule(e.profile == u64::from(ctx.profile), "N1")?;
        // N2
        rule(
            e.content_digest.as_slice() == ctx.content_digest.as_slice(),
            "N2",
        )?;
    }
    Ok(())
}

fn entry(raw: &[u8], item: &Item) -> Result<Entry, Refusal> {
    // B3 (errata A7, A8, A31): exactly keys 1–7. Key 8 is refused, and so is every key from 9 up,
    // 1000 and above included.
    let f = Fields::exact(item, &[1, 2, 3, 4, 5, 6, 7], "B3")?;
    // B4 (S1, S2; reading A17; V1). Role 6, `origin-boot-program`, is errata EX2's, and its suite 2
    // is EX4's.
    let role = f.req(1, "B4")?.uint().ok_or(Refusal("B4"))?;
    rule((1..=6).contains(&role), "B4")?;
    let suite = f.req(2, "B4")?.uint().ok_or(Refusal("B4"))?;
    rule(suite == if role <= 3 { 1 } else { 2 }, "B4")?;
    let key_id = f.req(3, "B4")?.bytes().ok_or(Refusal("B4"))?;
    rule(key_id.len() == 32, "B4")?;
    let chain = f.req(4, "B4")?.array().ok_or(Refusal("B4"))?;
    // V1, named apart from B4's other values: a non-empty chain is refused, never ignored.
    rule(chain.is_empty(), "B4-chain")?;
    let sig_ed25519 = f.req(6, "B4")?.bytes().ok_or(Refusal("B4"))?;
    rule(sig_ed25519.len() == 64, "B4")?;
    let sig_mldsa = f.req(7, "B4")?.bytes().ok_or(Refusal("B4"))?;
    rule(
        sig_mldsa.len() == if suite == 1 { MLDSA65_SIG } else { MLDSA87_SIG },
        "B4",
    )?;
    // B5 (S3; O1; errata A6, A31): exactly keys 0–6.
    let st_item = f.req(5, "B5")?;
    let st = Fields::exact(st_item, &[0, 1, 2, 3, 4, 5, 6], "B5")?;
    rule(st.req(0, "B5")?.uint() == Some(1), "B5")?;
    let st_profile = st.req(1, "B5")?.uint().ok_or(Refusal("B5"))?;
    // S3 key 1, "the §1 profile ID", named apart from B5's other values.
    rule((1..=8).contains(&st_profile), "B5-profile")?;
    let content_digest = st.req(2, "B5")?.bytes().ok_or(Refusal("B5"))?;
    rule(content_digest.len() == 64, "B5")?;
    let id = st.req(3, "B5")?.text().ok_or(Refusal("B5"))?;
    rule(
        !id.is_empty() && id.bytes().all(|b| (0x20..=0x7E).contains(&b)),
        "B5",
    )?;
    let version = st.req(4, "B5")?.text().ok_or(Refusal("B5"))?;
    rule(crate::semver::valid(version), "B5")?;
    rule(st.req(5, "B5")?.uint() == Some(role), "B5")?;
    let signing_time = st.req(6, "B5")?.uint().ok_or(Refusal("B5"))?;
    let statement = raw
        .get(st_item.start..st_item.end)
        .ok_or(Refusal("B5"))?
        .to_vec();
    Ok(Entry {
        role,
        suite,
        key_id: key_id.to_vec(),
        profile: st_profile,
        content_digest: content_digest.to_vec(),
        id: id.to_owned(),
        version: version.to_owned(),
        signing_time,
        statement,
        sig_ed25519: sig_ed25519.to_vec(),
        sig_mldsa: sig_mldsa.to_vec(),
    })
}
