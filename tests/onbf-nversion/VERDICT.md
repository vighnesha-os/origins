# ONBF N-version verdicts (TASKS item 164)

| | |
|---|---|
| Document | `tests/onbf-nversion/VERDICT.md` |
| Version | 2 (2026-12-03), by TASKS item 241, for errata EX2 to EX7: an EXE's manifest, its sections and its cross-checks (E1, §4.7, X1, X2 and the new X4), role 6 (B4), and the cases U2 and U3 without EXE (§3.3). An EXE's `manifest` line is new (§4.7). Every other line is as before, so the first line stays `onbf-verdict 1`. |
| Version 1 | 2026-11-28: the draft, with the nine changes the coordinating session ruled the same day. Amended 2026-11-30 by TASKS item 191, for the owner's decisions A24, A29, A31 and A32: B3, B5, the new B8, R5's note, R6 and KRN's key 24. What each side renders was unchanged. |
| Implements | ONBF §13 item 6: a second parser, written independently, must agree with the first on the whole corpus |
| Written from | `docs/spec/ONBF.md`, `ONBF-errata.md`, `ONBF-manifest-keys.md` and `ONBF-signature-encoding.md` alone |
| Binds | `onbf-second` (`tests/onbf-nversion/second`) and the first implementation's adapter (`tests/onbf-nversion/first`) |
| Readings | `tests/onbf-nversion/READINGS.md`: A1 to A36, each with its clause, the reading applied, and where the owner decided otherwise |

## 1. What this is

ONBF has two parsers:
- the first is `onbf-format`, with `onbf-merkle`, `onbf-verify` and `origin-crypto`;
- the second is `onbf-second`, written from the four specification documents by a session that never read the first.

Each side **renders** what it makes of an input as text in the form below. The comparator (`tests/onbf-nversion/compare`) requires the two renderings to be identical. Two correct parsers can never disagree about a file (ONBF-R6). In practice a difference is one of three things:
- **an ambiguity** in the specification, settled by the owner in the errata (§13 item 6);
- **a defect in the first side**, fixed there;
- **a defect in the second side**, fixed here.

Each entry of `tests/onbf-nversion/known-disagreements` records which of the three it is, once triaged.

**This document is the only interface between the two sides.**
- Each side is written from the specification and this document.
- The adapter's author does not read `onbf-second`.
- `onbf-second`'s author does not read the first implementation or the adapter.

**Reasons are not compared.** The first side renders no reason at all, so that its error taxonomy never reaches the second side's author. The second side may end a `refused` line with ` # ` and a reason, which the comparator strips before comparing.

**"Not supported" is such a reason** (errata EX3: the reserved keys 9, 10 and 11, and the sections an EXE may not hold yet). It is a refusal of its own on each side, apart from the one for an unknown key, and each side's own tests check that. A verdict shows `refused` for both. A side may make its checks in any order inside a stage (§4), so on an image with two faults the two sides may name different ones, and both be right.

**The adapter renders what the first implementation does.**
- It never adds a check to match this document, and never drops one.
- Where the first implementation makes a check this document does not list, or lacks one it does, the comparison shows the difference. That is its purpose.
- The adapter may compute what a rendering needs and the first implementation does not return, such as a SHA-256 of bytes the first implementation accepted. It does so with the first implementation's own code (`origin-crypto`).
- Where the first implementation cannot make a stage's checks apart from another stage's, the stage is `unimplemented` (§3.1), and only in the cases §3.3 lists. The adapter's author tells the coordinating session which stages those are, and why.

## 2. The interface

Each side is a library crate with one entry point:

```rust
pub fn render(input: &[u8], mode: &str) -> String
```

- The first side is the package `onbf-first`, in `tests/onbf-nversion/first`.
- The second side is `onbf-second`.
- `render` never panics, never reads or writes a file, and is deterministic. A panic is a finding of its own.
- An unknown `mode` returns the single line `mode unknown`.

### 2.1 Modes

| Mode | Input | Stages rendered |
|---|---|---|
| `image` | A top-level image. Integrity 3 is refused (C11). | all eight, in order (§4) |
| `nested` | An image its caller declares nested in a verified parent, as a PKG's PAYLOAD (C11) | all eight |
| `manifest-P` | A bare OCBOR-1 manifest. `P` is a profile ID, 1–8, in decimal: the schema it is read against. | `ocbor`, then `manifest` without its cross-checks |
| `sigblock` | A bare signature block: the generic rules only, with no header to compare against, no V2 and no `binding` | `sigblock` |
| `merkle` | The content of one section, 0 bytes or more | `merkle` |

Every mode ends with the `result` line (§3.2).

## 3. The text

- ASCII, one record per line, each ending in LF, with no trailing spaces.
- The first line is `onbf-verdict 1` and the second is `mode <mode>`. The stage lines follow in the order §4 gives, then the `result` line, and the last line is `end`.
- **Integers** are unsigned decimal with no leading zeros.
- **Byte strings** are lowercase hex, two digits a byte. An empty string is `-`.
- **Text strings** are rendered as the lowercase hex of their UTF-8 bytes, so no input text ever lands in the verdict.
- `sha256(x)` means the lowercase hex of SHA-256 over `x`.
- Fields are `name=value`, in exactly the order given below, separated by one space.
- Every index (`section <i>`, `entry <i>`, `integrity <i>`, `dwarf <index>`) counts from 0, in table or block order, as `merkle_index` does.

### 3.1 Stage lines

Each stage renders exactly one result line, `<stage> <result>`:

| Result | Meaning |
|---|---|
| `ok`, followed by its fields | Every check of the stage passed. Its detail lines follow it. |
| `none` | `sigblock`, `binding` and `relocs` only: the image has none (unsigned; no RELOCS section). It counts as `ok`. |
| `unchecked` | `relocs` only: the RELOCS section is compressed, so its content is not checked (§6). It counts as `ok`. |
| `refused` | Some check of the stage failed. No detail lines follow. |
| `skipped` | An earlier stage was `refused`. |
| `unimplemented` | **First side only:** the first implementation has no check that can be separated as this stage, in one of the cases §3.3 lists. |

- A stage runs only when every earlier stage was `ok`, `none`, `unchecked` or `unimplemented`.
- A side that renders `unimplemented` carries on to the next stage as if the stage had passed.
- Where the first side says `unimplemented`, the comparator compares nothing for that stage. If the second side refused it, the comparator stops comparing that input's stages there, and reports both of these as counts.

**What a refusal means.** A check fails when the input breaks a rule: a value outside its range, a size that does not fit, a digest that does not match, an arithmetic overflow, or bytes that run out. A failed check is a refusal, never a panic and never a partial result (ONBF §12).

### 3.2 The result line

Every verdict ends with `result accepted` or `result refused`, just before `end`. The comparator compares it on every input, whatever the stage lines say.
- **On the first side,** it is `accepted` when no stage is `refused`: every stage is `ok`, `none`, `unchecked` or `unimplemented`. The guard against a stage left vacuous is §3.3's declared list, not this line.
- **On the second side,** it is `accepted` when no stage is `refused`: every stage is `ok`, `none` or `unchecked`.

### 3.3 The cases the first side may render `unimplemented`

The comparator holds this declared list. Each case is a stage, with the profiles or modes it covers:

| Case | Stage | Covers |
|---|---|---|
| U1 | `binding` | every profile |
| U2 | `manifest` | every profile except EXE and KRN; and `manifest-P` for every P except 1 and 6 |
| U3 | `relocs` | LIB; and KRN images whose segments span more than 32 MiB |

The rules:
- A first-side `unimplemented` outside the list fails the run.
- A difference in `result` that comes only from a listed case is counted as uncompared, and reported per case.
- Any other difference in `result` fails the run.
- Every stage outside the list must be compared on at least one input, or the run fails. The report gives, per stage, how many inputs were really compared, and names the uncompared cases. They are limits on what TASKS item 164 shows.

**EXE is in neither case since version 2.** Its manifest is compared in the image modes and in `manifest-1`. Its relocations are compared too, whatever its segments span, up to `image_span`'s 2 GiB: errata A24 binds readers in every profile.

A KRN image's segments span the highest `mem_offset + mem_size` of its SEGMENT sections, and 32 MiB is 2^25 bytes.

## 4. Stages in the modes `image` and `nested`

The order is ONBF-R1's:
1. the fixed header and table;
2. the digest over them;
3. the signature block;
4. the binding of its statements to the header;
5. each section's own integrity;
6. the manifest's encoding, read only after its digest has matched;
7. the manifest's schema, with its cross-checks against the table;
8. the relocations.

A side may check in any order *inside* a stage. It must not move a check to another stage.

### 4.1 `structure`: the header, the section table, the layout and the padding

All of these read only the header, the table, the padding bytes and the file's length.

**Header (§4.2):**
- H1. The file holds at least 128 bytes, and bytes 0–7 are the magic.
- H2. `format_major` is 1. Any `format_minor` is accepted (C5).
- H3. `profile` is 1–8.
- H4. `header_size` = 128, `header_flags` = 0, `section_table_offset` = 128, `arch` = 1, and bytes 114–127 are zero.
- H5. `section_count` is 1–256, and the table (`128 + 128 × section_count` bytes) fits in the file.
- H6. `signature_block_offset` = 0 requires `signature_block_size` = 0. A non-zero offset requires a size of 1 to 1,048,576 (C4).

**Each section entry (§4.3, §4.4):**
- E1. `kind` is in §4.4's table (with errata G1's `0x00F2`); any other kind is refused (C13). The kind is allowed in the header's profile by §4.4's Profiles column, read as a list of what is allowed. MERKLE is allowed in every profile; DWARF only in SYM (G1). *(Reading A12.)* **An EXE holds only MANIFEST, SEGMENT, RELOCS and MERKLE.** STRINGS, RESOURCES, IMPORTS, TLS, UNWIND and DEBUG_LINK, which the column gives to EXE, are refused in it until their bytes are defined *(errata EX3)*. EXPORTS is refused in it as before: the column does not give it to EXE.
- E2. `flags` uses bits 0–5 only, has REQUIRED set (G5), and never has both WRITE and EXECUTE.
- E3. READ, WRITE, EXECUTE and RELRO are allowed only on a SEGMENT (C6). A SEGMENT has MAPPABLE (C6), and its permissions are exactly one of R, RW, RW + RELRO and RX (§6.1), in every profile. *(Reading A22.)*
- E4. MAPPABLE is allowed only on SEGMENT and IMAGE_FS. *(Reading A21.)*
- E5. `compression` is 0 or 1. It is never 1 on a MAPPABLE section (§4.3), a MANIFEST (C12) or a MERKLE (C9). With 0, `stored_size` = `content_size`. With 1, `stored_size` ≥ 1. *(Reading A27.)*
- E6. `content_size` = 0 only on a SEGMENT, which then has `mem_size` > 0 (C14).
- E7. `content_size` ≤ 2^40 (Appendix A). A MANIFEST's `content_size` is at most 1,048,576 (C12).
- E8. **Memory (C7, G4):**
  - A section other than a SEGMENT has `mem_offset` = 0 and `mem_size` = `content_size`. *(Reading A20: MERKLE included.)*
  - A SEGMENT has `mem_offset` and `mem_size` multiples of 4096, `mem_size` ≥ `content_size`, and `mem_offset + mem_size` without overflow.
- E9. **Integrity:** `integrity` is 0–3.
  - A MAPPABLE section uses 1 or 3 (C8). A MANIFEST uses 0 (C12).
  - A MERKLE section uses 2, and no other kind uses 2 (§4.3, C9). Under 2 the `digest` is all zero (C9).
  - Integrity 3 is allowed only in the mode `nested`, and its `digest` is all zero (C11). *(Reading A15.)*
- E10. **`merkle_index` (C9, C10):**
  - Under integrity 1, a tree with no hash blocks (ONBF §4.6: content of at most 4096 bytes) has `merkle_index` = `0xFFFF_FFFF`.
  - Otherwise, under integrity 1, it names a MERKLE section whose `stored_size` is the tree's hash-block count × 4096 (this document's §5).
  - Under any other integrity, `merkle_index` = `0xFFFF_FFFF`. *(Reading A19.)*
  - Every MERKLE section is named by exactly one section. *(Reading A13: by its `merkle_index`, from anywhere in the table.)*
- E11. Entry bytes 50–51, 56–63 and 96–127 are zero.

**Across the table:**
- T1. There is exactly one MANIFEST (§4.4).
- T2. **SEGMENTs (G4, §6.1):**
  - They appear in ascending memory order: each SEGMENT's `mem_offset` is at least the previous SEGMENT's `mem_offset + mem_size`.
  - In EXE, LIB and KRN, every SEGMENT ends at or below 2^31.
  - EXE and LIB hold 1–16 SEGMENTs. KRN holds at least one. *(Reading A11.)*
- T3. At most one section each of STRINGS, RESOURCES, RELOCS, IMPORTS, EXPORTS, TLS, UNWIND, IMAGE_FS and DEBUG_LINK. Any number of SEGMENT, MERKLE, PAYLOAD, FIRMWARE and DWARF sections, within the other limits. *(Reading A25.)*

**Layout and padding (C1–C3):**
- L1. The first section starts at `align_up(table_end, 4096)`, where `table_end = 128 + 128 × section_count`.
- L2. Each later section starts at `align_up(end of the previous section, a)`. Here `a` is 4096 for a MAPPABLE section and 8 otherwise, and a section's end is `file_offset + stored_size`.
- L3. **A signed image** has `signature_block_offset = align_up(end of the last section, 8)`, and the block ends exactly at the end of the file (C3).
- L4. **An unsigned image** ends exactly at the end of its last section. *(Reading A23.)*
- L5. Every byte between the table's end and the first section, between sections, and between the last section and the signature block is zero (C2).

**Rendered on `ok`:**

```text
structure ok minor=<format_minor> profile=<profile> sections=<section_count> sig_offset=<n> sig_size=<n> content_digest=<hex>
section <i> kind=<n> flags=<n> file_offset=<n> stored_size=<n> content_size=<n> mem_offset=<n> mem_size=<n> compression=<n> integrity=<n> merkle_index=<n> digest=<hex>
```

There is one `section` line per entry, in table order. `kind` and `flags` are decimal, like every integer. `content_digest=` is the header's stored field, not the digest the `digest` stage recomputes.

### 4.2 `digest`: the content digest (§4.5)

- D1. SHA-512 over `header[0..32] ‖ header[112..128] ‖ section table` equals `content_digest`.

Rendered: `digest ok`.

### 4.3 `sigblock`: the signature block (§7.1; signature encodings S1–S3; errata O1, V1, V2)

An unsigned image renders `sigblock none`. Otherwise the block is `file[signature_block_offset ..]`.

- B1. The block is at most 1,048,576 bytes (Appendix A; in the image modes, H6 already holds it). It starts with the 8 bytes `ONBFSIG1`, then a le32 version of 1, then a le32 `entry_count` of 1–8.
- B2. **Each entry** is a le32 `entry_size` followed by one OCBOR-1 map (this document's §4.6, rules O1–O8) of exactly `entry_size` bytes. The entries end exactly at the block's end. *(Reading A10: `entry_size` counts the map, not its own four bytes.)*
- B3. **The entry map's keys:**
  - 1 `role`, 2 `suite`, 3 `key_id`, 4 `chain`, 5 `statement`, 6 `sig_ed25519` and 7 `sig_mldsa` are all present. *(Reading A8.)*
  - Key 8, `log_proof`, is absent. *(Reading A7: "reserved" in v1.)*
  - Every other key is refused: 0, and 9 upward, 1000 and above included. The entry is strict in v1, and an extension of it comes with a format minor version *(errata A31, owner item 406)*. Until TASKS item 191 keys ≥ 1000 were skipped, by the registry's policy.
- B4. **The entry's values:**
  - `role` is 1–6 (S1; errata EX2 adds 6, `origin-boot-program`) and `suite` is 1–2 (S2).
  - `suite` is the one its role requires: 1 for roles 1–3, 2 for roles 4–6 (S2, §7.2; for role 6 errata EX4). *(Reading A17.)*
  - `key_id` is a 32-byte string. `chain` is an array, and it is empty: a non-empty chain is refused (V1).
  - `sig_ed25519` is 64 bytes, and `sig_mldsa` is 3,309 bytes under suite 1 or 4,627 under suite 2.
- B5. **The statement** is a map whose keys are 0–6, all present. Every other key is refused, 1000 and above included *(errata A31, owner item 406)*.
  - `format` = 1; `profile` is 1–8; `content_digest` is a 64-byte string.
  - `id` is non-empty text of printable ASCII, 0x20–0x7E (O1).
  - `version` is text matching SemVer 2.0.0's grammar. *(Reading A6.)*
  - `role` equals the entry's `role`; `claimed_signing_time` is an unsigned integer.
- B6. **Image modes only:** a KRN block has exactly one entry, with role 4 (V2). So a KRN signed in role 6 is refused here.
  - **No other profile is tied to a role by this stage.** An EXE may hold an entry of any role, and an entry of role 6 may stand in any profile but KRN. Which role an image needs is for its verifier to require. Errata EX2 says it for the program: an EXE that the boot loader verifies requires `origin-boot-program`. No verifier is compared here (B7).
- B7. No signature is verified, on either side: that is `origin-crypto`'s work (§13 items 1–2). This stage renders what the block *says*.
- B8. **No two entries share both `role` and `key_id`.** It is checked once every entry has met B2 to B5, and before B6. The same key in another role, or another key in the same role, is another entry. *(Errata A29, owner item 404: an addition, which no clause states.)*

**Rendered on `ok`:**

```text
sigblock ok entries=<entry_count>
entry <i> role=<n> suite=<n> key_id=<hex> profile=<n> content_digest=<hex> id=<hex> version=<hex> signing_time=<n> statement=<sha256(statement bytes)> sig_ed25519=<hex> sig_mldsa=<sha256(sig_mldsa)>
```

The statement bytes are the exact encoded bytes of the value under key 5. There is one `entry` line per entry, in order.

### 4.4 `binding`: the statements bound to the header (§7.1)

An unsigned image renders `binding none`. Otherwise, for every entry of the block:
- N1. The statement's `profile` equals the header's `profile`.
- N2. The statement's `content_digest` equals the header's `content_digest`.

Rendered: `binding ok`.

### 4.5 `integrity`: each section's own digest or Merkle root

Each section, in table order:

| `integrity` | Compression | Check | Rendered |
|---|---|---|---|
| 0 | 0 | SHA-256 of the content equals `digest` | `integrity <i> sha256` |
| 0 or 1 | 1 | none: decompression is out of scope (§6) | `integrity <i> unchecked` |
| 1 | 0 | The Merkle root of ONBF §4.6 over the content (`content_size` bytes; reading A14) equals `digest`. When the tree has hash blocks, the MERKLE section that `merkle_index` names holds exactly those blocks, highest level first (R3). | `integrity <i> merkle levels=<L> blocks=<B>` |
| 2 | 0 | none of its own: checked through the section that names it | `integrity <i> store` |
| 3 | — | none: covered by the parent (C11) | `integrity <i> parent` |

Rendered: `integrity ok`, then one `integrity <i> …` line per section.

### 4.6 `ocbor`: the manifest's encoding (§5, R5)

The MANIFEST section's content, for every profile; in a `manifest-P` mode, the input. The same rules bind the signature block's entry maps and statements, which `sigblock` judges (B2).
- O1. The input is exactly one data item, with nothing after it.
- O2. **Allowed:** major types 0–5 with definite lengths, and the simple values 20, 21 and 22 (`false`, `true`, `null`) in their one-byte form. **Refused:** floats, tags, `undefined`, indefinite lengths, additional-information values 28–31, and two-byte simple values.
- O3. Every integer, length and count uses its shortest form (RFC 8949 §4.2.1).
- O4. Text is valid UTF-8, at most 65,536 bytes. *(Reading A18.)* NFC is not checked: EXE's, KRN's and SYM's text is ASCII by R4 and G1, and the other profiles have no text fields.
- O5. **Map keys** are unsigned integers, in strictly ascending order. This holds for every map, including those inside skipped extension values. *(Reading A9.)*
- O6. **Depth** is at most 16. The outermost container is depth 1, and an empty container still counts (R5).
- O7. Each container holds at most 65,536 items, counting elements in an array and pairs in a map (R5).
- O8. A skipped value (under a key ≥ 1000) must still meet O2–O7, and counts toward the depth and item limits. *(Reading A9.)*
- O9. The manifest is at most 1,048,576 bytes (§5). In the image modes E7 already holds it.

Rendered: `ocbor ok`.

### 4.7 `manifest`: the manifest's schema, then its cross-checks

**The schema (key registry; K1–K3; R4; G1):** the top level is a map whose key 0, `schema`, is 1 (K2).

- **EXE (1)** *(errata EX3)*.
  - Keys 0 to 8 are required. Every other key below 1000 is refused: 9 `tls`, 10 `deps` and 11 `capabilities` as "not supported" (§1), and the rest, 24 and 25 included, as unknown.
  - `build_id`, `toolchain`, `cpu_features`, `cet` and `entry` (keys 1 to 5) are as KRN's, below, with the same checks *(errata EX7)*.
  - `abi` (key 6) is an array of exactly two unsigned integers, each at most 65,535.
  - `image_span` (key 7) is an unsigned integer: not 0, a multiple of 4096, and at most 2^31.
  - `stack` (key 8) is a map with both sub-keys, 0 `reserve` and 1 `commit`, each an unsigned integer:
    - each is not 0, and a multiple of 4096;
    - `commit` is at most `reserve`, and `reserve` at most 2^31;
    - as in `toolchain` and `cet`, another key below 1000 is refused, and keys ≥ 1000 are skipped *(errata EX6)*.
- **KRN (6).**
  - Keys 0, 1, 2, 3, 4, 5 and 24 are required. Every other key below 1000 is refused.
  - `build_id` is 32 bytes and `cpu_features` an unsigned integer with bits 6–63 clear (K3). `entry` is an unsigned integer, and `boot_info_abi` an array of exactly two unsigned integers, each at most 65,535 *(errata A32, owner item 407)*.
  - `toolchain` is a map with all four sub-keys *(reading A2)*:
    - `rustc` and `llvm` are non-empty printable ASCII (R4);
    - `rustc_commit` is exactly 40 lowercase hex digits;
    - `flags_digest` is 32 bytes.
  - `cet` is a map with both sub-keys *(reading A3)*: `shstk` is a boolean, and `ibt` is `false`.
  - In these nested maps, too, other keys below 1000 are refused and keys ≥ 1000 skipped.
- **SYM (8).**
  - Keys 0, 1 and 25 are required, and key 2 is optional, and when present is checked as KRN's. Every other key below 1000 is refused.
  - `dwarf_sections` is an array of two-element arrays `[unsigned integer, text]`, with strictly ascending indices. Each name is one of G1's eleven, and each name appears at most once.
- **LIB, APP, PKG, DRV and SYS (2–5, 7).** Only key 0, and keys ≥ 1000. *(Reading A1, below.)*

**What a reader does not check of an EXE** (errata EX3 gives both to the Loader Service): `abi` against the ABI the running system serves, and `stack` against the process's limits.

**Reading A1: an inconsistency in the key registry, decided by the owner.**
- The registry's "Top-level keys" table lists EXE and LIB under keys 1–5 (and keys 6–23 as reserved for EXE and LIB fields).
- Its "Profile requirements" table gives EXE and LIB only key 0, with no optional keys ("—").
- Both cannot hold. This document reads the second table, so a LIB manifest with key 1 is refused, and so was an EXE's until errata EX3 assigned its schema. The owner decided it so (errata A1, item 385): the second table governs until a profile's schema is assigned.

**Cross-checks (`image` and `nested` only; none in `manifest-P`):**
- X1. EXE and KRN: `build_id` equals SHA-256 over the contents of every SEGMENT, concatenated in table order (key registry, key 1). *(Reading A5; for EXE errata EX5.)*
- X2. EXE and KRN: `entry` lies in `[mem_offset, mem_offset + content_size)` of a SEGMENT with READ and EXECUTE. *(Reading A4: the file-backed bytes, as P3 rules for the ELF input.)*
- X3. SYM: every `dwarf_sections` index names a DWARF section, and every DWARF section is named. *(Reading A26.)*
- X4. EXE: every SEGMENT's `mem_offset + mem_size` is at most `image_span` *(errata EX3)*. `image_span` may be larger than the last SEGMENT's end.

**Rendered on `ok`:**

```text
manifest ok schema=1                                    LIB, APP, PKG, DRV, SYS
manifest ok schema=1 build_id=<hex> rustc=<hex> rustc_commit=<hex> llvm=<hex> flags_digest=<hex> cpu_features=<n> shstk=<0|1> ibt=0 entry=<n> abi=<major>,<minor> image_span=<n> stack_reserve=<n> stack_commit=<n>    EXE
manifest ok schema=1 build_id=<hex> rustc=<hex> rustc_commit=<hex> llvm=<hex> flags_digest=<hex> cpu_features=<n> shstk=<0|1> ibt=0 entry=<n> boot_info_abi=<major>,<minor>    KRN
manifest ok schema=1 build_id=<hex> toolchain=none      SYM without key 2
manifest ok schema=1 build_id=<hex> rustc=<hex> rustc_commit=<hex> llvm=<hex> flags_digest=<hex>    SYM with key 2
dwarf <index> <name as hex>                             SYM: one line per pair, in order
```

Extension keys (≥ 1000) are not rendered, on either side.

### 4.8 `relocs`: the RELOCS section's content (§6.1; errata P5, P7)

Without a RELOCS section, the line is `relocs none`. With a compressed RELOCS section, it is `relocs unchecked`.

ONBF names the encoding only as "RELR-style": "an address word followed by bitmap words that cover the next 63 slots" (§6.1), in "the greedy SHT_RELR encoding" (P7). Errata A24 (owner items 400 and 426) decides what ONBF does not state, with P5 and P7 binding readers. Item 426 words A24's greedy example as R5's rule below:

- R1. The content is a sequence of le64 words, so `content_size` is a multiple of 8.
- R2. **Words.** A word with bit 0 clear is an *address*: a slot at that RVA. The next base is the address + 8. A word with bit 0 set is a *bitmap*: each set bit `k` of 1–63 is a slot at `base + 8 × (k − 1)`, and the next base is `base + 8 × 63`. The first word is an address.
- R3. **Address words** are multiples of 8. All arithmetic is checked; an overflow is refused.
- R4. **Slots strictly ascend** (P5). An address word after the first is at least the running base.
- R5. **Greedy (P7),** after an address word or a bitmap word alike, as ruled for TASKS item 191 (Q2) and as A24 words it since owner item 426. With R4 this accepts exactly the greedy encoder's output:
  - No bitmap word is empty (exactly 1).
  - An address word after the first is at least the running base + 8 × 63, so that no bitmap could have covered it.
- R6. **Targets (§6.1; errata A24, owner items 400 and 426).** Every slot's eight bytes lie inside the file-backed bytes, `[mem_offset, mem_offset + content_size)`, of one SEGMENT with WRITE (RW, with or without RELRO), as A4 reads `entry`. A slot in the zero-filled tail up to `mem_size`, or one crossing `content_size`, is refused. Its 8-byte alignment follows from R2 and R3. Until TASKS item 191 the tail was allowed.

Rendered: `relocs ok slots=<count> slots_sha256=<sha256 of every slot RVA as le64, in ascending order>`.

## 5. The modes `merkle`, `manifest-P` and `sigblock`

**`merkle`:** the input is a section's content, `n` bytes, and the stage computes ONBF §4.6's tree over it.

- `d = ceil(n / 4096)` data blocks, with no data block for `n = 0`. At most one data block means no hash blocks and `levels` = 0. Otherwise, each level packs the previous level's hashes 128 to a block, until one hash is left. `levels` is the number of hash-block levels (G3), and `blocks` their total.
- Leaves are `SHA-256(0x00 ‖ le64(i) ‖ block_i)`. Nodes are `SHA-256(0x01 ‖ le8(L) ‖ le64(j) ‖ hash_block_j)`, with L the level being produced (G2). Padding is hashed as part of each full block (R2).
- The root is `SHA-256("ONBF-MERKLE-1" ‖ le64(n) ‖ le8(levels) ‖ top)` (R1). For empty content, `top` is 32 zero bytes.
- The store is every hash block, highest level first, ascending within a level (R3).

Rendered: `merkle ok content_size=<n> levels=<L> blocks=<B> root=<hex> store_sha256=<sha256(store), or - when B = 0>`.

**`manifest-P`:** this document's §4.6, then its §4.7 without the cross-checks.

**`sigblock`:** this document's §4.3 without B6, the only stage rendered.

## 6. Out of scope, on both sides

- Ed25519 and ML-DSA verification, trust stores and certificate chains, beyond V1's refusal of a non-empty chain.
- zstd: the integrity of compressed sections, and so the decompression-bomb case.
- NFC normalization.
- The contents of IMAGE_FS, PAYLOAD (beyond its rendering as an input in `nested` mode), IMPORTS, EXPORTS, TLS, UNWIND, DEBUG_LINK, STRINGS, RESOURCES, FIRMWARE and DWARF, which the specification gives no byte layout.
- What belongs to a caller's policy: developer mode, trusted time, which `boot_info_abi` major a loader provides, and the key `id` of V3.

## 7. The corpus files

- Every committed corpus file is listed in `tests/onbf-nversion/corpus/INDEX`, one per line, as `<mode> <path relative to corpus/>`, sorted by path.
- **Generated Merkle inputs.** `tests/onbf-nversion/corpus/merkle-generated` lists sizes `n`, one per line. For each, the comparator generates one input in the mode `merkle`, "content n": byte `i` is `(i + n) mod 251`, for `i` from 0 to `n − 1`. The other Merkle inputs are committed files, listed in `INDEX`.
- The comparator also reads the fuzz seeds:
  - `tests/fuzz/seeds/onbf_image` as `image`;
  - `tests/fuzz/seeds/loader_place` as `image`;
  - `tests/fuzz/seeds/ocbor` as `manifest-6`;
  - `tests/fuzz/seeds/signature` as `sigblock`.
- It also reads the images `cargo xtask build` writes, and it generates its mutation sweeps from all of these at run time.

## 8. Readings this document applies

Each is a place where the specification leaves room. The owner decided the open ones for ONBF v1.0 on 2026-11-28 (decision items 385 to 407; `docs/spec/ONBF-errata.md`). A33 to A36 were found by TASKS item 241 in the program profile's text: errata EX4 to EX6 decide the first three (owner item 452), and EX7 records the fourth, which K1 settles. The errata record A14–A20, A23 and A26 as already settled by the clauses they name, and those were not put to the owner. `onbf-second` follows each. `tests/onbf-nversion/READINGS.md` gives each, A1 to A36, with the clause it comes from, the reading applied, and where the decision differs from it.
