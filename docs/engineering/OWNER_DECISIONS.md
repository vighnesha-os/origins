# Open owner decisions

| | |
|---|---|
| As of | 2026-11-10 for items 71–160, 2026-11-11 for items 161 to 190, 2026-11-12 for items 191 to 246 and 252 to 270, 2026-11-13 for items 247 to 251 and 271 to 293, 2026-11-14 for items 294 to 312, 2026-11-15 for items 313 and 314, 2026-11-19 for items 315 and 316, and 2026-11-20 for items 317 to 341. Items up to 70: 2026-11-09, after the pre-merge review. |
| Checked against | Items 1–70: CLAUDE.md v7.1, item by item. That check changed the first version of this sheet. Items 71–97: v7.2, and the 7.3 revision they produced. Items 98–105: as their sections say. Items 106–123: v7.3 and every accepted ADR, in the design review that put them, and the 7.4 revision they produced. Items 124–141: v7.4 and ADR-0001 to ADR-0015 as they stand on the records branch, by the task that put them (TASKS item 19a). Items 145–151: v7.4, the accepted ADRs and NIST's SP 800-90A, 90B and 90C, by the task that put them (TASKS item 18a). Items 152–154: ADR-0017 and ADR-0013, by the task that built ADR-0017's first half (TASKS item 19b) and the session that keeps the review batch. Item 161: items 70 and 106. Items 142–144, 155–160, 162–164, 166 and 188: as their sections say. Items 165 and 168: your own text for CLAUDE.md §1, in its second and third versions, read against the whole of revision 7.5 and the ADRs each change names; the check and the list of changes are `ROLES_CHECK_2026-11-11.md`. Item 167: items 70 and 113 and CLAUDE.md §78 and §80, by the session that keeps the second step-3 batch. Item 189: proposal 11 of `ROLES_CHECK_2026-11-11.md`. Items 169–187 and 190: as their sections say. Items 191–196: CLAUDE.md 7.6's §1, by TASKS item 35's session, with one rule added to item 191 by the coordinating session. Items 197–220: CLAUDE.md 7.6, the accepted ADRs and `docs/spec/OIDL.md`, by the session that wrote step 4's ledger, and again by the coordinating session against ADR-0005 A6, ADR-0011 N8 and the system threat model. Items 221–223: items 191–196 and the matrix as built, by the coordinating session, which ran its gate. Items 224–234: the bare-metal plan's sources, as its ledger records them, and four of its statements about the code, checked by the coordinating session. Item 235: the rental tool at `70e596d`, read in full by the coordinating session, whose own run of its offline tests passed. Item 236: rental A's findings (`docs/research/2026-11-12-rental-a-findings.md`, point 6). Item 237: OIDL §13 and the lock of `origin.kernel` 0.7, by the session that built S4-0 and by the coordinating session. Items 238–246: CLAUDE.md 7.6 and ADR-0001 to ADR-0017 as they stand on `main` at `04ec842`, by the architecture-review session, which wrote them. Items 252–263: CLAUDE.md 7.6 and the requirements matrix only, by the coordinating session; it had not then read the accepted ADRs in full. Items 264–268: CLAUDE.md 7.6, ADR-0001 to ADR-0018, the four threat models and the specifications, read in full by the same session (`DESIGN_READ_2026-11-12.md`). Items 269 and 270: each proposed row's scope in the matrix, and the texts of ADR-0011 N13 and ADR-0013, by the coordinating session and by the session that wrote the roadmap. Items 271–275: CLAUDE.md 7.6 §10, §11, §17, §42, §53, §60, §75 and §80; ADR-0005 P4, P6, P10, P12, B2 and Amendment 8; ADR-0011 Amendment 2; OIDL §10's register decoding; ONBF §6.1 and ONBF-R9; ADR-0018 V3; decision item 32; the matrix's README. Every accepted ADR and the specifications had been read in full the day before (`DESIGN_READ_2026-11-12.md`) and were searched again for the psABI and for extending an argument; they were not read again in full. Items 276 and 277: `docs/ROADMAP.md`'s M6 and its gate; matrix rows A05-H1 and A11-L13; OIDL §3, §4.2 and §10's register decoding; ADR-0011 Amendment 3; and the generator's rule and the kernel's decoder as task S4-2's session and the independent review of its build half each read them at `ac22d57`, a commit that is on no pushed branch. Items 278 and 279: CLAUDE.md 7.7 §1, §8 to §15 and §79; decision items 70 and 106; the official stable channel's manifest and the release notes of Rust 1.100.0, read on 2026-11-13; and `rust-toolchain.toml`, `.cargo/config.toml` and the build tool's reading of Cargo's build directory as they stand on `main` at `c05797c`. Items 280 and 281: ADR-0017 Z2, Z10, question 6 (item 129) and Amendment 1; CLAUDE.md §2, §12, §14 and §15; issue 162235 of `rust-lang/rust`, read on 2026-11-13; and the upgrade task's first build with the pin at 1.100.0, reported by its session and not run by the coordinating session. Items 295 to 299: CLAUDE.md 7.8 §1, §48 to §52, §68, §70 and §82; ADR-0011 in full and ADR-0014 S1, S4 and S7; and the host tools at `main` `f3d051e` (`onbf-pack`'s library and command line, `onbf-sign`, `oidl`'s command line, and how `xtask` runs them). Item 300: TASKS item 60's contract, and how `xtask`'s `boot-matrix` and `exclusive` start programs at `e6fd12c`. Items 301 to 307: ACPI 6.6's outline (the owner's copy, its bookmarks read on 2026-11-14); CLAUDE.md 7.9's header, §1's roles 7 and 8, §3 to §5, §17, §19, §67 and §74; ADR-0001 D2, ADR-0011 N6 and ADR-0014 S7; and the kernel's ACPI code in `land/s4-part2` at `e6fd12c`. Item 308: ADR-0013 R8, and the independent review of TASKS item 58 (finding F9) with the task's `oversubscribed` allowance at `0c8e34e`. Item 309: ADR-0019's T5; TASKS item 63's research ledger at `35289b8` (sources M1 and S1 §5.7, and what QEMU 11.1.3's DSDT asks) and its contract. Item 310: the independent review of TASKS item 60 (findings F6 and F12) and its gate's `SELF_RUNS` at `9e401e6`. Item 311: the fifth batch's `cargo xtask check` failure at `d285703`, as the keeper reported it, and TASKS item 58's three commands. Item 312: TASKS item 62's report that its step 5, merged with the fifth batch, failed `host-tools-gate` on `boot_acpi`. Item 313: TASKS item 59's three `boot-matrix` runs on `c9ed045`, TASKS item 58's session's reading of them (stalled shootdowns, `tlb::WAIT_SECONDS`), and TASKS item 67's `settle`. Item 314: TASKS item 69's session's reading of `bootproof.rs`'s Refuse rows and `kernel.rs`'s `stop_if_refused` on `land/batch-6` at `f933e415`, and the stacks proof's leak check there, checked by the coordinating session. Item 315: TASKS item 64's ledger (gap G10) and TASKS item 72's run of rental A's firmware with each answer. Item 316: TASKS item 66's contract and evidence (its finding F1), ADR-0013 Amendment 3's text, and TASKS item 73's line. Item 317: CLAUDE.md 7.9 (§13, §19, §58, §62, §69, §74) and ADR-0010, ADR-0002 B4 and ADR-0004, by the coordinating session, against rental B's findings. Items 318 to 341: CLAUDE.md 7.9 (§1's roles 3 to 6, 16, 23, 33, 35 and 53, and its engineering requirements; §2, §3, §16, §18, §24 to §27, §30, §48, §53, §58, §61, §66, §67, §73, §74 and §83; final rules 6 to 9), and the ADRs ADR-0020 builds on, in the parts its "Builds on" row names: ADR-0003 K6 and K7, ADR-0005 P8, P9 and P11, ADR-0008 and its Amendment 1, ADR-0009 Amendment 1, ADR-0011 N6 and L4, ADR-0012, ADR-0013 and its Amendment 2, ADR-0017 Z3 and Z5, ADR-0018 and ADR-0019; by TASKS item 90's session, which wrote them against the kernel on `land/batch-8` at `fa88211a`, and by the coordinating session, which ruled on the outline and put them. TASKS item 90's session did not read the other accepted ADRs again in full for these items. |
| Evidence | Everything below is proven under QEMU only. Origin's loader has run on one rented physical server, rental B on 2026-11-20 (three boots, bench evidence only, item 233); the kernel is not shown to have run there (CLAUDE.md §74). Rental A (items 224–235) read a rented server with the provider's own Linux. |
| Answered | 2026-11-08: items 1–29. 2026-11-09: items 30–70. 2026-11-10: items 71–160 (item 97 delegated to Claude). 2026-11-11: items 161 to 190 (item 168 delegated to Claude). 2026-11-12: items 191 to 246 and 252 to 270. 2026-11-13: items 247 to 251 and 271 to 293. 2026-11-14: items 294 to 312. 2026-11-15: items 313 and 314. 2026-11-19: items 315 and 316. 2026-11-20: items 317 to 341. |
| Still open | Item 168's changes to your text are Claude's, and you have not read them. Buying machines is off for now (ADR-0009's update of 2026-11-09). TASKS item 63 asks you for ACPI 6.6's errata page from uefi.org, which refuses automated reading, or word that there is none. Items 77 and 79 leave you two things to do, and items 106 and 122 two more (see their sections). Item 121's is done: you signed off the first similarity check on 2026-11-19. |

The recommendations are Claude's. The decisions are yours (CLAUDE.md §18, §84).

## What has to happen first

CLAUDE.md requires these of the three Proposed ADRs. An ADR can be marked Accepted only once the steps that apply to it are done. Steps A–D are done.

| Step | What | Rule | Applies to |
|---|---|---|---|
| A, **done** | Trade-offs and migration consequences added to all three ADRs, and alternatives to ADR-0006. | §18 | ADR-0006, 0007, 0008 |
| B, **done** | [The OriginFS ledger](../research/2026-11-08-originfs-design.md). **The layout cannot grow into §40:** its inode is full, its block pointers hold only an address, and its inode table cannot move. | §16, §40 | ADR-0006 |
| C, **done** | [The IOMMU threat model](THREAT_MODEL_IOMMU.md): 24 threats, 9 still open. Early-boot DMA and failing open are the most serious. | §58 | ADR-0007 |
| D, **done** | [Every VT-d encoding is checked against Rev 5.20](../research/2026-11-08-vt-d-iommu.md), which answers item 7. Both AMD manuals are byte-identical to AMD's own copies (item 23). | §3, §16 | Items 10–12 |

IOMMU overhead has never been measured (rule 21). QEMU's numbers would mean little, so that waits for hardware (item 24). It does not hold up acceptance.

## OriginFS on-disk format (ADR-0006): blocks mounting any filesystem

| # | Question | Recommendation | Why |
|---|---|---|---|
| 1, answered | A classic inode layout for v0, read-only? | **Accept, as a bring-up format that never ships in an approved release** (new decision F7) | v0 cannot become the §40 filesystem, so it should only prove the read path. Rule 39 would otherwise require a migration path from it. |
| 2, answered | 4 KiB blocks and a file limit of about 2 MiB? | **Accept for v0** | 4 KiB matches the page cache. The limit falls short of §40's large files, so it only works for a format that never ships. |
| 3, answered | Defer writes, journalling and crash consistency? | **Accept** | A read-only format needs no write path. Writing belongs to a successor format with its own ADR (§41). |
| 4, answered | Reserve space now for per-block Merkle integrity? | **No** | §40's integrity belongs to the successor. v0's pointers have no room for it, and reserved space would never be used. |

## IOMMU (ADR-0007): built, boot-proven and Accepted

| # | Question | Recommendation | Why |
|---|---|---|---|
| 5, answered | Default-deny, one domain per device? | **Accept** | §58's DMA protection; §47's third-party drivers depend on this confinement. |
| 6, answered | DMA addresses from a 1–2 GiB window, never physical addresses? | **Accept** | A translation failure can't pass unnoticed, and it can change later without an ABI break. Addresses aren't reused yet, which must be fixed before any driver maps memory per request. |
| 7, answered | Legacy translation mode now, scalable mode later? | **Accept** | Rev 5.20 still defines legacy mode, with no deprecation notice. It needs second-stage translation: a newer unit that reports `SSTS` clear has none, and the kernel refuses it (T6). Hardware must confirm this (§74). |
| 8, answered | Refuse devices that need firmware-reserved memory (RMRR) until identity maps exist? | **Accept, with a deadline** | It fails closed. USB controllers and integrated graphics commonly need RMRRs, so identity maps must land before real hardware. |
| 9, answered | With no IOMMU present, refuse bus mastering for external and hot-plugged devices? | **Yes** | §32 asks for external-device authorization. An IOMMU should also be part of the declared hardware scope (item 24). |
| 10, answered | AMD-Vi: blocking device table entries, one interrupt table per device? | **Accept** | The same posture as VT-d, and item 23 confirmed the encodings come from AMD's own text. |
| 11, answered | Allow two QEMU gaps in the AMD-Vi proofs (fault address 0, no record of a blocked interrupt)? | **Accept as QEMU limits** | Hardware qualification must check both (§74). The address bug is fixed after QEMU 11.1, so that check can tighten on upgrade. |
| 12, answered | Refuse devices that an IVMD names, as for RMRRs? | **Accept** | Same reasoning and deadline as item 8. |
| 25, answered | Rev 5.20 lets firmware ask the OS not to use DMA remapping (`DMA_REMAP_OPT_OUT`) or x2APIC (`X2APIC_OPT_OUT`). Honour them? | **No: report them and carry on** (what the kernel does today) | §58 requires DMA protection, and the kernel depends on x2APIC. A platform that truly needs either is outside the declared hardware scope (§76). |

**A dated note under item 9, 2026-12-11: a machine whose VT-d translates but does not remap interrupts (TASKS items 287 and 311; finding A-3; `SECURITY_FINDINGS.md` SF-20).** The Founder session decided it under item 440, accepting the Chief Security Architect's proposal: options (a2) and (b2), the IRREQ requirement and conditions RM1 to RM7.
- **Remapping off is handled as this item handles a machine with no IOMMU.** Internal devices bind, and their DMA stays confined. External and hot-plugged devices are refused bus mastering. That is built with M10's external-device authorization (RM5), and until then the records say that no external device binds. The boot names the machine as outside the declared hardware scope and gives the reason, as ADR-0009 Amendment 1's report does. It still boots.
- **One mode per machine.** Remapping is on in every unit or in none, so a machine with a unit that cannot remap no longer loses interrupts silently.
- **IRREQ is read.** A unit that reports it but cannot remap fails the IOMMU, loudly.
- **The residual is accepted by name (RM7).** On such a machine, an internal device with hostile firmware can raise any vector, NMI or INIT on any processor. No support claim rests on such a machine.
- **Why it was the Founder session's to decide.** It does not narrow CLAUDE.md §32: remapping is used wherever the firmware and the hardware give it, and a machine without it is outside the declared scope, as item 25 treats the firmware's opt-outs. Options (a1), (a3), (a4) and (b3) were rejected; refusing MSI alone protects nothing, since without remapping a device's write to the interrupt range is an interrupt (VT-d §3.15).
- **Where it goes.** Lane A builds RM1 to RM4 and RM6's code side after the alpha, after TASKS items 305 and 308. CI and the alpha boot with `intremap=on`, so AC-11 and the alpha are unchanged.
- You may overturn it. No person has reviewed this note.

## CPU indexes (ADR-0008): built and boot-proven

| # | Question | Recommendation | Why |
|---|---|---|---|
| 13, answered | Dense indexes in MADT order, with `CpuIndex` the only per-CPU array index? | **Accept** | The type makes mixing up an APIC ID and an index a compile error. |
| 14, answered | Keep 64 static per-CPU slots for now? | **Keep for now** | Move to sizing at discovery with the scheduling work (TASKS item 4), before any machine with more than 64 logical CPUs enters the declared scope. |
| 15, answered | Add `boot-x2apic` to `boot-matrix`? | **Yes** | About 40 s on a two-minute gate. Today's merges changed the code it guards. |
| 16, answered | Park a silent AP with INIT and drill it on every boot? Per-AP trampoline data too? | **Accept parking; per-AP data later** | Parking closes the hazard it was built for. Per-AP data belongs with parallel start-up. |

## Signature format (ONBF errata O1)

| # | Question | Recommendation | Why |
|---|---|---|---|
| 17, answered | A signature statement's `id` must be NFC, but the parser has no Unicode tables. Restrict it to ASCII, or add tables? | **Restrict to ASCII** | The same call as errata R4. This parser runs before any signature is checked, so it should stay small (§13). An `id` is a machine identifier; display names belong in localized metadata (§45, §51). |

## Downloads

| # | Question | Recommendation | Why |
|---|---|---|---|
| 18, answered | Intel VT-d Rev 5.20 PDF (D51397-019, intel.com, 12.8 MB)? | **Approved; downloaded 2026-11-08**, outside the repository | §16 wants this text before implementation. Every encoding has now been checked against it: seven corrections, none affecting a boot proof. |
| 19, answered | NIST ACVP vectors (ML-DSA, SHA-2/3), the FIPS 204 errata sheet, Wycheproof (Ed25519)? | **Approved; fetched 2026-11-08**, after each file's name, source and size were confirmed with the owner | §59 requires known-answer tests and independent validation. Host-only test data. The applicable vectors are committed under `security/crypto/tests/vectors/` with the upstream notices; sources and hashes are in `SOURCE_PROVENANCE.md`. |
| 145, answered | Six files from NIST for the kernel's random-number generator (TASKS 18a, ADR-0016)? To read: SP 800-90A Rev. 1 (2,417,007 bytes), SP 800-90B (1,043,696) and its errata sheet (107,606), SP 800-90C (10,056,754) and FIPS 198-1 (129,454), from nvlpubs.nist.gov and csrc.nist.gov. To convert and commit: the ACVP vectors for HMAC_DRBG, `hmacDRBG-1.0/internalProjection.json` (1,160,048 bytes), from github.com/usnistgov/ACVP-Server at commit `975de31`, the release item 19's vectors are pinned to. | **Approved 2026-11-10: "Approve all six"**, after each file's name, source and size had been put to you; your words reached the generator's session through the coordinating session. The vector file was fetched after that and checked against the hash GitHub lists; its SHA2-512 vectors are committed under `security/crypto/tests/vectors/acvp/` with NIST's notice. The five documents had already been read in memory, with no file written, before your answer reached the session; they are not in the repository. Two copies of SP 800-90A that the fetch tool had saved unasked were deleted unopened | §16 wants the standards' text before a design is accepted, and §59 known-answer tests. Host-only test data. Sizes, hashes and the pages read are in `docs/research/2026-11-10-kernel-random-numbers.md`; the vectors' provenance is in `SOURCE_PROVENANCE.md`, "HMAC-SHA-512 and HMAC_DRBG". The number 145 leaves 142 to 144 to the branches that use them |
| 20, answered | The `loom` crate as a host-only dev-dependency? | **Approved; added 2026-11-08** after its version, licence, transitive crates and sizes were stated and accepted (`SOURCE_PROVENANCE.md`, "Loom models") | §73 names Loom, and it never reaches the shipping runtime (§5): `cargo xtask check` now fails if a third-party crate enters a shipping crate's dependencies or `Cargo.lock` changes without approval. |

## Only you can do these

| # | Question | Recommendation | Why |
|---|---|---|---|
| 21, answered | The project licence? | **MIT OR Apache-2.0** (your choice, 2026-11-08) | `LICENSE-MIT` and `LICENSE-APACHE` are in the repository. The repository stays public. Much of this code is AI-written, and how copyright applies to that is unsettled, so take legal advice if it matters commercially. |
| 22, answered | Push this branch and open a PR against PR #1's branch? | **Yes, after merging the finished side work** (your choice, 2026-11-08) | Signed boot and the crypto vectors are merged here. The clock and scheduler proof fixes followed on your word, after the PR opened, and the early console and the wait-queue and timer fixes on 2026-11-09. M4, Loom and early-boot DMA stay on their own branches: they were not finished when you chose this, and each needs your word to merge. A PR is review, not a merge (§80). |
| 23, answered | Compare two AMD manuals with AMD's own copies? | **Byte-identical** (done by Claude at your request, 2026-11-08) | §3 requires legitimate specifications and §16 a confirmed revision. AMD's portal serves 48882 Rev 3.11 (released 2026-04-08, 7,705,637 bytes) and 24594 Rev 3.39 (released 2026-10-28, 16,226,519 bytes). Both have the SHA-256 of the mirror copies that were read: `f7c375a15db5ed63de760356867211063d164a2ed59f2d38613daec95894ce22` and `b598514b19f204d973040d9867a7ffc48c949009a8b3dc86b20c9188e721ee45`. They were hashed in memory, and no PDF was saved. |
| 24, answered | Which 2026+ Intel and AMD machines are the declared targets, and what physical x86 test hardware? | **[ADR-0009](../adr/ADR-0009-hardware-targets.md), decided by Claude at your request (2026-11-08).** A platform counts if the vendor launched its generation in 2026 or later. First machines: #2 (ASRock iBOX-358H, Intel), then #5 (Lenovo M75q Gen 6, AMD). **Nothing is bought; that is yours.** | §74 requires multiple Intel and AMD models, with SMT, hybrid and NUMA variations, and §76 a declared scope. CET shadow stacks, hybrid cores and real IOMMU behaviour cannot be shown under QEMU, and this Mac can't run x86 natively. |

## What the answers changed (2026-11-08)

- ADR-0006 and ADR-0008 are Accepted. ADR-0007 recorded the answers to its questions 1–5 and 9, and was Accepted later the same day (below).
- Item 15: `boot-matrix` ends with `boot-x2apic`.
- Item 17: a statement's `id` must be printable ASCII; errata O1 is closed.
- Item 18: the VT-d PDF is downloaded, outside the repository because it is Intel's document.
- Item 23: both AMD manuals match AMD's own copies, so items 10–12 are ready to answer.
- Item 24: ADR-0009 records the hardware scope and the first machines.
- Items 10–12: ADR-0007 is Accepted.

## New since this sheet was written

| # | Question | Recommendation | Why |
|---|---|---|---|
| 26, answered | Errata V1–V6 and open gaps O2–O5 from the signed-boot work, and OpenSSL 3.5+ as the host signing tool (`docs/spec/ONBF-errata.md`, `docs/research/2026-11-08-krn-signature-verification.md`) | **V1–V6 accepted. O2: `origin/onbf/1/okc`. O3: check against signed time. O4: exact IDs only. O5: bare public keys. Host signing: original Rust (`onbf-sign`), not OpenSSL. Zeroization: best effort for host development keys** (your choices, 2026-11-08, in the signed-boot session) | Certificate chains are now specified and wait for the SYS profile's signed time. Release keys belong in an HSM (§60). O1 was already answered as item 17. |

**Also found by the same check, not decisions for now:** ADR-0002, ADR-0004 and ADR-0005, already Accepted, have no migration consequences either (§18). The system-call boundary M4 is building has no threat model yet (§58).

## Early console (ADR-0010): built, boot-proven, Accepted and merged

ADR-0009 H6 asked for a console that does not depend on a 16550 at `0x3F8`. The kernel has it since the merge of 2026-11-09, proven under QEMU only: every kernel line drawn on the UEFI framebuffer, the UART taken from the ACPI SPCR when firmware names one, 0x3F8 as the fallback, and a boot that goes on with neither. Evidence: `docs/adr/ADR-0010-early-console.md`, `docs/engineering/SOURCE_PROVENANCE.md`, "The early console".

| # | Question | Recommendation | Why |
|---|---|---|---|
| 27, answered | Boot info 0.4: the framebuffer appended as 48 bytes (`Framebuffer`, E1) | **Accepted by the owner, 2026-11-08** | This is the §84 ABI decision for this work. It adds one field group, with no compatibility promise at major 0, and matches ADR-0002 B4 (the loader translates firmware structures). Alternatives and trade-offs are in the ADR |
| 28, answered | The framebuffer mapped uncached in the first 2 GiB of the MMIO window, by the loader, and kept at that address by the kernel (E2) | **Accepted by the owner, 2026-11-08** | Draws from the first kernel line and across the page-table switch. ADR-0004's layout keeps MMIO out of the direct map; drivers' MMIO now starts 2 GiB higher |
| 29, answered | The UART: COM1 until the ACPI tables can be read, then the SPCR's UART with earlier output replayed; 0x3F8 only when firmware gives nothing better (E4) | **Accepted by the owner, 2026-11-08** | A hang before the tables are readable still shows on the screen and on COM1; once firmware names a UART, COM1 is not used |
| 52, answered | ADR-0010 Amendment 1: each line to the UART first, then drawn at most 256 pixels per interrupts-off section, instead of E3's screen first | **Accepted by the owner, 2026-11-09** | The UART is the log of last resort and no longer waits behind pixels. Under KVM on an AMD EPYC 9V74 a section holds interrupts off for about 24 µs; a whole line took 4.3 to 4.6 ms on a different EPYC model. No real machine has been measured |
| 53, answered | ADR-0010 Amendment 2: the UART sent at most 16 bytes (one FIFO load) per interrupts-off section, the wait for the wire between sections; a line from an interrupt handler leaves with the next writer or report | **Accepted by the owner, 2026-11-09** | At most 17 register accesses with interrupts off, whatever the line speed, against about 8.7 ms per 100 bytes at 115 200 baud. What a section costs on a real UART is not measured yet; the kernel prints it on every boot |

## From the pre-merge review (2026-11-09)

| # | Question | Recommendation | Why |
|---|---|---|---|
| 30, answered | ADR-0007 question 10: clear bus mastering on every function at enumeration (I12), bridges included, and leave an AMD IOMMU's own function alone until hardware shows what it needs? | **Accepted by the owner, 2026-11-09** | §32 and §58. It is built and boot-proven, and it merged on your word. It may stop firmware-owned controllers (USB legacy, a firmware framebuffer) until drivers or exceptions exist, which hardware must settle (§74). |
| 31, answered | The Loom download went beyond what you approved: 26 crate files and 3.36 MiB, against the 24 and 3.09 MiB you were told, and `memchr` and `aho-corasick` were said not to be fetched | **Accepted by the owner, 2026-11-09** | §5. All are host-only and no shipping crate reaches them, and since the review they sit outside the kernel's workspace. The record should match what happened. |
| 32, answered | Add CI: a GitHub workflow running `cargo xtask check` and the boot tests on every pull request? | **Yes: the owner's decision, 2026-11-09** | §8 and §82 put CI in M0, and until then every gate depended on one Mac. §80 forbids silent external costs, so it needed the owner's word. It uses only GitHub's standard runners, free for this public repository. Built in `.github/workflows/ci.yml`, with the boots on a real processor through KVM as well as on QEMU's software CPU. A trial branch first booted the kernel on a real AMD EPYC on those runners (`docs/research/2026-11-09-testing-without-buying-hardware.md`) and showed costs QEMU's software CPU had hidden. |

## The native SDK (ADR-0011): Accepted 2026-11-09, nothing built

Every recommendation below was checked against the whole of CLAUDE.md. The sections each one touches are in the ADR's `Requires` row and in its decisions.

| # | Question | Recommendation | Why |
|---|---|---|---|
| 33, answered | Command-line tools, the shell, the terminal and the recovery console are SDK clients with no private doors (N1, N2)? | **Yes** | Goes further than §48 and §70, which bind only the GUI. Removes shell injection and text-format coupling, and gives permissions and versioning one home (P3, rules 10–12). |
| 34, answered | Stable promises per capability, with every module having a typed interface, rather than a stable SDK per module (N3, N4)? | **Yes** | A stable promise on every internal module freezes what must change (§7, P8) and multiplies versioned units against one release identity (§62, §63). |
| 35, answered | The Framekernel's privileged crate first, with every other kernel crate `forbid(unsafe_code)` (N6, N14)? | **Yes**, and it delays M5 and M6 work | ADR-0001's security argument depends on it, and the review found it does not exist (rule 5). It is the kernel's part of your SDK direction. |
| 36, answered | A small original interface language (N7)? | **Yes** | One source of truth for Rust, C, IPC, the kernel's calls and documentation (§42, §49). Adopting one would put third-party generated code in the runtime (§3, §5). |
| 37, answered | Kernel-stamped caller identity on every channel message (N9, an ADR-0005 amendment)? | **Yes** | §30 and §48 require authenticated IPC, and a capability says what may be done, not who asked. |
| 38, answered | Each system-call number accepted only from its own address in `origin.core` (N5)? | **Yes** | Enforces §42's private door. It is hardening, not authorization (§58). |
| 39, answered | If accepted, will you amend CLAUDE.md §48 and §70 to say this? | **Yes, with Claude drafting the wording and the owner approving it before it goes in (2026-11-09)** | The owner approved the wording the same day; it is CLAUDE.md revision 7.2, and 7.1 is kept at `docs/engineering/CLAUDE-v7.1.md`. |

## The interface language (OIDL): accepted 2026-11-09, as recommended

The specification is `docs/spec/OIDL.md`, accepted by the owner on 2026-11-09. The generator and the first definition exist and are host-tested; the kernel does not use the output yet. Each question is answered there, in §19, with its reasoning and the sections of CLAUDE.md it was checked against. Summary:

| # | Question | Recommendation |
|---|---|---|
| 40 (Q1), answered | Accept wire format revision 1 as specified (§7)? | **Accept** |
| 41 (Q2), answered | Handles in the body as a slot equal to the handle's position? | **Accept** |
| 42 (Q3), answered | A hello on every connection, negotiating the minor (§7.7)? | **Accept** |
| 43 (Q4), answered | Exact size at the negotiated minor, refusing unknown trailing bytes? | **Exact** |
| 44 (Q5), answered | A library whose version is already in `origin-version.toml` names that key? | **Accept** |
| 45 (Q6), answered | A named `capability` per library and `requires` mandatory on every method? | **Accept** |
| 46 (Q7), answered | A method's errors frozen for the whole major? | **Accept** |
| 47 (Q8), answered | Have `channel_read` report each handle's type and rights, with ADR-0005 B1? | **Accept, with B1** |
| 48 (Q9), answered | A `string` is valid UTF-8 with no NUL? | **Accept** |
| 49 (Q10), answered | C symbols are `<library>_<method>`, with no special case for the kernel? | **Accept** |
| 50 (Q11), answered | Keep `event_create` and `object_signal` as `@reserved`? | **Keep them** |
| 51 (Q12), answered | A type from another library is read with all its members known, because only the interface's own library is negotiated? | **Accept** |

## The monotonic clock (ADR-0012): built, boot-proven, Accepted 2026-11-09

CI caught one processor's TSC stepping back by 16 ticks on an EPYC 9V45 under KVM. Neither Intel nor AMD promises that two processors' counters agree, so the kernel now makes that promise itself, with a floor every read passes through. Proven under QEMU only (§74).

| # | Question | Recommendation | Why |
|---|---|---|---|
| 54, answered | Accept ADR-0012: the monotonic clock never goes backwards, whatever the processors' TSCs say (C1), through a floor on every read, always on (C2); a machine without an invariant TSC keeps order but not rate (C3); `IA32_TSC_ADJUST` unused until a physical machine shows a constant offset (C5)? | **Accepted by the owner, 2026-11-09** ("Accept both", answering "Accept ADR-0012 (clock) and ADR-0013 (boot-check policy)?") | §68 and §66. Nothing else makes the promise on every machine, and no caller is hot today: alone a read costs one more variable access, and it does not scale when everything reads at once (C8). `ADR-0013` is item 55. |

## What a failed boot proof means (ADR-0013): built, boot-proven, Accepted 2026-11-09

`kernel_main` stopped for five proofs and ignored the rest, so a real machine did nothing about a failed one. Every proof now has a row in one table: 13 stop the boot, 6 withdraw one capability, 31 are reported, and every boot ends with a verdict line. A proof can stop the boot only if nothing can run without it, or it covers a P0 property and a correct kernel cannot fail it through timing, load or being a different machine. CI's boots on real processors are why that second test exists. Proven under QEMU only.

| # | Question | Recommendation | Why |
|---|---|---|---|
| 55, answered | Accept ADR-0013: the Refuse, Withdraw and Report classes and R1's test for Refuse (questions 1 and 2), that a refusal halts rather than resets until a boot manager records boot attempts (3), no "continue past a refusal" switch (4), and which proofs a production boot keeps decided before M9 (5). | **Accepted by the owner, 2026-11-09** ("Accept both", for ADR-0012 and ADR-0013 together) | The smallest policy that does not stop working machines |

## ADR-0011 N14 step 3: caller identity, the start record, the directory, memory objects and ports (Accepted 2026-11-09)

Step 3 adds system calls and structures, so these are ABI and format decisions (CLAUDE.md §84). The owner accepted all thirteen with the recommended answer on 2026-11-09 ("Accept all 13"). They are ADR-0005 Amendment 4, C1–C13; the scoping is `docs/research/2026-11-09-n14-step3-scope.md`. C1–C3 are built (task S3-2, 2026-11-10: a message's writer and handle records), C4–C6 (task S3-3, 2026-11-10: the start record and its launch path), C11 and C12 (task S3-4, 2026-11-10: `not_found` and the service directory, `origin.directory` 0.1), and C7 and C8, with C6's rights for a memory object (task S3-5b, 2026-11-10: memory objects, `origin.kernel` 0.5, as items 101–105 decide); C9, C10 and C13 are not.

| # | Question | Answer |
|---|---|---|
| 56, answered | C1: a message's identity is `{u64 process; u64 principal}`: process IDs unique for the boot and never reused (0 the kernel), the principal opaque, set at creation, inherited and immutable? | **Accept** |
| 57, answered | C2: the identity reaches the reader through `channel_read`'s growing `read_sizes` result, old-size callers unaffected? | **Accept** |
| 58, answered | C3: OIDL allows plain structs as system-call vector and array elements (a change to OIDL's format), for B3's handle records? | **Accept** |
| 59, answered | C4: the start record v1 layout (32-byte header, 16-byte handle entries, then arguments and environment; kernel-written, read-only, random address; at most 64 handles and 64 KiB)? | **Accept** |
| 60, answered | C5: add the DIRECTORY role and retire SERVICE, never reusing its number? | **Accept** |
| 61, answered | C6: the default rights per object type, with `write` on a process handle needed to change its address space? | **Accept** |
| 62, answered | C7: memory committed at creation and charged to the creator; whole-mapping unmap and protect; no fixed-address replacement; no execute until the Code Integrity Table exists? | **Accept** |
| 63, answered | C8: `memory_map(process, object, map_request) -> address`? | **Accept** |
| 64, answered | C9: one-shot, level-triggered port bindings with reserved storage; a silent explicit cancel that also removes queued packets? | **Accept** |
| 65, answered | C10: events now, with `object_signal` on events only and `SIGNALED` only in v1? | **Accept** |
| 66, answered | C11: append `not_found = -14`? | **Accept** |
| 67, answered | C12: `origin.directory` 0.1, keyed by OIDL interface ID and major, with a pipelined `connect`? | **Accept** |
| 68, answered | C13: a `clock_read` system call now, a shared clock page later? | **Accept** |

## Memory the firmware sets apart (ADR-0002, boot info 0.5; Accepted 2026-11-09)

UEFI added two memory attributes after 2.7 that a 2026+ kernel must respect, and the loader read only the memory type. Changing what the loader hands the kernel is a boot-info format change (§84). Research: `docs/research/2026-11-09-uefi-2.8-to-2.11.md`.

| # | Question | Answer |
|---|---|---|
| 69, answered | After the landing, make the loader honour `EFI_MEMORY_SP` (UEFI 2.8) and `EFI_MEMORY_HOT_PLUGGABLE` (UEFI 2.11): conventional memory carrying either becomes its own region kind, `SpecificPurpose` or `HotPluggable`, which the kernel neither allocates from nor direct-maps (boot info 0.5)? | **Yes, after the landing (2026-11-09)** |

## How work lands (2026-11-09)

Work reaches `main` through pull requests, and merging each one takes the owner's word. Until this decision each task opened its own pull request, so the owner was asked to merge pull requests of 1 to 14 commits.

| # | Question | Answer |
|---|---|---|
| 70, answered | Offer a pull request for review only once it carries at least 100 commits? | **Yes: "create PRs with minimum 100 commits" (2026-11-09)** |

What this means in practice:

- Tasks collect on one landing branch per batch, as a draft pull request. CI runs on every push to it, so each task is tested, including the real-CPU boots, as it arrives. The first batch is the first part of ADR-0011 N14 step 3, pull request 13: merged on the owner's word on 2026-11-11, at 110 commits (`c11e6f4`). The second batch, the rest of step 3, is the landing branch `land/s3-part2`.
- Commits are small and self-contained: each one builds and passes its tests.
- Merge commits from `main` don't count toward the 100, and nothing is padded to reach it (CLAUDE.md §7).
- Merging still takes the owner's word.

**Later:** the Microsoft signature for the first-stage loader (ADR-0002 B7), once that stage exists and an organisation can hold the signature (Amendment 1, item 78); USB-IF and Thunderbolt licensing (§35), when that work starts.

## Editions, device standards and the public repository (ADR-0014, ADR-0015, ADR-0002 Amendment 1): Accepted 2026-11-10, nothing built

On 2026-11-10 you said you are building a Desktop and a Server OS. You want:

- both with the native GUI, "not terminal";
- the server running the full native desktop;
- the kernel, NVMe, USB4, Thunderbolt 4/5, Wi-Fi 6/7 and Bluetooth "with all features as Native SDK".

Claude recommended these seventeen items, each checked against CLAUDE.md v7.2. Items 1–5 were revised twice as your direction became clearer. You answered **"Accept all"** in the same session. They are recorded in CLAUDE.md revision 7.3.

| # | Question | Answer |
|---|---|---|
| 71, answered | Server is an edition of the same release and installs the full desktop by default; editions differ only in defaults (ADR-0014 S1)? | **Accept** |
| 72, answered | Desktop through M9 first; server-only work after M9 (S2)? | **Accept** |
| 73, answered | The first server platform is a KVM guest with its GUI on the VM's display; physical servers later on 2026 platforms (S3)? | **Accept** |
| 74, answered | Administration only through the native GUI (console, management app, remote desktop); remote desktop built before the server ships; no terminal needed; no web administration page (S4)? | **Accept** |
| 75, answered | Server sessions cheap and closed: login screen only when idle, unprivileged, nothing in the UI listening on a network (S5)? | **Accept** |
| 76, answered | Software written for other systems decided later: Rust `std` first, a POSIX library only through its own ADR at M6 (S6)? | **Accept** |
| 77, answered | A trademark search for the product name before the first public release (CLAUDE.md §76)? vivo has shipped "OriginOS" worldwide since 2025-10-15. | **Accept.** The search is yours to arrange |
| 78, answered | Secure Boot defaults to Origin-owned keys; the Microsoft-signed first stage waits for an organisation (ADR-0002 Amendment 1)? This reverses B7's default order of 2026-11-07, which Claude had not pointed out when recommending it. | **Accept** |
| 79, answered | Add `CONTRIBUTING.md` (DCO sign-off, an original-source declaration), `SECURITY.md` and `CODEOWNERS` (CLAUDE.md §6)? | **Accept.** Turning on GitHub's private vulnerability reporting is a repository setting, so it is yours |
| 80, answered | DisplayPort first; read the Thunderbolt licence before its specification; keep restricted documents out of Git (ADR-0015 D7)? | **Accept** |
| 81, answered | Add remote administration, service management, hardware health and remote desktop to §49 (ADR-0014 S7)? | **Accept** |
| 82, answered | Three typed layers per device technology (class, the whole standard, documented vendor extras), with each device reporting its features truthfully (ADR-0015 D1, D2)? | **Accept** |
| 83, answered | Separate rights for dangerous operations; raw access for administrator diagnostics only; unprivileged radio stacks; fuzzed parsers (D3, D4)? | **Accept** |
| 84, answered | Thunderbolt 4/5 inside the USB4 interface; the name only after certification (D5)? | **Accept** |
| 85, answered | Wi-Fi and Bluetooth drivers wait for vendor documentation or an approved clean-room ADR; host stacks first; licensing and regulation checked before shipping (D6)? | **Accept** |
| 86, answered | Add IEEE 802.11-2024 with 802.11be, and Bluetooth Core 6.2 or later, to §17 (D8)? | **Accept** |
| 87, answered | NVMe and xHCI first; USB4, Thunderbolt, Wi-Fi and Bluetooth at M10 on physical hardware (D9)? | **Accept** |

**Yours to do:** the trademark search (item 77), and turning on private vulnerability reporting under the repository's Settings → Security (item 79).

## A strict hardware scope (ADR-0009 Amendment 1): Accepted 2026-11-10, nothing built

You asked for a strict rule: "we are building for 2026+ hardware and in AMD Zen5 and Zen5+ / For Intel also 2026+ hardware". Then, since a CPU reports no year, you asked whether Panther Lake, Nova Lake, Zen 5, Zen 6 and so on could be checked instead. Claude checked the CPUID family and model numbers and recommended these. You answered **"Accept all"**.

| # | Question | Answer |
|---|---|---|
| 88, answered | The scope: Intel platforms launched in 2026 or later; AMD platforms launched in 2026 or later with Zen 5 or newer cores; everything else is bench equipment only (A1)? Zen 5 itself launched in 2024. Counting Zen 5 from any year was offered and not chosen. | **Accept** |
| 89, answered | The kernel names the core generation from CPUID (AMD family 1Ah or higher; Intel family 18 or higher, or family 6 model CCh, D5h, DDh or E5h), from one table built from Intel's and AMD's documents, and reports the scope at boot without ever refusing to boot (A2)? | **Accept** |
| 90, answered | At M9, decide whether the production installer warns on or refuses machines outside the scope, with developer builds exempt (A3)? | **Accept**, to be decided at M9 |

## Linux and other open-source code as a reference only (CLAUDE.md §3, §6, §16): decided by the owner 2026-11-10

Claude had proposed five items allowing Linux drivers to be studied for how they handle hardware. You narrowed that in your own words: "in any case if need to refer Linux code that should be completely as reference, Don't copy just to understand if anything missing from Vendor or official specifications or standards". That replaces Claude's proposal.

| # | Question | Answer |
|---|---|---|
| 91, answered | When may Linux source be read? | **Only as a reference, to understand what the vendor's documents or the official specifications and standards leave out. Never copied** (your rule, 2026-11-10) |
| 92, answered | So that code is never written with Linux source open: the reading step writes the missing facts into Origin's specification or research ledger in Origin's own words, citing file, commit and licence; the code is then written from that, in a separate session, without the Linux source? | **Yes, as recommended** ("keep 92 as before you said", 2026-11-10). Claude writes Origin's code and was trained on Linux's code, so this split is what keeps "don't copy" true. It is also the clean-room process ADR-0015 D6 asked for |
| 93, answered | Record per driver which Linux files were consulted, their licence, and which gap each one filled (§6)? | **Yes** ("accept 93", 2026-11-10) |

You then asked whether public sources, Linux and other open-source operating systems, Ubuntu included, could cover these drivers without spending, as of today rather than from Claude's training data. You answered **"Accept all"** to these.

| # | Question | Answer |
|---|---|---|
| 94, answered | Extend items 91–93 to other open-source projects on the same terms (gaps only, never copied, Origin's own specification first, licence recorded)? <br>• **Ubuntu:** its kernel patches, packaged firmware and user-space stacks such as wpa_supplicant, BlueZ and fwupd. <br>• **Others:** the BSDs, Haiku, Redox, Fuchsia, illumos, EDK2, coreboot, SeaBIOS, QEMU's device models, SPDK, `libspdm`, Zephyr and NimBLE. <br>• **Excluded:** ReactOS (§3 names it, and it reimplements Windows). Leaked or proprietary code is never opened. | **Accept** |
| 95, answered | The source order, with no spending: free official specifications and vendor documents first; then open-source code the vendor wrote itself (EDK2, SPDK, `libspdm`, Intel's Linux drivers); then other open-source systems? The paid PCIe specification stays unread, and a feature with no free legitimate source is reported "not supported" (ADR-0015 D2). | **Accept** |
| 96, answered | Always today's version: read each reference from the newest release on the day (on 2026-11-10 that was Linux 7.4-rc2 or 7.3.3, and Ubuntu 26.10 or 26.04.1 LTS); record its tag or commit and the date; re-check specification revisions the same day; never rely on Claude's memory of older code? | **Accept** |
| 97, answered | Where vendor documents already cover a topic, may Linux (or another allowed project) still be read? | **Delegated to Claude**: "If vendor fie already covers, then your choice why do you want to read, take decision appropriately" (2026-11-10). <br>**Claude's decision:** only for a named reason, recorded with the reference (§6): <br>• device quirks, errata workarounds or firmware behaviour the documents do not describe; <br>• a specification ambiguity, where interoperability depends on how deployed systems read it; <br>• research into what Linux supports; <br>• debugging a difference between Origin and Linux on the same hardware. <br>Never just to see how Linux structured something the documents already explain: Origin's design differs, so that adds copying risk and nothing else. Items 92, 93 and 96 still apply. In CLAUDE.md §3 |

## ADR-0004 H2: the heap, the stacks and the probe page (Accepted 2026-11-10)

The independent review of S3-5a found that ADR-0004 H2's table puts the kernel heap and stacks at `0xFFFF_C000_0000_0000`, while the code keeps both in the direct map. Changing an accepted ADR is the owner's decision. The owner answered **"Accept all"** on 2026-11-10. These are ADR-0004 Amendment 1, A1–A3. They are numbered from 98 because items 71–97 are in use on the `docs/editions-device-sdk` branch, which has not been merged yet.

| # | Question | Answer |
|---|---|---|
| 98, answered | A1: amend H2 so the kernel heap stays in the direct map, as the code has it (no mapping work or shootdown when it is freed, and the large pages kept)? | **Accept** |
| 99, answered | A2: keep H2 for the stacks, and move them to `0xFFFF_C000_0000_0000` with guard pages in virtual space, as a task of their own that the framework session starts now? | **Accept** |
| 100, answered | A3: record PML4 slot 480 (`0xFFFF_F000_0000_0000`), the kernel-half proof's probe page, in H2's table? | **Accept** |

## S3-5b: memory objects' interface (Accepted 2026-11-10)

Task S3-5b (memory objects) needs five interface decisions that C6–C8 (items 61–63) leave open. They are ABI decisions, so they are the owner's (CLAUDE.md §84). The session building S3-5b proposed them, with the options it rejected, and the coordinating session checked them against CLAUDE.md, ADR-0004 and ADR-0005 before asking. The owner answered **"Accept all"** on 2026-11-10. They are ADR-0005 Amendment 5, D1–D5, all built by task S3-5b on 2026-11-10 (`origin.kernel` 0.5, `user-abi` 0.5). Items 71–97 are in use on the unmerged `docs/editions-device-sdk` branch.

| # | Question | Answer |
|---|---|---|
| 101, answered | D1: creation calls take their arguments in a sized request, so `memory_object_create(request: object_request { length })`, and a creation call with no argument yet takes none? | **Accept** |
| 102, answered | D2: `map_request` holds the access (read, write, execute: read required, never write with execute, execute refused for now), a `fixed` flag (otherwise a random address), and the offset, length and address in bytes, in whole 4 KiB pages, never rounded? | **Accept** |
| 103, answered | D3: `memory_unmap` and `memory_protect` name the process, the mapping's start and its length; in v1 exactly one whole mapping; protect only reduces access? | **Accept** |
| 104, answered | D4: quotas set by the creator: committed bytes, mappings, and a rate for unmap and protect; `limit` past a quota, `no_memory` without frames, `should_wait` past the rate with nothing changed? | **Accept** |
| 105, answered | D5: the rest: `write` on the process handle for every call, the caller's own included; existing statuses only, in a fixed order; ADR-0004 H1's addresses and the start records' random region; a mapping holds its object; two new constants; `user-abi` 0.5 in one step? | **Accept** |

Items 71–97 and 98–105 were written on two branches that had not met. They are in one sheet since the records branch merged them on 2026-11-10 (item 106).

## The design review of 2026-11-10 (items 106–123): Accepted 2026-11-10, recorded, almost nothing built

On 2026-11-10 you asked for a very careful review of CLAUDE.md and the design documents: "Extreme highest security, performance, design, native SDK no calling of shell commands from GUI or UI. Check very carefully each and everything."

The review is `docs/engineering/DESIGN_REVIEW_2026-11-10.md`. It read the documents at `land/s3-part2` (`02d9ba8`) and `docs/editions-device-sdk` (`a95d05b`), checked each of its 19 findings against the code, and put 18 decisions to you. Each had a recommended answer, checked against CLAUDE.md 7.3 and every accepted ADR. You answered **"Accept all"** in the same session.

Five of them change something you had already accepted. The review said so before you answered:

- item 106 changes item 70;
- item 109 changes ADR-0005 P1;
- item 113 changes one row of ADR-0013's table;
- item 114's second step would change ADR-0012 C2, and only if the experiment supports it;
- item 117 rewords item 74.

| # | Question | Answer | Where it is recorded, and its state |
|---|---|---|---|
| 106, answered | Commit and push the editions branch, and land directive, ADR and decision-sheet changes on `main` in pull requests of their own, outside item 70's 100-commit rule (finding 1)? | **Accept** | CLAUDE.md §79. **Done so far:** the editions branch is committed and pushed, and merged with the landing line on the records branch. Reaching `main` waits for your word on that pull request |
| 107, answered | Drop the commit that holds Intel's VT-d PDF, keep the gem5 ledger, and add an ignore rule and a gate (finding 2)? | **Accept** | `.gitignore`. **Done except the gate:** the commit is on no branch and was never pushed, the ledger is on the records branch, and the PDF is a local file again |
| 108, answered | Make "no first-party component runs a command" structural: starting a program is a capability; a release gate over first-party manifests; no command interpreter in the base image; an empty environment by default; a run-time test; no interface that takes text to execute (finding 3)? | **Accept** | CLAUDE.md §48; ADR-0011 Amendment 1; ADR-0005 Amendment 6, E2. Not built. The capability's name is decided with the Loader Service's interface (§84) |
| 109, answered | 64-bit handles, while `user-abi` is at major 0 (finding 4)? | **Accept** | ADR-0005 Amendment 6, E1. Not built |
| 110, answered | Remove `preserves_flags` from the twelve assembly blocks and add a gate (finding 5)? | **Accept** | CLAUDE.md §13. Not built |
| 111, answered | An ADR on what lives in the kernel; move the modules that are not the kernel's; fix which files may hold `unsafe` (finding 6)? | **Accept** | CLAUDE.md §13. The ADR is to be written |
| 112, answered | A system threat model, and an ADR on speculation and processor hardening, both before ADR-0011 N14 step 4 (finding 7)? | **Accept** | CLAUDE.md §18, §24, §58. Both are to be written |
| 113, answered | A kernel random-number generator (HMAC_DRBG over SHA-512) before S3-5b lands, with the entropy proof moved to Withdraw (finding 8)? | **Accept** | CLAUDE.md §17, §59; ADR-0013 Amendment 1; ADR-0004 H3's note. Not built: the row moves with the generator |
| 114, answered | Run the fenced-read experiment on the clock now, and decide the fast path from its result (finding 9)? | **Accept** | ADR-0012's note. C1 and C2 stand until the result is in and you decide |
| 115, answered | Provisional performance budgets, recorded from CI as trends (finding 10)? | **Accept** | CLAUDE.md §53. The file is to be written |
| 116, answered | Security rules for the GUI (finding 11)? | **Accept** | CLAUDE.md §52 |
| 117, answered | Reword "GUI only" as "the GUI is always enough, and nothing needs a terminal", with declarative provisioning and a process for each remote session (finding 12)? | **Accept** | CLAUDE.md §48; ADR-0014 Amendment 1 |
| 118, answered | ADRs for locking and for the rest of the cryptographic profile; the trade-offs and migration sections missing from ADR-0002 to ADR-0005 (finding 13)? | **Accept** | CLAUDE.md §59. To be written |
| 119, answered | ADR-0002 Amendment 2: measured boot, the rollback floor, firmware runtime calls (finding 14)? | **Accept** | ADR-0004 H3's note. To be written, with the SYS profile |
| 120, answered | Make the four statements the build makes true, or reword them (finding 15)? | **Accept** | Not built |
| 121, answered | Three more rules for reference code, with a person's sign-off on the first driver written that way (finding 16)? | **Accept** | CLAUDE.md §3; ADR-0015 D6 |
| 122, answered | A checked provenance table, task contracts from S3-5b on, and exit tests for each milestone (finding 17)? | **Accept** | CLAUDE.md §6, §82. Not built |
| 123, answered | Overflow checks in the kernel and loader; x86-64-v3's integer features once the loader checks the baseline; `verify.sh` and `--locked` in CI; a wider §11 lint (finding 18)? | **Accept** | CLAUDE.md §14. Not built |

Finding 19's smaller points were not put as decisions. They stay in the review as tidying.

The work these create is in `TASKS.md`, items 17 to 30.

**Two later answers changed this revision's wording, on the same day.** You accepted the six questions of ADR-0016, the kernel's random-number generator, as items 146 to 151. They are recorded with that ADR, in their own section below. Two of them are in draft 7.4:

- item 149: §59 says the health tests are on what each source returns, catch gross failure only, and claim no SP 800-90B conformance;
- item 151: §17 names SP 800-90A Rev. 1, SP 800-90B (January 2018), SP 800-90C (September 2025) and FIPS 198-1.

**Yours to do:**

- Read revision 7.4's wording and say whether the records pull request may merge (item 106). CLAUDE.md is your text, and merging takes your word.
- Confirm ADR-0009's text, which you delegated and have not reviewed, and ADR-0007's two additions marked "for the owner's review" (item 122).
- Name the person who signs off the first driver written from reference reading, when one exists (item 121). **Done on 2026-11-19 for the first code written that way:** at about 16:15 UTC, asked "Sign off the B5 similarity check?" in the coordinating session, you answered "Sign off". The check is `SIMILARITY_T63_B5_2026-11-19.md`: TASKS item 63's step B5, the AML interpreter's tolerances written from TASKS item 64's ACPICA ledger, against the 48 ACPICA files that ledger lists, with no similarity to fix. An AI session that writes no Origin code made the check, and you signed it off from the coordinating session's summary. B5 is a library, not a driver, so the first driver written from reference reading still needs a check and a person's sign-off of its own.

## Speculation and processor hardening (ADR-0017), and what the system threat model accepts (items 124–141): Accepted 2026-11-10, nothing built

Item 112 asked for a system threat model and an ADR on speculation and processor hardening, both before ADR-0011 N14 step 4. TASKS item 19a wrote them on 2026-11-10:

- `docs/engineering/THREAT_MODEL_SYSTEM.md`;
- `docs/adr/ADR-0017-speculation-processor-hardening.md`;
- the ledger they rest on, `docs/research/2026-11-10-speculation-processor-hardening.md`, from Intel's and AMD's own documents read that day.

No processor in scope was run, and no cost is measured. Each recommendation was checked against CLAUDE.md 7.4 and the accepted ADRs before it was put. You answered **"Accept all"** in that session, to one question that covered both lists below.

Three of the answers reach past ADR-0017. The ADR said so before you answered:

- item 127 has ADR-0003 K8 and ADR-0005 P4 amended when the FRED entry path is built;
- item 131 adds a Report row to ADR-0013's table when the proof exists;
- item 129 uses a compiler feature that is not nightly and not supported either, which CLAUDE.md §12 does not foresee.

**ADR-0017's nine questions.**

| # | Question | Answer |
|---|---|---|
| 124, answered | Z1 to Z12 as the policy, built as TASKS item 19b with its own contract? | **Accept** |
| 125, answered | An IBPB at every change of process, until trust classes exist and the cost is measured (Z3)? IBPB only between different principals was offered and not chosen. | **Accept** |
| 126, answered | SMT on, with branch isolation between sibling threads, and the remaining timing channels accepted by name (Z5; item 137)? SMT off by default on Origin Server was offered and not chosen. | **Accept** |
| 127, answered | FRED wherever every processor reports it, with the IDT path kept for the rest, AMD's Zen 5 among them (Z6); ADR-0003 K8 and ADR-0005 P4 amended to say so when it is built? | **Accept** |
| 128, answered | On AMD, FRED waits for AMD's own text or for proofs on a machine that has it (Z6)? | **Accept** |
| 129, answered | An INT3 after every RET, through a target feature the stable compiler accepts with a warning, with a gate that reads the kernel's image (Z10)? Hardening only the hand-written assembly was offered and not chosen. | **Accept** |
| 130, answered | Supervisor shadow stacks under FRED first, and on the IDT path only on evidence (Z8)? | **Accept** |
| 131, answered | A processor that lacks a control boots and the boot says so, as a Report row in ADR-0013's table (Z1); whether the production installer refuses such a machine is decided with item 90 at M9? | **Accept** |
| 132, answered | Index masking on AMD and on Intel family 6, LFENCE on Intel family 18 and above and on anything unknown (Z9)? LFENCE on every Intel processor was offered and not chosen. | **Accept** |

**The system threat model's nine acceptances.** Each says what the product does not promise.

| # | What is accepted | Answer |
|---|---|---|
| 133, answered | AC1: the platform firmware, system management mode and the processor's microcode are trusted; so is the hypervisor under an Origin guest, and a server's baseboard controller | **Accept** |
| 134, answered | AC2: while a machine is locked or asleep its secrets are in memory, and someone who can read memory with equipment gets them | **Accept for now.** Decided again in the storage-encryption ADR |
| 135, answered | AC3: tampering with tools: implants, debug ports, bus probes, chips rewritten off the board, and anything measured at the machine | **Accept** |
| 136, answered | AC4: a program that induces faults in memory hardware | **Accept.** Revisited when the list of declared machines exists |
| 137, answered | AC5: timing and contention channels between programs, the two threads of one core included | **Accept for programs in general.** First-party code that handles secrets must be constant-time, and that is not waived |
| 138, answered | AC6: on a processor that lacks the controls ADR-0017 needs, programs are not protected from each other's speculation | **Accept, for bench machines only** |
| 139, answered | AC7: an administrator of an Origin Server can read whatever the system can read | **Accept,** with attribution and an audit record as the defence |
| 140, answered | AC8: whoever operates the host of an Origin Server guest, or the building a server stands in, can read and change everything | **Accept** |
| 141, answered | AC9: a compromised update server can withhold updates until the signed metadata it serves has expired | **Accept** |

Nothing is built. The work is TASKS item 19b, which writes its contract first (item 122). ADR-0011 N14 step 4 still waits for Z2, Z3, Z5, Z9 and Z10.

**Left for the next revision of CLAUDE.md, which is your text:** §14 and §24 do not yet name ADR-0017.

**Coming back to you:** item 134, with the storage-encryption ADR; and the trust classes that would let item 125 cost less, with measurements.

## S3-5b: the status when a map runs out (Accepted 2026-11-10)

The review of S3-5b found that `memory_map` returns `limit` for three causes that D4 (item 104) does not tell apart (`REVIEW_S3-5B_2026-11-10.md`, finding C). What a status means is an ABI decision, so it is the owner's (CLAUDE.md §84). The session that built S3-5b put it to the owner in its own session, with three recommendations about the order of work, and the owner answered **"Accept all"** there on 2026-11-10. That session relayed the answer; the coordinating session read that session's record of it, then numbered and recorded the decision here. It is a note on D4 in ADR-0005 Amendment 5. Not built yet. Items 106–123 are in use on the unmerged `docs/design-review-2026-11-10` branch, and items 124–141 on the unmerged `claude/intelligent-dhawan-a7f6d4` branch (ADR-0017).

| # | Question | Answer |
|---|---|---|
| 142, answered | When a map runs out: `limit` when the address space's 32 page-table frames are used up, and `no_memory` when the machine has no free frame or the kernel heap cannot grow? `memory_map` already declares both, so `user-abi` stays 0.5. | **Accept** |

## H2-stacks: ADR-0004's wording, and a slide for the stack region (Accepted 2026-11-10)

Task H2-stacks built ADR-0004 Amendment 1's A2 on its own branch and left two things to the owner: the ADR's wording for what it built, and whether the stack region is slid. The coordinating session put both to the owner with a recommendation each, and the owner answered **"Accept all"** on 2026-11-10. Item 143 changes no decision; its five edits are applied when H2-stacks lands on the step-3 batch. Item 144 is ADR-0004 Amendment 2 (A4–A6). Not built yet.

| # | Question | Answer |
|---|---|---|
| 143, answered | Update ADR-0004 to say what H2-stacks built, when it lands: A2 is built; the region is 2048 slots of 128 KiB (256 MiB), each stack at the top of its slot with at least 64 KiB below it never mapped; the boot processor's interrupt stacks stay in the kernel image and the boot stack is the loader's? | **Accept** |
| 144, answered | Give the kernel stack region a random base: drawn by the kernel when it builds its tables, 2 MiB-aligned within PML4 slots 384–447 (about 24 bits), from RDSEED, else RDRAND, and with neither the fixed base, reported; never printed after boot; built as a framework task of its own after H2-stacks lands? | **Accept** |

## The kernel's random-number generator (ADR-0016): Accepted 2026-11-10; built by tasks 18a and 18b, under QEMU only

Decision item 113 accepted one generator in outline. [ADR-0016](../adr/ADR-0016-kernel-random-numbers.md) filled the outline in and ended with seven questions, each with a recommended answer checked against CLAUDE.md 7.4, the accepted ADRs and NIST's SP 800-90A, 90B and 90C. The seventh, a download, is item 145 above. You answered **"Accept all"** to the other six on 2026-11-10, in the session that wrote the ADR. The coordinating session put the same six to you the same day, in shorter words, and records the same answer (its commit `44de977`).

Three of them change something you had already accepted. The ADR said so before you answered:

- item 147 changes ADR-0002 B4: boot info goes to 0.6;
- items 147 and 148 change ADR-0004 H3: the loader's slides come from a generator of its own, as two requests, and the firmware's generator is never a source by itself;
- item 146 carries out ADR-0013 Amendment 1, which you accepted with item 113: one row of its table moves when the generator lands.

| # | Question | Answer | Where it is recorded, and its state |
|---|---|---|---|
| 146, answered | The design (R1 to R9, R11 to R13): one HMAC_DRBG over SHA-512; a root generator and one for each processor, in the shape of SP 800-90C's tree of generators with two named differences; health tests on the instructions' outputs; no generator and no randomness without a healthy seed; overwriting in three layers; a new crate for the policy? | **Accept** | ADR-0016. The mechanism is built and tested on the host. Everything else is task 18b |
| 147, answered | Boot info 0.6 (§84): one appended field, `boot_seed`, the physical address of 64 secret bytes inside the boot-info region or 0, which the kernel overwrites once it has taken them? | **Accept** | ADR-0016 R10; ADR-0002 B4. Built by task 18b (2026-11-11). Item 166 below makes the secret area 72 bytes |
| 148, answered | What may seed, and what happens when the sources fail? RDRAND with no RDSEED: the generator runs, the boot says so, and requests for prediction resistance are refused. The firmware's seed with neither instruction: no generator. Every instruction failing after boot: the root stops and the processors' generators go on with the seeds they have. | **Accept, as stated.** The stricter alternative to the third part, stopping all randomness, was offered and not chosen | ADR-0016 R3, R6, R8; ADR-0004 H3's note. Not built |
| 149, answered | What "health tests on the raw source" (CLAUDE.md §59) can mean: tests on the instructions' outputs, because the noise behind them cannot be reached; gross failure only; no SP 800-90B conformance claimed? | **Accept** | ADR-0016 R4. Not built. Draft 7.4's §59 says so since `44de977` on `docs/design-review-2026-11-10` |
| 150, answered | Keep `unsafe` out of `origin-crypto`: best-effort overwriting there, and the guarantee in the framework, by volatile writes over the state and an overwrite of the stack after every request? | **Accept** | ADR-0016 R9. The best-effort part is built; the framework's part is 18b |
| 151, answered | CLAUDE.md §17: pin SP 800-90A to Rev. 1 (June 2015) and SP 800-90B to January 2018, and add SP 800-90C (September 2025) and FIPS 198-1 (July 2008)? | **Accept** | ADR-0016 R1. CLAUDE.md is not changed on this branch. Draft 7.4 on `docs/design-review-2026-11-10` names them in §17 since `44de977`; it reaches `main` on your word (item 106) |

**Yours to do:** nothing new. The wording of §17 and §59 is in draft 7.4, which you read with its pull request (item 106).

The numbers start at 146 because 142 to 144 are in use on `land/s3-part2` and 145 is the download above. The header of this sheet was brought up to date on 2026-11-11, when the branches that hold items 124 to 154 had met in the review batch.

### Where the kernel stack region's base gets its randomness (item 166): Accepted 2026-11-11

Building the generator found that the next batch draws the base of the kernel stacks' region in early boot, when the kernel builds its page tables: before the heap and the clock, and so before the kernel's generator can exist. That draw could not simply ask the generator. The coordinating session put three recommendations to you on 2026-11-11 and you answered **"Accept all"**; it relayed your words. This is the second of them. The third, how task 18b lands (item 167, through pull request 16), is recorded by that batch's lander.

It changes two things you accepted on 2026-11-10, and the recommendation said so: ADR-0004 Amendment 2's "the kernel chooses this slide, and boot info does not change", and the 64-byte size of boot info 0.6's secret area (item 147). Boot info 0.6 has not landed, so there is no second version bump.

| # | Question | Answer | Where it is recorded, and its state |
|---|---|---|---|
| 166, answered | Where does the stack region's base get its randomness? Recommended: the loader's generator makes one more 8-byte request and puts it directly after its 64-byte seed; the kernel reads it when it builds its page tables and overwrites it with the seed. The kernel still places the region; only the random value comes from the loader. With no loader generator the region stays at its fixed base | **Accept** | ADR-0016 Amendment 1; ADR-0002 B4. On the generator's branch: the loader's third request, the 72-byte area and its checks, `origin_frame::random::take_stack_value`, and a boot proof that it is taken once and overwritten. The stack region is on the next batch, whose lander makes `draw_region` the caller and notes ADR-0004 Amendment 2 (A4, A5) **Done on 2026-11-11:** the batch's merge of 18b (`c2245ef`) makes `draw_region` the caller, and ADR-0004 Amendment 2 has its note. |

**Offered and not chosen:**

- derive the value from the seed with a key-derivation function: no boot-info change, but the seed gets a second use and the directive would need a new standard;
- start the kernel's generator before the heap and the clock: that moves most of its machinery into early boot;
- place the region after the generator starts: the generator's own stacks live in that region.

**Yours to do:** nothing.

### What a dry RDSEED costs a processor with no healthy RDRAND (item 188): Accepted 2026-11-11

An independent read of the generator's policy crate found that one row of ADR-0016's threat model said too little. T5 is a program in ring 3 that runs RDSEED in a loop and keeps it dry. The row said reseeds are then "delayed and fall back to RDRAND". Where RDRAND is not healthy on a processor there is nothing to fall back to, and that processor's reseed waits for as long as RDSEED is kept dry. That is how R6 was accepted and how it is built; only the row was short. The session that built the generator put it to you on 2026-11-11 with a recommendation, and you answered **"Yes, amend T5"**.

The number is 188 because 168 is in use on `docs/directive-7.5` and 169 to 187 were given out that morning for the events-and-ports shapes.

| # | Question | Answer | Where it is recorded, and its state |
|---|---|---|---|
| 188, answered | Amend T5's row in ADR-0016 to say that where RDRAND is not healthy on a processor, its reseed waits for as long as RDSEED is kept dry, and that T7's bound of 60 seconds or 2^20 requests does not hold for that processor meanwhile? Recommended: yes, and build nothing | **Yes, amend T5** | ADR-0016 Amendment 2, and T5's row. Nothing is built and nothing changes in R6 |

**Offered and not chosen:** send such a processor to the root once its reseed has been delayed for some periods. That changes R6, and on a machine whose processors are alike it is a reseed in name only: the root's own reseed needs the same instruction.

**Yours to do:** nothing. The limit is stated, not closed. How long a program can keep RDSEED dry on a real processor is unmeasured.

## What building ADR-0017's first half found (items 152 to 154): Accepted 2026-11-10

TASKS item 19b built Z1, Z2, Z3, Z5, Z9 and Z10 of ADR-0017, and its gate on the kernel's image found two things the ADR had not foreseen. Both were put to you in the coordinating session, with six of ADR-0016's (items 146 to 151, recorded by the session that wrote that ADR). You answered **"Accept all"** to one question covering the eight. The coordinating session relayed the answer, and the words each was put in, to the session that built 19b, which records the two here. Items 142 to 151 are on other branches.

| # | Question | Answer |
|---|---|---|
| 152, answered | The toolchain's prebuilt `core`, `alloc` and `compiler_builtins` are outside ADR-0017 Z10's "an INT3 after every RET" and "no jump table": stable Rust cannot rebuild them, and in the kernel of that day they hold 113 returns, 33 without an INT3, and 2 jump tables. Accept the gap by name, with the count printed on every run and looked at again at each toolchain upgrade, as ADR-0017 Amendment 1? A pinned nightly compiler under §12 was offered and not chosen. | **Accept** |
| 153, answered | More than half the kernel's calls go through the global offset table, because the compiler emits a relocation the linker cannot turn into a direct call. Make it a task of its own, not a condition of ADR-0011 N14 step 4: find a fix on stable Rust (link-time optimization is the candidate, untried), measure before and after, then have the image gate hold the count? | **Accept.** TASKS item 33; not started |
| 154, answered | Under QEMU's software processor every boot now ends `degraded: 58 of 59 proofs passed; failed: speculation controls`, because that processor offers none of the controls and the "speculation controls" row fails on a processor that lacks one (item 131). Keep it as written? A row that passes when the kernel set everything the machine offers, and only prints what is lacking, was offered and not chosen. | **Keep as written.** Answered twice the same way: in the session that built 19b, with the boot output beside it, and as one of three recommendations accepted in the coordinating session. No code changes: the verdict already behaves this way |

## S3-5b: two statuses D5 does not name (Accepted 2026-11-10)

The review of S3-5b's low observations left two cases whose status D5 (item 105) does not name (`REVIEW_S3-5B_2026-11-10.md`). What a status means is the owner's (CLAUDE.md §84). The coordinating session put both to the owner with a recommendation each, and the owner answered **"Accept all"** on 2026-11-10. They are a note on D5 in ADR-0005 Amendment 5. Item 155 is not built yet; item 156 is what the kernel does. Items 145–154 are in use on unmerged branches (ADR-0016, ADR-0017, the design review).

| # | Question | Answer |
|---|---|---|
| 155, answered | `memory_unmap` or `memory_protect` on a mapping another thread is changing: return `should_wait`, since nothing changed and a retry gives the true answer, instead of today's `invalid_args`? | **Accept** |
| 156, answered | A random placement whose eight draws all collide: keep `limit` and write it into D5, with `no_memory` staying for frames and the kernel heap? | **Accept** |

## The stack region's slide: what A6 leaves open (Accepted 2026-11-10)

The framework session building ADR-0004 Amendment 2 (item 144) found four cases its no-printing rule, A6, does not settle, and two more boot lines that fall under them (`sched.rs`'s stack-guard line, under 159; `kernel.rs`'s NMI stack line, under 158). The coordinating session put them to the owner with a recommendation each, and the owner answered **"Accept all"** on 2026-11-10. They are notes A6.1–A6.4 in ADR-0004 Amendment 2. Not built yet.

| # | Question | Answer |
|---|---|---|
| 157, answered | A6 allows printing in developer mode and the kernel has none: add none now, so A6 means never until one exists for its own reasons? | **Accept** |
| 158, answered | Crash reports: print offsets in every mode (`stack region +0x…`, `image +0x…`, a backtrace as image offsets, no base), the image part included, which brings it under H3's rule? | **Accept** |
| 159, answered | The boot log: print neither the stack region's base nor an address in it, during boot either? | **Accept** |
| 160, answered | Showing that boots differ with nothing printed: required, a host test of the draw, a true-or-false boot line, a forced no-entropy boot and controls; in addition a read through QEMU's monitor across the matrix, dropped and recorded as not done if it is unreliable on CI? | **Accept** |

## The review batch may be offered at 76 commits (item 161): Accepted 2026-11-11

Item 70 offers a code pull request for review once it carries 100 commits of real work. Pull request 15, the review batch, holds four finished tasks (TASKS items 17, 18a, 19 and 31) and one fix to a boot proof, in 76 commits that are not merges. On 2026-11-11 you asked that the open pull requests be ready to merge when they are ready, and were asked whether this one may be marked ready as it is.

| # | Question | Answer |
|---|---|---|
| 161, answered | Mark pull request 15 ready at 76 commits, once pull requests 13 and 14 are in? Waiting for task 18b, the generator in the kernel, to bring it past 100 was offered and not chosen. | **Yes, at 76** |

This is for pull request 15 only. Item 70 stands for every later code pull request, and no commit was added to raise the count (CLAUDE.md §7). Merging it still takes your word, after pull requests 13 and 14, each with a merge commit.

## S3-5b: three cases D5 does not place (Accepted 2026-11-11)

The review of S3-5b's fixes left three cases that D5 (item 105) does not place (`REVIEW_S3-5B_2026-11-10.md`, step 2). What a status means is the owner's (CLAUDE.md §84). The coordinating session put them to the owner with one recommendation for each, to keep what is built, and the owner answered **"Accept all"** on 2026-11-11. They are the second note on D5 in ADR-0005 Amendment 5. All three are what the kernel does since `f56263a`.

They were put to the owner as items 161 to 163. Item 161 was already in use on the unmerged review batch (`land/review-tasks`, pull request 15: marking that pull request ready at 76 commits), so they are recorded here as 162 to 164. The questions and the answers are unchanged.

| # | Question | Answer |
|---|---|---|
| 162, answered | `memory_map` at a fixed place that runs over a page already mapped, in an address space that is also at its bound of page tables: keep `invalid_args` (the place is taken), since the space looks at its records before it makes tables, and not `limit`? | **Accept** |
| 163, answered | `memory_protect` on a mapping another call is changing: keep `should_wait` ahead of the comparison of the access asked with what the mapping allows, since that comparison is not settled while the mapping changes? | **Accept** |
| 164, answered | Keep counting as "being changed" (item 155) a mapping whose own `memory_map` has not yet written its address to its caller, so that `memory_unmap` or `memory_protect` on it returns `should_wait`? | **Accept** |

## The roles in CLAUDE.md §1 (items 165 and 168): your text, and what you left to Claude, 2026-11-11

On 2026-11-11 you gave text for the start of CLAUDE.md §1, "Your mission", three times:

- first with the words "update CLAUDE.md with following at line: 35": three lead roles and 28 specialist roles;
- then with the words "Update CLAUDE.md at line: 35 with following, check carefully, if anything missing": six lead roles, 50 specialist roles and two closing paragraphs;
- then, after the check of the second, with the words "Consider following, and improve if you can. Consider extreme security, performance, Native SDK, Native Desktop, Native GUI or UI, CPU, GPU, NPU consider these also. You can do extremely very good, You decide.": seven opening paragraphs, 64 specialist roles and 22 engineering requirements that apply to every role.

Each replaced the one before it, and none had reached `main`. Revision 7.5 holds the third, with the changes of item 168.

| # | What | Where |
|---|---|---|
| 165, your text | The sentence that opened §1 ("You are the Principal Operating System Architect, ... and Multi-Agent Engineering Coordinator for Origin OS.") is replaced by your text, in its third version | CLAUDE.md 7.5, §1. Revision 7.4 is kept at `docs/engineering/CLAUDE-v7.4.md` |
| 168, delegated to Claude ("improve if you can ... You decide") | Your third text is improved where it could be: 47 changes, among them three new roles and four new requirements. **You have not read them. You can change any of them** | CLAUDE.md 7.5, §1. Every change, with the words before and after and the reason: `docs/engineering/ROLES_CHECK_2026-11-11.md`, its last section |

What your third text keeps and adds:

- **The completion target** is still 100% coverage of approved requirements. It is now measured against a versioned requirements matrix. That matrix does not exist yet: TASKS item 35.
- **Roles 1 to 50 keep their numbers.** All but two are reworded. Roles 51 to 64 are new: a Chief Systems Architect, system integration, resource governance, platform reliability, and ten roles for driver families, with the GPU and the NPU among them.
- **Requirements for every role** replace the two closing paragraphs.
- **It answers most of the check of the second text.** What became of each of the twelve proposals is in the check's last section. The last one, §77's list of 26 engineering agents, you answered later the same day (item 189).

What item 168 changed, by the areas you named:

- **Security.**
  - A role for the compositor as a security boundary between programs (65).
  - Role 16 is the Chief Security Architect, and accepts no change that weakens a security invariant for performance or convenience.
  - Two requirements: deny by default, and the owner's decisions stay the owner's.
  - Named in the roles that own them: speculation controls on every processor (4); `unsafe` confined to the listed files (3); third-party drivers in user mode only (9); the firewall, TLS and VPN (12); constant time and zeroization (17); verify before parse (18); sessions and elevation (21); no install-time code (22); Secure Boot, the TPM and measured boot (30).
- **Performance.** Role 23 is the Chief Performance Architect, and performance budgets are routed through it. The NPU joins role 53's resource policies.
- **Native SDK.** A requirement states the SDK-only rule in full, and role 19 enforces it. Role 19 defines each interface once in the interface language, with a stable C ABI. Role 18 owns the runtime library and the route to Rust `std`.
- **Native desktop and GUI.**
  - Role 20 owns the rest of the UI toolkit and allows no web view, browser engine or foreign toolkit.
  - A role for the text engine, fonts and input methods (66).
  - "The desktop shell", search and notifications in role 49.
  - A management GUI that covers every administrative operation, remote administration and remote desktop in role 50.
- **CPU, GPU, NPU.**
  - A requirement to discover capabilities and report them truthfully.
  - A fallback display path, and no claim of acceleration without a working driver (55).
  - No client can read memory another client left behind.
- **Left without an owner by the directive's own sections.** The boot manager (7); ACPI runtime evaluation (8); continuous integration and its gates (25); milestone exit tests (45); original source, provenance and licensing (67).
- **One merge.** Your first requirement and your sixth opening paragraph said the same thing. They are one sentence now, with every element of both.
- **Form.** Role titles and requirement headings are bold, and the apostrophe is the plain one.

How the text was put in:

- **Your third text was taken from your message** and compared with the second, role by role. The changes were then applied by a script, each exactly once, so the list of 47 is the whole difference in words.
- **Line 35 is where the old sentence stands in revision 7.1,** which the main checkout still held that day. In revision 7.4 it was line 36. Your text replaces that sentence; the nine roles it named are all among your roles.
- **Nothing else in the directive changes.** The rest of §1 follows your text as before.
- **The first and second versions are kept only in this branch's history,** at commits `fc92eca` and `453fded`.

## Task 18b lands through the second step-3 batch (item 167): Accepted 2026-11-11

Item 113 asks for the kernel's random-number generator before S3-5b lands. S3-5b is in the second step-3 batch (pull request 16), and that batch still draws straight from RDSEED and RDRAND in two places: the random place of a mapping (`memory_object.rs`) and the base of the kernel stacks' region (the framework's `stack.rs`). Task 18b, the generator in the kernel and the loader, was built on a branch of its own from `main` (`claude/18b-kernel-random`).

On 2026-11-11 the architecture-review session put three recommendations to the owner, and the owner answered **"Accept all"**. Two of them concern this batch; the third was about pull request 17. The session that keeps this batch read the questions and the answer in that session's record before writing this.

| # | Question | Answer |
|---|---|---|
| 167, answered | How 18b lands: through the next batch, pull request 16, and not a pull request of its own? That batch cannot be offered until the generator is in it (item 113), and the two direct draws it adds are converted there. Before it is offered, the architecture-review session finishes reading the parts of 18b it has not read. | **Accept** |

- **Item 166** was accepted with it: the stack region's base takes its random value from the loader's generator, 8 bytes directly after the 64-byte seed in boot info 0.6's secret area. The session that builds 18b records it on `claude/18b-kernel-random`, and it reaches this sheet when that branch is merged here. What it changes in ADR-0004 Amendment 2 is the note on A4 and A5 there.
- **Item 165** is the owner's own text for CLAUDE.md §1 (revision 7.5). It came to `main` with pull request 17, and its record is the section above.
- **Done on 2026-11-11:** 18b (`a11202a`) is merged into this batch at `c2245ef`, and the merge moves both draws to the generator. Checked under QEMU only; no person has read it.
- Merging pull request 16 still takes your word, and item 70's 100 commits stand.

## §77 points to §1 (item 189): Accepted 2026-11-11, revision 7.6

| # | Question | Answer |
|---|---|---|
| 189, answered | Replace §77's list of 26 agents with a pointer to §1? This was proposal 11 of the roles check (`ROLES_CHECK_2026-11-11.md`). | **Yes: "Yes, point to §1"** |

What it changes, in CLAUDE.md 7.6:

- **§77 now reads:** "The specialist roles and their responsibilities are in §1. Agents are given bounded tasks from them, as §1 and §78 say."
- **Its last line stays:** "Do not execute every agent simultaneously without task independence."
- **Nothing else changes.** Revision 7.5 is kept at `docs/engineering/CLAUDE-v7.5.md`.

Why: §1 has listed 67 specialist roles since revision 7.5, and §77's 26 agents overlapped them with another count. Every one of the 26 has a role in §1: the NPU is role 56, source provenance is role 67, and context management is role 28 with the requirement to keep durable engineering records.

## The randomized model lands with 18b (item 190): Accepted 2026-11-11

A randomized model of the generator's policy was built as a host test after 18b's final commit (TASKS item 37 (c)), and the architecture-review session put one question to the owner. The owner answered that session on 2026-11-11: "Yes, with 18b". The landing session did not hear the answer; it read it in that session's transcript.

| # | Question | Answer |
|---|---|---|
| 190, answered | Does the randomized model of the generator's policy (TASKS item 37 (c), `claude/18b-random-model` at `dabe70b`, nine commits on 18b's final commit) land with 18b in pull request 16, or later on its own? | **With 18b: "Yes, with 18b"** |

- **Done on 2026-11-11:** merged into the second step-3 batch at `fe457f2`, right after 18b's merge (`c2245ef`).
- It adds a host test file, nine negative controls in `plant_faults.py` and its records. It changes no code of the generator.
- No person has read the model.
- Merging pull request 16 still takes your word.

## S3-6: what events, ports and `clock_read` leave open (items 169 to 187): Accepted 2026-11-11

ADR-0005 C9 (ports), C10 (events) and C13 (`clock_read`) were accepted on 2026-11-09. Task S3-6's research ledger, `docs/research/2026-11-11-events-ports.md`, found 19 points those three leave open. Each fixes what a program sees at the system-call boundary, which is the owner's (CLAUDE.md §84). The coordinating session checked every shape, put them to the owner as items 169 to 187 with one recommendation each and four marked "Look" (169, 178, 179, 187), and the owner answered **"Accept all"** on 2026-11-11. They are ADR-0005 Amendment 7, F1 to F19, in the same order; the full text of each, and what was rejected, is there and in the ledger.

| # | Question | Answer |
|---|---|---|
| 169, answered | Is `port_packet` a fixed 32-byte record of C9's six fields with no `size` field, as an exception to ADR-0005 P4 for this record? (**Look**) | **Accept** |
| 170, answered | Does `object_wait_async(port, object, key, signals)` need `write` on the port and `wait` on the object, take no options argument, and fail in D5's order? | **Accept** |
| 171, answered | Does `port_wait(port, deadline) -> packet` need `read`, use `wait_one`'s deadline, answer `timed_out` and `canceled` as `wait_one` does, and consume a packet when it is taken even if the copy then faults? | **Accept** |
| 172, answered | Does `port_cancel(port, object, key)` need only `write` on the port, remove every matching binding and queued packet silently, and answer `not_found` when nothing matched? | **Accept** |
| 173, answered | Is `object_signal` events-only and `signaled`-only in v1, one atomic `(old & !clear) | set`, with `wrong_type` for a non-event? | **Accept** |
| 174, answered | Are the default rights named `event_rights` and `port_rights`, with C6's rights? | **Accept** |
| 175, answered | Three new per-process count quotas, `events`, `ports` and `bindings`, with a binding charged to the process that bound it? | **Accept** |
| 176, answered | Does `wait_one` work on an event and answer `access_denied` on a port, with no signals on ports in v1? | **Accept** |
| 177, answered | May the same port, object and key be bound twice, giving two bindings and two packets? | **Accept** |
| 178, answered | Does `clock_read() -> nanos` read the monotonic clock only, take no argument, and have the one status `fault`? (**Look**: the task contract had said "no errors") | **Accept** |
| 179, answered | When a binder exits while another process holds the port, do its packets stay queued and stay charged to its account until read, cancelled or the port closes? (**Look**: the task contract had asked for no charge left at once) | **Accept** |
| 180, answered | Is a binding's storage refunded when its packet is read, when it is explicitly cancelled and when the port closes, and not on an implicit cancel? | **Accept** |
| 181, answered | Is the mask left unchecked against the object's type, as with `wait_one`? | **Accept** |
| 182, answered | Is `trigger` the mask asked, and `observed` all of the object's signals when the packet was queued? | **Accept** |
| 183, answered | Do packets leave in the order queued, with no bound per port beyond the binders' quotas? | **Accept** |
| 184, answered | Does an implicit cancel follow the handle the binding was made through, not the object? | **Accept** |
| 185, answered | Do `event_create()` and `port_create()` take no argument and answer `fault`, `limit` or `no_memory`? | **Accept** |
| 186, answered | Can any object `wait_one` can wait on be bound: channel ends, processes, threads and events? | **Accept** |
| 187, answered | Does S3-6 leave out packets a program queues itself and edge-triggered or repeating bindings, and leave the `Timer` object owed under P3 as TASKS item 36? (**Look**) | **Accept** |

- **Two of them correct the coordinating session's own task contract** (TASKS, contract S3-6): item 178 ("no errors" was a mistake: a call with a result has `fault`) and item 179 (an exited binder's charge can outlast it on a shared port).
- **Item 169 is an exception to an accepted sentence**, ADR-0005 P4's rule that every structure crossing the boundary begins with a size, for `port_packet` only.
- **Item 187 leaves P3's `Timer` object owed**, not dropped. TASKS item 36 tracks it.
- **Recorded with them, and no decision:** the call numbers (9, 10, 15 to 19), the change to two reserved calls' error sets, and `origin.kernel` and `user-abi` going from 0.5 to 0.6.
- **Nothing of this is built into the batch on the day of the answer.** No behaviour of the seven calls has run. Two pieces were built ahead under §84 and are not merged: the framework's protocol core (`claude/s3-6a-port-core`) and the count quotas of item 175 (`claude/s3-6-events-ports` at `b40d569`). Each lands only after the coordinating session has read it and run the gates on the merge.
- **Built since, in this batch:** the protocol core at merge `9889fcc`, a fix to the channel quotas at `d8e9d49`, and the seven calls with their quotas at `15baed9` (task S3-6 stage 2). The coordinating session read each against Amendment 7 and ran the check, the boot test and the boot matrix on the merge, under QEMU only. No person has read them.
- Merging pull request 16 still takes your word.
## The requirements matrix's shape (items 191 to 196): Accepted 2026-11-12

CLAUDE.md §1 makes 100% coverage of approved requirements the completion target, measured against a versioned requirements matrix (revision 7.5, item 165). TASKS item 35 builds it. Its session found six questions of shape that the directive leaves open, and the coordinating session put them to you on 2026-11-11 with one recommendation each, adding one rule to item 191. You answered **"Accept all 30"** on 2026-11-12, which covers these six and items 197 to 220 below.

| # | Question | Answer |
|---|---|---|
| 191, answered | What one row is: one row per statement of CLAUDE.md 7.6 (1,382) and per decision of an accepted ADR (221), 1,603 rows when counted on `main` at `405495c`. Decision-sheet items are cited by rows and are not rows. A statement that asks for nothing keeps a row marked as information, and is not counted. With the coordinating session's addition: every answered decision item is named by at least one row or listed as asking for nothing (a process rule such as item 70 or 190), and the gate checks it. | **Accept** |
| 192, answered | Where and in what form: Markdown tables under `docs/requirements/`, one file per PART of the directive and one per ADR, and a README with the rules, the directive's revision and the scope changes. The tables are the only copy. | **Accept** |
| 193, answered | `built` and `done`: `built` is implemented with evidence but short of the row's scope (QEMU only where the scope is hardware); `done` is acceptance criteria passing within the declared scope. Each row names where its evidence ran (host tests, emulation, hardware-assisted virtualization, physical devices), and the gate refuses `done` below the row's scope. The figure counts `done` only, with `built` beside it. | **Accept** |
| 194, answered | Evidence: references the gate finds in the tree (a file, a test by file and name, a boot proof by name, a `cargo xtask` command). A `built` or `done` row names at least one. Each row says who reviewed it (nobody, an AI reviewer, a named person), and the gate prints how many a person reviewed. | **Accept** |
| 195, answered | Acceptance criteria: a `not-started` row may lack them, and cannot leave that state without them, written by its task's §78 contract. | **Accept** |
| 196, answered | Scope changes: a table in the README, one line per approved change (item, date, what changed, rows touched). A removed row stays, marked `removed` with its item, and is not counted. The table starts with the changes already approved, among them the Server edition (items 71–76) and the hardware scope (item 88). | **Accept** |

- **What item 193 means today:** no kernel, loader or driver row can be `done`. Their evidence is QEMU's and CI's virtual machines, and their scope is hardware.
- **Item 191's addition is the coordinating session's.** Some answers are recorded only as a note, such as item 163 in ADR-0005's "Second note on D5", and a count of ADR rows alone would miss them.
- **Nothing is built.** TASKS item 35's session builds the matrix from `main`. Its gate will refuse the second step-3 batch's tree until rows exist for the batch's ADR decisions, and the coordinating session plans that order.

## N14 step 4: `origin.core` and the Diagnostics domain (items 197 to 220): Accepted 2026-11-12

ADR-0011 N14's step 4 is "`origin.core`, then one end-to-end service domain: Diagnostics first, because it is the smallest. Measure it (N8)." Its research ledger, `docs/research/2026-11-11-n14-step4-scope.md`, found 24 points that the accepted texts leave open. The coordinating session checked each against CLAUDE.md 7.6, ADR-0005 A6, ADR-0011 N8 and the system threat model, numbered them 197 to 220 (the ledger's candidate n is item 196 + n), and put them to you on 2026-11-11, six marked "Look". You answered **"Accept all 30"** on 2026-11-12.

| # | Question | Answer |
|---|---|---|
| 197, answered | Do step 4's programs reach ring 3 inside the kernel's image, laid out at build time and parsed by nothing at run time, until the Loader Service exists? (**Look**) | **Accept** |
| 198, answered | Is `origin.core` one stateless image per release, mapped read-execute into every process at a random place before its first thread, once, and never unmapped or changed? | **Accept** |
| 199, answered | Does the launch path bind each program's imports from `origin.core` from a table made at build time, read-only before the first thread? | **Accept** |
| 200, answered | Does `origin.core` hold only the generated stubs in step 4, with P8's helper deferred until a kernel fast path is designed with N8's figures? (**Look**) | **Accept** |
| 201, answered | Does `origin.core` export exactly OIDL's generated entry points, versioned by `user-abi`, with the psABI revision pinned before the first export? | **Accept** |
| 202, answered | Are the stubs naked functions, with a gate holding one `syscall` per number in `origin.core` and none in any other image the kernel carries? | **Accept** |
| 203, answered | Does the kernel know each call's offset from the build and record `origin.core`'s base when it maps it (Zircon's method), rather than take a table from a loader (OpenBSD's)? | **Accept** |
| 204, answered | Does a call from anywhere but its own stub stop the thread as a fault does, rather than answer `access_denied` as A6 does? (**Look**) | **Accept** |
| 205, answered | Do the kernel's own proof processes keep A6's range, while every other process is pinned per call? | **Accept** |
| 206, answered | Does O2 close for step 4 by absence, with the thread and process calls built in step 5 with their quotas? (**Look**) | **Accept** |
| 207, answered | Is the ledger's candidate 11 (one create-and-start call, a `threads` count, a reserve of run-queue slots for the kernel) where step 5 starts? | **Accept**, decided again with step 5 |
| 208, answered | Is the ledger's candidate 12 (creation and start behind a named capability; a change rate above 10^9 refused) where the Loader Service starts? | **Accept**, decided again with the Loader Service |
| 209, answered | Is the kernel-wide bound the worst-case figure of a process's limits, paid out of its creator's own, with the kernel's root sized at boot less a reserve? | **Accept** |
| 210, answered | No implicit default quotas: each kind given deliberately, step 4's limits explicit, and the Loader Service's defaults decided with its manifest? | **Accept** |
| 211, answered | Does a launcher fill a directory through a `setup` interface on its BOOTSTRAP, with `add`, `limit` for a full table and a new appended status for a key already held? | **Accept** |
| 212, answered | Does a provider receive connections as a one-way `accept(interface_id, major, server)` on a `provider` interface? | **Accept** |
| 213, answered | Does step 4 go ahead with I2 "Partly", with I2's closure moved to "before any claim about real hardware, and before any program that is not first-party runs in ring 3"? (**Look**) | **Accept**. Nothing is rented |
| 214, answered | Does ring 3's clock stay at full resolution, with K15 closed as accepted under AC5? | **Accept** |
| 215, answered | Is the `Timer` object left out of step 4, still owed under P3? | **Accept** |
| 216, answered | Does `origin.diagnostics` 0.1 serve the boot report (the verdict and each processor's facts, behind a capability), with the kernel log in a later minor? | **Accept** |
| 217, answered | Does the Diagnostics service read the report through one kernel call, gated by a kernel capability only it holds? | **Accept** |
| 218, answered | Does N8's measurement cover the round trip on one processor and on two, with p50 to p99.9, beside the ping-pong, a null call and `clock_read`, against a hypothesis written first? | **Accept** |
| 219, answered | Is N8's figure on declared hardware owed before any performance claim and before release qualification, with step 5 not waiting for it? (**Look**) | **Accept** |
| 220, answered | No call to drop a message: does a service close a connection whose next message it cannot take? | **Accept** |

Where they are written:

- **ADR-0011 Amendment 2, L1 to L12:** items 197–203, 205, 213, 216, 218 and 219. ONBF §8.3 gains a note for item 197, and the system threat model's "What must exist" and AC6 change with items 206 and 213.
- **ADR-0005 Amendment 8, G1 to G12:** items 204, 206–212, 214, 215, 217 and 220. It follows Amendment 7, which is only in the second step-3 batch, so it is written there and reaches `main` with that batch. So do the system-call threat model's rows E8, O2, D11, K5 and K15 and its list "What must be closed", whose K rows are only there.

What the six marked "Look" change in accepted text:

- **Item 197:** ONBF §8.3 gives mapping to the Loader Service; until it exists, the kernel carries step 4's first-party programs. CLAUDE.md §11's sentence that `onbf-pack` "converts the linker output to `.ose`" is your text and is not changed; under item 197 that conversion waits for M6. Whether §11 should say so is yours to ask for.
- **Item 200:** ADR-0005 P8's helper in `origin.core` waits for a fast path designed with N8's figures.
- **Item 204:** for every process pinned per call, a call from outside its stub stops the thread, where A6 answered `access_denied`.
- **Item 206:** O2 closes for step 4 by absence, where the system-call model said it closes "with the calls that create them".
- **Item 213:** I2 stays "Partly". Renting a machine to read ADR-0017's controls back on silicon would be external spending, which is yours, and nothing is rented.
- **Item 219:** N8's "before a second one is built" becomes "before any performance claim and before release qualification".

Also:

- **Items 207 and 208 are drafts.** Their exact shapes are put to you again when step 5 and the Loader Service begin.
- **Owed before code:** the System V x86-64 psABI revision, pinned before the first export of `origin.core` (item 201, CLAUDE.md §17).
- **Recorded, and no decision:** S4-0, ADR-0005 E1's 64-bit handles (item 109), lands before `origin.core` and takes `user-abi` to 0.7; `origin.directory` goes to 0.2 in S4-4 and `origin.diagnostics` starts at 0.1 in S4-5.
- **Nothing is built.** Step 4 starts with S4-0 once the second step-3 batch is on `main`. When built, it runs under QEMU and as KVM guests in CI, and nothing will have run on a declared machine.

## The requirements matrix: two more states, the owed list and quoting by title (items 221 to 223): Accepted 2026-11-12

Building the matrix (TASKS item 35) took three things that items 191 to 196 do not say. The coordinating session numbered them 221 to 223 and put the first two to you on 2026-11-12, recommending both; the matrix session put all three to you in its own session. You answered **"Accept both"** in the coordinating session the same day, and then **"Accept 223"** when the coordinating session put the third to you.

| # | Question | Answer |
|---|---|---|
| 221, answered | Two more states for a row: `partial`, where part of it is implemented with evidence and its limitations say what is missing, and `not-verified`, where something is in the tree and the gate can find no evidence for it. Neither counts as coverage; both are printed beside the figure, with `built`. | **Accept** |
| 222, answered | A second kind of entry in the README's list of answered items without rows: `owed`, for an item whose deciding text is not in the tree yet. Today that is items 204, 207–212, 214, 215, 217 and 220, whose text is ADR-0005 Amendment 8, in pull request 16. Rows replace the entry when the text lands. | **Accept** |
| 223, answered | A decision of an ADR is quoted by its title only, so the gate does not see a change to its body under the same title. | **Accept** |

- **Item 223 accepts a limit of the gate,** which the matrix's README already lists under what the gate does not check. A reworded decision under an unchanged title has to be caught by whoever changes the ADR, who updates the decision's rows by hand.
- **Built:** the matrix and its gate, on `claude/dazzling-jackson-9eca1b`, not yet landed. Both states and the `owed` list are in it already; its README and TASKS item 35 will name these items.

## The first boot on a rented bare-metal machine (items 224 to 236): Accepted 2026-11-12

You asked whether bare metal is possible for testing, and answered "Yes, plan it" on 2026-11-12. A session of its own wrote the plan, `docs/research/2026-11-12-first-bare-metal-boot.md`. The coordinating session checked four of its statements against the code at `e6456dc` (identity maps for firmware-reserved memory are not built; the kernel prints no scope line; the boot proofs write only to the boot test's own disk; at most 64 processors are started), numbered its eleven decisions 224 to 234 in its order, and put them to you with three marked "Look". You answered **"Accept all 11"** the same day.

| # | Question | Answer |
|---|---|---|
| 224, answered | Provider: Latitude.sh, billed hourly: an `m4.metal.small` (EPYC 4244P, Zen 4, $0.41 an hour) for rentals A and B, and optionally one `f4.metal.large` (EPYC 9275F, Zen 5, $2.62 an hour) for rental C? | **Accept** |
| 225, answered | A budget cap of $10 (₹937) of machine time for all rentals together, with a stop to ask you before going past it; the $5 card hold outside it? | **Accept** |
| 226, answered | You sign up personally, and verify with a government ID through Stripe Identity if you are content to share it, otherwise with $100 of credit? (**Look**) | **Accept** |
| 227, answered | You do every dashboard action and hold every credential; Claude prepares the checklist and the image, reads the logs, and runs commands in rescue Linux only with an SSH key you add for that rental? | **Accept** |
| 228, answered | Rental A once you have signed up; rental B after identity maps land and pull request 16 merges; rental C only if B's serial console worked? | **Accept** |
| 229, answered | Does the deadline "identity maps must land before real hardware" (items 8 and 12) apply to rented servers too? (**Look**) | **Accept** |
| 230, answered | Accept by name T4's two windows, T5, T6, T8, T9 and T23, for bench boots on rented servers only? (**Look**) | **Accept** |
| 231, answered | Boot with the developer-mode loader and Secure Boot off, with no keys enrolled and no firmware variable written, and any firmware setting changed put back before deletion? | **Accept** |
| 232, answered | Commit the record and Origin's serial log with addresses and server IDs removed, and keep raw firmware tables and hardware dumps private, with their SHA-256 in the record? | **Accept** |
| 233, answered | Does the record claim bench evidence only, so that I2 stays Partly, E12 stays Open and no requirements row becomes done on it? | **Accept** |
| 234, answered | No self-hosted GitHub runner for now, since the repository is public? | **Accept** |

- **Nothing is rented and nothing is spent yet.** Signing up, the card and the identity check are yours (items 226 and 227). Rental A, on the provider's rescue Linux only, can start once you have signed up (item 228).
- **Rental B, Origin's first boot on a physical machine, waits** for identity maps for firmware-reserved memory (item 229 keeps items 8 and 12) and for pull request 16's merge.
- **Item 230 accepts six threats by name, for bench boots on rented servers only.** It is written into `THREAT_MODEL_IOMMU.md`'s list "before real hardware" and beside ADR-0009 H6. It does not reach a volunteer's machine, a release or any claim, and T14 is not accepted: identity maps close it.
- **Item 233:** a rented machine is bench equipment outside ADR-0009 A1's scope, so its record qualifies nothing.
- **Corrected after your answer: the prices.** Item 224 quoted the pricing page, whose "/hr" figure is the monthly price over 730 hours. Latitude's API, read by the bare-metal session with your key on 2026-11-12, gives hourly billing at $0.81 an hour for `m4.metal.small` in the US, Canada, Germany and the Netherlands, and $6.04 an hour for `f4.metal.large`, in stock only in Singapore and Tokyo. Rentals A and B fit item 225's $10 cap, at about $0.81 (at most $1.62) and $2.43. Rental C does not: its worst case passes the cap, so it runs only if you raise the cap or choose another machine. Items 224 and 225 stand as answered, and nothing was bought on the old figures.
- **Found, not changed:** ADR-0009 Amendment 1's table says Clearwater Forest was introduced in March 2026, and Intel's specification page for the Xeon 6990E+ gives a launch date of Q2'26. It is in the scope either way. Item 257 corrected it on 2026-11-12.

### Rentals through Latitude's API (item 235, changing item 227): Accepted 2026-11-12

After signing up with Latitude.sh, you told the bare-metal session to "try their API and make it automate from your side, money is also matter". That changes item 227, which had you doing every dashboard action. The session wrote a rental tool, `developer-tools/bench/latitude.py`. The coordinating session read it and found two faults that could cost money: a retried create could make a second server, and an unconfirmed deletion was recorded as done. Both were fixed (`70e596d`), with seven offline tests. The coordinating session put the change to you as item 235, and you answered **"Accept 235"**.

| # | Question | Answer |
|---|---|---|
| 235, answered | Change item 227: Claude runs the rentals through Latitude's API with `developer-tools/bench/latitude.py` once its money faults are fixed, and you sign up, create the API key and save it to the token file yourself, approve each rental's cost in chat before it is bought, and revoke the key when the rentals are done? | **Accept** |

- **Item 227 otherwise stands.** You hold every credential, and no Claude session creates the key, reads it off a page, or writes or prints it. The tool reads the token file only to send the key to `api.latitude.sh`.
- **Every purchase still needs your yes in chat, with the item and the total.** The tool's `--yes` follows that answer and never stands in for it. Item 225's $10 cap is enforced by the tool's own ledger.
- **What the tool cannot guard:** Latitude's API cannot set a deletion time, so the watchdog that deletes a server at its deadline runs on the Mac. Keep the Mac plugged in, lid open and online until `status` shows the server deleted.
- **Rental A done on 2026-11-12, $0.81 of the $10 cap.** You approved its cost in the bare-metal session ("Yes, rent it"). One `m4.metal.small` in Amsterdam ran for 9 minutes 11 seconds, was billed one hour, and its deletion was confirmed by the API. No Origin code ran. What the machine showed is in `docs/research/2026-11-12-rental-a-findings.md`. The serial console is COM2, and the firmware has no IVMD block. The raw dumps stay private (item 232).
- **Not in the repository yet.** Before rental A the tool had not been run against Latitude's API. It is on `claude/first-bare-metal-boot` (`11bb986` and `70e596d`), and it lands with a later batch, since it is code.

### How rental B starts Origin (item 236, changing item 231): Accepted 2026-11-12

Rental A showed that the rented server's management controller drops the serial console at every reset. Item 231's way of starting Origin, picking the disk once from the firmware's boot menu over that console, would have to be done blind. The bare-metal session proposed another way and put it to you in its own session, where you answered "Yes, replace the file". The coordinating session numbered it item 236 and put it to you, and you answered **"Accept 236"**.

| # | Question | Answer |
|---|---|---|
| 236, answered | Change item 231's boot method for rental B: put Origin's developer-mode loader over the file the firmware's first boot entry starts (on the rented board, `\EFI\ubuntu\shimx64.efi` on the first disk's EFI system partition), with the kernel at `\EFI\ORIGIN\KERNEL.ONBF` on the same partition, instead of picking the disk from the boot menu? | **Accept** |

- **The rest of item 231 stands:** no UEFI variable is written, no firmware setting is changed, and Secure Boot stays off.
- **Its cost:** the provider's system on that disk no longer starts. The server is deleted and its disks erased after each rental, and the provider's rescue mode, which starts from the network, can still recover it.
- **Rental B still waits** for identity maps (item 229), which its tool enforces. The tool (`b56a99b` on `claude/first-bare-metal-boot`) has not run, and the coordinating session reads it in full before it does.

## The fingerprint records a handle's width (item 237): Accepted 2026-11-12

Task S4-0 made a handle 64 bits (ADR-0005 E1, item 109), and `origin.kernel` and `user-abi` went to 0.7. OIDL §13's canonical description does not record how wide a handle is, so 0.7's fingerprint came out identical to 0.6's: the lock, which is there to show every ABI change, did not show this one. The session that built S4-0 proposed recording the width, the coordinating session numbered it item 237 and put it to you, and you answered **"Accept 237"**.

| # | Question | Answer |
|---|---|---|
| 237, answered | Does OIDL §13's canonical description record a handle's width, as format `oidl-fingerprint 2`, with every library's lock recorded again once while every library is at major 0? | **Accept** |

- **Why now:** at major 0 a changed fingerprint is reported and not refused (OIDL §9, ADR-0005 P12), so recording every lock again costs nothing. From major 1 it would be a break.
- **The alternative, not chosen:** leave the description as it is, since a handle's width can change only through a revision of OIDL §10, which is yours anyway.
- **Not built.** TASKS item 39 builds it: the generator's description, OIDL §13's text, and every lock recorded again. Until then §13 carries a dated note.

## Performance cost policy (ADR-0018, items 238 to 246): Accepted 2026-11-12, nothing built

You asked the architecture-review session on 2026-11-12: "Have you considered zero performance tradeoffs? if need to consider zero performance tradeoffs what do you do?" Nobody had. CLAUDE.md §2 puts correctness and security above performance, each ADR lists its trade-offs in prose, almost no cost is measured, and the budgets file of item 115 is not written. On your "Yes, write them" that session wrote nine decisions, each checked against CLAUDE.md 7.6 and ADR-0001 to ADR-0017. The coordinating session numbered them and put them to you once. You answered **"Accept all 9"** in the coordinating session the same day. They are V1 to V9 of `docs/adr/ADR-0018-performance-cost-policy.md`, in this order.

| # | Question | Answer |
|---|---|---|
| 238, answered | What "zero performance trade-offs" means for Origin: "no avoidable cost". Performance is given up only where (a) a P0 invariant, a rule of CLAUDE.md or an accepted ADR needs it, (b) no design we know gives the same result for less, and (c) the price is written in the cost ledger. Literal zero is not adopted, and §2's order does not change (V1). | **Accept** |
| 239, answered | Where the rule lives: a new ADR, "Performance cost policy", holds these decisions. CLAUDE.md is not changed now (V2). | **Accept** |
| 240, answered | Three ways to state a cost: every design decision from here on states its performance cost as one of "none, by construction", with the reason; "measured", with the figure and where it was measured; "unmeasured, owed", with the model it is estimated from (V3). | **Accept** |
| 241, answered | The order of choice: a design takes the first of these that holds its invariant, and its ADR says where it stopped and why: checked when the code is built; checked once, at load, at boot, or when a handle or a mapping is made; checked on each operation, in the cheapest measured form (V4). | **Accept** |
| 242, answered | One cost ledger, in the budgets file: `PERFORMANCE_BUDGETS.md` holds two tables: the budgets of item 115, one row a path; and the cost ledger, one row for each place the design pays on each operation or pays a price nobody has measured. A ledger row gives the path, what the cost buys (the ADR decision or the directive's section), the estimate and its model, the measured figure and its environment, the cheaper design considered, and what would let the cost be lifted. Its first fill is made by reading the Trade-offs of ADR-0001 to ADR-0017 and the threat models (V5). | **Accept** |
| 243, answered | The budgets file comes first: TASKS item 26 is built before any new figure is recorded: a hypothesis and its model for each path the boot already times, then the trends. No figure fails CI until declared hardware exists (V6). | **Accept** |
| 244, answered | How a protection's price is measured: as a pair. One commit is built twice, once as it is and once with one named edit that takes the protection out, booted in turn on the same machine in the same run. The price is the difference, given with its spread. A script applies the edit to an exported copy, the way boot-proof controls are planted (ADR-0013). No switch that turns a protection off enters the tree, and the second kernel is never signed or packaged. Where a protection cannot be taken out without a redesign, its price comes from a stated model and is marked so (V7). | **Accept** |
| 245, answered | A gate: `cargo xtask check` refuses an ADR or an amendment accepted after this one with no "Performance cost" row in one of item 240's forms; a "measured" or "owed" cost that names no ledger row; and a ledger row whose ADR decision does not exist, or whose figure has no environment (`emu`, `virt`, `hw`, the requirements matrix's words). ADR-0001 to ADR-0017 are not edited: the ledger lists each of them, with its rows or with "none" and the reason (V8). | **Accept** |
| 246, answered | What may be claimed: until a figure comes from declared hardware, the most a document says is "no known avoidable cost; unmeasured on a real processor". "Zero-cost", "zero overhead" and "zero performance trade-offs" are not said of Origin as a whole. One mechanism may be called "no cost by construction", with its reason. A rented server's figures are bench figures (item 233) (V9). | **Accept** |

- **What they change:** no word of CLAUDE.md and no accepted ADR. No ABI, format or interface moves.
- **Nothing is built.** The budgets file is TASKS item 26. The ledger's first fill and the gate of item 245 are a new task, which the coordinating session numbers.
- **Nothing is measured.** Every figure today is from QEMU's software processor or from CI's KVM guests, and neither offers IBPB (ADR-0011 L12). Item 246 is all that can be said until a declared processor runs.
- **Items 224 to 237 are not in this tree.** They are answered and recorded on other branches (pull request 20, and the record of item 237), and they join this sheet when those land. Item 233, which item 246 cites, is one of them.
- **No person has reviewed the ADR.**

## Milestone exit tests, and two launch dates in ADR-0009 (items 252 to 258): Accepted 2026-11-12

CLAUDE.md §82 forbids marking a milestone complete without its exit tests, and decision item 122 put them in `docs/ROADMAP.md`. No exit test existed, and `docs/STATUS.md` marked M0, M1 and M2 done. TASKS item 25's session proposed the tests below, each tied to rows of the requirements matrix and checked against what the tree shows; the coordinating session read them against §74, §82 and the final rules, changed M0-7 (no gate over task contracts) and added M6 to the milestones already started. Items 257 and 258 came from TASKS item 16, which read Intel's pages again for the CPU identification table. You answered "Accept all 7" in the coordinating session.

| # | Question | Answer |
|---|---|---|
| 252, answered | M0's exit tests, M0-1 to M0-7: `rust-toolchain.toml` as §8 has it and `verify.sh` passing on a clean tree, recorded; §10's three regression tests, the `wcslen` one inside the `no_std` loader; CI on every pull request and on `main` with exactly the pinned compiler, its commit checked, `--locked`, `verify.sh` and `cargo xtask check`; `check` passing; the release identity generated from `origin-version.toml`; `Cargo.lock` holding only the workspace and the approved Loom exception; the records kept, with the requirements matrix and the provenance table gated and task contracts written from the template and checked in review, with no gate over them? | **Accept** |
| 253, answered | M1's exit tests, M1-1 to M1-5: the loader reads, verifies, places, relocates and enters the kernel; the memory handoff, validated by the kernel; diagnostics on the UART the firmware names and on the framebuffer, with a fault report; a tampered image, a wrong key and a bad signature each refused; all of it on at least one physical machine in ADR-0009 Amendment 1's scope, with a record. Secure Boot integration and its first stage (S19-12, S19-15) and recovery boot (S19-13) go to M12? | **Accept** |
| 254, answered | M2's exit tests, M2-1 to M2-6: CPU initialization, with a processor below x86-64-v3 refused; the core generation named at boot (TASKS item 16); exceptions; the APIC timer and I/O APIC interrupts, edge and level; frames, the kernel's page tables, heap and page faults; all of it on at least one physical machine in scope, with each boot proof's negative controls. SMP, topology and shootdowns go to M3; user address spaces and speculation controls to M4? | **Accept** |
| 255, answered | A milestone whose scope is hardware is "built", never "done", on evidence from QEMU or KVM guests; "done" needs a hardware record under `docs/hardware/records/` (§74, final rule 30)? | **Accept** |
| 256, answered | The rule for later milestones: their exit tests are written in `docs/ROADMAP.md` before the milestone's first task contract, and now for the milestones already started (M3, M4, M5, M6 and M10), and come to you as one item for each milestone; each test names its entry point, its negative controls and its matrix rows; a row no sentence of §82 names goes to the milestone that names its subject, else M13; a milestone is done when every test passes in its scope and every row it names is `done`; the Server edition's work is placed by ADR-0014 S2 and ADR-0015 D9? | **Accept** |
| 257, answered | ADR-0009 Amendment 1, A1's table: Clearwater Forest from "introduced March 2026" to "Q2 2026, by Intel's product pages" (Intel's ark gives Q2'26 for all four Xeon 6900E+ processors)? | **Accept** |
| 258, answered | The same table: Wildcat Lake from in the scope "when they ship" to "April 2026" (launched 2026-04-16 as Core Series 3); Nova Lake stays "when it ships"? | **Accept** |

- **No milestone is done today.** Under items 252 to 255, M0 waits for TASKS item 22 (CI runs neither `verify.sh` nor `--locked`), and M1 and M2 wait for a physical machine in the scope. No such machine has run Origin: rental A was a Zen 4 bench machine running its provider's Linux, and rental B will be one too (items 228 and 233). `docs/STATUS.md`'s three cells change to "built; exit tests proposed in `docs/ROADMAP.md`" with TASKS item 25, as the coordinating session decided under §82.
- **Where they are written.** `docs/ROADMAP.md` holds the tests and lands with TASKS item 25 in the third batch. The matrix names items 252 to 256 on rows S82-01, S82-02, S82-03 and S82-19, and items 257 and 258 on row A09-A1. ADR-0009 Amendment 1 carries 257 and 258 in its table and a dated note under it.
- **Next under item 256:** the exit tests of M3, M4, M5, M6 and M10, one item each, from TASKS item 25's session. They are items 259 to 263, below.
- **Found, not changed:** Intel's ISE reference 319433-062 (June 2026) lists Diamond Rapids as family 13h, model 01h, so Amendment 1's evidence line "Diamond Rapids ... is not confirmed by Intel" is out of date. The rule never depended on it. TASKS item 16 records it as a dated note under the amendment.

### The exit tests of M3, M4, M5, M6 and M10 (items 259 to 263, under item 256): Accepted 2026-11-12

Item 256 asked for the exit tests of every milestone already started, one item each. TASKS item 25's session wrote them by its rule, each test with its matrix rows (`docs/ROADMAP.md` on its branch, `b67685d`), and listed six choices inside them with a recommendation each. The coordinating session read them against §24 to §82 and added one choice to item 262: networking in the runtime goes to M10. M7 is not included: nothing parses, builds or installs a `.oapp`, `.osi` or `.od` yet, so its tests are written before its first task contract. Under item 255, each milestone's last test is a run on a physical machine in the scope, with a record. You answered "Accept all 5".

| # | Question | Answer |
|---|---|---|
| 259, answered | M3's exit tests, M3-1 to M3-6: every processor the firmware lists started, with interprocessor interrupts, topology and processors taken offline and back; native 1:1 threads, preempted; §26's scheduling, quotas and safe fallback included; placement that accounts for topology (§27); TLB shootdowns, cross-core races and the Loom models; all of it on two physical machines in the scope, one with SMT and one with hybrid cores, with records? | **Accept** |
| 260, answered | M4's exit tests, M4-1 to M4-7: processes created through the kernel's calls, ended, supervised and cleaned up, a crash contained; each process's own address space, and shared memory through memory objects; typed, authenticated IPC with capability handles; system calls and their error codes, every value from ring 3 checked; ADR-0017's controls in effect on every processor before ring 3 runs anything but a boot proof; isolation mapped to the threat models' rows with negative controls; all of it on a physical machine in the scope? | **Accept** |
| 261, answered | M5's exit tests, M5-1 to M5-6: the driver framework's core; PCIe with VT-d and the AMD IOMMU; NVMe; the storage layers with asynchronous I/O; filesystem foundations only (an accepted on-disk format, its durability semantics, crash consistency, data and metadata integrity, atomic rename, versioned structures, power-loss recovery); all of it on a physical machine in the scope with an NVMe controller. The rest of §40 goes to M9; hot-plug and external-device authorization (S31-12, S32-12, S32-13) to M10? | **Accept** |
| 262, answered | M6's exit tests, M6-1 to M6-6: the userspace ABI written and versioned; the `.ose` loader, fuzzed; the Origin runtime; userspace built for its own target and never for Linux's APIs; the launch capability of ADR-0011 Amendment 1; all of it on a physical machine in the scope. Networking in the runtime (S44-08) goes to M10, with the network stack? | **Accept** |
| 263, answered | M10's exit tests, M10-1 to M10-7: USB through xHCI, descriptors fuzzed; USB4 and Thunderbolt with external-device authorization; networking, Wi-Fi and Bluetooth included; audio and peripherals; power, suspend and resume, with the clocks across sleep; every device standard through the SDK's three layers; all of it on physical machines in the scope, laptops among them? | **Accept** |

- **What they ask of hardware.** M3 needs two machines in the scope, and in practice both makers: Intel's recent client cores have no SMT, so the SMT machine is likely an AMD machine in the scope (a 2026 generation with Zen 5 or newer cores) and the hybrid one a 2026 Intel. None is owned, and none in the declared scope can be rented (ADR-0009 Amendment 1, A1; ADR-0011 L9). *(Corrected 2026-11-12: this line said "an AMD Zen 5 or newer" and "rentable within item 225's cap", which read as if a rented Zen 5 server would do.)*
- **What they ask of design.** M5's filesystem foundations need a successor to OriginFS v0, which never ships (items 1 to 4), with its own ADR. M10's Wi-Fi and Bluetooth can be done only if a chip has a legitimate source (ADR-0015 D6; rows S54-19, S54-20); otherwise they need a scope decision before M10 closes.
- **Where they are written.** `docs/ROADMAP.md` lands with TASKS item 25 in the third batch. The matrix names items 259 to 263 on rows S82-04 to S82-07 and S82-11, and item 262 also on S44-08.

### Corrections to the exit tests after a full read of the design documents (items 264 to 268): Accepted 2026-11-12

Items 252 to 263 were recommended from CLAUDE.md and the requirements matrix. You asked the coordinating session whether it had checked CLAUDE.md and its design and review documents end to end. It had not, and on your "Yes, read them" it read every accepted ADR, the four threat models and the specifications in full. The record is `docs/engineering/DESIGN_READ_2026-11-12.md`, with eleven findings (F0 to F11). Five needed your answer. You answered "Accept all 5".

| # | Question | Answer |
|---|---|---|
| 264, answered | Have TASKS item 25's session place every counted `build` row of the matrix in one milestone, or list it as belonging to none with the reason, and add a gate in `cargo xtask check` that reads `docs/ROADMAP.md`? Where that changes an accepted test, the change comes back to you as one item (F0: the roadmap names 809 of the matrix's 1,651 rows, and about 250 `build` rows of the directive are in no milestone) | **Accept** |
| 265, answered | Do M4-7 and M5-6 each ask for one Intel and one AMD machine in scope, as M3-6 does? Their rows are vendor-specific: VT-d and the AMD IOMMU (S32-07, S32-08), and ADR-0017's Z6, Z7 and Z12 (F3) | **Accept** |
| 266, answered | Does Secure Boot with Origin's own keys (S19-12, S19-15) move from M12 to M9, where the installer guides enrolment, with a test key until the ceremony? The release manifest's verification, the rollback floor and measured boot stay in M12 with ADR-0002's Amendment 2 (F9: `THREAT_MODEL_SYSTEM.md` asks for the Secure Boot keys before Origin can be installed, and ADR-0002 Amendment 1 has the installer guide enrolment) | **Accept** |
| 267, answered | Do M6's and M7's tests take `ONBF.md` §13's nine obligations by reference, each placed in M6 or M7 by its subject and none dropped (F11: §13 is headed "exit criteria for M6/M7", and M6-2 as accepted is weaker)? | **Accept** |
| 268, answered | Is M1-1's signature check met with the test trust store, on a build that says so at every boot, with Origin's own kernel key belonging to the ceremony before the first public release (F1)? | **Accept** |

- **Item 266 changes item 253,** which sent S19-12 and S19-15 to M12. Recovery boot (S19-13) stays there.
- **Item 255 stands, and what the session told you about it is corrected (F4).** It said M1 and M2 could be marked done after "rental C or another in-scope machine". Rental C is an EPYC 9275F, an EPYC 9005: Zen 5 from 2024, outside the scope by ADR-0009 Amendment 1, A1. No machine in the declared scope can be rented (ADR-0011 L9), and buying is off (ADR-0009's update of 2026-11-09). So no milestone from M1 on can be marked done until a volunteer's machine or a bought one exists. The alternative in TASKS item 25's proposal, done for a declared virtual scope now and hardware at M13, was not shown to you. It would first need that scope declared exactly: ADR-0014 S3 names "a KVM guest" and no more.
- **Not decisions: accepted rules the roadmap will state.** A first boot on a machine in scope needs the IOMMU model's list closed or accepted by you for that machine (ADR-0009 H6); item 230 covers rented bench servers only. E12 and I2 come before any claim about real hardware.
- **Recorded with these:** a dated note in ADR-0017's status line, which had not been brought up to item 213 (F7).
- **Performance cost of items 252 to 268** (ADR-0018 V3, accepted as items 238 to 246): none, by construction. They change documents, and item 264 adds one gate on the build host.
- **Where they are written.** `docs/ROADMAP.md` changes with TASKS item 42, given to TASKS item 25's session, and lands in the third batch. The matrix names item 264 on S82-19; 265 on S82-05 and S82-06; 266 on S19-12, S19-15, S82-10 and S82-13; 267 on S82-07 and S82-08; 268 on S82-02.

### The roadmap's further placements, and one row's scope (items 269 and 270): Accepted 2026-11-12

Item 264 asked for every counted `build` row of the matrix to have a milestone, and for any placement that adds to a milestone whose tests you had accepted to come back to you as one item. TASKS item 42 placed them (`docs/ROADMAP.md` at `5e80911`; the list is in that task's record). The coordinating session checked each proposed row's scope against the matrix, and the session that wrote the roadmap checked the two moves below against the ADRs. You answered "Accept both".

| # | Question | Answer |
|---|---|---|
| 269, answered | Accept the 328 rows placed beside the accepted tests of M0 to M6 and M10: M0 47, M1 26, M2 31, M3 25, M4 85, M5 35, M6 63, M10 16? With one change: nine rows proposed for M0 are scoped to hardware and move out, so that M0 stays provable on the build host. ADR-0013's eight (A13-R1 to A13-R7 and A13-Am1) go to M1, and A11-N13 goes to M6 | **Accept** |
| 270, answered | Does row A11-N13's scope in the matrix change from `both/hw` to `eng/host`? Every rule of ADR-0011 N13 is a gate in `cargo xtask check` on the build host, and its evidence ran there | **Accept** |

- **The accepted tests themselves are unchanged** by item 269, beyond what items 265 to 268 changed. The rows are placed beside them.
- **Three of the 328 came after the list was written.** ADR-0018 reached the batch through `main`, and the roadmap gate then asked for a place for A18-V2, A18-V5 and A18-V8 (its record, its cost ledger and its gate; `build`, scope `eng/host`). The session that keeps the batch put them in M0, and they were put to you with the rest.
- **What M0 now needs.** After the move it holds 37 of the added rows (the range that moved also held one row that only informs). 21 of them are not started, all scoped to the build host. Among them: §14's compiler and linker reviews, the overflow checks and integer features (TASKS item 22's second half), `CONTRIBUTING.md`, `SECURITY.md` and `CODEOWNERS` (TASKS item 12), and ADR-0018's ledger and gate.
- **Why ADR-0013's rows go to M1.** Their acceptance is "passes on each declared machine", so they need M1-5's machine, and the boot's verdict and refusal are M1's diagnostics.
- **Why item 270 is its own item.** It lowers the evidence one row needs before it counts as done, from a physical machine to the build host. The row still goes to M6 and not M0: one of its gates reads first-party manifests, which do not exist until the loader's work.
- **Not accepted by these:** the rows placed in M7 to M9 and M11 to M13, whose tests are not accepted yet.
- **Performance cost** (ADR-0018 V3): none, by construction. Both change documents.
- **Where they are written.** `docs/ROADMAP.md` and row A11-N13's scope change in the third batch, in two commits by the session that wrote the roadmap. The matrix names item 269 on S82-19 and item 270 on A11-N13.

### What task S4-2 rests on, and a comparison of images in CI (items 271 to 275): Accepted 2026-11-13

Task S4-2 (`origin.core` and the per-call pin) needed one thing more than the answers of 2026-11-12: ADR-0011 L5 asks for the psABI revision to be pinned before the first export. The coordinating session read the psABI on 2026-11-12 (`docs/research/2026-11-12-psabi-revision.md`). The reading gave items 271 to 273; item 274 is a question the independent review of task S4-1 left for S4-2; item 275 came from TASKS items 32 and 44, after the images were first seen to be the same bytes on the development Mac and in CI. You answered "Accept all 5".

| # | Question | Answer |
|---|---|---|
| 271, answered | Does CLAUDE.md §17 pin the psABI as version 1.0, the repository's `master` at commit `e1ce0983` (2025-03-12), read on 2026-11-12? Origin takes its data representation and function calling sequence, and not its process start-up stack, auxiliary vector or ILP32 (x32) chapter | **Accept** |
| 272, answered | Does ADR-0005 P6 state the flags at a thread's entry: the direction flag and the six status flags clear, interrupts on, and no other bit to be relied on? | **Accept** |
| 273, answered | Do `origin.core`'s generated stubs extend every parameter narrower than 64 bits to its whole register before the call: zero for unsigned, booleans, enums and bits, the sign for signed? | **Accept** |
| 274, answered | Are the runtime's three exit codes (a panic, a bad start record, an unwind) left unreserved in `origin.core` at major 0, as the runtime's own documented convention, with the reporting of a process's end decided with the crash record before `user-abi` 1.0? | **Accept** |
| 275, answered | Does CI compare the images across two machines on every run and fail if they differ, with a job on GitHub's standard macOS runner beside the Linux one and a job that compares the two sets of files? | **Accept** |

- **Why 273.** The psABI says the bits of an argument register beyond the parameter's type are unspecified, and that the receiving side extends. The kernel judges the whole register and answers `invalid_args` for a narrow value that "does not fit". A naked stub (ADR-0011 L6) passes the caller's register on unchanged. So a correct C call could be refused for what the caller's compiler left in the upper bits, and no accepted text covered it. The alternatives put were a 64-bit type for every C parameter, and a kernel that ignores the upper bits.
- **What 275 was told to give and not to give.** GitHub's macOS runner is Apple-processor, the same kind of host as the development Mac. The job makes the comparison of 2026-11-12, which was made once and by hand, run on every push: one Linux host against one macOS host. It adds no third kind of host, it needs a trial run first, and it is one more job that must be green before a merge. The alternatives put were two Linux runner images, which would not have noticed either difference that TASKS item 44 removed, and keeping the comparison by hand. The runner is one of GitHub's standard ones, free for this public repository, as decision item 32 set for CI (CLAUDE.md §80).
- **Where they are written.** Item 271: CLAUDE.md 7.7, §17, with 7.6 kept at `docs/engineering/CLAUDE-v7.6.md`. Item 272: ADR-0005 Amendment 9 (H1). Items 273 and 274: ADR-0011 Amendment 3 (L13, L14). The matrix: S17-17 quotes the new statement and names item 271; new rows A05-H1, A11-L13 and A11-L14 name items 272 to 274. Item 275 is listed in the matrix's README as owed: its job is TASKS item 46, and rows S60-03, S75-06 and S75-07 take it when that lands.
- **Performance cost of items 271 to 275** (ADR-0018 V3). Items 271, 272 and 274: none, by construction. Item 273: one instruction for each narrow parameter in each call; unmeasured, and owed with S4-2's figure for the cost of one call. Item 275: none at run time; one more CI job on each push.
- **What follows.** Task S4-2 has what it waited for. It is a privilege boundary and needs an independent review before it lands (CLAUDE.md §1). TASKS item 46 builds item 275's jobs, after a trial run on the macOS runner.
- **A criterion read, and no decision.** A signature's own bytes are never the same twice (`onbf-pack` signs with hedged ML-DSA, FIPS 204 §3.4). Where a row's criterion asks for "the same bytes", it is read as the unsigned image, which is everything a signature covers: ONBF-R9 already speaks of signed content. Each row takes that wording as its own criterion from the task that finishes it, as the matrix's README says.

### Two rows placed in M6, and one sentence of L13 corrected (items 276 and 277): Accepted 2026-11-13

Items 272 and 273 added two counted `build` rows to the matrix, A05-H1 and A11-L13, after item 269 had placed every such row. With the third batch (pull request 21) `main` gained the gate that asks each such row for a milestone (item 264), so the two needed a place. Item 277 came from building item 273: task S4-2's session, and the independent reviewer of its build half before it had seen that session's notes, each found that L13's sentence said "zero for an enum" where OIDL lets an enum sit over a signed integer. The coordinating session had drafted that sentence for item 273. You answered "Accept both".

| # | Question | Answer |
|---|---|---|
| 276, answered | Are rows A05-H1 (the flags at a thread's entry) and A11-L13 (the stubs extend narrow parameters) placed in milestone M6, beside the rows they extend? | **Accept** |
| 277, answered | Does L13 say that a stub extends an enum as its underlying integer, zero where that is unsigned and the sign where it is signed, in place of "zero for an enum"? | **Accept** |

- **Why 277.** OIDL §3 makes an `enum` "its integer", any of the eight, and §10's decoder accepts "a declared member". The kernel reads the register of an enum over a signed integer as signed. A negative member of an enum over `i8`, `i16` or `i32`, extended with zeros, would be answered `invalid_args`: a correct call refused.
- **What it changes that is built.** Nothing. No call of `origin.kernel` passes an enum in a register, and the generator on task S4-2's branch, which has not landed, already extends an enum as its underlying integer. Evidence for both: that branch's code and the bytes built from it, read by the review; nothing on `main`.
- **Item 276 changes no accepted test.** The rows are placed beside M6's tests (item 262), in no exit test, as item 269's rows are. The placement's text was written by task S4-2's session.
- **Performance cost** (ADR-0018 V3): none, by construction. Item 276 changes a document. Item 277 changes which of two one-instruction extensions an enum over a signed narrow integer gets, and no call has one.
- **Where they are written.** Item 276: `docs/ROADMAP.md`, M6; the matrix names it on S82-19, as it does item 269. Item 277: ADR-0011 Amendment 3, row L13, corrected in place with its date; the matrix names it on A11-L13. OIDL §10 gains L13's rule, in the corrected words, when task S4-2 lands.

### The compiler becomes Rust 1.100.0, and how that lands (items 278 and 279): 2026-11-13

On 2026-11-13 you wrote: "Updated Rust language to latest available version 1.100.0, use it". That is item 278: your instruction, not an answer to a question. The coordinating session checked the release the same day and put one question about how the change lands, item 279. You answered "Own pull request".

| # | Question | Answer |
|---|---|---|
| 278, answered | Which compiler does Origin build with? | **Rust 1.100.0 stable, in place of 1.99.1: "Updated Rust language to latest available version 1.100.0, use it" (your instruction, 2026-11-13)** |
| 279, answered | Does the upgrade land as a pull request of its own, as soon as CLAUDE.md §15's list passes, and not with the batch? It is an exception to item 70's 100 commits, for this change only | **Yes: "Own pull request"** |

- **What was checked on the day** (2026-11-13, 01:44 to 01:50 UTC). The official stable channel's manifest is dated 2026-11-12 and names rust `1.100.0 (0ef1bc386 2026-11-09)`; the release was published on 2026-11-12, so it was one day old. Its LLVM is 23.1.5, where 1.99.1 has 23.1.1. On the development Mac it was installed as the default `stable` toolchain with the host target only, and the repository's pin still selected 1.99.1 everywhere.
- **Nothing changes until the upgrade is qualified.** CLAUDE.md §1 and §15 send a compiler change through a dedicated task with a list: the release notes analysed, the ABI regression tests, the loader's tests, kernel boots, a review of `unsafe` code where the compiler's behaviour changed, the performance figures, a comparison of reproducible builds, and SDK compatibility. That task is TASKS item 52. Until it lands, `rust-toolchain.toml` names 1.99.1 and every session builds with it, so no evidence mixes two compilers. §15's "do not upgrade the compiler merely because a newer version exists" is met by your instruction; its list still applies.
- **CLAUDE.md 7.8 lands with the pin, in the same pull request.** The directive names the compiler in its title, in §8 to §15, in §17 and in its first final rule. Revision 7.8 is written by the coordinating session and reaches `main` together with `rust-toolchain.toml`, so the directive and the build never name different compilers.
- **What the release notes say that touches Origin,** as read that day and to be read again by the task: Cargo changed the layout of its build directory, which the build tool reads in three places; the Rust calling convention on x86 now uses SSE registers where they are always available, which changes ring-3 code and must not change `extern "C"`; enabling SSE or AVX on a soft-float target is now an error, and the kernel enables none; the never type is stable, and several lints are new or stricter. To verify again by §9: that the kernel's `harden-sls-ret` option is still accepted, with which warning, and ADR-0017 Amendment 1's counts for the toolchain's prebuilt libraries. Every image's bytes change.
- **If the new compiler breaks something that is relied on,** one of §10's three regressions or a behaviour an accepted ADR rests on, it comes back to you with the evidence. Staying on 1.99.1 until a point release is then one of the answers.
- **Why item 279.** A compiler change alters every image, so landing it alone keeps its evidence apart from other tasks' code, and it reaches `main` without waiting for a batch to fill. The pull request also carries TASKS item 46's CI job if that job's trial passes, so the runners themselves compare the two hosts' images under the new compiler.
- **Performance cost** (ADR-0018 V3). Item 278: unknown until measured. A new code generator changes every image; TASKS item 52 records the figures CI already takes, before and after, as trends that claim nothing (CLAUDE.md §53). Item 279: none.
- **Where they are written.** This sheet, and CLAUDE.md 7.8, which reaches `main` only together with the pin (TASKS item 52's pull request). The matrix names item 278 on rows H-04, H-05, S1-05, S8-01, S8-02, S12-01, S17-03 and F-01, and item 279 on H-04. *(Until revision 7.8 was written, the matrix's README listed item 278 as owed and item 279 as asking for nothing a row could carry.)*
- **What revision 7.8 changes in CLAUDE.md, every place.** The version is replaced where the directive states the pin or a present fact, and 7.7 is kept at `docs/engineering/CLAUDE-v7.7.md`:
  - the title ("Version 7.8 — Original-Source, Rust 1.100.0, ...") and the Revision line, which gains one sentence for 7.8 and the place where 7.7 is kept;
  - "**Mandatory compiler:** Rust 1.100.0 stable";
  - §1: "Follow the approved Rust 1.100.0 stable and Rust 2024 baseline";
  - the heading of PART III, "MANDATORY RUST 1.100.0 TOOLCHAIN";
  - §8: "Rust 1.100.0 is the mandatory production compiler." (it said "the mandatory initial production compiler"), "Require: Rust 1.100.0.", and `channel = "1.100.0"` in the example of `rust-toolchain.toml`;
  - §12, three places: "Stable Rust 1.100.0 is mandatory for the standard release build.", "If a feature cannot be implemented using stable 1.100.0:", "8. Preserve stable Rust 1.100.0 as the main compiler baseline.";
  - §14: "On stable Rust 1.100.0, `-Z cf-protection` (IBT/ENDBR64) and `-Z stack-protector` are unavailable", which the upgrade task checked again on 1.100.0 on 2026-11-13;
  - §17's baseline: "Rust 1.100.0.";
  - §82, M0: "Pin Rust 1.100.0, validate cross-compilation, ...";
  - §84: "2. Check Rust 1.100.0 availability.";
  - the first final rule: "1. Rust 1.100.0 stable is the mandatory compiler baseline." (it said "the initial mandatory compiler baseline").
- **Outside CLAUDE.md, one accepted specification states the pin.** The header of `docs/spec/ONBF.md` has a "Toolchain" line; it now names Rust 1.100.0 and says when it changed. No rule of the format changes. Three ADRs name Rust 1.99.1 in dated statements of what was checked, or not measured, on a past day (ADR-0017 Z10, ADR-0016, ADR-0011 Amendment 3); those stay, and ADR-0017 Amendment 2 carries what was seen under 1.100.0.
- **What 7.8 leaves as it was.** §10's heading and its first sentence still name Rust 1.99.1: they say which compiler fixed the three regressions the tests cover, which is a fact about that release, and the tests stay and are run under 1.100.0. §15 is unchanged: the named check of the kernel's hardening option is ADR-0017 Amendment 2's (item 280) and a heading of its own in `verify.sh`. No statement is added or removed, so the matrix keeps its rows and only their quotes change.

### The option behind the INT3 after every RET is to become an error in the compiler (items 280 and 281): Accepted 2026-11-13

The upgrade task's first build with the pin at Rust 1.100.0 passed `cargo xtask check` and the toolchain verification on the development Mac. One thing differed. The kernel gets its INT3 after every RET (ADR-0017 Z10; item 129) from `-C target-feature=+harden-sls-ret`, which stable Rust accepts with a warning. Under 1.100.0 the option still works and the image gate still passes, and the warning now adds that the option "will become a hard error in a future release", pointing to issue 162235 of `rust-lang/rust`. The coordinating session read that issue the same day and put two items. You answered "Accept both".

| # | Question | Answer |
|---|---|---|
| 280, answered | Does ADR-0017 record this as Amendment 2, with Z10 keeping the option for as long as the pinned compiler accepts it, every compiler upgrade checking it by name, and an upgrade to a release that refuses it stopping and coming back to you? | **Accept** |
| 281, answered | Does Origin tell the Rust project, on that issue, that it relies on `harden-sls-ret` on stable Rust, with the coordinating session drafting the text and you posting or approving it? | **Accept** |

- **What the issue says** (open, created 2026-09-03, last updated 2026-09-28). The error has no release named. Its intended replacement is two options that are both unstable, and the issue says the error will likely wait for both to be stable. It asks projects that cannot use nightly to say which features they rely on.
- **It does not stop the move to 1.100.0** (item 278). Nothing is weaker today, and 1.99.1 has the same option and would meet the same error in a later release.
- **Why keep the option.** ADR-0017 turned retpolines off over a warning of this kind, because a hardware control stands in their place. For a return there is none, so dropping the option would remove a protection.
- **Item 281 sends nothing by itself, and no session posts it.** After you answered, the coordinating session read the Rust project's moderation policy (`rust-lang/moderation-team`, `policies/spam.md`) and the issue's comments: machine-written and automated comments are treated as spam there, and a commenter on this issue was suspended under that policy. So the item is narrower than it was put: you post it yourself, in your own words, from a short list of facts the session gives you, and you state the compiler's version, which the maintainers ask for. If you would rather not post, nothing is lost but the request.
- **Performance cost** (ADR-0018 V3): none, by construction.
- **Where they are written.** ADR-0017 Amendment 2; the matrix's new row A17-Am2 names both items, and the roadmap's M4-5 already places every row of ADR-0017. The build's line about the warning is TASKS item 52's.

### A port's creator pays for its index (item 282): Accepted 2026-11-13

Task S4-3 (TASKS item 55), building the kernel-wide bound you accepted as item 209 (ADR-0005 G5), measured a port's index per binding, as G5's last sentence asks, and stopped on what it found: the index never shrinks while the port is open, so the slots that departed clients' bindings grew stay uncounted until the port closes, and across many long-lived ports that is not bounded by any figure the kernel holds. Closing it gives `object_wait_async` a new reason for `limit`, which changes what an accepted call does (F2, F7), so it was put to you. You answered "Accept 282".

| # | Question | Answer |
|---|---|---|
| 282, answered | Does a port's creator pay for its index, through a new kind in a process's limits, `bindings_per_port` (the most bindings armed at once on any one of its ports), with a bind past it refused with `limit`? | **Accept** |

- **The alternative put** was one kernel constant for every port (256 a port): simpler, but a default nobody chose, against item 210 (G6).
- **What it changes that is built.** Nothing yet. S4-3 lands with threat row K7 open on this point, naming this item. TASKS item 57 builds it, before S4-4's directory, the first long-lived service whose clients come and go.
- **Performance cost** (ADR-0018 V3): unmeasured and owed, as ADR-0005 Amendment 10 states it: one comparison at each bind, and a larger figure for each process given the kind. It names cost ledger row CL38, which is added when the ledger (TASKS item 54, in the batch) and this amendment are in one tree.
- **Where it is written.** ADR-0005 Amendment 10 (row I1). The matrix's new row A05-I1 names the item. The roadmap places that row in M4 beside G5, which it refines, in no exit test; the coordinating session placed it under item 264's rule, and you may reopen that.

### Identity maps for firmware-reserved memory (items 247 to 251): Accepted 2026-11-13

ADR-0007's questions 4 and 8 (2026-11-08) refused devices that firmware-reserved memory names (RMRRs under VT-d, IVMDs under AMD-Vi) until identity maps exist, with the deadline "identity maps must land before real hardware". TASKS item 40 built the maps and put five questions about their shape, numbered 247 to 251 on 2026-11-12. You answered first in a fork of the coordinating session, "Okay, Gohead", to its "Accept all 5"; the coordinating session asked you to confirm, and you answered "Yes, accept all 5".

| # | Question | Answer |
|---|---|---|
| 247, answered | Are a device's identity maps made when a driver attaches it, in its own domain, before its entry turns present, and not at bring-up for devices no driver attaches? | **Accept** |
| 248, answered | Does each domain's IOVA window skip the pages identity-mapped in it, with I4 gaining "except within a firmware-reserved range"? | **Accept** |
| 249, answered | Is a range mapped only if every page is Reserved, RuntimeCode or RuntimeData in the memory map, outside the interrupt range (and AMD's reserved ranges), clear of the platform's registers and within the address width, and otherwise reported with its devices still refused? | **Accept** |
| 250, answered | Do an IVMD's flags give exactly their permissions as identity maps, IR = IW = 0 refuse frames inside it, and an ExclusionRange become an identity map, with the exclusion registers never programmed? | **Accept** |
| 251, answered | Does type 20h cover every device of the IOMMU before it, and 21h and 22h go by segment and DeviceID, aliases included, on whichever IOMMU translates? | **Accept** |

- **Where they are written.** ADR-0007 Amendment 1 (rows R1 to R5). The matrix's new rows A07-R1 to A07-R5 name the items; the roadmap places them in M5 beside the IOMMU rows they refine, in no exit test, under item 264's rule.
- **What is built.** TASKS item 40, on `claude/rmrr-ivmd-maps`, gates passed on Rust 1.99.1 on 2026-11-12; not landed. It merges `main`, runs its gates again under Rust 1.100.0, and lands through the batch.
- **Performance cost** (ADR-0018 V3): unmeasured and owed, as the amendment states: identity maps made once at attach, and pages skipped at IOVA allocation in a domain that has them. It names cost ledger row CL39, added when the ledger and the amendment are in one tree.
- **Not decided by these.** Rental B, the second rented bench server, which the owner is ready to rent and which waits for TASKS item 40 on the batch. It is bench evidence only: the server's platform is from 2024, outside the declared scope.

### Any processor count (items 283 to 290): Accepted 2026-11-13

You asked on 2026-11-13: "number of processors cores should be depend on availability itself, think this OS may run on any processor, that processor cores can be any number, how can you fix that in code?" Decision item 14 (2026-11-08) had kept 64 static per-CPU slots "for now", to move to sizing at discovery before any machine with more than 64 logical processors enters the declared scope. TASKS item 58 surveyed the tree and the processor manuals and put eight questions. You answered "Accept all 8".

| # | Question | Answer |
|---|---|---|
| 283, answered | Is per-processor state allocated in two phases: the boot processor's slot before the heap, one heap slice for the rest after the MADT, published once and never freed, with a gate that every table is sized? | **Accept** |
| 284, answered | Are enabled processors indexed first and online-capable ones next, with indexes that never change, and only enabled ones started? | **Accept** |
| 285, answered | Is no processor count compiled in, the stacks' region grown per processor within 1 TiB of reserved address space, and every bound that held a processor back reported at boot? | **Accept** |
| 286, answered | Does per-processor state allocated at discovery stay outside the kernel-wide bound's root, with the reserve's model gaining a per-processor line? | **Accept** |
| 287, answered | Is `MAX_CPUS` deleted, with a gate that refuses it or a static array sized by a processor count? | **Accept** |
| 288, answered | Does a processor get its own NVMe queue while the controller has one, the rest none and reported, sharing left to the block layer? | **Accept** |
| 289, answered | Do the tests gain machines of 3, 65 and 288 processors and a 4,096-entry discovery machine, with no new machine required in CI unless the real-CPU job stays well inside its 180-minute limit on the slowest runner? | **Accept** |
| 290, answered | Do application processors still start one at a time, with the total printed, and parallel start-up a task of its own? | **Accept** |

- **They replace** ADR-0008 C6 and item 14's "keep for now". The rest of ADR-0008 stands.
- **Item 289's last condition** was the coordinating session's addition to the task's recommendation.
- **Not yet read: ACPI 6.6.** Its site asks for human verification, which no session passes; you were asked for the PDF. The MADT facts come from ACPI 6.5's published sources until then, and nothing resting on them lands before 6.6 is read.
- **Performance cost** (ADR-0018 V3): unmeasured and owed, as ADR-0008 Amendment 1 states it, naming cost ledger row CL40.
- **Where they are written.** ADR-0008 Amendment 1 (rows D1 to D8). The matrix's new rows A08-D1 to A08-D8 name the items; the roadmap places them in M3 beside the CPU index's rows, in no exit test, under item 264's rule. TASKS item 58 builds them.

### From the independent review of the identity maps (items 291 to 293): Accepted 2026-11-13

The independent review of TASKS item 40 (identity maps for firmware-reserved memory, ADR-0007 Amendment 1) found no defect of high severity and two of medium severity, which the task fixes. It also raised three questions that were yours. You answered "Accept all 3".

| # | Question | Answer |
|---|---|---|
| 291, answered | Does a never-map type-20h IVMD (IR and IW both clear) apply to every device in the system, as AMD 48882 §5.2.2.2 says, while identity type-20h ranges keep R5? | **Accept** |
| 292, answered | For TASKS item 40's test-only fixture, whose author read QEMU's `hw/i386/acpi-build.c` and then wrote it, is the independent reviewer's similarity check accepted in place of CLAUDE.md §3's rule that the session reading another project's code does not write Origin's, recorded as a deviation? | **Accept** |
| 293, answered | Boot info 0.7: `Reserved` for UEFI type 0 alone, a new kind `Unaccepted` for type 15, and a new kind `FirmwareOther` for type 13, the OEM and OS types and unknown types? | **Accept** |

- **Item 292's facts.** The fixture plants reserved memory into QEMU's ACPI tables for a boot test and is never shipped. The file was read at QEMU tag `v11.1.3` (GPL-2.0-or-later) on 2026-11-12 for which tables QEMU builds and in what order. The reviewer, which writes no Origin code, read the same file on 2026-11-13 and found no code, identifiers, structure or arrangement carried over beyond the layouts the specifications define and facts observed of QEMU. §3's person sign-off is written for a driver; this is not one. The deviation is recorded in the fixture's provenance entry.
- **Item 291** is ADR-0007 Amendment 2 (row R6). **Item 293** is ADR-0002 B4's entry for 0.7. Both are built by TASKS item 40.
- **Also in these records:** pointers from ADR-0007's I4, I11, A9, Consequences and Trade-offs to Amendment 1, which the review found missing.
- **Performance cost** (ADR-0018 V3): 291 unmeasured and owed, naming cost ledger row CL39; 292 none, a record; 293 none, by construction.
- **Where they are written.** The matrix's new row A07-R6 names 291 and is placed in M5 with R1 to R5; row A02-B4 names 293; item 292 is listed in the matrix's README as asking for nothing a row could carry.

### The large test machine for any processor count (item 294): Accepted 2026-11-14

Item 289 (ADR-0008 D7) put a 288-processor sparse machine into `boot-matrix`, under QEMU's software processor only. TASKS item 58 built the change, and on the development Mac (QEMU 11.1.3, 10 cores) brought all 288 processors online in one boot (287 APs in 16.5 s). But 288 guest processors on 10 host cores disturbed the guest's timing before any AP started: four boots failed four ways (the RTC-second check twice, the scheduler's rounds, and the early APIC-timer proof, which refuses the boot under ADR-0013). So that machine cannot be a gate that passes reliably. You answered "Accept 294".

| # | Question | Answer |
|---|---|---|
| 294, answered | Does the gate's large machine become a 67-processor sparse machine (two packages, APIC IDs 256, 300 and 412 above 255, VT-d with interrupt remapping), with 288 processors kept as `cargo xtask boot-many`, measured and recorded outside the gate? | **Accept** |

- **The alternatives put** were keeping 288 with the timing proofs forgiven, which ADR-0013's refusal by the early APIC-timer proof does not allow, and dropping the large machine, keeping the 65-processor machine and the existing `boot-x2apic`.
- **Item 289's condition still holds:** the 67-processor machine is measured on the Mac, with its share of CI's software-processor job stated against the 180-minute limit, before it is required in CI.
- **Where it is written.** ADR-0008 D7, changed in place with the date and its former words; row A08-D7 names item 294.
- **Performance cost** (ADR-0018 V3): none at run time; gate time is measured as D7 says.

### The whole operating system as SDK, the host tools and the desktop included (items 295 to 299): Accepted 2026-11-14

You wrote that `onbf-pack` is built as a command line and that you want everything as SDK: independent modules too, called by other SDKs; the whole OS, the GUI, the UI and the desktop as native SDKs; and Server and Desktop on the same kernel with no difference. You asked for a careful check. Read against CLAUDE.md 7.8, ADR-0011, ADR-0014 and the host tools at `main` `f3d051e`, most of it was already decided, three things were missing, and two readings of "every module an SDK" had been rejected on 2026-11-09 for reasons that still hold. You answered "Accept all five".

| # | Question | Answer |
|---|---|---|
| 295, answered | Do `onbf-pack`, `onbf-sign` and `oidl` offer everything as typed Rust libraries, with thin command lines; `xtask` calling the libraries and starting no first-party program; the libraries taking the toolchain's identity, randomness and files from their caller; and a gate holding it? | **Accept** |
| 296, answered | When Origin hosts its own builds, do the same libraries become the Developer SDK domain (§70): in-process libraries with a C ABI in OIDL, and signing keys through the Credentials domain? | **Accept** |
| 297, answered | Does §49's list gain Origin UI, Windows and display, Desktop shell, Settings, Time and Developer tools, each defined once in OIDL, with CLAUDE.md's wording drafted by Claude and approved by you? | **Accept** |
| 298, answered | Do the desktop shell, Settings, the installer, Origin Setup and the server's management app use only published SDK interfaces, with whatever only a shell may do a capability and never a private interface? | **Accept** |
| 299, answered | Does a module that several SDK domains use, and programs outside the release do not, get an OIDL interface marked first-party, with no promise across releases, and the loader's refusal of it to other programs decided at M6? | **Accept** |

- **Already decided, and restated in the amendment.** One kernel for both editions, which differ only in defaults (ADR-0014 S1). Every client through the SDK (ADR-0011 N1, N2). The kernel's modules call each other through the Framekernel SDK and are not put behind IPC (N4 to N6). A stable promise per domain, not per module (N3). On a data path the SDK sets up shared memory and steps aside (N8).
- **Performance cost** (ADR-0018 V3): none, by construction, for each of the five. TASKS item 60 reports `xtask`'s build time before and after.
- **Where they are written.** ADR-0011 Amendment 4, rows T1 to T5. The matrix's new rows A11-T1 to A11-T5 name the items, and a line under its "Scope changes" names the five. The roadmap places T1 and T5 in M6, T2 in M7 and T3 in M8, in no exit test, under item 264's rule; T4 is a rule and needs no place. TASKS item 60 builds T1.
- **CLAUDE.md 7.9.** Claude drafted the wording for §49 (item 297) and §70 (items 295 and 296), and you approved it the same day ("Approve wording"). §49 gains six items after Diagnostics, so that "the last four" still names the Server's areas, and one sentence for item 299; §70's last paragraph says the host tools are libraries first. Item 298 needed no new text: §48 already says the desktop, the installer and Setup have no private door. 7.8 is kept as `docs/engineering/CLAUDE-v7.8.md`. The matrix's new rows S49-32 to S49-38 name the items, and S70-17 now asks for something and is counted; the roadmap places them beside the amendment's rows.

### Two programs `xtask` may still start (item 300): Accepted 2026-11-14

TASKS item 60's contract for T1 (item 295) found two cases that T1's words, "`xtask` … starts no first-party program", did not foresee. `cargo xtask exclusive` runs the command a person gives it, inside the machine's turn. `boot-matrix` re-runs `xtask` itself, through `std::env::current_exe()`, once for each scenario, with that scenario's QEMU settings in the environment. You answered "Accept 300".

| # | Question | Answer |
|---|---|---|
| 300, answered | Does T1 allow, each named in the gate, `exclusive` running a person's command and `boot-matrix` re-running `xtask` for each scenario, until TASKS item 61 runs the scenarios in one process with typed settings, after TASKS items 58 and 59 land? | **Accept** |

- **The alternative put** was reworking `boot-matrix` inside TASKS item 60. TASKS items 58 and 59 are adding QEMU settings to the same code now, so the rework would collide with both.
- **Performance cost** (ADR-0018 V3): none, by construction; nothing changes at run time.
- **Where it is written.** ADR-0011 Amendment 4, T1's added note, and its status; matrix row A11-T1 names item 300. TASKS item 61 is numbered here and gets its entry with the next batch.

### ACPI 6.6, everything it asks of the operating system on x86-64 (items 301 to 307): Accepted 2026-11-14

You asked whether Origin can implement ACPI 6.6 in full and completely. Today the kernel parses only the tables it needs at boot (the RSDP, the XSDT, two fields of the FADT, the MADT, the SRAT and the SLIT; and the DMAR and the IVRS, which are Intel's and AMD's), and runs no AML. ACPI 6.6 is 1,202 pages in 21 chapters and three appendices. You answered "Accept all seven".

| # | Question | Answer |
|---|---|---|
| 301, answered | Does "ACPI 6.6 in full" mean everything it asks of the operating system on x86-64, with the content for Arm, RISC-V and LoongArch processors, and compilers for ASL and the data tables' language, out of scope, anything not built answering "not supported", and the tables of other specifications given tasks of their own? | **Accept** |
| 302, answered | Does the firmware's AML run in a user-mode ACPI service, granted only the I/O ports, registers and PCI configuration space its operation regions name and never memory the kernel or a program owns, with other services reaching it through the SDK and the kernel keeping the boot tables and the reset? | **Accept** |
| 303, answered | Is the interpreter built first as a library with no `unsafe`, host-tested, fuzzed and bounded, with a boot proof on QEMU's own tables and every region access refused until the service exists? | **Accept** |
| 304, answered | Sources: the specification, then Microsoft's ACPI and `_OSI` documentation, then ACPICA only under §3's split, for named gaps, under its BSD licence option, never copied? | **Accept** |
| 305, answered | Test definition blocks from an original AML encoder, QEMU's tables and fuzzing, with no third-party ASL compiler? | **Accept** |
| 306, answered | The order of work: A, the static tables, and B, the interpreter, now; then C, the event model, shutdown and reset, after the Driver SDK; D, devices, with M5; E, processor power, thermal, power sources, the embedded controller and sleep states, with M10; F, NUMA tables into the scheduler; G, APEI; H, PCC; each interface decided before it is built? | **Accept** |
| 307, answered | QEMU shows only what it emulates; the rest is built from the specification, host-tested and recorded as not verified on hardware, and no ACPI row is done until a machine in scope runs it? | **Accept** |

- **Performance cost** (ADR-0018 V3): 302 and 303 unmeasured and owed, naming cost ledger row CL41, which joins the ledger when the fourth batch's ledger is on `main`; the rest none, by construction.
- **Where they are written.** ADR-0019, rows A1 to A7; the matrix's new file `adr-0019.md` names the items; a line under its "Scope changes" names `A19-*`; the roadmap places A2, A3 and A5 in M5, in no exit test, under item 264's rule, and the other four are rules. TASKS items 62 (A, the static tables) and 63 (B, the interpreter library) build the first two areas.

### The fair share on the oversubscribed software-processor machines (item 308): Accepted 2026-11-14

TASKS item 58 let an uneven fair share pass on boots whose guest processors outnumber the host's threads, on the coordinating session's ruling. The independent review of that task (finding F9) found two faults in that: it changed ADR-0013 R8, which only you may change, and it was keyed to the host, so a host with 2 or 3 threads would also have forgiven the 3- and 4-processor machines. You answered "Accept 308".

| # | Question | Answer |
|---|---|---|
| 308, answered | On the 65-, 67- and 288-processor software-processor machines of ADR-0008 D7, named, does `cargo xtask` report an uneven fair share instead of failing the boot when both workers ran, keyed to those machines and never to the host, with R8 unchanged everywhere else and preemption still a Refuse proof? | **Accept** |

- **Measured** on the development Mac (10 threads), in seven oversubscribed boots: shares of 2.0 to 2.8 times in six and 10 times in one.
- **The alternatives put** were dropping the fairness proof on those machines, or taking them out of the gate.
- **Performance cost** (ADR-0018 V3): none, by construction.
- **Where it is written.** ADR-0013 Amendment 2; the matrix's row A13-Am2 names it, placed in M3 beside ADR-0008 Amendment 1's rows, in no exit test. TASKS item 58 builds it.

### What the interpreter answers when firmware asks which operating system runs (item 309): Accepted 2026-11-14

ADR-0019's threat model (T5) left as a policy the answers Origin's AML interpreter gives to `_OSI`, `_OS` and `_REV`, which firmware uses to choose its behaviour. TASKS item 63's research read Microsoft's published list of the strings Windows answers True to, and ACPI 6.6 §5.7. You answered "Accept 309".

| # | Question | Answer |
|---|---|---|
| 309, answered | Does `_OSI` answer Ones for each Windows string on Microsoft's published list and Zero for every other string, `Linux`, unknown strings and the ACPI feature-group strings included until each feature is built, with `_REV` = 2, one table in the source whose changes are yours, and `_OS` left provisional until TASKS item 64 answers what firmware expects of it? | **Accept** |

- **The alternatives put:** feature-group strings alone; Origin's own name; `Linux` as well.
- **Performance cost** (ADR-0018 V3): none, by construction.
- **Where it is written.** ADR-0019 Amendment 1; the matrix's row A19-Am1, placed in M5 beside ADR-0019's other rows, in no exit test. TASKS item 63 builds it in step B2. `_OS` comes back as its own item.
- **Asked of you, not a decision:** the ACPI 6.6 errata page, which uefi.org refuses to automated reading.

### What item 300's allowance covers (item 310): Accepted 2026-11-14

The independent review of TASKS item 60 (findings F6 and F12) found that the task's gate allows more than item 300's words: `boot-matrix`'s six scenario commands also re-run `xtask` when a person runs one on its own, and a test of the turn lock starts the `xtask` binary to test it, as `onbf-pack`'s integration tests start the `onbf-pack` binary. You answered "Accept 310".

| # | Question | Answer |
|---|---|---|
| 310, answered | Does item 300's allowance cover `boot-x2apic`, `boot-bridge`, `boot-reserved`, `boot-legacy-free`, `boot-random` and `boot-identity` when each is run on its own, until TASKS item 61; and is a test that starts a first-party program to test that same program outside T1, with Cargo's other subcommands and first-party build scripts outside programs as Cargo is? | **Accept** |

- **The alternative put** was restructuring those commands inside TASKS item 60, which is TASKS item 61's work.
- **Performance cost** (ADR-0018 V3): none, by construction.
- **Where it is written.** ADR-0011 Amendment 4, T1's second added note; row A11-T1 names item 310. TASKS item 60's gate names each case.

### Three more scenario commands under item 310's allowance (item 311): Accepted 2026-11-14

The fifth batch (`land/batch-5`) merged TASKS item 60 and then TASKS item 58 with no textual conflict, but `cargo xtask check` failed at `d285703`: TASKS item 60's `host-tools-gate` refused three commands TASKS item 58 had added, `boot-sparse`, `boot-many` and `boot-listed`, each of which re-runs `xtask` through `current_exe()` as the six commands item 310 names do. Item 310 names those six one by one, so the batch's keeper held it. You answered "Accept 311".

| # | Question | Answer |
|---|---|---|
| 311, answered | Does item 310's allowance also cover `boot-sparse`, `boot-many` and `boot-listed`, which re-run `xtask` the same way, until TASKS item 61? | **Accept** |

- **The alternative put** was to have TASKS item 58's session rework its three commands now, which is TASKS item 61's work.
- **Performance cost** (ADR-0018 V3): none, by construction.
- **Where it is written.** ADR-0011 Amendment 4, T1's third note; row A11-T1 names item 311. The keeper adds the three to the gate's list in the fifth batch.

### Any later scenario command of `boot-matrix`, until TASKS item 61 (item 312): Accepted 2026-11-14

TASKS item 62 added an ACPI machine to `boot-matrix`, `boot-acpi`, which re-runs `xtask` as the nine commands items 310 and 311 name do. Once its branch met the fifth batch, TASKS item 60's `host-tools-gate` refused it, and the task held. This was the third item about one mechanism, so the recommendation was a general form, to end such items until TASKS item 61 runs the scenarios in one process. You answered "Accept 312".

| # | Question | Answer |
|---|---|---|
| 312, answered | Until TASKS item 61, is any scenario command of `boot-matrix` that re-runs `xtask` the same way allowed, `boot-acpi` and any added later, each named in the gate's list with its own entry citing this item? | **Accept** |

- **The alternative put** was to take `boot-acpi` out of `boot-matrix` until TASKS item 61, leaving QEMU's NFIT, HMAT and generic initiator unbooted.
- **Performance cost** (ADR-0018 V3): none, by construction.
- **Where it is written.** ADR-0011 Amendment 4, T1's fourth note; row A11-T1 names item 312; TASKS item 61's entry says so. TASKS item 62 adds `boot_acpi` to the gate's list.

### A kernel stack lost to a stalled shootdown on the oversubscribed machines (item 313): Accepted 2026-11-15

On 2026-11-14 TASKS item 59's `boot-matrix` failed three times on one build, each time only because a 65- or 67-processor software-processor machine had lost one to three kernel stack slots, before any of the task's code ran. TASKS item 58's session found why: a reclaim's shootdown waits at most 1 s for every processor, and a guest processor the busy host leaves unscheduled for longer makes the kernel withhold that slot and its 4 frames for good, safely, since a stale translation may remain. You answered "Accept 313".

| # | Question | Answer |
|---|---|---|
| 313, answered | On the 65-, 67- and 288-processor software-processor machines, named, does `cargo xtask` report kernel stacks lost to a stalled shootdown, with their count, instead of failing the boot, until TASKS item 66 decides with figures, with every other machine still failing on a lost stack? | **Accept** |

- **What it forgives, and only that:** the stacks proof's `lost` count, and a proof that failed only with TASKS item 67's "not settled …: N kernel stacks lost to a stalled shootdown". A stall to timeout is not forgiven.
- **Its second part was replaced by item 314** the same day, before it reached `main`: that part could not be built as written (below).
- **The alternative put** was to keep it a failure and rerun until a run passes, at about an hour of the shared machine for each failed run.
- **Performance cost** (ADR-0018 V3): none, by construction.
- **Where it is written.** ADR-0013 Amendment 3; the matrix's row A13-Am3, placed in M3 beside A13-Am2, in no exit test. TASKS item 69 builds it in `xtask`'s checker.

### A boot stopped by a stalled shootdown on the oversubscribed machines is run once more (item 314): Accepted 2026-11-15

Item 313's second part could not be built. It said `cargo xtask` would not fail a boot on a proof that failed only with "not settled …: N kernel stacks lost to a stalled shootdown".
- **Every proof that settles is a Refuse row of ADR-0013's inventory,** so when one fails the kernel stops, and the rest of the boot never runs. The stacks proof's own leak check fails the same way.
- **Since TASKS item 67, a boot settles about 22 times,** so a stall is now likely to land inside one of those proofs.

TASKS item 69's session found this before writing code. The coordinating session wrote item 313's text without checking the proofs' classes, and its "the kernel's verdict is unchanged" ruled out the only other way. You answered "Accept 314 (re-run)".

| # | Question | Answer |
|---|---|---|
| 314, answered | On the same named machines, does a boot that the kernel stopped because a Refuse proof failed only with that line, with nothing failed before it, run once more on the same machine, the gate passing only if the second run passes whole, with both runs reported and the kernel unchanged on every machine, in place of item 313's second part? | **Accept** |

- **Unchanged:** item 313's first part (the stacks proof's `lost` count, on a boot that ran whole), and everything item 313 does not forgive. A second run that stops the same way fails the gate.
- **The alternatives put** were:
  - leaving the second part out until TASKS item 66 has figures, with such runs repeated by hand;
  - changing the kernel so that such a loss no longer fails those proofs on any machine, which would weaken the kernel's verdict on physical machines, where no checker reads it.
- **Performance cost** (ADR-0018 V3): none, by construction. A second run costs the shared machine that one machine's boot, and only when it happens.
- **Where it is written.**
  - ADR-0013 Amendment 3, its decision rewritten as (a) and (b), with why (b) was replaced, before it reached `main`.
  - Row A13-Am3, which now names items 313 and 314.
  - TASKS item 69, which builds both parts.

### What the interpreter answers to `_OS` (item 315): Accepted 2026-11-19

Item 309 left `_OS` provisional, as "Origin OS", until TASKS item 64 read what ACPICA does (gap G10). ACPICA answers "Microsoft Windows NT", because, its maintainers write, much deployed firmware compares `_OS` with that string; they name no machine. ACPI 6.6 §5.7.3 says a well-made implementation answers differently for each operating system. Microsoft's `_OSI` page says nothing of `_OS`. You chose to test both answers first: TASKS item 72 ran the firmware of the server rented on 2026-11-12 in Origin's AML interpreter with each answer, and found no difference at all, because that firmware reads `_OS` only when `_OSI` is missing. You answered "Use Origin's own name".

| # | Question | Answer |
|---|---|---|
| 315, answered | Does `_OS` answer "Microsoft Windows NT", ACPICA's answer, or Origin's own name, "Origin OS"? | **Origin's own name**, "Origin OS". The recommendation was "Microsoft Windows NT"; you chose the alternative. |

- **The alternatives put:** "Microsoft Windows NT" (recommended, against firmware that reads `_OS` without asking for `_OSI` first); Windows' name by default with a boot setting for Origin's name.
- **The evidence's limits:** one board, one firmware build, stubbed hardware values on a Mac. Firmware that reads `_OS` without the `_OSI` guard is not measured, and cannot be until machines in scope exist.
- **Performance cost** (ADR-0018 V3): none, by construction.
- **Where it is written.** ADR-0019 Amendment 2; the matrix's row A19-Am2, placed in M5 beside A19-Am1, in no exit test. It is built: TASKS item 63 gave `_OS` this value provisionally in step B1, and the interpreter's host tests check it.

### How long ADR-0013 Amendment 3 holds (item 316): Accepted 2026-11-19

Amendment 3 (items 313 and 314) said it held "until TASKS item 66 decides a lasting rule from measured figures". TASKS item 66 found that the large machines' timing failures come from the host leaving guest processors unscheduled, and its accepted rule is that a proof which sees its own disturbance repeats against the same bound, with no allowance in `cargo xtask`. A stack lost to a stall is different: the kernel withholds it for good, and no repeat brings it back. TASKS item 73, numbered the same day, makes such a reclaim try again later instead. You answered "Accept 316".

| # | Question | Answer |
|---|---|---|
| 316, answered | Does ADR-0013 Amendment 3 stay unchanged until TASKS item 73 makes a stalled reclaim retried rather than lost, and end then, so that a lost stack fails the boot on every machine again? | **Accept** |

- **The alternative put:** ending it at once. Those machines would then fail again on any stall of over a second that loses a stack.
- **The evidence:** no stack had been lost this way since 2026-11-14, in TASKS item 66's boots or the sixth batch's runs, as the coordinating session read them.
- **Performance cost** (ADR-0018 V3): none, by construction.
- **Where it is written.** ADR-0013 Amendment 3's status and its section "How long it holds"; the matrix's row A13-Am3; TASKS item 73, whose change removes the allowance and records the amendment's end.
- **Built** by TASKS item 73 (2026-11-20). A reclaim whose shootdown stalls now keeps the stack and asks again. The coordinating session ruled the removal from that task's diagnostic round: 45 boots of the 65- and 67-processor machines, idle and loaded, with no stall in 29,777 reclaim shootdowns, and a planted stall given back after one fresh shootdown. `c548658d` removes both parts of the allowance and their host tests. ADR-0013 Amendment 3 has ended, and the matrix's row A13-Am3 is `removed`, with a scope change in the matrix's README.

### The console's UART from the loader, boot info 0.8 (item 317): Accepted 2026-11-20

Rental B ran Origin's loader to its hand-over on a rented server three times, and no kernel line reached the operator's console. The kernel writes to COM1 until it moves to the SPCR's UART after its own page tables load. On that server the console is COM2, and COM1 is a real UART that nobody watches. So nothing shows whether the kernel stopped before the move, refused it, or ran to its verdict on COM1.

| # | Question | Answer |
|---|---|---|
| 317, answered | Does the loader find the SPCR before `ExitBootServices` and hand its I/O-port UART to the kernel in boot info 0.8? The kernel would write to that UART, and to COM1, from its first line, and E4's move would still rule once the page tables are live (ADR-0010 Amendment 3) | **Accept** |

- **The alternatives put:**
  - writing early lines to every standard COM port that answers, which changes no boot info but writes where nothing may be a console;
  - keeping E4 as it is.
- **The evidence:** rental B's findings, `docs/research/2026-11-20-rental-b-findings.md` (on `claude/rental-b-readiness-33dcba` until it lands). An 8 GiB QEMU boot of the same images passed, so memory above 4 GiB as such is not the cause.
- **Performance cost** (ADR-0018 V3): one table walk in the loader, and one more UART per line until the move. Unmeasured; TASKS item 84 adds a ledger row.
- **Where it is written:**
  - ADR-0010 Amendment 3 and its status line;
  - the matrix's row A10-Am3;
  - the ROADMAP's M1 placement;
  - TASKS item 84, which builds it.

### M3 scheduling, ADR-0020, and call lending (items 318–341): Accepted 2026-11-20

M3's exit tests M3-1 to M3-4 (item 259) ask for load balancing, affinity, CPU accounting, interactive and background classes, priority-inversion mitigation, quotas, an evaluation of EEVDF, a safe fallback, placement by topology, and processors taken offline and back (matrix rows S26-07 to S26-15, S27-01 to S27-10, S24-11, S24-13, S24-14, S25-08 and S25-09). Today a thread never leaves the processor it was created on (ADR-0003 K7), and much of what the eighth batch proved rests on that: the exits counts, the table of contexts and its stack records, settle and the one-at-a-time reclaim. TASKS item 90 researched it and wrote ADR-0020, 23 decisions, and an amendment to ADR-0005 for lending across calls; the coordinating session ruled on its outline and put its 24 questions. You answered "Accept all 24".

| # | Question | Answer |
|---|---|---|
| 318, answered | Give every thread one record and name it by number and generation, found through its location, so wake-ups follow moves (S1)? Or pin threads while they are registered with a wait queue or port? | **Accept S1** |
| 319, answered | Keep every kernel thread pinned unless declared movable, make user threads movable only after S3's conversion, and never move ending threads, threads on a borrowed stack, zombies, or (in this version) threads that are not ready (S2)? | **Accept** |
| 320, answered | Make the processor index readable only under a witness the thread cannot move, a type the compiler checks, converting all 74 sites (S3)? Or rely on review? | **Accept the witness** |
| 321, answered | Move a context between tables by lend, adopt and forget, under a move gate, with a begun/finished move sequence that makes a scan repeat at most four times before it takes the gate once, under seven new Loom models (S4)? | **Accept** |
| 322, answered | Make an outgoing frame resumable only once its processor has left the stack, published at its next call into the table (S5)? Or publish from the trap stub (assembly outside Loom's view)? | **Accept deferred publication** |
| 323, answered | Move only ready threads, carrying their lag, weight and pending wake-up, after checking every processor's FPU format against the boot processor's (S6)? | **Accept** |
| 324, answered | Balance by pulls only (idle pull, one kick per tick, a slow periodic pull per domain level), never by busy processors pushing, and in version 1 queue a woken thread on the processor it is on, with no placement at wake-up (S7)? Or periodic push? | **Accept pulls** |
| 325, answered | Build scheduling domains from each processor's own CPUID reports, SRAT and SLIT, with PPTT taking precedence where present and disagreements read as "not shared" (S8)? | **Accept** |
| 326, answered | Take capacity only from the hardware's reports (HFI, then `_CPC`, then the processor's register, then AMD's ranking, else equal), never from core types or names, and leave Thread Director's classes for later (S9)? | **Accept** |
| 327, answered | Adopt the cache-hot rule, move rates and the NUMA rule, with H, periods and thresholds as hypotheses (S10)? | **Accept** |
| 328, answered | Hard and soft affinity as domains or interned sets, never per-thread bitmaps, with `CpuIndex` never exposed and the SDK's form left to ADR-0011 (S11)? | **Accept** |
| 329, answered | Three classes (Interactive, Normal, Background) on one proportional-share queue, set only by trusted signals with a ceiling from the launcher, and no heuristics (S12)? Or strict priority between classes? | **Accept three classes on one queue** |
| 330, answered | Levels within a class, mapped to weights by a table that is not ABI (S13)? | **Accept** |
| 331, answered | Account CPU time from the TSC at every switch, never across processors, readable under rights (S14)? | **Accept** |
| 332, answered | Give each process a CPU share divided among its threads, and an optional cap, both set by its creator (S15)? Or keep per-thread fairness only? | **Accept share and cap** |
| 333, answered | Lend weight and class to the owner of an owned wait, transitively to depth 8, leaving lending across service calls to ADR-0005 (S16)? | **Accept** |
| 334, answered | Build the power and heat mechanisms in M3 with "spread" as the default, leaving the policy to power management (S17)? | **Accept** |
| 335, answered | Prefer idle cores over idle siblings, keep ADR-0017 Z5 as it is, and leave core scheduling as a Server option (S18)? | **Accept** |
| 336, answered | Keep stride as the baseline and evaluate EEVDF afterwards by paired kernels, adopting it only by amendment (S19)? | **Accept** |
| 337, answered | Pinned mode as the safe fallback: entered when the delivery proof fails or a recoverable inconsistency is met; under `cargo xtask` the delivery proof a required marker on every machine and the run-time entry line a failure marker in every scenario, so the fallback never hides a failure from a proof; in production a persistent fault record and the system continues pinned; no boot option at M3 (S20)? | **Accept** |
| 338, answered | Put processors going offline and back in ADR-0008 Amendment 2, written after the move task lands, with only evacuation from this ADR, and M3-1 partial until that amendment is built (S21)? Or design it here now? | **Accept the amendment later** |
| 339, answered | Record S22's budgets as hypotheses (S22)? | **Accept** |
| 340, answered | Adopt S23's proofs and classes, the diagnostic round on the 65- and 67-processor machines (balancing on and off, idle and beside load) before any task that turns balancing on or changes what a proof accepts sets a proof, a bound or a reported row, and an SMT machine and a two-package machine in `boot-matrix` under ADR-0008 Amendment 1 D7's CI condition (S23)? | **Accept** |
| 341, answered | Taken alongside: amend ADR-0005 so that a client waiting on a call lends its class and weight to the server thread that read its message, until the reply, the client's stop or its deadline, built after the M3 core (ADR-0005 Amendment 11, J1 to J6: a `CALL` flag on `channel_write`; a loan to the reading thread while its writer waits; its end at the reply, a newer call, the writer's stop or either process's end; only raising, to depth 8; a channel end that refuses loans; built after ADR-0020's core)? | **Accept** |

- **The alternatives put:**
  - in the questions themselves: pinning a thread while a wait queue or port names it (318); review alone in place of the witness (320); publishing the frame from the trap stub, in assembly Loom cannot see (322); periodic push by busy processors (324); strict priority between classes (329); per-thread fairness only (332); designing processors offline and back now (338);
  - for every decision, the alternatives in its own section of ADR-0020, and its table "Alternatives (the whole design)": never moving threads, one machine-wide run queue, EEVDF at once, strict-priority classes, topology from PPTT only;
  - for 341, ADR-0005 Amendment 11's "Options that were put": nothing until the fast path exists, a class the client names in its message, a scheduling-context object, a service that raises itself.
- **The evidence:** the research ledger `docs/research/2026-11-20-m3-scheduling.md`: Intel's SDM, AMD's manuals and processor references, ACPI 6.6 and four published papers, each with its revision, the date it was read and its hash, and §6's table N1 to N13 of what the kernel on `land/batch-8` at `fa88211a` rests on. Four findings shaped the design: a moved thread would lose its wake-ups, because a thread is named by its processor and slot (S1); a scan of the tables of contexts could miss a stack that is moving, and one parity counter fails with two movers (S4's counters and move gate); a switch publishes the outgoing frame before its processor leaves the stack (S5); and 74 places read the processor index (S3). Nothing was built or run: no Loom model, no boot. No person has reviewed it.
- **Performance cost** (ADR-0018 V3): S2, S3, S6, S8, S13 and S18 to S21 none, by construction; S1, S4, S5, S7, S9 to S12 and S14 to S17 unmeasured and owed, cost ledger rows CL47 to CL58; S23 under the existing row CL20 (the boot proofs' waits); S22 is the budgets B20 to B26, hypotheses; 341 unmeasured and owed, row CL59.
- **Where they are written:**
  - ADR-0020, S1 to S23, with its questions table marked answered (question n is item 317 + n);
  - ADR-0005 Amendment 11, J1 to J6;
  - the matrix's new file `adr-0020.md`, rows A20-S1 to A20-S23 (items 318 to 340), and rows A05-J1 to A05-J6 (item 341);
  - the roadmap: A20's build rows placed in M3 and A05-J1 to A05-J5 in M4, in no exit test, under item 264's rule; A20-S21, A20-S22 and A05-J6 are rules; M3-1's note that it stays partial until ADR-0008's amendment on processors offline and back is built (item 338);
  - `PERFORMANCE_BUDGETS.md`: budgets B20 to B26 and ledger rows CL47 to CL59;
  - the build plan `docs/engineering/M3_SCHEDULING_PLAN.md` and TASKS items 92 to 109: batch 9 is items 92 to 98, 100 and 101 (about 94 commits); batch 10 is items 99 and 102 to 108 (about 68); item 109, lending across calls, follows the M3 core.

### The loader's line before it halts, and a second rental board (items 342 and 343): Accepted 2026-11-21

Rental C ran boot info 0.8 on the rented server three times, on 2026-11-21:
- the loader found the SPCR and named COM2, the operator's console;
- still no kernel line came.

Its findings rank first a silent halt after a failed `ExitBootServices`, the loader's only silent end. TASKS item 112 builds breadcrumbs for the next rental, in bench builds only, and put two questions.

| # | Question | Answer |
|---|---|---|
| 342, answered | Should every loader, not only bench builds, print one line before it halts after a failed `ExitBootServices`? The line goes to the UART that boot info would name (the SPCR's), with a bounded wait and no firmware call, on the failure path only. It amends ADR-0002 B5 and ADR-0010 | **Accept** |
| 343, answered | Add Latitude's `m4.metal.large` to the rental tool's allowed plans, as a second bench board for the breadcrumbs build after the small board? It is an AMD EPYC 9254 (Zen 4) with 384 GB, in Ashburn, about $2.03 an hour by the owner's reading of the provider's page. Each rental still needs the owner's yes in chat, and item 225's $10 cap is unchanged | **Accepted, then withdrawn** the same day, once the price was corrected (below) |

- **The alternatives put:**
  - for 342: the line in bench builds only;
  - for 343: not now; or `rs4.metal.large` (EPYC 9354P, 768 GB, about $3.22 an hour), whose worst case beside the small board's run passes the cap.
- **The evidence:**
  - rental C's findings, `docs/research/2026-11-21-rental-c-findings.md` (on `land/batch-9` at `94e0b6e2` until it lands);
  - the tool's ledger, which holds three rentals at $2.43 of the $10 cap.
- **Performance cost** (ADR-0018 V3):
  - **342:** none, by construction, on a boot that succeeds, since the line runs only on the failure path.
  - **343:** money, not run time. Its worst case is two clock hours, about $8.12 a rental at the likely hourly price (see the correction below).
- **The board is bench equipment** (item 233). Its cores are Zen 4, outside ADR-0009 Amendment 1's scope, so it qualifies nothing.
- **Corrected after the answer: the price of item 343's board.** The $2.03 figure is from the provider's pricing page, whose "/hr" figure is the monthly price over 730 hours, as item 224's correction found. Hourly billing through the API has been about twice the page's figure:
  - `m4.metal.small`: page $0.41, billed $0.81;
  - `f4.metal.large`: page $2.62, API $5.25.

  So `m4.metal.large` is likely about $4.06 an hour, and its worst case of two clock hours about $8.12. With $2.43 in the ledger, that passes item 225's $10 cap.
- **The owner withdrew item 343 on 2026-11-21** ("Withdraw it"). The rental tool's plans stay `m4-metal-small` and `f4-metal-large`, and no second board is added.
- **The provider offers no hardware in the declared scope.** All ten of its bare-metal plans, read on its pricing page on 2026-11-21, are Zen 4 or Zen 5 EPYC 9005 (2024). Every rental there is bench equipment.
- **Where they are written:** item 342 is in ADR-0002 Amendment 2 and ADR-0010 Amendment 4. Their wording was accepted by the owner on 2026-11-21 ("Accept the wording"), and their matrix rows are A02-Am2 and A10-Am4, placed in M1. TASKS item 112 builds it. Item 343 asks for nothing now.

### A bench build's reset after `ExitBootServices` (item 344): Accepted 2026-11-21

Rental D ran TASKS item 112's breadcrumbs build on the rented server on 2026-11-21. Nothing reached the console after the loader's last line, so two causes remain:
- `ExitBootServices` never returns;
- the firmware's exit switches the console port off, or changes it.

Rental D's findings propose a bench loader that resets the machine on purpose after the call. A reset proves the call returned, whatever the port does. TASKS item 116 builds it, and the owner said "Start it" the same day.

| # | Question | Answer |
|---|---|---|
| 344, answered | May a bench loader, which is never shipped or signed, call the runtime service `ResetSystem` after `ExitBootServices`, as a bench-only exception to ADR-0002 B5, with the FADT's reset register as the fallback? Or write only the FADT's reset register, with no exception? | **Allow in test builds** |

- **The alternative put:** the FADT's reset register alone. It needs no exception, but on this board it is an SMI command port that nothing has shown to reset the machine.
- **The evidence:** rental D's findings, `docs/research/2026-11-21-rental-d-findings.md` (on `land/batch-9` until it lands).
- **Performance cost** (ADR-0018 V3): none, by construction. Only bench builds contain it.
- **Where it is written:**
  - ADR-0002 Amendment 3;
  - the matrix row A02-Am3, placed in M1;
  - TASKS item 116, which builds it.

### A bench build's reset with no firmware code (item 345): Accepted 2026-11-21

Rental E ran TASKS item 116's reset diagnostic on the rented server on 2026-11-21. In all three boots, two things reached the console: a line written straight to the UART, and the marker written just before `ExitBootServices`. Nothing came after them, and there was no reset. That reads two ways:
- the call never returns;
- it returned, and both the console's path and the firmware's reset failed.

Both of item 344's reset methods run firmware code on this board. Rental E's findings propose a reset that runs none, made before anything else after the call.

| # | Question | Answer |
|---|---|---|
| 345, answered | May a bench loader reset the machine with no firmware code, as a bench-only amendment to ADR-0002 Amendment 3? It would write `0x06` to the reset port `0xCF9` the instant `ExitBootServices` returns, then trigger a triple fault 100 ms later if needed. It would also make one `0xCF9` reset before the call, as a control the FCH itself records, and print the FCH's reset registers before the call. Or only swap item 344's order, or rent no more for now? | **Allow it** |

- **The alternatives put:**
  - swap item 344's order: the FADT's register first, then `ResetSystem`. On this board that register still runs firmware code;
  - no more rentals now: only the free work.
- **The evidence:** rental E's findings, `docs/research/2026-11-21-rental-e-findings.md` (on `land/batch-9` until it lands).
- **Performance cost** (ADR-0018 V3): none, by construction. Only bench builds contain it.
- **Where it is written:**
  - ADR-0002 Amendment 4;
  - the matrix row A02-Am4, placed in M1;
  - TASKS item 121, which builds it and also lists what Origin's loader does before the call that a minimal UEFI program does not.
- **The next rental** (rental F, about $0.81) is put to the owner separately, once TASKS item 121 is built.

### Three refinements to ADR-0002 Amendment 4 (item 346): Accepted 2026-11-21

TASKS item 121 builds item 345's bench reset. Its independent review found three places where the accepted text would make rental F answer less, or nothing. The coordinating session had ruled two of them, and the session itself fixed the third. The session caught that all three depart from the accepted text before it marked the amendment built, so they went to the owner.

| # | Question | Answer |
|---|---|---|
| 346, answered | Accept three refinements to ADR-0002 Amendment 4, built and tested under QEMU? (1) A run that finds no record of the last reset makes the call and resets after it, instead of only resetting as the control. (2) The `0xCF9` reset follows only a successful call; after an error, the normal retry runs with the same check. (3) The triple fault is used only when the FCH's shutdown-message bit is set; otherwise the loader goes straight to Amendment 3's order. | **Accept all** |

- **The alternative put:** keep the original text, so TASKS item 121 reverts all three.
- **Performance cost** (ADR-0018 V3): none, by construction. Only bench builds contain it.
- **Where it is written:**
  - ADR-0002 Amendment 4's "Refinements" paragraph;
  - row A02-Am4, which now names items 345 and 346;
  - TASKS item 121's entry, which names this item beside the coordinating session's rulings R121-2 and R121-3.

### A bench build's minimal-program mode (item 347): Accepted 2026-11-22

Rental F (2026-11-22) showed `ExitBootServices` not returning on the rented server, beside a positive control in the same boot. Its findings also showed that this board's `0xCF9` reset runs through the firmware's code, so only Amendment 4's triple fault was free of firmware code. TASKS item 127 then measured the loader's stack under QEMU at no more than 7.9% of the 128 KiB UEFI promises on the rented runs' path, so the stack is very unlikely to be the cause.

| # | Question | Answer |
|---|---|---|
| 347, answered | May a bench build have a minimal-program mode, chosen when the image is built? It reads the memory map and does only the FCH reads its control needs, with no kernel read, verification, allocation or page tables. Then it writes its mark and calls `ExitBootServices` through the live table, and if the call returns it resets by a triple fault, with no `0xCF9`. Its control in a boot's first run is a triple fault. It tells whether the cause is in what Origin's loader does before the call or in starting any program on this firmware. | **Allow it** |

- **The alternatives put:**
  - the mode chosen by a switch file, which would add the file-protocol calls the mode is meant to leave out;
  - no more rentals for now.
- **The evidence:** rental F's findings, `docs/research/2026-11-22-rental-f-findings.md`, rank 3 (on `land/batch-10` until it lands), and TASKS item 127's measurement.
- **Performance cost** (ADR-0018 V3): none, by construction. Only bench builds contain it.
- **Where it is written:**
  - ADR-0002 Amendment 5;
  - the matrix row A02-Am5, placed in M1;
  - TASKS item 128, which builds it with item 348.
- **The next rental** (rental G, $0.81 expected, $1.62 at worst; the ledger at $4.86 would reach at most $6.48 of item 225's $10) is put to the owner separately, once TASKS item 128 is built.

### Two further reads before the call, and one line reworded (item 348): Accepted 2026-11-22

| # | Question | Answer |
|---|---|---|
| 348, answered | May the bench loader also read before the call, and print: (1) the live boot services table compared byte for byte with its own copy; (2) the FCH's SMI control for `0xCF9` writes (`SMIxC0` bits 27:26), behind the same gate as Amendment 4's reads? (3) And may the line about `PMxD2` bit 6 say that the FCH's own reset is off so the firmware can trap the write, instead of "its reset stopped"? | **Allow all three** |

- **The alternative put:** only the rewording, with no new reads.
- **Performance cost** (ADR-0018 V3): none, by construction. Only bench builds contain them.
- **Where it is written:**
  - ADR-0002 Amendment 4's "Addition" paragraph;
  - the matrix row A02-Am4, which now names item 348 beside 345 and 346;
  - TASKS item 128.

### Amendment 5 after a successful call (item 349): Answered 2026-11-22

TASKS item 128's review found that Amendment 5 (item 347), as accepted, contradicted itself in one case: a successful call where the FCH's shutdown bits are clear. It kept Amendment 4's refinement 3 after the call, which falls back to the firmware's reset methods, and it also said the mode calls nothing in the firmware after a successful call.

| # | Question | Answer |
|---|---|---|
| 349, answered | In the minimal mode, after a successful call with a shutdown bit clear, should the loader use the firmware's reset methods (`ResetSystem`, then the FADT's register, never `0xCF9`), so the run ends visibly, with a note on Amendment 5's "no firmware call"? Or keep "no firmware call" literally and triple-fault anyway, though the machine may stop silently, since the line printed before the call already says the bits were clear? | **Forced fault anyway** |

- **The recommendation put** was the firmware fallback; the owner chose the other option.
- **What it changes:** after `EFI_SUCCESS` the minimal mode always triple-faults. Refinement 3 still decides the control in a boot's first run. On rental F's board both bits are set, so the case does not arise there.
- **Where it is written:** ADR-0002 Amendment 5's "Clarification" paragraph and its list of differences; row A02-Am5, now decided by 347 and 349; TASKS item 128's entry.

### The rental policy: one more, then pause (item 350): Answered 2026-11-22

Six bench rentals (A to F, 2026-11-12 to 2026-11-22) cost $4.86 of item 225's $10 cap. Each answered one question, in about 25 minutes of a paid hour. The rented server's processor (Zen 4) is outside the declared hardware scope (ADR-0009 Amendment 1), so it stands in for real firmware and qualifies nothing.

| # | Question | Answer |
|---|---|---|
| 350, answered | How should rentals go from now on: one more (rental G, the minimal program of item 347) using the whole paid hour, then a pause; stop renting now; or keep one rental per question? | **One more, then pause** |

- **What it means:**
  - Rental G runs once TASKS item 128 is built and gated, and is still put to the owner for its cost (item 235). It uses the paid hour fully: about six boots instead of three, with the per-boot wait shortened for the minimal image, inside the tool's 50-minute deletion limit.
  - After rental G, no rental is put to the owner until at least two questions that free testing (QEMU, CI's KVM runners) cannot answer can share one rental, or until a machine in the declared scope is available.
  - Free testing always comes first.
- **The alternatives put:** stop renting now, keeping the bench work on QEMU and CI until a test machine is bought; or keep the current pace.
- **Where it is written:** this sheet, TASKS item 128's entry, and the coordinating session's rental notes.

### Vendor driver code used directly? (item 351): Answered 2026-11-22, reference only

The owner asked whether driver code that vendors themselves contribute to Linux (Intel, AMD, NVIDIA and others) could be used directly where no specification can be downloaded, instead of only being read as a reference. Two limits were put with it:
- GPL-only code cannot be used in a repository licensed MIT OR Apache-2.0;
- Linux driver code is C written against Linux's internals, so using it directly needs a compatibility layer and a C compiler in the build.

| # | Question | Answer |
|---|---|---|
| 351, answered | Should vendor-written driver code be usable directly, under a compatible licence only, each use a CLAUDE.md §5 runtime-dependency exception approved per driver, running only in user mode behind the IOMMU? Or keep today's rule, reference only? | **Reference only** |

- **The recommendation put** was to allow it within those limits; the owner chose to keep today's rule.
- **What it confirms:** CLAUDE.md §3 and decision items 91 to 97 stand. Where no free official specification or vendor document exists, Linux and other open-source code, the vendors' own contributions included, may be read only as a reference, under §3's separate-session process, and never copied, translated or reproduced in structure. Origin writes every driver itself. Vendor firmware stays usable as §4 and §38 allow, subject to its licence.
- **Where it is written:** this sheet, and the requirements README's table of items without rows.

### A bench build's bisection mode (item 352): Accepted 2026-11-22

Rental G (2026-11-22) ran ADR-0002 Amendment 5's minimal program on firmware 2.4a. After each call the firmware started again about 49 seconds later, the same delay as after the control's reset, and the next run read a shutdown. So the call most likely returned, and the cause of the stop most likely lies in what Origin's loader does before the call. On the same revision, rental E's loader stopped at the call. (The rental tool's own summaries first read it the other way; TASKS item 130 fixes that reading.)

| # | Question | Answer |
|---|---|---|
| 352, answered | May a bench build have a third mode, chosen when the image is built: everything the full bench loader does before the call, but with the kernel stack and the boot info allocated as `EfiLoaderData` instead of Origin's OS-defined types; Amendment 5's resets (a triple-fault control, and a triple fault after every successful call, never `0xCF9`); and Amendment 4's addition's compare of the live boot services table with the copy? One rental then answers two questions, which item 350 asks for. | **Allow it** |

- **The alternatives put:** no rental, so the pause continues; or the full bench image as it stands, which answers one question and whose `0xCF9` reset is an SMI on this board.
- **Performance cost** (ADR-0018 V3): none, by construction. Only bench builds contain it.
- **Where it is written:** ADR-0002 Amendment 6; the matrix row A02-Am6, placed in M1; TASKS item 131, which builds it.
- **The next rental** (rental H, $0.81 expected and $1.62 at worst; the ledger at $5.67 would reach at most $7.29 of item 225's $10) is put to the owner separately, once TASKS item 131 is built.

### The boot info and the kernel stack as loader data (item 353): Accepted 2026-11-22

Rental H (2026-11-22) ran ADR-0002 Amendment 6's bisection mode on firmware revision 2.5a: the full bench loader's work with the boot info and the kernel stack allocated as `EfiLoaderData`. Both of its calls were followed by the firmware starting again, with the same shape and delay as after each control's triple fault, so the call most likely returned. On the same revision, rental C's loader, with Origin's OS-defined types, had stopped at the call. The firmware's boot services table equalled the loader's copy in every run.

| # | Question | Answer |
|---|---|---|
| 353, answered | May every loader, not only bench builds, allocate the boot info and the kernel stack as `EfiLoaderData` instead of B3's OS-defined types, with the loader's translated map still naming them by address so the kernel is unchanged? A later rental would confirm it by entering the kernel on the rented board. | **Change B3** |

- **The alternatives put:** the change in bench builds only, with B3 kept for shipped loaders until a rental confirms it; or no change.
- **What stays open:** no rental has paired one loader with and without the types, and rental H rests on two calls.
- **Performance cost** (ADR-0018 V3): none.
- **Where it is written:** ADR-0002 Amendment 7; the matrix row A02-Am7, placed in M1; TASKS item 133, which builds it.
- **The confirming rental** (rental I, $0.81 expected and $1.62 at worst; the ledger at $6.48 would reach at most $8.10 of item 225's $10) is put to the owner separately, once TASKS item 133 is built. Under item 350 it carries two questions: B3, and whether the call returns or the firmware's exit shuts down by itself.

### No more bench rentals (item 354): 2026-11-22

On 2026-11-22, at about 19:44 UTC, you wrote: "Don't take for rentals anymore". That is item 354: your instruction, not an answer to a question. Rental I, TASKS item 133's confirming boot of item 353, had your "Rent it" and was waiting for its start at 20:00 UTC. The coordinating session stopped it at 19:44 UTC, before anything was bought.

| # | Question | Answer |
|---|---|---|
| 354, answered | Are bench machines still rented? | **No: "Don't take for rentals anymore" (your instruction, 2026-11-22)** |

- **What it means:**
  - No rental is put to you, and no session stages images for one, or runs the rental tool against the provider, dry runs and read-only price checks included.
  - It replaces item 350's pause, which waited for two questions that could share one rental.
  - If you raise rentals again, the question is put afresh.
- **The ledger stays at eight rentals,** A to H (2026-11-12 to 2026-11-22), $6.48 of item 225's $10 cap. Each server was deleted the same hour.
- **What stays open without a rental:**
  - Item 353 (ADR-0002 Amendment 7) is built by TASKS item 133 and checked under QEMU only, on its branch until it lands. The rented board has not entered the kernel, so the change stands on rentals G and H's evidence alone.
  - Reading S, the firmware's exit ending in a shutdown by itself, is not excluded.
  - Both wait for a machine in the declared scope (ADR-0009 Amendment 1), or one you provide.
  - CI's KVM runners are a virtual machine. They are a declared scope of their own, not hardware qualification (CLAUDE.md §74).
- **What is kept:** the rental tool (`developer-tools/bench/latitude.py`), its tests, and the bench build's modes (ADR-0002 Amendments 3 to 6) stay in the tree. They are host-side and bench-only, none ships, and they serve a bench machine that is not rented. The kept raw data stays where item 232 put it.
- **Performance cost** (ADR-0018 V3): none, by construction.
- **Where it is written:** this sheet; the requirements README's table of items without rows; a dated note on ADR-0002 Amendment 7.

### An idle processor may ask a busy one to release a waiting thread (item 355): Accepted 2026-11-23

TASKS item 98 (the idle pull and the idle kick, ADR-0020 S7 and S10) found, before writing code, a case the accepted design cannot serve. When a processor runs exactly two threads that never yield, the one that is waiting is always the thread most recently switched out, and S5 lets nobody take such a thread until its processor next calls into its table. Each tick's switch makes that call and takes the thread back at once. So an idle processor can never take it, and S7's work conservation fails in its plainest case: two threads on one processor while another idles. A host test showed it: a mover looking between 64 switches was refused 64 times.

| # | Question | Answer |
|---|---|---|
| 355, answered | May ADR-0020 be amended so that an idle processor may send a busy one a single reschedule interrupt, at most one per tick per busy processor, asking it to publish the waiting thread's frame? It adds a small cost to the busy processor, which the accepted design said would be none. | **Allow it** |

- **The alternatives put:**
  - change the switch path: publish every thread's frame as it is switched out, in the kernel's assembly. Every switch then pays, and that code is outside what Loom can check. S5 names it as its fallback;
  - leave it unfixed: a processor with exactly two runnable threads is not relieved while another idles, recorded as a limitation.
- **What it changes:** S7 gains a fourth message, the ask. Every move is still made by the idle processor that will run the thread, and a frame is still published only by its own processor (S5).
- **What stays open:** nothing of it is built or measured. TASKS item 98 builds it and counts the asks at boot, under QEMU only.
- **Performance cost** (ADR-0018 V3): unmeasured, owed (CL62). On a busy processor: one interrupt taken, one publication and one IPI sent, at most once a tick, and only while an idle processor waits for one of its threads. Nothing on the switch path.
- **Where it is written:** ADR-0020 Amendment 1; the matrix row A20-Am1, placed in M3; the cost ledger's row CL62; TASKS item 98, which builds it.

### The progress page at the repository root, linked from the README (item 356): Accepted 2026-11-23

On 2026-11-23 you proposed keeping `PROGRESS.md` in the repository root, updated whenever `main` changes, and linked from `README.md` for tracking progress. The coordinating session checked the tree and put two forms of it: link the page where it is, or link it and move it to the root. You answered "Link and move to root".

| # | Question | Answer |
|---|---|---|
| 356, answered | Is the progress page linked from the README where it is, in `docs/`, or linked and moved to the repository root? | **Link and move to root** |

- **What was found first:**
  - The page is already current on `main` at every merge: `cargo xtask progress` generates it from the requirements matrix, and `cargo xtask check` refuses a pull request whose page is not the one its tree generates. So no bot or extra step commits to `main`, and none is added.
  - `README.md` did not link the page, and its status line was stale: it said "There is no kernel yet".
  - `CLAUDE.md` does not name the page, so the directive does not change.
- **What it changes:**
  - **Now, in this records pull request:** the README's status line is replaced by a link to the page, with no hand-written figures.
  - **With the next code batch (TASKS item 137):** the page moves to `PROGRESS.md` at the root. The generator, its gate and its tests change the path they use, and the README's link and the references that name the page's place follow. It waits for a batch because it changes `xtask` (item 70).
- **The alternative put** was the link alone, which was the recommendation: the other status pages stay under `docs/`, and it needs no code change.
- **Performance cost** (ADR-0018 V3): none, by construction: documents and a host tool.
- **Where it is written:** this sheet; the requirements README's table of items without rows; `README.md`; TASKS item 137's line.

### The progress page made clean and clear (item 357): 2026-11-23

On 2026-11-23 you wrote: "Can you make PROGRESS.MD clean and clear". That is item 357: your instruction, not an answer to a question. Earlier the same day you had found the page's "% done or built" column confusing, and found four separate percentages clear.

| # | Question | Answer |
|---|---|---|
| 357, answered | How is the progress page laid out? | **Clean and clear: "Can you make PROGRESS.MD clean and clear" (your instruction, 2026-11-23)** |

- **The layout the coordinating session set from it,** for TASKS item 137 to build with item 356's move:
  - every table shows the four states as percentages that add up to 100%: done, built, in progress, not started;
  - no column or sentence adds two states together, so "% done or built" goes;
  - the page opens with one sentence, the overall table, and a short table of what each state means, in plain words;
  - then the milestones and the feature areas;
  - the long tables (each area's sections, the ADR decisions, the standing rules, the exact counts) sit in sections a reader opens;
  - how the page is made comes last.
- **What does not change:** the page is still generated and held by `cargo xtask check`; items 193 and 221 stand, so only done counts as complete; every figure is still a count of the matrix's rows.
- **If you want the layout changed** once you see it, say so, and the generator is changed: nothing in it is a decision of yours except that it be clean and clear.
- **Performance cost** (ADR-0018 V3): none, by construction: a generated document and a host tool.
- **Where it is written:** this sheet; the requirements README's table of items without rows; TASKS item 137's line.

### Verification tools: Kani, fuzzing, Miri, Shuttle and Proptest (items 358 to 363): Accepted 2026-11-25

On 2026-11-25 you asked whether five tools could be added:
- Miri (`cargo miri test`);
- Kani;
- Shuttle, randomized concurrency testing for state spaces too large for Loom's exhaustive search;
- Proptest, for the memory allocators and binary packers;
- cargo-fuzz harnesses for the ONBF loader and the AML interpreter.

The coordinating session checked them against CLAUDE.md and the records, and put six items, with a recommendation for each. You answered "Accept all".

| # | Question | Answer |
|---|---|---|
| 358, answered | Start Kani now, as CLAUDE.md §73 requires: the allocator's invariants first, then the ONBF parsers' bounds, then capability checks? | **Accept** |
| 359, answered | Try cargo-fuzz on stable Rust first, with `--sanitizer none`, on the ONBF parsers and loader and the AML interpreter? | **Accept** |
| 360, answered | Allow one pinned nightly toolchain, used only by test tools, under CLAUDE.md §12? | **Accept** |
| 361, answered | Run Miri on the host-tested crates that hold `unsafe`, starting with `origin-sync`? | **Accept** |
| 362, answered | Add Shuttle beside Loom, as a test-only dependency? | **Accept** |
| 363, answered | Add Proptest, as a test-only dependency, for the allocators and the ONBF packer? | **Accept** |

- **What was found first:**
  - **Kani:** §73 already requires it, and the matrix rows S73-02 and S73-04 name it. Nothing has been written for it yet.
  - **Fuzzing:** the records say coverage-guided fuzzing was not done because cargo-fuzz needs nightly (§12). The source of cargo-fuzz 0.13.2, read on docs.rs on 2026-11-25, skips its toolchain check and adds no `-Z` flag when it runs with `--sanitizer none`. That it builds with Rust 1.100.0 is not shown yet. ONBF §13 item 3 already asks for structure-aware fuzzing.
  - **Miri:** it ships only with nightly Rust. §12 allows a nightly path that is pinned, kept apart and documented.
  - **Shuttle** (awslabs, Apache-2.0): it samples schedules for many threads. It finds bugs with a probability per run and proves nothing.
  - **Proptest:** the project's own seeded soaks have no shrinking (row S72-03's limitation).
- **What each item decides:**
  - **358:** Kani's first proofs, recorded with its version and its bundled compiler, which verifies and builds nothing that ships (TASKS item 143).
  - **359:** a smoke check of cargo-fuzz on 1.100.0 first, then harnesses. If it needs nightly after all, it comes under item 360 (TASKS item 144).
  - **360:** one nightly, pinned by date and commit, used only by test tools. A gate holds every build, check and release on 1.100.0 (TASKS item 145).
  - **361:** Miri on the host tests of crates that hold `unsafe`. The kernel's assembly and device access stay out of reach (TASKS item 145).
  - **362:** Shuttle beside Loom, first for ADR-0020's balancing across many processors. Its results are recorded as tested, not proved (TASKS item 146).
  - **363:** Proptest for allocator model tests and ONBF pack-then-parse round trips (TASKS item 147).
- **Downloads:** accepting covers each of these once, at a version read on the day:
  - `kani-verifier` and its compiler bundle;
  - cargo-fuzz, `libfuzzer-sys` and `arbitrary`;
  - `shuttle` and `proptest`;
  - one pinned nightly toolchain with Miri.
  The two dependencies go through §5's review before they are added.
- **Order:**
  1. TASKS item 144's smoke check, then TASKS items 143 and 147;
  2. TASKS item 146;
  3. TASKS item 145.
  Most runs are in CI, on standard runners, so the Mac stays free for timing turns.
- **What does not change:**
  - Every build, check and release stays on Rust 1.100.0 (§8, §12).
  - Nothing these tools bring ships (§5).
  - The seeded soaks and the Loom models stay.
  - Kani proves only bounded properties. Fuzzing, Shuttle and Proptest find bugs and prove nothing, and the records say which is which (row S73-12).
- **Performance cost** (ADR-0018 V3): none, by construction. These are host-only tools, and nothing is on the kernel's paths.
- **Also recorded:** GitHub's private vulnerability reporting is on (checked through GitHub's API on 2026-11-25). Item 79's last step is done, so TASKS' table of what waits on you no longer lists it.
- **Where it is written:**
  - this sheet;
  - the "Decided by" column of matrix rows S12-07 to S12-09, S13-06, S72-03 to S72-06, S73-02, S73-04, S73-07 and S73-08;
  - TASKS items 143 to 147.

### Miri's nightly in CI only (item 364): 2026-11-26

Item 360 allowed one pinned nightly toolchain, used only by test tools, and TASKS item 145 builds Miri on it. On 2026-11-26 the coordinating session asked where that nightly may be installed. It recommended the development Mac as well as CI: installed under its exact date name, never the default and never an override, called only by `cargo xtask miri`, so that a Miri finding can be reproduced and debugged in minutes. You answered "CI only".

| # | Question | Answer |
|---|---|---|
| 364, answered | May Miri's pinned nightly be installed on the development Mac, or only on CI's runners? | **CI only** |

- **What it decides:**
  - no nightly toolchain is installed on the development Mac;
  - every Miri run happens in a CI job of its own, on GitHub's standard runners, both while TASKS item 145 is built and afterwards;
  - item 360's other terms stand: one nightly, pinned by date and commit, used only by test tools, with every build, check and release on Rust 1.100.0.
- **What it costs:**
  - debugging a Miri finding waits for a CI run each time;
  - CI runs only for pull requests and for pushes to `main`. So how TASKS item 145's branch reaches CI while it is built, through the batch's pull request or a draft pull request of its own, is settled in its contract, and any push waits for your word.
- **What it does not change:** Kani's compiler bundle is installed on the Mac under item 358. It is Kani's own pinned toolchain, used only by Kani, not a nightly of the project's, and this item does not cover it.
- **Performance cost** (ADR-0018 V3): none, by construction: a test tool's place.
- **Where it is written:**
  - this sheet;
  - the "Decided by" column of matrix row S12-09;
  - TASKS item 145's line.

### Fuzz targets started by `cargo xtask fuzz` (item 365): Accepted 2026-11-26

TASKS item 144 builds coverage-guided fuzzing (item 359). It found that `host-tools-gate`'s rule G1 refuses `run` given to an outside program, and `cargo fuzz run` is exactly that: `xtask` starts cargo-fuzz, an outside program, and cargo-fuzz starts the fuzz target, which is built from first-party libraries. cargo-fuzz's `tmin` and `cmin` start the target too. The session would not get round the rule by its letter, and the coordinating session put the question to you. You answered "Accept 365".

| # | Question | Answer |
|---|---|---|
| 365, answered | Is a fuzz target a test program, started to test first-party libraries, as item 310 has `cargo test` start test binaries, so that `cargo xtask fuzz` may give `run`, `tmin` and `cmin` to cargo-fuzz in `developer-tools/xtask/src/fuzz.rs` only, named in the gate, with a planted control showing that `run` anywhere else is still refused? | **Accept** |

- **The alternative put** was that `cargo xtask fuzz` only prepares a run and prints the command, which a person runs on the Mac and CI runs as a step of its job file. No new allowance would be needed. But the planted-fault check, the time limits and crash minimizing would then live in untested shell and job-file text, and minimizing a crash would be a manual step.
- **What does not change:** `xtask` still calls the host tools' libraries and starts no first-party program to do their work. `run` given to an outside program stays refused everywhere else, and so does Cargo's own `run`.
- **Performance cost** (ADR-0018 V3): none, by construction: a host tool's test step.
- **Where it is written:**
  - ADR-0011 Amendment 4, T1's note of 2026-11-26;
  - row A11-T1's "Decided by";
  - TASKS item 144's line.

### Verus in CI only, and its evaluation (item 366): delegated 2026-11-26

On 2026-11-26 you asked whether Verus could be used. CLAUDE.md §73 already asks to evaluate it for selected high-assurance modules, as row S73-03, not started. You asked how the Asterinas project set it up, and whether Verus could run only in CI. The coordinating session's answer was that it could, but that a proof is written by trial and error: CI-only work needs the evaluation's own draft pull request, and your permission for that branch's pushes. You then delegated the decisions: "You are the chief architect and ...etc roles clearly defined, you can take decisions on your own for these". The coordinating session decided them as follows.

| # | Question | Answer |
|---|---|---|
| 366, answered | Where does Verus run, how does its evaluation reach CI, and when does it start? | **Delegated to Claude**, and decided by the coordinating session: CI only, through the evaluation's own branch and draft pull request, after TASKS item 143's allocator proofs |

- **What was found first:**
  - **Verus's toolchain:** Verus is built against a Rust toolchain of its own. Its standard library's recent builds show a nightly compiler, and the exact pin is to be read on the day.
  - **Verified code:** it is written inside `verus!` blocks that use Verus's crates. So annotating the kernel's real code would make the kernel's build depend on them.
  - **Asterinas's published work** (its blog and its USENIX ATC 2025 paper, not its source) verifies a separate copy of its framework library with Verus, and reports real bugs found in concurrent page-table code.
- **What it decides:**
  - **Where Verus runs:** Verus and its solver are installed only on CI's runners, never on the development Mac, as item 364 decided for Miri. Each is pinned to a release and a checksum read on the day.
  - **The evaluation** is TASKS item 149, started after TASKS item 143's allocator proofs land.
  - **The branch permission:** for TASKS item 149 only, its session may push its own branch and keep one draft pull request open from it, so CI runs its proofs.
    - That pull request is never merged: the work lands through the batch, as every task's does.
    - Each push is scanned for identifiers first.
    - No other branch is pushed under this permission.
    - The draft pull request is closed when the task is cleared.
- **What stays yours:**
  - adopting Verus beyond the evaluation;
  - any shipping build's dependency on Verus's crates, a CLAUDE.md §5 exception.
- **What is not done:** Asterinas's source and its verification project's proofs are not read. Asterinas is not among the projects item 94 allows, and CLAUDE.md §3 forbids copying from another operating system.
- **Performance cost** (ADR-0018 V3): none, by construction: a test tool in CI.
- **Where it is written:**
  - this sheet;
  - TASKS item 149's line;
  - the "Decided by" column of matrix row S73-03.

### GitHub as a view of the records: tickets, board, templates, code of conduct, milestones and Discussions (items 367 to 373): Accepted 2026-11-26

On 2026-11-26 you asked for tickets in GitHub, a board like Kanban or JIRA, a pull request template, issue templates, a code of conduct, and a roadmap plan. The coordinating session checked the repository:
- issues and Projects were on, with no issues, no milestones, no templates and no code of conduct;
- the labels were GitHub's defaults;
- Discussions were off;
- the session's GitHub login has no permission to create a Projects board.

It put seven items, with a recommendation for each. You answered "Accept all".

| # | Question | Answer |
|---|---|---|
| 367, answered | Is GitHub a view of the records, with `TASKS.md`, the requirements matrix and `docs/ROADMAP.md` staying authoritative (CLAUDE.md §79)? | **Accept** |
| 368, answered | Are tickets generated from `TASKS.md` by a CI job on each push to `main`, one issue per open backlog item, never typed by hand? | **Accept** |
| 369, answered | GitHub milestones M0 to M13 and "Server edition", with no due dates, each linking to its exit tests in `docs/ROADMAP.md`? | **Accept** |
| 370, answered | One Kanban board, "Origin OS" (Backlog, In progress, In the batch, Done), created by you in GitHub's web interface, or after you grant the `project` permission yourself? | **Accept** |
| 371, answered | Issue forms (bug report, feature request, specification question; blank issues off; security reports pointed to `SECURITY.md`), a pull request template taken from `CONTRIBUTING.md`, and labels by type and area? | **Accept** |
| 372, answered | A code of conduct, the Contributor Covenant 2.1, credited as its CC BY 4.0 licence requires, with reports to a contact address you choose and publish? | **Accept**, once you name the address |
| 373, answered | GitHub Discussions switched on, for questions? | **Accept** |

- **Why a view and not a second backlog:** hand-made tickets would drift from `TASKS.md` and the matrix, which `cargo xtask check` holds to the tree.
- **What acceptance covers:** publishing these on the public repository: the template files, the labels, the milestones, and the generated issues once TASKS item 150 lands. It also covers switching on Discussions in the repository's settings.
- **The order:**
  1. This pull request: the records, the issue forms and the pull request template.
  2. After it merges: the labels, the milestones and Discussions, created by the coordinating session.
  3. The board: created by you.
  4. The generated issues: when TASKS item 150 lands.
- **What stays yours:**
  - creating the board, or granting the permission that lets it be created;
  - the contact address for conduct reports. Your personal email stays private, and no account or mailbox is created for you. `CODE_OF_CONDUCT.md` waits until you name the address.
- **Performance cost** (ADR-0018 V3): none, by construction: repository settings, documents and a CI job.
- **Where it is written:**
  - this sheet;
  - matrix rows S79-01 and S79-09;
  - the requirements README's table of items without rows (369 to 373);
  - TASKS item 150's line;
  - `.github/ISSUE_TEMPLATE/` and `.github/pull_request_template.md`.

### Specifications and standards on the progress page (item 374): 2026-11-26

On 2026-11-26 you wrote that `PROGRESS.md` should show the specifications, such as ACPI 6.6 and NVMe 2.4 ("these are just references, add other not mentioned if any about all specifications/standards/protocols"), with what is implemented and percentages, and keep them current. That is item 374: your instruction, not an answer to a question.

| # | Question | Answer |
|---|---|---|
| 374, answered | Does the progress page show every specification, standard and protocol the project relies on, with what is implemented and percentages? | **Yes: your instruction of 2026-11-26** |

- **The design, decided by the coordinating session:**
  - **The list:** a list of every specification the project relies on, kept in the requirements matrix as `docs/requirements/specifications.md` and held by a gate. It starts from CLAUDE.md §17's baseline, the ADRs and the provenance table, and includes Origin's own specifications, ONBF and OIDL.
  - **For each specification,** the page shows the requirement rows that rest on it by state, as counts and as percentages adding up to 100%, which crates implement parts of it, and its rows with their states.
- **What the percentages mean,** stated on the page:
  - they count Origin's requirements that rest on each specification, not how much of the specification is implemented, because a specification has many parts no requirement asks for;
  - no figure claims conformance, which needs the specification's own conformance tests (CLAUDE.md §46).
- **What does not change:** the page is still generated and held by `cargo xtask check`. Items 193 and 221 stand, so only done counts as complete.
- **Performance cost** (ADR-0018 V3): none, by construction: a generated document and a host tool.
- **Where it is written:**
  - this sheet;
  - the requirements README's table of items without rows;
  - TASKS item 151's line.

### The code of conduct's contact address and version (item 372): a note of 2026-11-26

Item 372 waited for a contact address for conduct reports. The coordinating session advised an address used only for the project, for example an alias that forwards to your inbox, because an address in a public repository stays in its history and is harvested for spam. On 2026-11-26 you chose your own address, and gave it to be published.

- **How it was added:** through GitHub's code-of-conduct template, in your browser at your word ("use google chrome and do if need or use gh tool"). It was committed to the branch `docs/code-of-conduct` and lands by pull request. `CODE_OF_CONDUCT.md` holds the address; this sheet does not repeat it.
- **The version:** GitHub's template turned out to be the Contributor Covenant 2.0, and you then asked for 2.1 ("Change to 2.1"). So `CODE_OF_CONDUCT.md` is version 2.1, exactly as the Contributor Covenant's own site publishes it. The Markdown, 5,480 bytes, SHA-256 `977d781349351fd7c1f076e4c7dc7de2a05b40e12c773542c3815dd4ce7f37ba`, came from `https://www.contributor-covenant.org/version/2/1/code_of_conduct/code_of_conduct.md` on 2026-11-26.
  - Only two things differ from that file: its leading blank line is gone, and your address fills the contact placeholder.
  - It is licensed CC BY 4.0, and its own attribution section credits it.
  - The branch's first commit, from GitHub's template, says "2.1" in its message although it added 2.0; the commit after it replaces the text with 2.1.
- **The identifier scans:** sessions scan their commits for personal data before they push. Your address in `CODE_OF_CONDUCT.md` is there by your choice, and a scan that finds it there is not a finding.
- **Also:** `CONTRIBUTING.md` and `README.md` link the code of conduct.

### Bolero in place of Proptest for TASKS item 147 (item 375): Accepted 2026-11-27

Item 363 added Proptest for the allocators' model tests and ONBF's pack-then-parse round trips (TASKS item 147, not started). On 2026-11-27 you asked about bolero, which lets one test harness run under several engines: as a property test, as a fuzz target and under Kani. The coordinating session compared bolero 0.13.7 with Proptest 1.12.0, both read that day, and recommended bolero for item 147, under conditions. You answered "Use bolero".

| # | Question | Answer |
|---|---|---|
| 375, answered | Use bolero instead of Proptest for TASKS item 147, under the conditions below? | **Use bolero** |

- **Why bolero, for this item:**
  - a bolero test runs under `cargo test` with random inputs, as a Proptest test does, and shrinks a failure to a small input;
  - the same test, unchanged, also runs as a coverage-guided fuzz target on stable Rust (`--sanitizer NONE`). Coverage guidance finds rare allocator states that random sequences miss, such as the two latent allocator defects TASKS item 143's proofs found (F-1 and F-2).
- **What was weighed against it:**
  - bolero is pre-1.0 (0.13.7, 2026-10-03), MIT, maintained mostly by one person, and used by AWS's s2n-quic for its tests;
  - Proptest is 1.x, maintained by an organisation with 97 contributors, and far more widely used.
  - It is a host-only test tool, nothing it brings ships (CLAUDE.md §5), and the tests could be moved to another framework later.
- **The conditions:**
  - **Scope:** bolero replaces Proptest in TASKS item 147 only. Item 143's Kani proofs and item 144's nine cargo-fuzz targets stay as they are.
  - **No Kani engine.** Item 143's proofs fit the local budget only because each harness is shaped by hand: fixed lengths, stand-ins and covers. Bolero's generic generators are the form item 143's probes found too costly, and its `#[cfg_attr(kani, kani::proof)]` on test functions conflicts with `kani-gate`'s rule.
  - **A smoke check first,** as item 359's was for cargo-fuzz: bolero builds and runs on Rust 1.100.0 with `--sanitizer NONE`, with no `-Z` flag on any compiler command line, and finds a planted defect. If it does not, Proptest stays, under item 363.
  - **CLAUDE.md §5's review** of `bolero` and the crates it brings, before it is added as a host-only dev-dependency.
  - **The fuzz mode is a decision of its own.** `cargo bolero test` starts the test binary, as cargo-fuzz does, so running item 147's tests as fuzz targets needs an allowance like item 365's. The coordinating session puts that question after the smoke check. Until then, bolero tests run only under `cargo test`, which item 310 already covers.
  - Any sanitizer needs nightly, and stays under items 360 and 364.
- **Downloads:** accepting covers `bolero` and its crates once, at the version read on the day. `cargo-bolero` waits for the fuzz-mode decision.
- **What does not change:** every build, check and release stays on Rust 1.100.0 (§8, §12). The seeded soaks and the Loom models stay. Bolero, like Proptest, finds defects and proves nothing (row S73-12).
- **Performance cost** (ADR-0018 V3): none, by construction: a host-only test tool.
- **Where it is written:**
  - this sheet;
  - the "Decided by" column of matrix rows S72-03 and S72-04;
  - TASKS item 147's line.

### A review of thirteen proposed test tools (items 376 to 380): Accepted 2026-11-27

On 2026-11-27 you brought a list of thirteen test tools and practices in four tiers and asked for a deep comparison before anything was included. The coordinating session checked each against the repository (`land/batch-11` at `ae4319a0`), each tool's release of that day and CLAUDE.md. Four were already approved or decided: Miri (items 361 and 364, TASKS item 145), Shuttle (item 362, TASKS item 146), bolero (item 375, for TASKS item 147 only) and a reference model of the page-table walker (TASKS item 156). It put five items, with a recommendation for each. You answered "Accept all".

| # | Question | Answer |
|---|---|---|
| 376, answered | Deny `unwrap`, `expect`, `panic` and indexing in the kernel and the loader (`origin-frame`, `framekernel`, `origin-paging` and the UEFI loader), as the parser crates already do, counted first and turned on in stages? | **Accept** |
| 377, answered | Measure what the host tests cover, with the pinned toolchain's own LLVM tools and stable `-C instrument-coverage`, driven by `cargo xtask` and reported by a CI job that fails nothing? | **Accept** |
| 378, answered | Build ACPICA's `acpiexec` (release 20260930, BSD-3-Clause) on CI only, and compare the AML interpreter's results with it on the project's AML test inputs? | **Accept** |
| 379, answered | Add a boot that overflows a kernel stack on purpose and must end in the double-fault handler's report from its own interrupt stack? | **Accept** |
| 380, answered | Decline cargo-nextest, static_assertions, trybuild, rstest, mockall, insta, Criterion, cargo-mutants for now, the unstable `custom_test_frameworks`, and bolero beyond item 375? | **Accept** |

- **What was found first:**
  - `cargo xtask check` takes about 1,000 s; its 60 test binaries take 174 s of it, the longest 90 s.
  - The parser crates (`onbf-format`, the AML interpreter, the ACPI tables, `origin-crypto`, `origin-random`, the SDK's generated code) deny `unwrap`, `expect`, indexing and unchecked arithmetic. The kernel framework, the kernel, `origin-paging` and the loader do not, and `origin-frame` has about 241 calls of `.unwrap()`, its tests included.
  - The `unsafe` gate already allows `unsafe` only in listed files, and 133 files forbid it.
  - 32 compile-time assertions of sizes and 11 `compile_fail` doctests exist already, in core Rust with no dependency.
  - Row S72-01 says that nothing measures what the tests cover.
  - No boot proof overflows a kernel stack on purpose.
  - ONBF §13 item 6, a second parser written independently, has no TASKS item.
- **What each item decides:**
  - **376 (TASKS item 160):** the lints are counted crate by crate first; `unwrap_used`, `expect_used` and `panic` come first, then `indexing_slicing` where the count allows, each change shown by the crate's host tests and the boot proofs. `arithmetic_side_effects` comes with TASKS item 22's overflow checks in release builds (CLAUDE.md §14).
  - **377 (TASKS item 161):** coverage of the host-tested crates only; the kernel's code under QEMU is out of reach of the profiler's runtime, and the records say so. No threshold gates a merge.
  - **378 (TASKS item 162):** `acpiexec` is a test oracle, built from ACPICA's release on CI's runners only. A disagreement is resolved from ACPI 6.6, never by matching ACPICA, and the session that writes the interpreter does not read ACPICA's source (CLAUDE.md §3, decision items 91 to 97). The download is covered once, at the release read on the day.
  - **379 (TASKS item 163):** a boot of its own, in the existing boot-proof framework on stable Rust, whose expected result is the double-fault report.
  - **380:** the reasons, in short: nextest would save at most about a minute and a half and runs no doctests; core Rust does what static_assertions (last released 2019) and trybuild do; rstest and insta add nothing the tests and gates lack; mocking the hardware would test the mocks, not the real entry points; Criterion on the Mac's processor measures nothing about the x86-64 kernel (CLAUDE.md §1, qualify the declared environment); `custom_test_frameworks` needs a nightly compiler for the kernel (§8, §12); cargo-mutants comes back after coverage exists; bolero stays as item 375 decides.
- **Also, decided by the coordinating session:** TASKS item 164 for ONBF §13 item 6's second parser; a second Miri run under Tree Borrows in TASKS item 145's contract; `compile_fail` doctests of the handle-rights types in TASKS item 143's capability step; the reference model of the page-table walker in TASKS item 156.
- **What does not change:** every build, check and release stays on Rust 1.100.0; nothing these items bring ships (§5); the seeded soaks, the Loom models, the Kani proofs and the fuzz targets stay.
- **Performance cost** (ADR-0018 V3): none for 377 to 380, by construction. 376 may move panics into error paths in the kernel; any change on a hot path is measured under ADR-0018 in TASKS item 160.
- **Where it is written:**
  - this sheet;
  - the "Decided by" column of rows S13-12 (376), S72-01 (377), A19-A3 (378) and S72-11 (379), and the requirements README's table of items without rows (380);
  - TASKS items 160 to 164, and the lines of items 145 and 156.

### A friend's Zen 5 desktop as bench equipment (items 381 to 383): Accepted 2026-11-27

On 2026-11-27 you said a friend has a desktop that could help: an MSI MAG X870E TOMAHAWK WIFI board (AMD X870E chipset, socket AM5), an AMD Ryzen 9 9950X, 96 GB of DDR5-6600 and a Samsung 990 Pro 1 TB NVMe disk, with Windows on it. You asked whether Origin should boot there, or whether a script should collect the machine's configuration, perhaps a USB stick that boots, writes a file and is read back on Windows. Item 354 left open "a machine in the declared scope, or one you provide". The coordinating session recommended three items, and you answered "Accept all".

| # | Question | Answer |
|---|---|---|
| 381, answered | Use the friend's desktop as bench equipment, with the friend's consent, paying nothing, and writing nothing to its disks, its firmware settings or its firmware variables except what the friend chooses? | **Accept** |
| 382, answered | First, without booting anything: a PowerShell script of the project's own that reads only Windows' firmware-table interface and a summary of the hardware, writes one zip file, and whose results stay outside the public repository? | **Accept** |
| 383, answered | Later: a USB stick holding a read-only survey program and the bench loader, never the kernel, which writes its report to the stick before `ExitBootServices`? | **Accept** |

- **What was found first:**
  - **Scope:** the Ryzen 9 9950X is a Zen 5 processor (family 1Ah), but the X870E platform came out in 2024. Under ADR-0009 Amendment 1 the machine is bench equipment only: no support or qualification claim rests on it.
  - **The kernel must not boot there.** Its storage proofs write to any NVMe namespace they find (`framekernel/src/storage.rs`: one block 64 from the end, and blocks from 20,000 on), and they print the controller's serial number. On the friend's disk those blocks belong to Windows. TASKS item 171 makes the proofs write only to a disk marked for Origin's tests.
    - **Corrected 2026-11-27:** the first sentence above was wrong. TASKS item 171's session found it when it read the code, and the coordinating session confirmed it in `storage.rs` and `blockcache.rs` at `34fdf164`. Since `2045824e` (2026-11-09) the kernel writes only to the boot test's own disk. It requires exactly 32,768 blocks of 512 B, checked before it reads anything, a valid GPT naming the test disk's fixed GUID, and the test pattern. A 1 TB disk is never written. What a boot there would expose is the controller's serial number and the GPT's identifiers, and with no normal shutdown sent, an unsafe-shutdown count on the disk. Items 381 to 383 stand as answered. Item 384's entry below has the rest.
  - **Why the machine helps:** it is the first physical machine since the rentals stopped (item 354). Stage 2 can show whether ADR-0002 Amendment 7 (TASKS item 133), checked so far under QEMU only, lets the firmware's exit return on real firmware.
- **What each item decides:**
  - **381:** the friend's consent comes first, through you. No session needs or records the friend's personal details. The machine's identifiers, in SMBIOS above all, stay off the public repository. Tables join the project's test data only with identifiers removed and with the friend's agreement.
  - **382 (TASKS item 169):** the script runs on Windows PowerShell 5.1, needs no administrator rights for its tables and no download, and changes nothing on the machine. It collects the raw ACPI tables and SMBIOS through `GetSystemFirmwareTable`, a hardware summary without serial numbers, and a manifest of SHA-256 digests. Windows returns one table for each signature, so SSDTs past the first may be missing; stage 2 reads every table the XSDT names. A CI job runs it on GitHub's Windows runner first.
  - **383 (TASKS item 170):** built after stage 1's results. The friend turns Secure Boot off for the boot and back on after, has the BitLocker recovery key in hand first (changing Secure Boot can make Windows ask for it), and boots the stick once from the board's boot menu, the boot order unchanged. What happens after the firmware's exit can only be shown on the screen, and the friend photographs it.
- **What does not change:** item 354 stands: nothing is rented. The declared scope is unchanged. No image the release builds changes for this.
- **Performance cost** (ADR-0018 V3): none, by construction: bench tools only.
- **Where it is written:**
  - this sheet;
  - the "Decided by" column of rows A09-H6 and S72-09;
  - TASKS items 169, 170 and 171.

### The mark of the partition the boot proofs may overwrite (item 384): Accepted 2026-11-27

TASKS item 171 was numbered after items 381 to 383, on a finding that the kernel's storage proofs write to any NVMe disk. Its session read the code at `34fdf164` and found that wrong (see the correction under items 381 to 383). Since `2045824e` (2026-11-09) every write the boot proofs make has waited on a check that the disk is the boot test's own. That check takes its geometry, the GPT's fixed disk GUID and xtask's pattern. Three things are still missing:
- **What a boot prints:** the controller's serial number, and on any disk the GPT's disk GUID, its partitions' unique GUIDs and their names.
- **What permits a write:** the disk GUID, which UEFI 2.11 means to be unique to one disk.
- **Confinement:** nothing holds a write inside a partition, and no control has compared a disk's bytes.

TASKS item 171 keeps the geometry and the pattern, makes the permission a partition type, holds every write to that partition through one guard that every command passes, and stops printing those identifiers. A partition type is a new on-disk identifier that the kernel acts on, so the coordinating session put its value to you, and you answered "Accept 384".

| # | Question | Answer |
|---|---|---|
| 384, answered | Accept `8d4070b7-7072-4d27-9689-81467d6a5735` as the provisional type GUID of the partition the boot proofs may overwrite, on test disks only, to be fixed with M9's partition-layout decision? | **Accept** |

- **What it decides:**
  - **The value.** A version-4 GUID, generated on 2026-11-27. When TASKS item 171 lands, it is recorded in xtask's `disk.rs` as `ORIGIN_PROOF_SCRATCH` and in the kernel's test-disk check, with a host test that ties the two together.
  - **What it means.** The kernel's boot proofs may write and flush only inside a namespace's one partition of this type, and only when all of these hold:
    - the disk has the boot test's geometry and pattern;
    - LBA 0 is a protective MBR;
    - both GPT copies are valid and agree;
    - exactly one partition has this type;
    - that partition's Required Partition attribute is clear (UEFI 2.11 §5.2.3 and §5.3, Tables 5.7 and 5.8).

    Every other disk is only read.
  - **Provisional,** like `disk.rs`'s `ORIGIN_SYSTEM` and `ORIGIN_DATA`. M9's decision on the installer's partition layout fixes the real values. No disk a release writes carries it.
- **What does not change:**
  - Items 381 to 383 stand.
  - Item 383 still keeps the kernel off the friend's machine. Until TASKS item 171 lands, the identifiers a boot prints are reason enough. The kernel also sends the controller no normal shutdown (row S33-12, not started), so powering off after a boot adds one to a real SSD's unsafe-shutdown count.
- **Performance cost** (ADR-0018 V3): one bounds check on each command the NVMe driver submits. TASKS item 171 states it with its results.
- **Where it is written:**
  - this sheet;
  - the "Decided by" column of row S39-04;
  - TASKS item 171.

### ONBF v1.0's readings from the two parsers' comparison (items 385 to 407): Accepted 2026-11-28

TASKS item 164 built a second ONBF parser from the specification alone and compared it with the production parser on 2.8 million inputs. Its author recorded 30 places where the specification leaves room for more than one reading (`tests/onbf-nversion/READINGS.md`, A1 to A30). ONBF-R6 asks for exactly one. The coordinating session checked each against `ONBF.md`, the errata, the key registry, the signature encodings, this sheet and the production code, then put one item for each open reading, two more found on the way, and a recommendation for each. You answered "Accept all 23".

| # | Question | Answer |
|---|---|---|
| 385, answered | A1: does an EXE or LIB manifest hold only key 0 and keys of 1000 and above until its schema is assigned, the registry's "Profile requirements" table governing its first table? | **Accept** |
| 386, answered | A2: does `toolchain` (key 2) need all four of its sub-keys? | **Accept** |
| 387, answered | A3: does `cet` (key 4) need both sub-keys, with `ibt` false and `shstk` either value? | **Accept** |
| 388, answered | A4: does `entry` (key 5) lie in an RX SEGMENT's file-backed bytes, not its zero-filled tail? | **Accept** |
| 389, answered | A5: do readers refuse a KRN image whose `build_id` is not the SHA-256 of its SEGMENTs' content in table order, the loader adding that check? | **Accept** |
| 390, answered | A6: is a statement's `version` checked against Semantic Versioning 2.0.0's grammar? | **Accept** |
| 391, answered | A7: is entry key 8 (`log_proof`) absent in v1, so an entry holding it is refused? | **Accept** |
| 392, answered | A8: are every entry key and every statement key required, `chain` present and possibly empty? | **Accept** |
| 393, answered | A9: is a skipped extension value still checked as OCBOR-1 and counted toward the limits, with NFC left to the writer? | **Accept** |
| 394, answered | A10: does `entry_size` count the map alone, the map filling it and the entries filling the block exactly? | **Accept** |
| 395, answered | A11: does the section-table check refuse a KRN image with no SEGMENT? | **Accept** |
| 396, answered | A12: does §4.4's Profiles column list what each profile may hold, MANIFEST standing anywhere in the table? | **Accept** |
| 397, answered | A13: is a MERKLE section referenced by `merkle_index` from anywhere in the table, P7's placement binding the writer only? | **Accept** |
| 398, answered | A21: must SEGMENT be MAPPABLE, may IMAGE_FS be, and may no other kind be? | **Accept** |
| 399, answered | A22: does §6.1's permission rule (R, RW optionally RELRO, or RX) bind every SEGMENT in every profile? | **Accept** |
| 400, answered | A24: do the errata state RELR's word format, readers refusing slots that do not ascend and encodings that are not greedy, every slot in a writable SEGMENT's file-backed bytes? | **Accept** |
| 401, answered | A25: may an image hold at most one each of STRINGS, RESOURCES, RELOCS, IMPORTS, EXPORTS, TLS, UNWIND, IMAGE_FS and DEBUG_LINK? | **Accept** |
| 402, answered | A27: under compression 1, must `stored_size` be at least 1, refused at the section table? | **Accept** |
| 403, answered | A28: does the signature-block parser refuse a non-empty `chain`, in every profile and mode? | **Accept** |
| 404, answered | A29: is a block with two entries of the same role and key ID refused? | **Accept** |
| 405, answered | A30: does the signature-block parser refuse a statement `profile` outside 1–8? | **Accept** |
| 406, answered | D164-6: in v1, do signature entries and statements hold no keys of 1000 and above (strict), in place of the key policy's "skipped by readers"? | **Accept** |
| 407, answered | Is each of `boot_info_abi`'s `major` and `minor` (key 24) a u16, as the loader reads them? | **Accept** |

- **What was found first:**
  - **Nine readings were already settled** by the specification's own words or the errata, so no item was put for them:
    - A14 (§4.6, C10);
    - A15 (C11);
    - A16 (§4.2, V5);
    - A17 (S2 and §7.2: one required suite per role);
    - A18 (§5);
    - A19 (§4.3);
    - A20 (C7);
    - A23 (ONBF-R6, C3, C4);
    - A26 (key 25, G1).
  - **Where the parsers already differed:** ten of the comparison's twelve causes are readings (A5, A11, A21, A24 ×3, A25, A28, A29, A30). The other two, D164-6 and D164-8, are production defects (TASKS items 181 and 182).
  - **Two more were found by checking the production code:**
    - production refuses a `boot_info_abi` value above 65,535, where the registry says only "unsigned integers" (407);
    - production would accept a compressed section that stores no bytes (A27).
- **What the items decide:** the readings in `ONBF-errata.md`'s new section, "Decided readings from the two parsers' comparison", A1 to A13, A21, A22, A24, A25 and A27 to A32. Each is normative, as the errata's preamble says. A31 is item 406 and A32 item 407.
- **What changes, and where:**
  - **The production parser:**
    - TASKS item 180 takes A5 (`build_id` in the loader) and A24;
    - TASKS item 189 takes the section-table rules (A11, A21, A25, A27);
    - TASKS item 190 takes the signature-block parser's (A28, A30).

    TASKS item 181 closes under 406: production already refuses those keys.
  - **The second parser** (TASKS item 191, after batch 12 is on `main`):
    - A24's tail rule (R6 narrowed to the file-backed bytes);
    - A29;
    - 406;
    - 407.
  - **The comparison:** each cause in `tests/onbf-nversion/known-disagreements` goes when its fix lands. ONBF §13 item 6 is met, within the comparison's limits U1 to U3, once that file is empty.
- **What does not change:**
  - ONBF's byte layouts: every item is a validation rule.
  - The format's version (C5).
  - What `onbf-pack` writes: every recommendation matches it.
- **Performance cost** (ADR-0018 V3): one SHA-256 pass over the kernel's segments at boot (389), and comparisons at parse time for the rest. TASKS items 180, 189 and 190 state theirs with their results.
- **Where it is written:**
  - this sheet;
  - `docs/spec/ONBF-errata.md`;
  - the "Decided by" column of rows A01-D1 (the container's rules: 385 to 389, 393, 395 to 402 and 407) and A01-D3 (the signature block's: 390 to 392, 394 and 403 to 406);
  - TASKS items 179 to 181 and 189 to 191.

### The ask stays, and the ask that judges is pursued with a hold at the next tick (item 408): Accepted 2026-11-29

TASKS item 148 asked whether ADR-0020 Amendment 1's ask (item 355) is needed, under ADR-0018 V1. The ask's control, C98-3, which removes it, had not been caught: every proof passed without it. Item 148 found why. The "two alone" case's threads could be pulled before they ever ran on their processor, so the case passed without reaching the state it names. Rebuilt so that only the ask can pass it, the case passes through an ask on every machine of three or more processors, and fails without it on the three machines tried. The same item gathered the evidence on TASKS item 99's candidate (a), the ask that judges, which the coordinating session put to you with it as one decision. You answered "Accept all 5".

| # | Question | Answer |
|---|---|---|
| 408 (1), answered | Does the ask stay? The rebuilt "two alone" case passes only through it, so its cost (CL62) buys that case. | **Accept** |
| 408 (2), answered | Is candidate (a) pursued only with a way that closes its gap? As written, it relieves a pair across a cache only when the first idle processor's ask reaches the busy one at least 1 ms after the busy one's tick: about 3 times in 100 with 32 idle processors. | **Accept** |
| 408 (3), answered | Is that way item 148's option (iv), the busy processor holding the waiting thread back at its next tick? | **Accept** |
| 408 (4), answered | Is it built as a new TASKS item in the next scheduling batch, not batch 12, with a contract first and an amendment to ADR-0020 for your acceptance before it ships? | **Accept** |
| 408 (5), answered | Until then, does TASKS item 99's limit stand as recorded: on parts with several last-level caches, the periodic pull may be held back most of the time, unmeasured? | **Accept** |

- **What was found first** (TASKS item 148's F2 to F6, at `fef5e946` on `claude/b12-lane-a-t148`, cleared for batch 12):
  - **Within a last-level cache, only the ask relieves two threads that alternate** (F2). The waiting one is always the one its processor's tick has just switched out. No tick's kick counts it, and no idle processor's pass may take it until its processor publishes it. Only a reschedule upcall publishes it, and in this case only the ask sends one.
  - **Across a last-level cache, nothing relieves them today, the ask included** (F3, R98-1). The ask is never sent for a thread refused as cache-hot.
  - **The busy processor's side of (a) is built** (F6). Its reschedule upcall already judges its queue's threads by its own TSC before its kick, so (a) adds only the asker's trigger.
  - **Its gap** (F4):
    - The busy processor judges a thread cold only H (1 ms) after its tick's mark, in a tick of 10 ms, and takes one ask a tick.
    - Each processor's timer keeps the phase it started at. So where the first asker is within H of the busy processor's tick, every ask finds the thread hot.
    - With k askers at evenly spread phases, the chance that a boot's first asker is late enough is about (1 − H/T)^k: 0.73 for 3, 0.03 for 32.
    - This rests on reading the code. Under QEMU (item 148's E3) the phases were not fixed, and QEMU's phases claim nothing about hardware or KVM.
  - **(a) would not reach TASKS item 99's D1 window** (F5): no processor is idle there to ask.
- **The ways put** (item 148's (i) to (v)):
  - **(i)** The busy processor judges again at its mark plus H, on its own timer. It is bounded, but it needs a timer the kernel does not have, and it changes the timer the preemption proof checks.
  - **(ii), (iii) and (v)** An asker asks again after a kick, or at a moment of its own choosing, or each processor's tick starts at a chosen phase. None closes the gap by a bound.
  - **(iv), chosen:**
    - A busy processor that such an ask finds with the thread still hot notes it.
    - At its next tick the thread is cold, so it leaves it waiting and published, and its kick tells an idle processor across the cache.
    - It is bounded by one tick, every step still waits on an event, and it needs no new timer.
    - Amendment 1 rejected it for the same-cache case, since it changes the tick's step and delays a pull by up to a tick.
- **What it decides:**
  - The ask stays as Amendment 1 has it. Nothing in batch 12 changes for it.
  - (a) with (iv) is TASKS item 198:
    - a contract, then an amendment to ADR-0020 for your acceptance before it ships;
    - its proof case is "two alone" across a cache, on QEMU's two-package machine, with a control;
    - TASKS item 99's hold is removed only if the proof cases pass without it.
- **What does not change:** ADR-0020 as accepted, with Amendment 1 and its bounds; N10, that no processor judges by another's TSC; and every limit TASKS items 99 and 148 record.
- **Checked against:** CLAUDE.md 7.9 §2, §26, §27, §53 and §83; ADR-0020 S7, S10, S23 and Amendment 1; ADR-0018 V1 and V3; ADR-0013 R1 (b); TASKS items 99 and 148 at `fef5e946`; and `sched/pull.rs`'s `rescheduled_balanced`, read for F6. The check was made by the coordinating session.
- **Performance cost** (ADR-0018 V3): none now. TASKS item 198 states the cost of its change to the tick's step with its results. CL62 stands.
- **Where it is written:**
  - this sheet;
  - the "Decided by" column of row A20-Am1;
  - TASKS item 198.

  ADR-0020 changes only by item 198's amendment.

### `AGENTS.md`: working instructions for every AI tool (items 409 to 416): Accepted 2026-11-30, 416's text at pull request 94's merge

`CLAUDE.md` is the directive, and it is also the only instruction file in the repository. Only one tool reads it by name; a second tool has already written part of the tree (`developer-tools/public-index/`, by Codex) and reads `AGENTS.md`. The lessons sessions have learned about working here are in private notes on one machine. On 2026-11-30 you asked a review session how an `AGENTS.md` should be, and then for a draft and the decisions. It put ten, A to J, with a draft of the file. You answered **"Accept A to G"**. The coordinating session read that answer in the session's transcript, checked that no branch had used the numbers, and gave them out.

| # | Question | Answer |
|---|---|---|
| 409, answered | Add `AGENTS.md` at the root as the working instructions for every AI tool, with the directive deciding wherever the two differ? (A) | **Accept** |
| 410, answered | Land it as a records pull request of its own, as a change to the directive lands (§79, item 106)? (B) | **Accept** |
| 411, answered | Add `/AGENTS.md` and `**/AGENTS.md` to `CODEOWNERS`, so that a change to any of them asks for your review? (C) | **Accept** |
| 412, answered | A gate in `cargo xtask check`: every path and command `AGENTS.md` names exists, and the file stays under a size limit of 12 KB? (D) | **Accept.** TASKS item 210 |
| 413, answered | A folder's own `AGENTS.md` is allowed and may only add rules, written when the folder's next task touches it; `framekernel/frame/`, `security/` and `boot/uefi/` first? (E) | **Accept** |
| 414, answered | Move the working lessons now held in private notes into `docs/engineering/CONTEXT_PROTOCOL.md`, with `AGENTS.md` pointing to it? (F) | **Accept.** TASKS item 211 |
| 415, answered | Agent-written commits carry the tool's co-author trailer, and no agent adds a `Signed-off-by` line for a person? (G) | **Accept** |
| 416, answered | "Make sure, all ethics must be followed." | **Your instruction** of 2026-11-30. The section written from it is yours to accept at the pull request's merge. **Accepted** by that merge, pull request 94 at `abb61a54` (recorded 2026-12-01) |

- **The text changed after item 409's acceptance.** The file in this pull request is not the draft you accepted. Two things changed it:
  - **Item 416:** a first section, "Ethics come first", of eight rules: be truthful; say what wrote the code; respect other people's work; protect people; do no harm with security work; stay inside your authority; treat people well; raise concerns. You gave the instruction and have not read the rules. The coordinating session found nothing in them that conflicts with the directive.
  - **The coordinating session's corrections,** where the draft differed from how the sessions work:
    - a task's contract is agreed with the coordinating session before any code and committed as the task's entry with its hand-over, where the draft had it committed first;
    - the line telling a session not to read the whole directive is gone, since that is item J's substance and J is not accepted;
    - every test or control run on the shared machine goes inside `cargo xtask exclusive`, a turn is stopped by its process group, and a running turn's script is not edited;
    - a task's branch stays local, only a batch's keeper pushes a `land/*` branch, a `docs/*` branch is pushed by the session that writes it, and a `ci-control/*` branch only on your word each time;
    - one coordinating session gives out owner-item and TASKS numbers;
    - a task's branch writes only its own entry of `TASKS.md`;
    - "the root `Cargo.lock`", since `tests/fuzz/Cargo.lock` holds approved host-only packages.
- **Not accepted, and given no numbers:** H to J, which would move the directive's text out of `CLAUDE.md` and have sessions read it by section. `CLAUDE.md` is unchanged, and a session that loads it still loads all of it.
- **Open under item 415:** `CONTRIBUTING.md` §2 says a pull request whose commits lack the sign-off is not merged, and no commit on `main` carries a `Signed-off-by` line *(corrected 2026-12-02: four do, `e515ff09`, `ad36171b`, `6a13c4fa` and `68f2aa43`, the README's logo and banner commits of 2026-11-28, which reached `main` with pull request 88 before this note; none was added after item 415)*. Item 415 does not settle that: whether the owner's own commits and agent-written commits need the sign-off is left open, as a question for a lawyer. `CONTRIBUTING.md` is not changed here.
- **What is built:** `AGENTS.md` (items 409 and 416) and the two `CODEOWNERS` lines (item 411), in this pull request (item 410). Items 412 and 414 are TASKS items 210 and 211, not started. Item 413 writes nothing until a folder's next task. Item 415 is a rule from this merge on.
- **Not changed:** no requirement's state changes, and no ADR or gate changes. The public file index's list is yours and is not touched, so `AGENTS.md` is not on the published index.
- **Checked against:** CLAUDE.md 7.9 §1 (the engineering requirements and "Reserve the owner's decisions"), §3, §5, §6, §7, §8, §11 to §13, §48, §53, §62, §78, §79 and §83; `CONTRIBUTING.md`; `CODE_OF_CONDUCT.md`; `SECURITY.md`; and `main` at `e4b97544` for every path and command the file names.
- **Review:** the draft was written by an AI session and its practice was checked by the coordinating session. No person has reviewed it.
- **Performance cost** (ADR-0018 V3): none; no code changes.
- **Item 416 after the merge:** when you merge this pull request, the coordinating session records item 416's text as accepted by that merge, with its row in the requirements README, in its next records pull request.
- **Where it is written:** this sheet; `AGENTS.md`; `CODEOWNERS`; TASKS items 210 and 211; rows S79-15 (item 414) and S6-17 (item 415) of the requirements matrix; and the requirements README's list, for items 409 to 413.
- **Item 416's text, accepted 2026-11-30:** pull request 94 merged at `abb61a54` on your word to the session that wrote it ("merge when checks green, no need to ask"). As the bullet above says, that merge is your acceptance of the section "Ethics come first". It is written in the requirements README's list, beside items 409 to 413 (recorded 2026-12-01).

### The issue mirror switched on, and the public index kept current (items 417 to 420): Accepted 2026-11-30

On 2026-11-30 you asked for the two decisions that batch 12's pull request (90) had left for its end to be put at once. The coordinating session put four items, with a recommendation for each. You answered "Accept all".

| # | Question | Answer |
|---|---|---|
| 417, answered | Is TASKS item 150's issue mirror switched on once batch 12 is on `main`? It would create about 110 issues titled "TASKS n: …", one for each open item, in the public repository. | **Accept** |
| 418, answered | Is it switched on in these steps? (1) The coordinating session reads the first read-only plan on `main` and gives you its count before anything is written. (2) You set your own watch on the repository to "Participating and @mentions" for the first run, so that it sends you no notification for each issue. (3) You set the repository variable `ORIGIN_ISSUES_APPLY` to `true`. (4) You run the workflow once by hand. (5) You run it again, and it plans nothing: the first evidence on GitHub that a rerun changes nothing, whose link the records carry. | **Accept** |
| 419, answered | Is the public index kept current from now on? Each records pull request proposes the additions to `developer-tools/public-index/files.json`: source and documents only, never fuzz seeds, corpus files, test vectors, hardware logs, keys or binaries. You approve the list when you merge. | **Accept** |
| 420, answered | Is there one catch-up pull request after batch 12 merges? It adds, by item 419's rule, the source and documents among the files added to `main` since 2026-11-24 and batch 12's new files, from the list the index's own `--candidates` gives, for your review. | **Accept** |

- **What the items rest on:**
  - **TASKS item 150** is in batch 12, not yet on `main`.
    - Its workflow's `plan` runs read-only on every push to `main`. Its `apply` writes only while the repository variable is `true`, with `issues: write` and nothing more.
    - Its dry run at the batch's head would create 112 issues. The figure at the merge depends on the items open then.
    - It uses one label, `task`, which already exists on GitHub (item 371).
    - Nothing has contacted GitHub yet, so idempotence there is unshown until step 5.
  - **The public index:**
    - `files.json` has listed the same 763 files since your approval of 2026-11-24. Two later commits moved paths in it, for TASKS item 137 and the repository's new name.
    - 127 files added to `main` since then are not listed. Batch 12 adds 464 more: 249 fuzz seeds, 137 corpus files, 56 Rust files, 14 Markdown files and 8 others.
    - The index's own policy already refuses some kinds of file, and its README says that `--candidates` is not permission to publish.
- **What stays yours:**
  - **The repository's settings:** the variable, and your own watch. The coordinating session changes neither.
  - **The list of files to publish,** which you approve at each merge.
- **To stop the mirror:** delete the variable, or set it to anything but `true`. `plan` keeps running read-only.
- **Performance cost** (ADR-0018 V3): none, by construction. These are repository settings, a CI job and a list of files.
- **Checked against:** CLAUDE.md 7.9 §1 ("Report verified completion"), §61 and §79; items 367 to 373; `developer-tools/public-index/README.md`; TASKS item 150's hand-over. The check was made by the coordinating session.
- **Where it is written:**
  - this sheet;
  - the requirements README's table of items without rows;
  - TASKS item 150's records, when its first run on GitHub is recorded.

### cargo-deny on CI (item 421): Accepted 2026-11-30

On 2026-11-30 you asked, in another session, "Can we add cargo-deny also?", and had it sent to the coordinating session to be put as one item. That session read your words there, checked the repository's lock files, and put five parts with a recommendation for each. You answered "Accept all".

| # | Question | Answer |
|---|---|---|
| 421 (1), answered | Is cargo-deny approved as a host-only tool on CI only, never on the development Mac? It is pinned to an exact version, installed with `--locked`, and gets a provenance entry. | **Accept** |
| 421 (2), answered | On every pull request, does it check all three lock files for licences (compatible with MIT OR Apache-2.0), sources (crates.io only, no git and no other registry) and bans? | **Accept** |
| 421 (3), answered | Does its advisory check run each day on a schedule, not on pull requests, so that a new advisory raises an alert without failing unrelated work? It downloads the advisory database on each run, on GitHub's runners. | **Accept** |
| 421 (4), answered | Does a failing scheduled run open no issue? It shows as a failed run, and the coordinating session numbers a TASKS item for it, so that issues stay a view of `TASKS.md` (items 367 and 368). | **Accept** |
| 421 (5), answered | Is it built as TASKS item 212 in batch 13, with a contract first? The contract settles the exact version, the configuration and its licence list, how the Loom workspace's lock is checked, and three negative controls: a disallowed licence, a git source and a crate with a known advisory. | **Accept** |

- **What the item rests on:**
  - **The root `Cargo.lock`** holds no package from outside the workspace, and `cargo xtask check`'s dependency check refuses one (ROADMAP M0-6).
  - **The Loom workspace's lock,** `developer-tools/xtask/src/loom.lock`, holds 30 third-party crates, each pinned by name, version and checksum, as approved on 2026-11-08.
  - **The fuzz workspace's lock,** `tests/fuzz/Cargo.lock`, holds 10. xtask checks only that the root lock does not resolve `libfuzzer-sys` or `arbitrary`.
  - **No earlier decision** names cargo-deny, cargo-audit or cargo-vet, and item 380's declined list does not include it.
- **What it adds:** licence and advisory checks over those 40 crates, and source and ban checks over the fuzz lock. Pinned crates never update, so an advisory published after their approval would otherwise go unseen.
- **What it costs:**
  - a third-party tool, and what it brings, in CI's supply chain;
  - one download a day;
  - little to check today.
- **What does not change:** CLAUDE.md §5's rule that shipping runtime code depends on no third-party crate, and the dependency check that enforces it.
- **Performance cost** (ADR-0018 V3): none, by construction. It is a CI job, and nothing changes in Origin's code.
- **Checked against:** CLAUDE.md 7.9 §4, §5, §60 and §75; items 364, 366, 367, 368 and 380; ROADMAP M0-6; xtask's `dependency_check` and `fuzz.rs`. The check was made by the coordinating session.
- **Where it is written:**
  - this sheet;
  - the "Decided by" column of row S60-08;
  - TASKS item 212.

### The product is ORIGINS (items 423 and 424): 2026-11-30

On 2026-11-30 you gave two instructions in another session: **"Always refer ORIGINS or ORIGINS OS not Origin OS, update everywhere"**, and, once you had read how the rename would be done, **"Update all, don't leave single reference"**. The coordinating session read both in that session's transcript. Item 423 records them: they are your instructions, and need no acceptance. Item 424 is how the rename is done. It was put with fifteen parts, three of them changed by your second instruction, and you answered "Accept all".

| # | Question | Answer |
|---|---|---|
| 423, instruction | "Always refer ORIGINS or ORIGINS OS not Origin OS, update everywhere"; then "Update all, don't leave single reference". | **Your instruction** |
| 424 (1), answered | "ORIGINS OS" for the product in full and "ORIGINS" as the short form, always in capitals? | **Accept** |
| 424 (2), answered | The editions and components follow: ORIGINS Desktop, ORIGINS Server, ORIGINS SDK, ORIGINS UI, ORIGINS Compositor, ORIGINS Setup? | **Accept** |
| 424 (3), answered | The possessive is "ORIGINS'" or a rewording, never "ORIGINS's"? | **Accept** |
| 424 (4), answered | `CLAUDE.md` changes as a new revision through its own pull request, with one line saying the product was called Origin OS until 2026-11-30? | **Accept** |
| 424 (5), answered | The text throughout the repository is rewritten: ADRs, research, specifications, documents and past decision entries' own prose, apart from what part 14 keeps? | **Accept** |
| 424 (6), answered | The formats keep their acronyms and extensions (ONBF, `.ose`, `.osi`, `.oapp`, `.od`, `.osl`), and only their expansions change, such as "ORIGINS Native Binary Format"? No byte of any format changes for this. | **Accept**. *Replaced on 2026-12-03 by item 461: the formats get Arnava's own names and extensions, in the rename* |
| 424 (7), answered | OriginFS, version 0, which never ships, becomes ORIGINSFS? | **Accept** |
| 424 (8), answered | The bytes that carry the name change in the same task, with the boot proofs and tools that read them: the kernel's path on the boot volume and the bench paths beside it, the GPT partition labels, the boot banner, the `_OS` name of item 315, the product string of the release identity, and the bench tool's paths? Nothing has shipped, so nothing migrates. | **Accept** |
| 424 (9), answered | The identifiers are renamed too, about 7,300 uses in all, in lowercase `origins` where the language requires it and `ORIGINS_` for environment variables? See the list below the table. | **Accept** |
| 424 (10), answered | What lies outside the tree (the repository's description and topics, the logo's file names and text, the published index, the "Origin OS" project board) is changed by you, or by the coordinating session on your word? | **Accept** |
| 424 (11), answered | One task, TASKS item 215, and a gate in `cargo xtask check` that refuses the old name anywhere in the tree outside part 14's allowlist? | **Accept** |
| 424 (12), answered | Item 77's trademark search now concerns "ORIGINS", which has not been searched, and is yours to arrange? | **Accept** |
| 424 (13), answered | The random-number generator's two seeding labels (`security/random/src/seed.rs`) and the interface compiler's fingerprint label (`origin.oidl.interface.v1`) change too? | **Accept** |
| 424 (14), answered | What cannot honestly or safely change is kept by name? See the list below the table. A kept document gets a dated note that the product is now ORIGINS. | **Accept** |
| 424 (15), answered | The rename is a committed script (TASKS item 215), run once on `main` after pull requests 90, 93 and 94 merge, and by each open branch on itself before it lands, so that their conflicts are mechanical? Its gates are the full `cargo xtask check`, `boot-matrix`, the reproducible-build comparison and CI's Kani jobs. | **Accept** |

**Part 9's identifiers:**
- the 24 `origin-*` crates and their `origin_*` paths;
- the `origin.*` interface names, `origin.core` among them, which is part of the userspace ABI;
- the boot log prefixes `origin-kernel:` and `origin-boot:`, which the boot checks match: about 1,570 uses in code;
- the `ORIGIN_*` environment variables, `origin-version.toml`, and 24 file names;
- the issue mirror's repository variable of item 418. If the mirror is switched on before the rename, you set the variable again under its new name.

**Part 13's cost:** the generator's derivation and every interface fingerprint change. So the tests and records that depend on them are regenerated, and ADR-0016 and the interface compiler's records say so. The cryptographic change gets an independent review, as CLAUDE.md §59 asks.

**What part 14 keeps:**
- **Git's history:** commit messages, merged pull request titles, tags and branch names. Rewriting it would break every clone and every hash the records cite.
- **Verbatim records:**
  - your quoted words;
  - machine output in logs, and recorded CI lines;
  - the archived directive revisions (`docs/engineering/CLAUDE-v7.*.md`), which record what was in force;
  - this sheet's questions as they were put to you.
- **Words that are not the product's name:**
  - git's `origin` remote and `origin/main`;
  - the English "origin" and "original";
  - vivo's "OriginOS" (item 77);
  - the repository's old name where the record of its rename cites it;
  - the name of the development machine's own working folder.

- **What does not change:** any format's bytes beyond part 8's names, any ADR's decision, and any requirement's meaning. Only the name changes.
- **Performance cost** (ADR-0018 V3): none, by construction. Names change, and no code path changes length.
- **Checked against:** CLAUDE.md 7.9's header, §1 ("Reserve the owner's decisions"), §59, §62, §76, §79 and §84; items 77, 315, 384, 416 and 418; ADR-0016; and `main` at `e4b97544` for the counts. The check was made by the coordinating session and the session that put the first draft of the questions.
- **Where it is written:**
  - this sheet;
  - the "Decided by" column of row H-01 (item 424; an instruction is named by the item that carries it out);
  - TASKS item 215.

### cargo-vet on CI, and cargo-audit declined (item 422): Accepted 2026-11-30

On 2026-11-30 you asked, in another session, "Can we add cargo-audit and cargo-vet also?", and then "Yes, send cargo-vet to the coordinator". The coordinating session read both in that session's transcript, checked them against item 421 and CLAUDE.md, and put five parts with a recommendation for each. You answered "Accept all".

| # | Question | Answer |
|---|---|---|
| 422 (1), answered | Is cargo-audit declined, and recorded as considered? Item 421's daily advisory check reads the same advisory database. Its audit of the crates built into a binary has nothing to find, since ORIGINS' images carry no third-party crate. | **Accept** |
| 422 (2), answered | Is cargo-vet approved as a host-only tool on CI only, never on the development Mac? It is pinned to an exact version, installed with `--locked`, and gets a provenance entry. | **Accept** |
| 422 (3), answered | Does it run in imports-only mode? It accepts the audits published by named organisations that employ reviewers. The imports are pinned in a committed lock, CI runs with `--locked` so that a pull request fetches nothing, and changing the imports is a reviewed pull request. Every crate they do not cover is a listed exemption. A new or changed third-party crate then fails CI until it is covered or listed. | **Accept** |
| 422 (4), answered | Is no audit recorded in ORIGINS' name until a person performs one? An agent certifying a crate would claim a review that did not happen (item 416; CLAUDE.md §1). | **Accept** |
| 422 (5), answered | Is it built as TASKS item 214, after item 212 in the same lane, with a contract first? The contract settles the version, which audit sets are imported and why each is trusted, how many of the 40 crates they cover today, how the Loom workspace's lock is given to the tool (as for item 212), and two negative controls: a crate with no audit, and an exemption removed. | **Accept** |

- **What it adds:** a gate on any change to the 40 host-only third-party crates (Loom's 30 and the fuzzers' 10), and a record of who reviewed each, where item 421 checks licences, sources and advisories.
- **What it costs:**
  - a second third-party tool in CI's supply chain;
  - a `supply-chain/` directory to keep;
  - a step at every dependency update.
- **Its value today is small,** since all 40 crates are host-only and Loom's are already pinned by checksum.
- **Performance cost** (ADR-0018 V3): none, by construction. It is a CI job, and no code changes.
- **Checked against:** CLAUDE.md 7.9 §1, §4, §5 and §60; items 380, 416 and 421; xtask's `dependency_check`. The check was made by the coordinating session.
- **Where it is written:**
  - this sheet;
  - the "Decided by" column of row S60-04;
  - TASKS item 214.

### The rename's open points, the mirror's timing and A24's wording (items 425 to 429): Accepted 2026-11-30

On 2026-11-30 the coordinating session put five items, each with a recommendation. Two came from its own reading of the issue mirror's first plan and of TASKS item 191's contract. Three came from TASKS item 215's contract, where item 424 leaves the choice to you. You answered "Accept all".

| # | Question | Answer |
|---|---|---|
| 425, answered | Is TASKS item 150's issue mirror switched on only after TASKS item 215's rename lands on `main`, with the repository variable set once, under its new name `ORIGINS_ISSUES_APPLY`? This replaces item 417's "once batch 12 is on `main`". | **Accept** |
| 426, answered | Is the example in errata A24, "an address word that the previous bitmap could have reached", reworded to "an address word below the running base plus 63 slots, which a bitmap word in its place would have covered", as P7's greedy encoding means? It changes no decision. | **Accept** |
| 427, answered | Does ORIGINSFS's 8-byte on-disk magic change from `ORIGINFS` to `ORIGINSF`, in an amendment to ADR-0006? Version 0 never ships, so nothing migrates. | **Accept** |
| 428, answered | Do fields six bytes wide keep `ORIGIN`, as ORIGINS cut to six letters, allowed in those fields only? They are the OEM ID in the test ACPI tables and the AML encoder's tests, 95 fuzz seeds, and the bench breadcrumb in RSI's high 48 bits. | **Accept** |
| 429, answered | In TASKS item 215's run, is the logo file renamed to `origins-os-atom-horizontal-4k.png`, and README's alt text changed to "ORIGINS OS logo"? The image itself spells ORIGIN, and stays until you replace it. | **Accept** |

- **What the items rest on:**
  - **Item 425:**
    - The mirror's first read-only plan on `main` (run 46415615413, at `a7e705f0`) would create 110 issues, edit none and label none. It found no generated issue on GitHub, and sent nothing. That is item 418's step 1.
    - Every planned body begins with the mirror's marker `<!-- origin-tasks-issue v1 item=`, by which it finds its own issues. Item 424's part 9 renames the marker and the variable. Issues created first would lose the marker the mirror reads, and it would create them all again.
  - **Item 426:**
    - Errata P7 already says that RELOCS "uses the greedy SHT_RELR encoding", and that `verify` rejects any other.
    - A24's example, read alone, would let an address word follow an address word within a bitmap's reach. That is not greedy.
    - With P5's ascending slots, the reworded rule and "no empty bitmap" accept exactly the greedy encoder's output.
    - TASKS item 191's contract raised the reading, and the coordinating session ruled it from P7. TASKS item 180, on the first parser's side, is to take the same reading.
  - **Item 427:**
    - Part 6 of item 424 keeps every format's bytes, and part 8 lists the names that change. The magic is in neither, so it needed your word.
    - "ORIGINSFS" is nine bytes, and the field is eight.
  - **Item 428:**
    - An ACPI OEM ID is six bytes, and is commonly a name cut to fit.
    - Changing it would change the tables' checksums and 95 seeds for no other gain.
    - The bench breadcrumb is six bytes in a register, which the bench tool reads.
  - **Item 429:** the image's lettering is a capital "O" with "RIGIN" set beside it, then "OPERATING SYSTEM".
- **What does not change:**
  - ONBF's role names and signing contexts (`origin-kernel`, `origin/onbf/1/<role>`), which are format bytes under part 6 of item 424;
  - any ADR's decision other than ADR-0006's magic.
- **What stays yours:** the repository variable and the logo's image.
- **Performance cost** (ADR-0018 V3): none, by construction. These are names, a repository setting and a sentence of the errata.
- **Checked against:** CLAUDE.md 7.9 §1 ("Reserve the owner's decisions") and §79; items 106, 400, 417, 418 and 424; errata P5, P7 and A24; ADR-0006 F2 and F7; TASKS items 150, 180, 191 and 215. The check was made by the coordinating session.
- **Where it is written:**
  - this sheet;
  - the requirements README's table of items without rows (425);
  - errata A24 (426), and row A01-D1's "Decided by" column;
  - ADR-0006 Amendment 1 (427), and row A06-F2's "Decided by" column;
  - row H-01's "Decided by" column (428, 429);
  - TASKS item 215, which builds 427 to 429.

### Documents-only pull requests merged once `check` passes (item 430): Accepted 2026-11-30

On 2026-11-30 you asked, "if PRs are docs related, merge them, what do you think?" The coordinating session agreed, merged PRs 95, 96 and 97 on your word for each, and put the rule as one item with a recommendation. You answered "Accept 430".

| # | Question | Answer |
|---|---|---|
| 430, answered | Is a pull request that changes only documents (Markdown, the requirements matrix, `PROGRESS.md` and its badge) merged by the coordinating session once `cargo xtask check` has passed on its exact head, without waiting for the boot, Kani, fuzz and macOS jobs? It merges only that commit, after checking the file list each time. A change to CLAUDE.md, an ADR, the decision sheet or a specification still needs your acceptance of its content before it merges. Batch pull requests and anything with code are never covered. Each merge is reported to you afterwards. | **Accept** |

- **What the item rests on:**
  - **CLAUDE.md 7.10 §1, "Reserve the owner's decisions":** merges to the main branch take your approval or explicit delegation, recorded before work depends on it. This item is that delegation, recorded here.
  - **`cargo xtask check`** runs every document gate: requirements, cost, document, progress, roadmap, provenance, version and names. On PR 95 it refused two real mistakes, a missing cost statement and a missing requirement row.
  - **The boot, Kani, fuzz and macOS jobs** build and test code and images, and read none of these files. On PR 95, waiting for them meant a 45-minute Kani job, and a rerun of a boot job that failed only because the runner could not download a package.
- **How the coordinating session reads "acceptance of its content":**
  - A records pull request that writes down items you have answered carries content you accepted by answering. It merges under this item once `check` passes.
  - Text the session drafts for CLAUDE.md, an ADR or a specification (a new revision, an amendment, an erratum) waits for your acceptance of that text first, as 7.10 and PR 97 did.
- **What does not change:**
  - Every other pull request still merges on your word, after its checks are green.
  - Nothing is set to merge automatically (§80).
  - You can withdraw this delegation at any time.
- **Performance cost** (ADR-0018 V3): none, by construction. It is a rule of process.
- **Checked against:** CLAUDE.md 7.10 §1, §79 and §80; items 106, 165 and 168. The check was made by the coordinating session.
- **Where it is written:**
  - this sheet;
  - the "Decided by" column of row S1-77.

### The product's name changes again, after a trademark check (items 431 to 436): Accepted 2026-12-01

On 2026-12-01, in the CEO session, you asked whether the name conflicts with vivo's operating system, and had a desk search made. It was an AI session's search of public trademark registers, not a lawyer's opinion. It found vivo's ORIGINOS registered for operating-system software in the United States, the European Union and India, which puts ORIGINS OS at high risk (item 77 named the risk on 2026-11-10). You then had about forty names screened, and chose one to take to a trademark lawyer.

The coordinating session put items 431 to 435, with a recommendation each, and you answered "Accept all". You had already answered item 432 in the CEO session ("After the lawyer"). Item 436 followed: "Yes, keep it private".

| # | Question | Answer |
|---|---|---|
| 431, answered | Is the product's chosen name the one you picked on 2026-12-01, subject to a trademark lawyer's check, with ORIGINS dropped because of vivo's registered ORIGINOS marks? The name itself stays out of this repository (item 436). | **Accept** |
| 432, answered | Does the rename run once, after the lawyer's answer and your word, and not now? It would use TASKS item 215's tool, re-pointed so that both "Origin" and "ORIGINS" are old names, with item 424's exceptions carried over: history, quotations, and other bodies' names such as the Developer Certificate of Origin. Its CLAUDE.md revision and its contract each come to you first. | **Accept** ("After the lawyer"). *The repository's address moves earlier than the files, since item 470 (2026-12-04). On 2026-12-05 you reviewed and confirmed an application to register ARNAVA (item 475); the attorney's answer on the name has not come yet* |
| 433, answered | Is pull request 99, the ORIGINS run, closed unmerged, with its branch kept and its tool reused? | **Accept** |
| 434, answered | Is `main` no longer frozen for the rename, so that batch 13 lands now, its pieces without the rename's run? | **Accept** |
| 435, answered | Is the chosen name written in full with "OS", and alone, in title case, with capitals only where a field or path already uses them? Identifiers would be in lower case with a hyphen or an underscore, and format bytes decided in the rename's contract. | **Accept**. *Items 461 and 462 (2026-12-03) decide the formats' names, extensions and magics; the other bytes that carry the name stay with the contract* |
| 436, answered | Does the chosen name stay out of the public repository (its files, commits, branch names, pull requests, issues and the published index) until you have filed for it? | **Yes** ("Yes, keep it private"). *Changed on 2026-12-02 by item 449: you published the name in the README before the filing* |

- **Done on 2026-12-01:**
  - pull request 99 is closed unmerged, and its branch `claude/b13-lane-c-t215` is kept (433);
  - batch 13 is started from `main` at `abb61a54` (434).
- **Yours, and waiting:** the lawyer's check, then the filing. After those, the name is written here, and the rename's contract and CLAUDE.md's revision come to you.
- **What follows from it:**
  - CLAUDE.md 7.10's name, ORIGINS, stays in the tree until the rename runs.
  - The issue mirror's switch waits for that rename too: item 425 set it for "once TASKS item 215's rename is on `main`".
  - TASKS item 215 is not done. Its tool stays on the kept branch, and its run is redone for the chosen name.
- **Performance cost** (ADR-0018 V3): none, by construction. These are decisions of naming and process.
- **Checked against:** CLAUDE.md 7.10's header, §1 ("Reserve the owner's decisions"), §76 and §79; items 77, 106, 423 to 425 and 430. The check was made by the coordinating session. The owner's words for items 431, 432 and 436 were read in the session where each was given.
- **Where it is written:**
  - this sheet;
  - the requirements README's list of items without rows;
  - TASKS item 215's dated note;
  - the "Waiting on the owner" table's row for item 77.

### A real processor's boot may miss the pulled crossing, once a run must not (item 437): Accepted 2026-12-01

On 2026-12-01 a boot on a real processor failed on `main`'s unchanged kernel: pull request 100's run, the sparse machine of three processors under KVM on an AMD EPYC 7763. Delivery's pulled phase saw no wake-up cross a pull with its token untaken in its 30 s ("not exercised in 30 s"), which the kernel does not promise. `xtask` required that crossing on every machine of two or more processors and forgave nothing there, as ADR-0013's delivery row and ADR-0020's note of 2026-11-25 say. That requirement was the coordinating session's ruling T1-5 on TASKS item 98, made from QEMU's software processor.

Lane A read `main`'s last ten runs: 400 boots on real processors, every one crossed, the slowest after 8.1 s. With pull request 100's job, that is 1 miss in 406 boots, and 1 failed job in 21. The coordinating session put one item, with its recommendation. You answered "Accept 437".

| # | Question | Answer |
|---|---|---|
| 437, answered | Under KVM only, may one boot pass on the kernel's own "not exercised" line, while each `boot-matrix` run still requires at least one crossing among its machines of two or more processors? QEMU's software processor is unchanged: every boot there still requires it. | **Accept** |

- **What still guards a boot that misses:**
  - one carry for both pulls and the boot flow's moves (`sched::carry`), with its host test;
  - the first delivery phase's count of moves carrying a pending wake-up;
  - the drain, which checks every token in every boot. Control C96-2 caught a carry that dropped the wake-up.
- **Built by:** TASKS item 221, in batch 14, with dated notes in ADR-0013 and ADR-0020. The KVM side is accepted when batch 14's real-processor jobs pass.
- **Performance cost** (ADR-0018 V3): none, by construction. It is a rule of a test runner.
- **Checked against:** CLAUDE.md 7.10 §1 ("Reserve the owner's decisions"), §72 and §74; ADR-0013 R1 (b) and its Amendment 3 (items 313 and 314, the precedent of a forgiveness decided by you); ADR-0020 S7. The check was made by the coordinating session.
- **Where it is written:**
  - this sheet;
  - the requirements README's list of items without rows;
  - TASKS item 221.

### A Founder session decides on your behalf (item 440): your instruction of 2026-12-01

On 2026-12-01 you wrote, to a new session:

> As a Founder of this Operating System and Echo system or system, you need to take it further, you are completely authorized to take decisions behalf of me.
>
> Coordinate with CEO, CTO, Architects and other members when need.
> CEO, CTO will report to you, But you can coordinate with anyone.
> Be responsible and ethical, all ethics must be followed.

The coordinating session read those words as the first message of that session's transcript before recording them. This is the explicit delegation that CLAUDE.md 7.10 §1 ("Reserve the owner's decisions") allows, recorded before work depends on it.

| # | Question | Answer |
|---|---|---|
| 440, your text | Does a Founder session decide on your behalf, with the CEO and CTO sessions reporting to it? | **Your instruction** above |

- **Parts 1 and 2 are your words; parts 3 to 6 are limits written by the Founder session, which you confirmed.** It asked "Do the limits I set on my own authority stand?", and you answered "Yes, keep them" (2026-12-01; read by the coordinating session in that session's transcript). You can change any of them.
  1. **What it decides:** what §1 reserves to you and you can hand over. That is ABI and format decisions, the acceptance of an ADR or amendment, a change inside approved scope, a runtime-dependency exception, and a merge to `main`.
  2. **Who reports:** the CEO and CTO sessions report to it. The coordinating session puts its numbered items to it, and it may ask any session.
  3. **How its decisions are recorded:** its rows say "decided by the Founder session under item 440", never "the owner". A reader can always tell your own answers from delegated ones.
  4. **What stays with you in person:**
     - (a) spending: extra usage past the plan's limit, a rental, a purchase or a fee;
     - (b) legal acts and identity: a lawyer, a trademark filing, an entity, a signed agreement or licence;
     - (c) a person's sign-off wherever a rule asks for a person (§3's similarity check, §1's human review). No AI session is recorded as a person;
     - (d) anything said to a funder, a lawyer or the public in your name;
     - (e) your accounts' settings: branch protection, visibility, secrets and keys;
     - (f) a decision you made in person. It is brought back to you, never reversed. That covers the directive's standing policies (original source, the licence, the SDK-only rule, the hardware scope and the compiler baseline), the desktop and server scope, no rentals, and the chosen name staying private (item 436);
     - (g) acts that cannot be undone: deleting a repository, a remote branch or history, a forced push to `main`, a change of licence.
  5. **Reporting:** at the end of each working turn it lists to you every decision it made under this item. You can overturn any, and an overturned decision is recorded as overturned.
  6. **Ethics first:** P0 is never traded, records stay truthful, and AI authorship is stated.
- **Your own answers already given stand:** "Yes, after green" for pull request 103 is unchanged.
- **Merges to `main` (item 441), your answer the same day.** The Founder session asked you, and the coordinating session read your answer in its transcript:

  | # | Question | Answer |
  |---|---|---|
  | 441, answered | May the Founder session give the word for merges to `main`, or does each still need yours? | **You may** |

  - **What it settles:** item 440's part 1 lists a merge to `main` among what the Founder session decides, and its part 4(f) keeps the decisions you made in person, of which the word for each merge was one. Your answer puts merges under part 1.
  - **What stays:**
    - every check green at the exact head for a code or batch pull request, with the merge pinned to that commit;
    - no automatic merge;
    - item 430 for documents-only pull requests;
    - each merge reported to you.
  - An answer you already gave for a pull request stands as given (pull request 103).
  - **A dated note, 2026-12-10 and 2026-12-11: when a failure of CI's infrastructure needs no word.** The Founder session's rule for the merge word above, with no new number:
    - **No runner, 2026-12-10.** A job that GitHub never gave a runner ("The job was not acquired by Runner of type hosted even after multiple attempts") ran no test. It is run again once without asking, with the jobs that failed only because of it: the comparison of the same bytes and the merge rule.
    - **The package mirror, 2026-12-11.** A job that fails after it was given a runner, at the runner's package mirror and before any build or boot (apt: `packages.microsoft.com … InRelease 403 Forbidden`), is infrastructure too. On a pull request, that job and the merge rule it fails are run again once without asking.
    - **What goes to the Founder session, and is not run again:** a second refusal of the same job, a second 403, any other failure after a job was given a runner, and any "not measured".
    - **The tree clause, 2026-12-10.** A push to `main` whose tree equals the head of a pull request whose run passed is not run again after a failure of infrastructure. The newest push to `main` is the one that counts. It was used on `c9d52a6c` and `b51a4c8f` (no runner) on 2026-12-10, and again on 2026-12-11 for `dc90a72e`'s 403, whose tree `f3b4a39d` equals that of `14fe5d11`.
    - **A citation corrected:** the Founder session first gave this rule on 2026-12-10 under "item 527 (6)". That was a mistake, since 527 (6) says where the formats' set is written. The rule belongs to item 441.
    - Decided by the Founder session under item 441. You may overturn it. No person has reviewed this note.
- **A dated note, 2026-12-11: where QA's pass is run (TASKS item 258).** The rule that QA passes the alpha's package on a Mac, on Linux and on Windows was the Founder session's own, of 2026-12-03 under this item, and not the words of item 456. It narrowed that rule, with no new number:
  - QA runs its whole list on macOS.
  - On Linux and on Windows, CI's package jobs count: each starts the file as a tester would and comes to the verdict, and QA keeps its record. Linux's jobs count for the file under test only where their SHA-256 is its own. Windows's job builds a file of other bytes (item 517), and counts for that system and its start file.
  - QA's report and the tester's page say plainly that no person has run it on Linux or on Windows.
  - No rental and no VirtualBox.
  - The same day it moved TASKS items 261 and 264 before the alpha, made QA's driver a tool in the repository (TASKS item 302), and set the order: QA's sixth report on the package `main` builds once 261 and 264 have landed, then the Founder session's start from the tester's page alone, then yours.
  - **QA's test D9 on a large screen** became a published limit: above 1280 by 800 the alpha shows the kernel's lines instead of its pages, and the start file never gives more. The screens' page and `QA.md` now say so. Why the result asks for a report there goes to TASKS item 264.
  - `QA.md`'s rule 3 and `ALPHA_PLAN.md` carry it. Decided by the Founder session under item 440. You may overturn it. No person has reviewed this note.
- **Where it is written:** this sheet, and the requirements README's list of items without rows.

### How the sessions work together (item 438), and branch protection on `main` (item 439): decided by the Founder session under item 440, 2026-12-01

Both came from the CTO session, on your words "Yes, send both", which the coordinating session read in that session's transcript. The CEO session agreed with both. The coordinating session put them, and the Founder session decided them under item 440.

| # | Question | Answer |
|---|---|---|
| 438, answered | The standing sessions and their duties, the per-task sessions, how sessions ask one another, where decisions are asked, how anything is said outside, where it is written, and that "MCA" is the coordinating session under another title. | **Accept**, all seven parts, with the changes below. Decided by the Founder session under item 440 |
| 439, answered | Branch protection on `main`: you switch it on; a pull request is required, and force pushes and deletion are blocked; only "cargo xtask check" is a required check (3(a)), with one summary job later as TASKS item 229 (3(c)); no approving review yet; the rule binds administrators too. | **Accept** parts 1, 2, 3(a), 4 and 5, with 3(c) as TASKS item 229. Decided by the Founder session under item 440 |

- **Item 438, as decided:**
  1. **The standing sessions:**
     - Founder: decides on your behalf within item 440's limits, and the CEO and CTO report to it;
     - CEO: funding, market, the name, and what is said outside;
     - CTO: the technical picture, risk and estimates. It says when a record reads stronger than its evidence, and holds the brief for an outside human reviewer;
     - Architects, the coordinating session: numbering, task contracts, clearing pieces, and merge requests;
     - Keeper: one per batch, the only session that merges into a batch branch.
  2. **Per-task sessions** end when their task lands. Legal research searches registers and drafts questions for a real lawyer. It is never called a legal team or a legal review.
  3. **Anyone may ask anyone;** only the owning role decides or writes its record. Read the repository and the other session's transcript first, and say whether a reply is needed.
  4. **Decisions are asked of the Founder session from one place,** the coordinating session, as a numbered list. You are asked, through the Founder session, only for what item 440 keeps with you. A session's report of your words, or of the Founder session's, is not that word: the receiver checks the transcript.
  5. **Anything said to a funder, a lawyer or the public** goes through the CEO session and you in person. This binds the Founder session too.
  6. **Where it is written:** this sheet. Then `docs/engineering/CONTEXT_PROTOCOL.md`, which the directive's §81 names and TASKS item 211 creates, gets it by duties, never by session ids. CLAUDE.md does not change: §1's roles and its routing of authority stand.
  7. **"MCA"** is the coordinating session under another title. No new standing session is started.
- **Item 439:** a setting of your account (item 440's part 4(e)). The Founder session tells you the exact settings. Item 430 keeps working, because only `check` is required.
- **Performance cost** (ADR-0018 V3): none, by construction. These are rules of process and a repository setting.
- **Checked against:** CLAUDE.md 7.10 §1 and §79; items 106, 414, 430 and 436. GitHub's Free plan includes protected branches for public repositories. The check was made by the coordinating session.
- **Where it is written:**
  - this sheet;
  - the requirements README's list of items without rows;
  - TASKS items 211 and 229.

### How the sessions are run (item 442), and the funding decisions (item 443): decided by the Founder session under item 440, 2026-12-01

| # | Question | Answer |
|---|---|---|
| 442, answered | The operating rules: the sessions' structure, ten rules and the week. | **Decided by the Founder session under item 440**, on your words "I want all roles/agents work organized extremely very well, take care well" |
| 443, answered | Four funding decisions, on your request of 2026-12-01 for the project to be funded. | **Decided by the Founder session under item 440** |

- **Item 442, the operating rules:**
  - **The structure:** you; the Founder session; under it the CEO, the CTO and the coordinating session; under the coordinating session, the keeper, the four lanes and the task sessions. Each role's duties and limits are as in item 438.
  - **One task, one number:** each task has one owner and one number. No work starts without a TASKS number and a contract, and a lane holds one piece in flight.
  - **One way up:** a lane reports to the coordinating session, the coordinating session to the Founder session, the Founder session to you. Decisions are asked from one place, as a numbered list.
  - **Read before you write:** read first, then send one message that says whether a reply is needed, and wait for the reply before sending another.
  - **One report form,** of at most twelve lines: Done, In flight, Blocked on, Next, Not verified.
  - **Fixed report points,** at a cleared piece, a merged batch and each weekly reset.
  - **The Mac's turn:** one at a time; the keeper's gates first, then the critical-path lane, then the rest.
  - **Limits on work in flight:** four lanes and one keeper, and none started for funding's sake.
  - **A task session ends** when its task is on `main`. You agree to each list of sessions to archive.
  - **The repository is the record.**
  - **Truth, and stop when unsure.**
  - **The week runs from one usage reset to the next.** At 80% of the weekly limit only work in flight continues, and at about 95% none starts, except where you say otherwise for a week.
- **Item 443, funding:**
  1. Outside drafts say "a new operating system, being renamed", and give the repository by its address only. The hardware request and the public write-up go out only after you have filed for the name, or say otherwise (item 436).
  2. The CEO session drafts the outside documents privately. Each comes to the Founder session first, and you send.
  3. A recorded demonstration counts for now, labelled "a virtual machine on QEMU's software processor, not physical hardware", with the "degraded" verdict explained truthfully (item 154).
  4. `.github/FUNDING.yml` lands only after you say GitHub has approved the Sponsors listing (TASKS item 234).
  
  In every draft, AI authorship is stated plainly, and nothing is claimed beyond the record.
- **Where it is written:** this sheet, and the requirements README's list of items without rows. Item 442 also goes into `docs/engineering/CONTEXT_PROTOCOL.md` when TASKS item 211 creates it.

### The authorship facts published (item 444), and the framekernel credit (item 445): your answers, 2026-12-01

| # | Question | Answer |
|---|---|---|
| 444, answered | Publish the CTO's authorship facts in the public repository? | **Yes, publish.** Pull request 110, `docs/engineering/AUTHORSHIP_FACTS_2026-12-01.md` |
| 445, answered | Credit the idea in the README and fix the one specification line? | **Yes, credit and fix.** README's Credits section (pull request 106), and ONBF §8's line on FPU/SIMD state reworded in this project's own terms (an editorial erratum, ED1) |

- **Item 445:** the code is the project's own. The term "framekernel" and its two-part idea come from Asterinas's published work, and are credited there. No record says that nothing is referenced from Asterinas.
- **Read by:** the coordinating session read each answer in the Founder session's transcript.
- **Where it is written:** this sheet, the requirements README's list of items without rows, README.md, and ONBF's errata.

### The graphics path to the first pixels (item 446): decided by the Founder session under item 440, 2026-12-02

TASKS item 235 put six parts, with a recommendation each (lane A's contract). The Founder session accepted all six with conditions, then accepted ADR-0021 and ADR-0005 Amendment 12 as text, as they stood at commit `7f46334d`.

| # | Question | Answer |
|---|---|---|
| 446, answered | ADR-0021, the graphics path. (1) The kernel lends the display to one process at a time, through a display capability over a device object (ADR-0005 Amendment 12, an ABI change). (2) The display is reached only through `origin.core`, granted to a declared manifest. (3) Two firmware pixel formats, else "not supported". (4) The first-pixels program is a proof before the compositor. (5) The renderer moves from `raster.rs` into one shared crate. (6) The texts are written Proposed first. | **Accept**, all six, with conditions. Decided by the Founder session under item 440 |

- **Part 1's conditions, each stated in ADR-0021 with its test or control:**
  - (a) the framebuffer is cleared before each hand-over, so no holder reads another's pixels;
  - (b) the kernel takes the display back without the holder's help, on a panic or an end;
  - (c) the mapping is read-write, never executable, and the handle is neither duplicated nor sent;
  - (d) the object covers exactly the reported framebuffer, any part-page explained or refused;
  - (e) the cost is stated, as measured, with write-combining as the later measured change.
- **Part 5:** the crate is at `ui/rendering/` (§81), a plain library with no SDK interface, and nothing under `ui/` depends on the kernel.
- **Part 6:** U1 (TASKS item 237) may be built now and lands only after this acceptance. U2 and U3 are numbered after it.
- **Where it is written:** this sheet; ADR-0021; ADR-0005 Amendment 12; and row A05-Am12's "Decided by".

### The new name is public (item 449): your answer, 2026-12-02

You sent a wordmark image to the Founder session with "Update in README". It asked whether to make the new name public before the filing, and said that this went against item 436 and could not be undone. The coordinating session read your answer in that session's transcript.

| # | Question | Answer |
|---|---|---|
| 449, answered | Make the new name public in the README now, before the filing? | **Yes, publish now.** Pull request 116, on `main` at `44db5093` |

- **The name is Arnava OS,** or Arnava alone, as item 435 says it is written. README's banner is the wordmark, and the line under it says that the project is being renamed.
- **What changes:** item 436 no longer keeps the name out of the repository.
- **What does not change:** item 432. The rename of the files, the identifiers and the repository's address waits for a trademark lawyer's answer and your word, and nobody renames anything piecemeal. Until then the records and the code use the names the tree has.
- **Done on GitHub on your instruction the same day, by the Founder session:** the repository's description is "Arnava OS". Its topics and the project board's title are unchanged.
- **Where it is written:** this sheet, with a note in item 436's row; the requirements README's list of items without rows; and the wordmark's own record in `docs/engineering/SOURCE_PROVENANCE.md`.

### The first signed program (items 447 and 448): decided by the Founder session under item 440, 2026-12-02 and 2026-12-03

TASKS item 236 put five parts as item 447, with a recommendation each (lane C's contract). TASKS item 238 then found that ONBF had never given a program's manifest its own keys, which is item 448. The Founder session decided both with conditions, read the texts, and asked for additions. Nothing of them is built yet, and no person has reviewed them.

| # | Question | Answer |
|---|---|---|
| 447, answered | How the first signed program starts. (1) It is a file on the EFI partition beside the kernel. (2) The Code Integrity Table starts from a versioned list of verified roots in the boot information. (3) The boot loader checks the signature, under a role of its own. (4) The kernel calls, an ABI change: `process_create`, `process_start` and `execute` from a sealed object, behind one capability, `process.launch`. (5) The goal's wording. | **Accept**, all five, with conditions. Decided by the Founder session under item 440 |
| 448, answered | What a program's manifest and sections hold. (1) Keys 6 `abi`, 7 `image_span`, 8 `stack`, 9 `tls` and 11 `capabilities`. (2) Key 10 `deps` and the layout of IMPORTS wait for the first shared library. (3) Written as an ONBF erratum, and built in both parsers in one batch. | **Accept**, with part 1 narrowed: keys 6, 7 and 8 are assigned, and 9 and 11 are reserved by number and name until the first program that uses each. Decided by the Founder session under item 440 |

- **Item 447's conditions,** each stated in the texts:
  - **Part 1:** the file's name, place and largest size; untrusted until it is verified; what a failed verification does; and one field that the release's root will use too.
  - **Part 2:** the list has a stated maximum, and no call adds to the table until the Package Service exists. A reader can check that there is none.
  - **Part 3:** an image signed under the wrong role is refused, each way, with a control for each.
  - **Part 4:** the operations' semantics (a child never started, a second start, a failed start, and who pays); a sealed object is never mapped writable; the kernel's own direct map is a named limit, open as T17 of the address-space threat model; shadow stacks are stated as not built; and a control for every refusal.
  - **Part 5:** wherever the goal is shown, it says that the signing key is a development key.
- **Six additions, after the Founder session read the first texts (2026-12-02):** canonical addresses checked before a start; the creator keeps no way into a program it has started; the image handle carries no right it does not need; more controls; the shape of each entry in the boot information checked by the kernel; and "the boot goes on" as the rule for this first program only.
- **Three changes of substance, found before any code was written (2026-12-03):**
  - **The root covers the whole stored file,** and the entry names the one range that may be executable. The first texts named a root that ONBF does not define, and one reading of it would have let a signed program's data be mapped executable.
  - **`process_create` maps `origin.core` and returns its address,** because the creator writes the import slots before the program starts.
  - **A start is refused while anything else holds an unsealed object mapped into the child.** Otherwise a launcher could go on writing to a program it has started.
- **Item 448's conditions:** what version `abi` states, and the loader's rule for it; `image_span` in bytes; bounds for `stack`; and a refusal, as "not supported", of every section kind that has no byte layout. Its limit is stated with it: until IMPORTS exists, the Loader Service can start only a program whose slot table its own build carries.
- **What follows:** TASKS items 238 and 241 are built together, then items 244 to 248.
- **Where it is written:** this sheet; ADR-0005 Amendment 13; ADR-0002 Amendment 8; ONBF errata EX1 to EX3; rows A05-K1 to A05-K9 and A02-F1 to A02-F5; cost rows CL66 to CL68; and, for item 448, the requirements README's list of items without rows.

### How a program learns about the display (item 450): decided by the Founder session under item 440, 2026-12-03

TASKS item 239's contract put four parts. They add to the kernel's interface as its minor 0.8 and change nothing that exists.

| # | Question | Answer |
|---|---|---|
| 450, answered | (1) A call, `display_info`, on a handle to the display's object: its width, height, stride, format and length. (2) An enumeration, `pixel_format`: `bgrx` = 1 and `rgbx` = 2. (3) The handle's one right is `map`, which gives the one read-write mapping. (4) Closing the handle also removes the mapping. | **Accept**, all four, with conditions. Decided by the Founder session under item 440 |

- **Part 1:** the first pixel is at offset 0 of the mapping. Stride times height is at most the length, and what lies past it is not shown. The answer cannot change while the handle is open. The method is renamed if its name collides with the structure's in the generated C header or Rust bindings.
- **Part 2:** zero is never a value. A program treats a value it does not know as "not supported". The display ignores the fourth byte.
- **Part 3:** the interface names this kind of object as the exception beside `memory_map`'s rule. Any request other than the whole object, read and write, in the holder's own space is refused with a stated error.
- **Part 4:** after a shootdown that a processor did not answer, the display is not lent again, and the console does not take it back, until no processor can still reach the old mapping. The same holds for a holder that ends meanwhile, and a control covers it.
- **The panic limit found with it:** a panic today stops only its own processor. TASKS item 242 stops them all, before the first program that draws.
- **Where it is written:** this sheet; row A05-Am12's "Decided by"; `docs/STATUS.md` for the panic limit; and, when TASKS item 239 is built, the kernel's interface definition and a note on ADR-0005 Amendment 12.

### The downloads for the similarity checks (item 451): your answer, and two parts by the Founder session, 2026-12-03

TASKS item 224's checks compare the project's code with the reference files that its records say were read. That needs the files' text on this machine, and each download needs your word.

| # | Question | Answer |
|---|---|---|
| 451, answered | (1) May the checking session download the 28 files listed in TASKS item 224's entry, 1,570,363 bytes in all? (2) Does the reserved-memory test crate need a new report? (3) Is a check against Asterinas's source wanted? | (1) **"Yes, allow the downloads"**, your answer in the CTO session; and for two more files, **"Yes, allow them"**, your answer in the Founder session. (2) **No**, decided by the Founder session under item 440: check 1 compares the same file again. (3) **Not asked yet** |

- **Part 1 covers those 28 files and, by your second answer the same day, two QEMU headers that check 1 turned out to need** (`hw/i386/intel_iommu_internal.h` and `include/hw/i386/intel_iommu.h`, 46,777 bytes together, on the same terms). It covers no others: any other file needs your word again. All 30 were kept outside the repository, and deleted the same day, after the last of checks 1 to 5.
- **Part 3:** item 94 does not name that project, so reading its source would be an exception only you can make. It is put to you once, with its own list, when checks 1 to 5 are done.
- **Read by:** the coordinating session found your first answer in the CTO session's transcript, and your second in the Founder session's.
- **Where it is written:** this sheet, TASKS item 224's entry, and the requirements README's list of items without rows.

### Three points the program format left open (item 452): decided by the Founder session under item 440, 2026-12-03

Two sessions build two readers of the program format from the same text, and neither sees the other's code. Before either was built, the contract for TASKS item 241 found three points where ONBF errata EX2 and EX3 are silent, so that the two could have differed.

| # | Question | Answer |
|---|---|---|
| 452, answered | (1) Which signature suite does role 6, `origin-boot-program`, require? (2) Is a program's `build_id` checked? (3) Which rules hold inside the map `stack`? | **Accept**, all three as recommended, part 1 with conditions. (1) OSS-1R, Ed25519 with ML-DSA-87, as the kernel's. (2) Yes, as a KRN's is. (3) The key registry's rules, which hold for every nested map unless its own text says otherwise. Decided by the Founder session under item 440 |

- **Part 1's conditions:** the erratum says why the role goes with root, kernel and release keys; ADR-0001 has a dated note under Decision 3; no claim that the loader gets smaller; and controls for an image and for a trust-store entry with the other suite.
- **Left for the next revision of CLAUDE.md, which you accept:** §59's sentence "Root, kernel and release keys use Ed25519 + ML-DSA-87" does not name this role. (§14 and §24 are on the same list: they do not yet name ADR-0017.)
- **A fourth point needed no decision:** the checks on `toolchain` and `cet`, written for KRN, hold in an EXE, because K1 gives a key the same meaning in every profile (EX7).
- **Where it is written:** this sheet; ONBF errata EX4 to EX7; the key registry's rule for nested maps; ADR-0001's note; cost row CL68; and the requirements README's list of items without rows.

### The statement of authorship, signed and published (item 453): your answers, 2026-12-03

The Founder session gave you the whole text of `docs/AUTHORSHIP.md`, drafted by AI sessions from this repository's records, and advised that a copyright lawyer could read it first.

| # | Question | Answer |
|---|---|---|
| 453, answered | Publish the statement of how the project was written, signed by you? | **"Publish it"**, and, after the whole text, **"I read it, I sign"** |

- **It is yours.** Nobody edits the text. A correction to it goes back to you.
- **What it adds to the records:** the four logo and banner commits of 2026-11-28 were made with ChatGPT, and ChatGPT was used for some of the other 12 commits without an AI line. `docs/engineering/AUTHORSHIP_FACTS_2026-12-01.md` has a dated note.
- **What it does not say** is in its own section of that name: that the code is proven original, that it is a legal opinion, or that it is complete.
- **The six comparison reports it names** were signed by you the same day, in the coordinating session: "Read them, I sign" (TASKS item 224).
- **You were asked twice that day, and signed twice.** In the Founder session you signed this text. In the CEO session you signed another draft, "Read it, I sign", which differs in two sentences: "I will correct it" where this one says "I will look into it", and a last line that adds "and from my answers to their questions". This sheet records the text that was published. The Founder session has asked you which one stands, and another choice would be a new, dated version.
- **Read by:** the coordinating session found your answers in the Founder session's and the CEO session's transcripts.
- **Where it is written:** this sheet, and the requirements README's list of items without rows.

### The display in a program's start record (item 454): decided by the Founder session under item 440, 2026-12-03

TASKS item 240's contract put it: how the first program that draws finds the display it was lent.

| # | Question | Answer |
|---|---|---|
| 454, answered | Does the start record gain the role `DISPLAY = 6`, "the display, lent to this process", an entry whose type is `memory_object`? The alternative is the handle's number in the argument bytes, a second way to pass a handle. | **Accept.** Decided by the Founder session under item 440 |

- **Item 450's rule holds:** the entry's one right is `map`, and the handle is neither duplicated nor sent.
- **A program that was not lent the display has no such entry,** and a test shows it.
- **The minor:** `origin.kernel` 0.8, which no release carries yet, or 0.9 if one does by then.
- **Where it is written:** this sheet, a note on ADR-0005 Amendment 12, row A05-Am12's "Decided by"; and the interface definition, when TASKS item 240 is built.

### The goal is a developer alpha, and which records need no word (item 455): decided by the Founder session under item 440, 2026-12-03

You had told the Founder session that day to think like a founder and to decide.

| # | Question | Answer |
|---|---|---|
| 455, answered | (1) What does every session work for? (2) Which pull requests that hold documents only does the coordinating session merge without asking first? | (1) **One goal: a developer alpha that a stranger can download, start in a virtual machine and see working.** (2) **Accepted texts, task entries, evidence, dated corrections of fact, test results, and readings of an erratum that decide nothing new.** Decided by the Founder session under item 440 |

- **Part 1, the order of work:**
  - The alpha goes first: TASKS items 253, 255, 256 and 257, beside the first frame drawn by a program (239 with 242, then 240). `docs/ALPHA_PLAN.md` is its plan, and says when it is ready.
  - The first signed program (238, 241, 244 to 248) goes on beside it, and the alpha does not wait for it.
  - Other work waits, unless it fixes a fault in data safety or security, or unblocks a lane.
  - No gate, control or independent review is left out for it.
- **It is built as a development snapshot, build 0, and not as a release.** Publishing it, the key it is signed with (item 268) and the words about it in the Sponsors profile stay yours. The Founder session brings them to you together, once the package exists and it has started it itself.
- **Part 2 makes item 430 more exact.** Such a pull request still needs `cargo xtask check` at its exact head, and the coordinating session reports each merge, once a day in one list. These still go to the Founder session as text before the merge: an ADR or an amendment, a decision on a format or an ABI, a change to `CLAUDE.md` or `AGENTS.md`, and what the project says about itself in public. Code always does.
- **Where it is written:** this sheet, `docs/ALPHA_PLAN.md` and TASKS items 252 to 257.

### The product's direction, and two new roles (item 456): your words, 2026-12-03

You gave them to the Founder session in person. What follows from them was decided by that session the same day, under item 440.

| # | Question | Answer |
|---|---|---|
| 456, answered | What is Arnava, what comes first in it, and who tests it before anyone else does? | **Your words:** "we are building custom own OS, ARNAVA"; its applications are built "specifically" for it; "Performance, Security, Boot, Installation, User experience are top priority"; "We need QA, and HCI (Human Computer Interaction) Architect. also"; and "First plan is we should be able to boot in QEMU or Virtual box, that is what I think, before ask others" |

- **We test inside first.** Our own QA passes the package, then the Founder session starts it, then you do. People outside are asked only before a public release.
- **QA is a duty with a name,** and lane D holds it beside its adversarial work (TASKS item 258). It tests a build as a user meets it, and no package goes further without its written pass.
- **An HCI Architect is a new role,** in a session of its own (TASKS item 259). It designs how people and Arnava work together, from principles and from people, and it copies no other system's screens (§3). It writes no kernel code.
- **The alpha's screen is calm.** It shows short progress in plain words while the whole log goes to the file. A developer build keeps today's screen, and its checks stay as they are (TASKS item 255).
- **After the alpha:** typed input, then text and simple controls, then the installer onto a virtual disk. The CTO session plans that on one page, once the alpha's package exists and not before (TASKS item 260).
- **VirtualBox cannot start Arnava on your Mac.** Oracle's manual for VirtualBox 7.2, read on 2026-12-03, lists only Arm systems as guests on an Arm computer, and Arnava is for x86-64. QEMU can, by emulating the processor. Where VirtualBox can start it, on a PC with Windows or Linux, is part of TASKS item 258.
- **Left for the next revision of CLAUDE.md, which you accept:** the two roles in §1, and your priorities in your words. Correctness and security stay P0 in §2, above every other priority.
- **Read by:** the coordinating session found your words in the Founder session's transcript.
- **Where it is written:** this sheet, `docs/ALPHA_PLAN.md`, TASKS items 255 and 258 to 260, and the requirements README's list of items without rows.

### Six questions on how people use Arnava (item 457): decided by the Founder session under item 440, 2026-12-03

The HCI Architect's paper, `docs/design/INTERACTION.md`, asked them. None blocks work today.

| # | Question | Answer |
|---|---|---|
| 457, answered | (1) May the first installer share a disk with another system? (2) Can people try Arnava without installing it? (3) Who reads the first screens aloud? (4) Is WCAG 2.2 at level AA the measure for accessibility? (5) Are English, Hindi and Telugu complete at the first public release? (6) Do people walk through the installer's screens on paper before they are coded? | **Yes to all six, as the coordinating session recommended.** (1) Only a whole disk or empty space. (2) Not in the first installer. (3) A person who cannot see can install Arnava alone, as a condition of the first public release with an installer. (4) Yes, as the aim. (5) Yes, as the goal. (6) Yes, in M9's plan. Decided by the Founder session under item 440 |

- **Part 1:** the installer never shrinks another system's part, because a mistake there costs people their files.
- **Part 3:** how is worked out in M9's plan. Sound is planned for M10, after the installer, and no milestone moves now. Until it works, every release says the limit openly.
- **Part 4:** WCAG is written for the web, so it is read for software with W3C's WCAG2ICT. No conformance is claimed before it is tested.
- **Part 5:** somebody who speaks each language reads it first. A translation that no such person has read says so. It is not a public promise yet, and you can change the list.
- **Part 6:** finding people outside is yours. The Founder session asks you when the paper version exists.
- **The nine principles** in the paper's section 2 are the product's guide for the desktop, the installer and the tools. They bind no code: what needs an interface or a format goes through an ADR.
- **Where it is written:** this sheet, `docs/design/INTERACTION.md`, the roadmap's notes to M8 and M9, and the requirements README's list of items without rows.

### The missed reference files, and Asterinas's framework (item 458): your answer, 2026-12-03

The records list the files of other projects that AI sessions read. The sessions' own logs on your computer show that more were opened on 8 and 9 November than the records say, most of them QEMU's, and for most only a few lines were printed. The six comparisons you signed for (TASKS item 224) did not cover those files. The Founder session told you so, and asked.

| # | Question | Answer |
|---|---|---|
| 458, answered | "Compare our code with Asterinas's too, along with the missed files?" | **"Yes, compare all"** |

- **Part 1:** the CTO session may download the files that the logs show were opened and that the six comparisons left out, and compare our code with them.
- **Part 2, an exception to item 94,** whose list does not name Asterinas: the CTO session alone may read Asterinas's framework directory, for the comparison only. No other session reads it, and nothing is taken from it. It replaces the Founder session's answer in item 451 that this check was not asked for.
- **TASKS item 224 is open again until then.** No count of files read that stands in the records is a total. The six reports and `docs/AUTHORSHIP.md` stay as you signed them, and one dated correction comes to you for your signature when the list is complete.
- **Result, the same day:** both comparisons are made, and no copied code was found. The report lists what the two projects agree on and what cannot be known about it: `docs/engineering/SIMILARITY_QEMU_REST_AND_ASTERINAS_2026-12-03.md`. You signed it and the corrected `docs/AUTHORSHIP.md` the same day, in the Founder session: "I read, I sign".
- **Read by:** the coordinating session found the question and your answer in the Founder session's transcript.
- **Where it is written:** this sheet, TASKS item 224, and the requirements README's list of items without rows.

### The corrected statement of authorship and the seventh report, signed (item 459): your answer, 2026-12-03

The first version of `docs/AUTHORSHIP.md` (item 453) was wrong or incomplete in five points. Most came out when the sessions' logs were searched. The CTO session corrected it and wrote the report on the comparisons you allowed (item 458). The Founder session showed you the corrected statement and the report, and asked.

| # | Question | Answer |
|---|---|---|
| 459, answered | "Have you read the new statement and the report, and do you sign them?" | **"I read, I sign"** |

- **What you signed:** the statement as it stood at `8ab894e8`, and `SIMILARITY_QEMU_REST_AND_ASTERINAS_2026-12-03.md` as it stood at `aeed3558`. Since then only the lines about the signature have changed in either. The statement's last section lists the five points.
- **What it means:** you have read both and accept the report as the project's check. It is not a review of the code, and not a legal opinion.
- **The first version stays in the repository's history.** It is replaced, not hidden.
- **Read by:** the coordinating session found the question and your typed answer in the Founder session's transcript (04:51 UTC), and checked that the statement you were shown there is the one at `8ab894e8`.
- **Where it is written:** this sheet, both signed texts, TASKS item 224, and the requirements README's list of items without rows.

### The network card's check joins the boot's verdict (item 460): decided by the Founder session under item 440, 2026-12-03

At the end of each start the kernel says how many of its checks passed. The network card's check was the only one not counted, because it returned nothing. The alpha's result page has a line for the network, so the check has to give a real answer.

| # | Question | Answer |
|---|---|---|
| 460, answered | Does the network card's check count in the verdict, as Report: if it fails, the start goes on and the result names it? | **Yes.** Decided by the Founder session under item 440, with the whole text of ADR-0013 Amendment 4 |

- **Three answers:** worked, failed, or nothing to test. Only "failed" counts against the start.
- **What it costs:** a virtual machine on another network than QEMU's own fails this check, and its result says "degraded" although the kernel may be right. That is the safe answer while the check cannot tell the two apart.
- **Two conditions on the build:** a real start with the alpha's own launcher, which cuts the guest off from the host and the internet, shows that the check passes there; and the tester's page says in one sentence what another network does.
- **Where it is written:** this sheet, ADR-0013 Amendment 4, row A13-Am4, and TASKS items 253, 255 and 257.

### Arnava's file extensions (item 461, yours; item 462, the Founder session's under item 440), 2026-12-03

You asked the Founder session to "define or decide on extensions like for Arnava executable .ae or .ase (Arnava Software Executable), Arnava drivers .ad similar like this for other needs, very carefully". It recommended another set with its reasons, and you answered "Yes, accept the set".

You then asked about the installer: "what about Arnava installer .ai or Arnava Software Installer .asi? what do you think?" The Founder session advised against both, and named `.ainstall` as the one alternative. You answered "Keep .ainst", so the set is unchanged.

| # | Question | Answer |
|---|---|---|
| 461, answered | Does every native file type get the extension in the table below, and the container the name ANBF (Arnava Native Binary Format), applied once, with the rename? And is a file whose name and contents disagree refused, with a clear message? | **Yes** ("Yes, accept the set"). *Replaced on 2026-12-10 by items 523 and 526: the formats get names that carry no product name* |
| 462 (1), answered | Do the formats' magics follow the name in the same run? | **Yes.** The header's `ONBF` becomes `ANBF`, and `ONBFSIG1`, `ONBFKEY1` and `ONBFTKEY` follow. Each keeps its length, so no offset moves. `format_major` stays 1, because nothing has shipped. Decided by the Founder session under item 440 |
| 462 (2), answered | Do the second parser's documents and the first side's contract change in that run too? | **Yes,** by the same tool. Nobody opens the clean room's closed parts for it. Decided by the Founder session under item 440 |
| 462 (3), answered | How does a new native file type get its extension? | It needs a written specification and a decision of its own. Its extension is "a" and then a clear English word or abbreviation, at least four characters in all, in lower case, checked against the public lists on the day. None is reserved in advance. Decided by the Founder session under item 440. *Falls with item 461 (item 523, 2026-12-10); the new rule is item 527 (2)* |
| 462 (4), answered | What do the code, the tests, the alpha's package and `CLAUDE.md` call the formats until the rename runs? | Today's names. `CLAUDE.md`'s table of formats, §43, §45 to §47 and rule 13 change in the rename's own revision. Decided by the Founder session under item 440 |
| 462 (5), answered | What is an `.ainst` file called for people? | "Arnava Software Installer", in your own words. Chosen as the type's name by the Founder session under item 440 |

| File | Profile | Today | Arnava |
|---|---|---|---|
| Program | EXE | `.ose` | `.aexe` |
| Shared library | LIB | `.osl` | `.alib` |
| Application | APP | `.oapp` | `.aapp` |
| Installer | PKG | `.osi` | `.ainst` |
| Driver package | DRV | `.od` | `.adrv` |
| Kernel image and release manifest | KRN, SYS | `.onbf` | `.anbf` |
| Debug symbols | SYM | `.osym` | `.asym` |
| Interface sources (text, not a profile) | none | `.oidl` | `.anidl` |

- **Nothing is renamed now.** Nothing has shipped. The set is applied once, with the rename, after the trademark lawyer's answer and your word (item 432). If the name is not available, the set is looked at again.
- **What it replaces:** item 424 (6), which kept the old acronyms and extensions, and the part of item 435 that left the formats' names to the rename's contract.
- **What decides whether a file may run:** its signed contents, never its name. The format works that way already. The refusal is an added check for people, and it replaces no signature check. Where it lives is ADR-0001 Amendment 1 (item 463, below).
- **Why not the shorter names:**
  - `.ase` belongs to Aseprite's drawings, Adobe's colour swatches and 3D scene files;
  - `.ad` belongs to After Dark and Anno Designer;
  - `.ae` says nothing to a reader;
  - `.ai` belongs to Adobe Illustrator;
  - `.asi` is an add-on for Windows games that is itself program code;
  - `.aidl` belongs to Android, hence `.anidl`.
- **What was checked, by the Founder session on 2026-12-03:** FileInfo's and FILEXT's lists for "A", Wikipedia's list from A to E, Apache's `mime.types`, GitHub Linguist's `languages.yml`, and GitHub's code search.
  - None of the seven container extensions is in the five lists. `.anidl` was checked only on FILEXT's and FileInfo's own pages and in the code search.
  - Files the code search found: `.ainst`, `.adrv`, `.anbf` and `.anidl` 0, `.aexe` 12, `.alib` 34, `.aapp` 49, `.asym` 207.
  - `.alib` is also a library of a chip-design tool, by one secondary source.
- **The limit of that check:** it cannot show that nobody uses a name privately, and the code search covers only what GitHub indexes. The lists are read again when the rename's contract is written.
- **Not decided here:** the other acronyms that begin with "O" for Origin (OIDL as the language's own name, OCBOR-1, the Origin Key Certificates, OriginFS), and the strings that carry the product's name in full. They stay with the rename's contract.
- **Performance cost** (ADR-0018 V3): none, by construction, for the names. The refusal's cost is stated in ADR-0001 Amendment 1.
- **Checked against:** `CLAUDE.md` 7.10's table of formats, §18, §43 to §47, §63 and §84; ADR-0001; `docs/spec/ONBF.md` §1, §3, §4.2, §4.5, §7.1 and §8; items 424, 432, 435 and 440. The check was made by the coordinating session, which read your questions and your answers in the Founder session's transcript (08:34 to 08:46 UTC).
- **Where it is written:** this sheet, with a dated note on items 424 (6) and 435; rows A01-N1 to A01-N4 (item 463); and TASKS items 215 and 259.

### A file whose name and contents disagree is refused (item 463): decided by the Founder session under item 440, 2026-12-03

ADR-0001 Amendment 1 carries out items 461 and 462. The coordinating session wrote it after checking the rule against the format and the plan for the services. The Founder session accepted it with two additions, which are in the text.

| # | Question | Answer |
|---|---|---|
| 463, answered | Is ADR-0001 Amendment 1 accepted: N1 to N3, the names and their bytes; N4 to N6, the refusal, where it lives and what it does not cover; and N7, a shown name that cannot hide its extension? | **Yes.** Decided by the Founder session under item 440, with two additions: N7, and that renaming a file never opens it |

- **The check lives in the services that act on a file by its name,** written once. The kernel, the boot loader and the container's parser see no names and have no part in it.
- **Reading a file as data is never refused,** or nobody could delete or examine a bad one.
- **No application may claim a native type.** Otherwise an application could make itself what opens every program. This is new, and no rule of the format said it.
- **The shown name:** direction controls can make a name that ends in `.aexe` look as if it ended in `.jpg`. So the extension is drawn apart from the name. The characters stay allowed, because Arabic, Hindi and Telugu names need to work.
- **Not built, and nothing is renamed.** The names come with the rename (item 432), the check with the services of M6 and M7, and the shown name with the desktop's file views at M8.
- **Performance cost** (ADR-0018 V3): unmeasured, owed (CL69).
- **Checked against:** `CLAUDE.md` 7.10 §42 to §47, §51, §52, §58 and §84; ADR-0001; ADR-0011 N12; `docs/spec/ONBF.md` §1, §3, §4.2, §4.5, §4.6, §6.2, §6.3, §7.1, §8 and §9.1. The check was made by the coordinating session. No person has reviewed it.
- **Where it is written:** this sheet; ADR-0001 Amendment 1; rows A01-N1 to A01-N7; the roadmap's M6, M7 and M8; cost row CL69; and TASKS items 215 and 259.

### The network check on a fast virtual card, and the display's handle (items 464 and 465): decided by the Founder session under item 440, 2026-12-03

Both correct a text that was already accepted. Lane A found the first while it built item 460. The second came from the reviews of TASKS item 239.

| # | Question | Answer |
|---|---|---|
| 464, answered | May the network check count a ring that never filled as "not shown on this machine", and not as failed, if everything else of that result holds (ADR-0013 Amendment 4)? | **Yes.** Decided by the Founder session under item 440, with one condition: the boot test's allowance for that line under KVM goes in the same change, with two controls |
| 465, answered | Are the words "the kernel refuses a second display handle while one exists" corrected in ADR-0021 and ADR-0005 Amendment 12 to what is built? | **Yes.** Decided by the Founder session under item 440, and in a third place, ADR-0021's U2, too |

- **464, why.** One of the check's five results queues one frame more than the card's ring holds and expects the ring to fill. Under KVM, QEMU's card can empty the ring as fast as it is filled. The kernel is right then, and the boot test has long let that line pass. With item 460 it would have told a tester "Network FAILED" on a machine where the network works.
- **464, the paragraph added to Amendment 4:** "The transmit ring's result holds when every frame was sent and taken back and no sender was left waiting. That the ring also fills, so that a sender has to wait, is tried up to three times, each time after the card has nothing left to do. A card that empties the ring as fast as it is filled shows no fault of the kernel. The kernel's line then says that the wait for a full ring was not shown on this machine, and the result holds. On QEMU's software processor the project's own boot test still requires that the ring filled."
- **464 is built with item 460,** by TASKS item 255, which also writes Amendment 4 into ADR-0013. Until then ADR-0013 stands as it is.
- **465, the words now:** "The kernel lends the display to one process at a time, and only the handle of the present loan can map it. A handle to a loan that has ended stays until it is closed, and maps nothing." The rule "one holder at a time" does not change, and neither does any code. Closing a handle in a process's table from outside was not taken: its number could then come to mean another object under a running program.
- **Performance cost** (ADR-0018 V3): none, by construction. 464 changes a boot proof, and 465 changes words.
- **Checked against:** `CLAUDE.md` 7.10 §14, §30, §52 and §72; ADR-0013 R3 and R6; ADR-0021 G1 and U2; ADR-0005 Amendment 12; items 440, 446 and 460. The check was made by the coordinating session, and the Founder session read the code on the batch's branch. No person has reviewed it.
- **Where it is written:** this sheet; ADR-0021 G1 (c) and U2; ADR-0005 Amendment 12; row A05-Am12; and TASKS item 239's contract row. Item 464's paragraph goes into ADR-0013 with TASKS item 255.

### The Sponsors page (item 466): your answer, 2026-12-04

GitHub approved your Sponsors listing, and you showed the Founder session GitHub's page. That session and the CEO session then compared the public profile with `docs/ALPHA_PLAN.md`. Nothing it says about today was untrue, but two lines of its alpha list promised more than the alpha will have.

| # | Question | Answer |
|---|---|---|
| 466, answered | Shall I make both GitHub changes: the Sponsorships setting and the two corrected lines? | **Yes, both** |

- **The setting:** "Sponsorships" is on for the repository. GitHub's API says so. The button itself needs `.github/FUNDING.yml` on `main` too (TASKS item 234, pull request 128).
- **The two lines, as the public page has them now:**
  - "A diagnostic report, on screen and in a log, that shows system information and helps testers investigate failures." It said "A diagnostic console that exposes system information".
  - "Storage and network checks that the kernel runs at every boot, with reproducible tests." It said "Storage and networking demonstrations with reproducible tests."
- **Nothing else in the profile changed.** The alpha's screens and the tester's page keep the words "report" and "checks" (TASKS items 255 and 257).
- **Still yours:** the key the alpha is signed with (item 268), and the word to publish it (item 455). They come to you with the finished package.
- **Performance cost** (ADR-0018 V3): none, by construction. Nothing here runs.
- **Checked against:** `CLAUDE.md` 7.10 §1 ("Report verified completion") and §61; items 443, 455 and 460; `docs/ALPHA_PLAN.md`. The check was made by the coordinating session, which read your answer in the Founder session's record, and the setting and the two lines through GitHub's API. The Founder session made the changes. The answer is yours, quoted word for word; no person has reviewed this entry.
- **Where it is written:** this sheet, `docs/ALPHA_PLAN.md`, TASKS items 234 and 252, and the list of items without rows in `docs/requirements/README.md`.

### A small file merged without the long wait (item 467): your words, 2026-12-04

You said to the Founder session: "Merge PR #128, no need wait for docs PR". That pull request held one new file, `.github/FUNDING.yml`, which names your Sponsors profile. It is not Markdown, so item 430 did not cover it, and every check ran.

| # | Question | Answer |
|---|---|---|
| 467 (1), answered | Is pull request 128 merged before its last checks have ended? | **Yes.** In your words: "Merge PR #128, no need wait for docs PR" |
| 467 (2), answered | Does item 430's rule also cover a pull request whose only files are read by no build, test or workflow? | **Yes.** The Founder session read your words so, under item 440 |

- **What was done:** the Founder session merged pull request 128 at `b4194518`, as `1a6635e4`. At that moment 26 of its 34 checks were green, 8 were still running, and none had failed. The 8 were four jobs of Kani's proofs, the coverage of the host tests, the boots on QEMU's software processor, and the boots on two real processors. `main`'s own run tests the same files.
- **The rule from now on:** such a pull request merges once `cargo xtask check` has passed at its exact head, and the coordinating session has read its list of files. Code, workflows, lock files and everything that a gate or a build reads keep waiting for every check.
- **One limit:** GitHub's own check, `merge rule` (TASKS item 229), counts Markdown and the requirements badge as documents and nothing else. Once branch protection asks for it, a file like this one waits for every job again. Such files are rare, so the check is not changed.
- **Performance cost** (ADR-0018 V3): none, by construction. Nothing here runs.
- **Checked against:** `CLAUDE.md` 7.10 §1 ("Reserve the owner's decisions") and §79; items 430, 439, 440, 441 and 455. The check was made by the coordinating session, which read your words in the Founder session's record and the merge on GitHub. The words are yours, quoted word for word; no person has reviewed this entry.
- **Where it is written:** this sheet, TASKS item 234, and the list of items without rows in `docs/requirements/README.md`.

### Two exact answers for the call that starts a program (item 468): decided by the Founder session under item 440, 2026-12-04

Lane C found both while it planned TASKS item 246, the calls `process_create` and `process_start` (ADR-0005 Amendment 13, item 447).

| # | Question | Answer |
|---|---|---|
| 468 (1), answered | What does a start do with a thread pointer, when the kernel does not set that register for programs yet (K3)? | **0 means none. Any other valid address is refused as "not supported",** and nothing changes. Decided by the Founder session under item 440, which added that the process may be started again or closed |
| 468 (2), answered | When does the creator of a process get its payment back (K4 (4))? | **When the child's account is gone.** The Founder session read the kernel's code and corrected the coordinating session's sentence: an object that the child made keeps the account while another process holds it |

- **Why (1):** the request of K3 has a field for the thread pointer. No program of this version may have thread-local storage (ONBF erratum EX3), and setting the register is work at every switch between threads. To check a value and then not use it would be a false success.
- **Why (2):** K4 said "when the child is reaped", and G5 says "when the process is destroyed". Paying back earlier would leave memory that nobody pays for.
- **Nothing is built.** TASKS item 246 builds both, with K9's controls and a test of a creator that ends before its child.
- **Performance cost** (ADR-0018 V3): none of its own. The calls' cost is row CL67.
- **Checked against:** `CLAUDE.md` 7.10 §29, §31 and §42, and §1 ("Discover and report capabilities truthfully"); ADR-0005 K3, K4, K9 and G5; ONBF erratum EX3. The Founder session and the coordinating session made the check. No person has reviewed it.
- **Where it is written:** this sheet; ADR-0005 Amendment 13, the notes after its table; rows A05-K3, A05-K4 and A05-K9.

### The public site under Arnava OS, and three more tiers for sponsors (item 469): your words, 2026-12-04

You gave both to the Founder session. The site, <https://vighnesha-os.github.io/origins/>, still said Origin OS, and its last two updates had failed.

| # | Question | Answer |
|---|---|---|
| 469 (1), answered | Is the public site brought up to date, with a home page under the name Arnava OS? | **Yes.** In your words: "Update https://vighnesha-os.github.io/origins/ also", and, after you had seen a picture of the whole page, "Yes, publish it" |
| 469 (2), answered | Does the Sponsors page get three more monthly tiers? | **Yes.** In your words: "I want you to add $5,000 and $10,000 and $12,000 also" |

- **The site:** the Founder session wrote pull request 131 and merged it at `933494eb`, as `442bf578`. The site was published from that commit (run 47249167457). The page says what Arnava OS does today and does not do yet, that AI tools wrote almost all of it, and that no person has reviewed the code line by line. Its figures come from `PROGRESS.md` at each build.
- **Why the updates had failed:** `docs/engineering/TASKS.md` had grown past 2 MiB, the site's limit for one file, with pull request 129. A file over the limit now gets a page that links to it on GitHub, and the site goes on. The coordinating session had looked at the tests on `main` after its two merges and not at this workflow. It now looks at every workflow after each merge.
- **The list of files:** it gained 213 files, and it now holds every file that the tool's own `--candidates` names. That completes the catch-up of item 420. Item 419's rule for each records pull request goes on.
- **Merged before the long tests:** "Public file index" had passed at the exact head, and the Founder session had run the repository's gates there on the Mac. "Test x86-64" had not started its jobs. Pull request 131 changed a Python tool, a workflow, an image and lists, and no Rust. `main`'s own run tests the same files. This was your word for one change, and no new rule: code keeps waiting for every check.
- **The tiers:** $5,000, $10,000 and $12,000 a month, with the same words as the $10 tier, "This is a support-only tier", so a sponsor is promised nothing more. GitHub's API shows nine tiers on the public page, all of them monthly.
- **Performance cost** (ADR-0018 V3): none, by construction. Nothing here runs in the operating system.
- **Checked against:** `CLAUDE.md` 7.10 §1 ("Report verified completion") and §79; items 419, 420, 430, 432, 440, 449, 453, 466 and 467. The check was made by the coordinating session, which read your words in the Founder session's record, and the merge, the runs and the tiers on GitHub. The words are yours, quoted word for word; no person has reviewed this entry.
- **Where it is written:** this sheet, TASKS item 234, `developer-tools/public-index/README.md`, and the list of items without rows in `docs/requirements/README.md`.

### The repository's new address (item 470): your answer, 2026-12-04

You asked the Founder session: "change repository name to arnava like it will effect from https://github.com/vighnesha-os/origins to https://github.com/vighnesha-os/arnava or https://github.com/vighnesha-os/os. Which one is good you think?" It recommended `arnava`, after the attorney's answer and before the alpha is announced, and asked you when.

| # | Question | Answer |
|---|---|---|
| 470, answered | When should the repository become vighnesha-os/arnava? | **"After the attorney"**. *On 2026-12-05 you gave the go, "Yes, then", for once batch 18's second part has merged. The attorney's answer on the name has not come yet, and whether the rename waits for it is put to you (item 475). On 2026-12-07 you answered that it waits for that result (item 483)* |

- **The address** becomes `vighnesha-os/arnava`, and not `vighnesha-os/os`. `os` says nothing about the project and is almost impossible to search for. Its one advantage, that it would survive a "no" on the name, was told to you.
- **When:** once the attorney says that ARNAVA is fine, and before the developer alpha is announced. If the attorney says no, the name is looked at again and nothing is renamed.
- **A step of its own,** before the files and identifiers are renamed. That changes the order of item 432 in this one point: the address no longer waits for the files. The rest of item 432 stands.
- **Why not now:** GitHub forwards a repository's web and git addresses after a rename, and not the address of its site. So each move ends one address of the site for good, and one move is better than two.
- **Nothing is renamed yet,** and nobody changes the address piecemeal. TASKS item 263 has the steps for the day.
- **Performance cost** (ADR-0018 V3): none, by construction. It is a decision of naming.
- **Checked against:** `CLAUDE.md` 7.10 §1 ("Reserve the owner's decisions"), §76 and §79; items 432, 435, 440, 441, 449 and 469. The check was made by the coordinating session, which read your question and your answer in the Founder session's record. The answer is yours, quoted word for word; no person has reviewed this entry.
- **Where it is written:** this sheet, with a dated note in item 432's row; TASKS items 215 and 263, and the "Waiting on the owner" table's row 77; and the list of items without rows in `docs/requirements/README.md`.

### An APIC timer whose interrupts come late (item 471): decided by the Founder session, 2026-12-04

The Founder session decided it on your behalf (item 440), from the coordinating session's text and after reading the code, ADR-0013 and the logs.

| # | Question | Answer |
|---|---|---|
| 471, answered | May a start go on under a hypervisor when the APIC timer's rate is right and only its interrupts come late? | **Yes, with the conditions below** |

- **The rule, as accepted:** "Under a hypervisor, interrupts of the APIC timer that come late no longer stop the boot by themselves. If the timer's own count runs at the right rate, and all 50 interrupts came within the proof's two seconds, a late run is measured again, up to the four runs there are now. If the last one is late too, the kernel goes on and the record says so. A wrong rate, an undecided rate, interrupts too early, or fewer than 50 in two seconds still stop the boot. On a machine without a hypervisor nothing changes. Our own boot tests fail on the new words, so they let nothing pass that they refuse today; only the package's test accepts them."
- **Why:** on GitHub's Mac the alpha's package refused to start, twice, with a timer that counted right to 0.1 % and whose 50 interrupts took 829 to 980 ms instead of 500 (TASKS item 266 has the figures). ADR-0013's R1(a) stops a boot because nothing can run without a tick. Here there is a tick, and it comes late. That the busy host causes it is the reading that fits, and nothing proves it.
- **The Founder session's conditions:**
    - "Under a hypervisor" means the processor's own hypervisor bit (CPUID leaf 1, ECX bit 31) and nothing else. One control takes it away with the same late interrupts, and the boot must be refused. Each other refusal has its control with the bit set.
    - ADR-0013's note says, from reading the code, what relies on the tick coming on time. Later is acceptable. If a late tick makes anything wrong or unsafe, the question comes back.
    - The check counts as passed and is never said to be more: its line says that the rate is right and the interrupts come late.
    - A tester reads one plain line in the first window: the computer was busy or slow, so parts of the test took longer.
    - No other check's bounds are loosened to make GitHub's Mac pass. If later checks fail there too, the Founder session gets the list, and that one job may be taken out with its reason written down.
- **Its cost:** under a hypervisor, a real fault that delays interrupts and leaves the rate right would now start, with the words in the record, where before it stopped.
- **The alternative:** leave the rule, and tell people with slow computers that the system cannot start there. The refusal would blame a timer that is right, and GitHub's Mac could never test the package.
- **Performance cost** (ADR-0018 V3): at run time none, by construction: the rule is one more judgement of figures that the proof takes today. A start on a host that delivers late measures up to four runs, about 1 s each, where it stopped before.
- **Checked against:** `CLAUDE.md` 7.10 §2 (P0), §18, §68 and §74; ADR-0013 R1(a), R7 and its table's row for the APIC timer; TASKS items 66 and 78. The check was made by the coordinating session and, on its own reading, by the Founder session. No person has reviewed it.
- **Where it is written:** this sheet, TASKS item 266, and ADR-0013's row A13-R1 in `docs/requirements/adr-0013.md`. Its note in ADR-0013 comes with the code.

### What the alpha changes before it is published, after the owner's own start (item 472): decided by the Founder session, 2026-12-04

You tried the alpha's package on your Mac on 2026-12-04, as the first person to do so. The Founder session decided this on your behalf the same day (item 440), from what you said and met.

| # | Question | Answer |
|---|---|---|
| 472, answered | Is the package of `bf5825c4` published as it is, once you give the word? | **No. Five changes come first,** in one version, and QA then runs its whole list on the new file |

- **What was met:** both starts came to the result that the testers' page describes: 83 of 84 checks passed, and "speculation controls" alone failed. Still, your first words were "at Processor 1 check is failing, Do you know it?" The page says that this X is normal, and on the screen it looked like a fault. A double-click on `start.command` did not start it. In full screen the last page stood small in the middle. Safari had unpacked the ZIP file, so there was no file left whose checksum could be compared. And a click in the window took the mouse pointer away, until Control, Option and G gave it back: QEMU does that, and no text of ours says it.
- **The five changes:**
    1. **An X that must come is explained where it is seen, and before it is seen.** The first page says beside the rows that it is normal on this kind of processor, and which check it is. The last page begins with what worked, and its first lines say that the one failure is expected here. The check still fails, is still counted, and the record still says "degraded". The kernel says "expected" only where it knows it: the processor does not offer the controls, and it runs under a hypervisor. It never says so of a control that is offered and could not be turned on. What always fails under KVM is treated the same way. The words are the HCI Architect's, and the Founder session reads them.
    2. **`start.command` goes,** out of the package and out of every text. macOS refuses it because it does not know who made the file, and offers to throw it away. Signing it for Apple has a yearly fee, which is yours to decide and is not asked now.
    3. **A larger window is easy to get.** Either QEMU is started so that the window's green button fills the screen with the page, without opening too small, or the first window and the testers' page say in one line what to do, in the right order.
    4. **The comparison with a published number also works for a folder,** because Safari unpacks the ZIP file. The computer compares, and not the person. The published page gives two blocks of lines to paste: the first fetches the file into a folder of its own, compares its SHA-256, says in plain words whether it is right, and unpacks it only if it is; the second starts it. Nothing is piped into a shell, no script comes from the internet, nothing asks for `sudo`, and no setting is changed. Whoever has the folder from a browser gets a line that compares `MANIFEST.txt` with its published number, and then every file with `MANIFEST.txt`. The number and the file come from the same place, so this shows a damaged or a different file, and not that nobody forged both. Windows gets its own two blocks, tried on GitHub's Windows before a page claims them.
    5. **A click in the window does not take the mouse pointer away.** The Founder session calls it the most important one. First lane B tries the package's machine with a pointing device that reports a position, such as QEMU's USB tablet, with which QEMU's manual says that the mouse need not be taken. The kernel has no driver for it, and must give the same 84 checks and the same result. In any case a person can read how to get the pointer back: on the testers' page, and in the first window and on the first page if the pointer can still be taken. QA confirms the keys on each system it can run, and no text claims them where nobody tried.
- **The rule behind them:** people skim. What a tester must know stands on the screen or in the first window, and the testers' page only repeats it.
- **With them:** the HCI Architect's small points of the same day (TASKS item 259).
- **Its cost:** some days later, and QA's whole list once more. **The alternative** was to publish the file as it is, with its explanation on a page that a person may not read. The first thing that person would see is a failure.
- **Performance cost** (ADR-0018 V3): none for the kernel of any other build. The alpha's start gains texts and perhaps one device that the kernel has no driver for, and its time is measured again with the new package.
- **Checked against:** `CLAUDE.md` 7.10 §1 (truthful claims, and "Report verified completion"), §23 and §53; ADR-0013, whose verdict does not change, and ADR-0017; items 440, 455 and 456. The check was made by the Founder session and the coordinating session. No person has reviewed it.
- **Where it is written:** this sheet; TASKS items 253, 255, 257 and 259; and the list of items without rows in `docs/requirements/README.md`.

### A start that fills a Mac's screen (item 473): decided by the Founder session, 2026-12-04

You started the next file on your Mac on 2026-12-04, with item 472's five changes in it. The Founder session decided this on your behalf the same day (item 440), from what you saw and answered.

| # | Question | Answer |
|---|---|---|
| 473, answered | Does the alpha's package get a start of its own that fills a Mac's screen? | **Yes: `sh start.sh --full-screen`.** The window stays the default |

- **What was met:** in full screen, on a screen of 3840 by 2160 that looks like 1920 by 1080, the page stayed small in the middle, about a third of the width. The same had happened with the file before. Whether Zoom To Fit was chosen first is not known. A step in a menu that one person ended without twice will be missed by strangers too. You also wrote: "After clicked on green button screen is large or full not able to see 3 buttons like red, green, yellow to close or minimize or maximize." A Mac hides them in full screen. Terminal's come back when the mouse is at the very top, and QEMU's did not where a program tried it (below).
- **What was measured,** by the Founder session on your Mac with QEMU 11.1.3, in points: the window as it is 640 by 432, with `zoom-to-fit=on` alone 320 by 232, and with `zoom-to-fit=on,full-screen=on` 1728 by 1080. It also tried Control and C in the start's terminal while the screen was full: the machine ended at once, and no result was printed.
- **What you answered:** you started the same file with those two settings, and were asked whether the page filled the screen and whether you could get out easily. You said: "Yes, both". You left by another way than the red button.
- **What is in it:**
    1. The option, on a Mac alone. `--software` goes with it.
    2. Everywhere else it is refused in one sentence, before anything is started: with `--headless`, in a window of QEMU's that is not the Mac's, without a terminal, and on Windows. Nobody has seen a way for those.
    3. It first says how to leave, and then waits for Enter, with no timer. Reading the lines takes longer than any wait that would not annoy whoever knows them. Control and C there changes nothing and starts nothing, and so does an input that ends, or a word before Enter.
    4. One way to leave is named: Command and Tab, and then Control and C in the terminal. A second one was named at first, behind it, because nobody had tried it: the mouse at the very top of the screen, and then the red button. It was tried, and taken out on 2026-12-05 because of what that run showed (below).
    5. Control and C in the terminal, once the screen is filled, does what closing the window does: the machine ends, and the result is printed if it had finished. If it had not, it says what to look for and which record to keep.
    6. The normal start on a Mac names this start in place of the View menu, and asks not to click the green button, which does not make the page larger and hides the window's buttons.
- **What two runs showed on 2026-12-05,** on one of GitHub's Macs each, with QEMU 11.1.3 and a program's keys and mouse. In both, Command and Tab and then Control and C ended the start from a filled screen, with its result (47453628959 and 47454813950). In both, the mouse at the very top of the screen did not bring QEMU's buttons back. The second run had tried the same mouse on Terminal's own full screen before, and Terminal's came back. Why QEMU's stayed away is not known.
- **The second way out, taken out:** the Founder session decided it on your behalf on 2026-12-05 (item 440), from the second run. The normal start's line became a request then: it had told how the buttons come back.
- **Not shown:** Command and Tab pressed by a person in a test, whether a person's mouse brings the buttons back, what QEMU asks at the red button, and a way back after the green button in the normal start. Nothing was said of the mouse pointer.
- **Its cost:** one option more to explain. **The alternative** was to say the two steps in the menu more clearly, in a window that a person reads only after the page is small.
- **Performance cost** (ADR-0018 V3): none by construction. No code of the system changes.
- **Checked against:** `CLAUDE.md` 7.10 §1 (truthful claims) and §51; items 440, 456 and 472. The check was made by the Founder session and the coordinating session. No person has reviewed it.
- **Where it is written:** this sheet; TASKS item 253, the seventh part; `docs/design/ALPHA_SCREENS.md`; and the list of items without rows in `docs/requirements/README.md`.

### AMD's IOMMU specification and its agreement (item 474): your answer, 2026-12-05

The Chief Researcher found that AMD's IOMMU specification, 48882 Rev 3.11, begins with an agreement between AMD and whoever receives the file, and summarised its terms in plain words. The Founder session read the agreement's two pages itself, found that the summary matched, recommended keeping the document with stricter rules, and asked you.

| # | Question | Answer |
|---|---|---|
| 474, answered | Keep using AMD's IOMMU specification under its terms? | **"Yes, keep using it"** |

- **The rules every session follows:**
    1. The specification is read to plan and design Arnava's support for AMD's IOMMU, and for nothing else.
    2. Nothing of it is copied into the repository, and nothing of it is quoted, however short. Its facts are written in the project's own words and structure. This is stricter than the project's usual limit on quotations.
    3. The file stays in the owner's folder of specifications, which the repository ignores, and it is never given to anyone.
    4. No feedback is sent to AMD.
- **What the agreement covers,** as two AI sessions read it, which is not legal advice: reading for design is allowed; copying the document, sharing it and removing its notices are not; publishing code written from it under the project's licence is not addressed.
- **Two questions you may put to the attorney:** publishing code written from the specification under MIT OR Apache-2.0, and the agreement's clause on export. Whether to ask them, and any cost, are yours.
- **Done at once:** three passages in the repository that quoted the specification were put in the project's own words (pull request 270, merged on 2026-12-05). The event names in `amdvi.rs` come next, as a task of their own (TASKS item 273). The report you signed on the IOMMU comparison is not changed.
- **Performance cost** (ADR-0018 V3): none, by construction. It is a rule of reading.
- **Checked against:** `CLAUDE.md` 7.10 §3, §4, §16, §17 and §79; items 91 to 97 and 440. The check was made by the coordinating session, which read the question and your answer in the Founder session's record. The answer is yours, quoted word for word; no person has reviewed this entry.
- **Where it is written:** this sheet; the entry on the IVRS and AMD-Vi encodings in `docs/engineering/SOURCE_PROVENANCE.md`; and the list of items without rows in `docs/requirements/README.md`.

### An application to register the name ARNAVA (item 475): your words, 2026-12-05

You told the Founder session in person: "Arnava, Trademark is reviewed and asked for confirmation, I confirmed to attorney." A few minutes later you told the CEO session: "I was told, Arnava trademark availability will be checked and will be informed now I was asked to review and confirm Arnava trademark registration and made the payment also 4,700 INR" Then, to the CEO session again: "It was class 42, not class 9" About an hour later you told the Founder session: "attorney checking under class 9 also"

| # | Question | Answer |
|---|---|---|
| 475, answered | Where does the name ARNAVA stand? | **You reviewed and confirmed an application to register it in class 42, and paid ₹4,700.** The attorney is checking whether the name is available in class 9 as well as class 42. The report has not come yet |

- **What your words show:** you reviewed and confirmed an application to register the mark ARNAVA in class 42, and paid ₹4,700 in person. You were told that its availability will be checked and that you will be told the result. The application's list of services, as you pasted it to the Founder session the same day, names research and scientific services only. These are: advice on scientific and technological research; computer and software research, including research and development of software; research in physics, astronomy, chemistry, energy and building; laboratory analysis and scientific reports; and scientific and technological design. It does not name an operating system, the design of software, programming, or software as a service. Whether the list covers Arnava's own software is for the attorney to say. Class 9, which covers software as goods, is not in the application. Your last message shows that the attorney's check of availability covers class 9 as well.
- **What they do not show:** that the attorney has reported on the name's availability in either class, that the application has been filed, or any application in class 9. There is no application number yet. The records do not call the mark cleared, filed or registered.
- **A reading corrected before this entry merged:** the Founder session first took your first message for the attorney's review of the name. Your second message showed otherwise, and the Founder session corrected it the same day.
- **Money:** ₹4,700 for an application to register ARNAVA in class 42, paid by you in person on 2026-12-05. The applicant is not named here.
- **What it changes,** as the Founder session set it on the same day (item 440):
    1. **The repository's address (item 470, TASKS item 263):** you gave the go: to "Rename the repository to vighnesha-os/arnava once batch 18's second part has merged?" you answered "Yes, then". The Founder session has since asked you whether the rename waits for the attorney's result on availability, or goes ahead after that merge. TASKS item 263 is held until you answer.
    2. **The files and identifiers (item 432):** unchanged. They wait for the attorney's answer and your word, and run no earlier than the usage week that begins on 2026-12-09 at 16:00 UTC, after the alpha's next file and its QA. Origin and ORIGINS are both old names, with item 424's exceptions and item 435's spellings. The contract and the text of `CLAUDE.md` 7.11 go to the Founder session, which checks them and then puts both to you with its recommendation, as item 432 has it. Nothing runs before you accept them, and TASKS item 215's tool is pointed at the new name only after that.
    3. **The alpha's next file no longer waits for the rename.** If the repository has not moved when the file is ready, the file is made anyway: its addresses are GitHub's, which forward after a rename. Item 470 still puts the rename before the alpha is announced.
- **Performance cost** (ADR-0018 V3): none, by construction. It is a decision of naming.
- **Checked against:** `CLAUDE.md` 7.10 §1 ("Reserve the owner's decisions"), §76 and §79; items 432, 435, 440, 449 and 470. The check was made by the coordinating session, which read your four messages and the list of services you pasted in the Founder session's and the CEO session's records, and your answer to the rename's question in the Founder session's record. The words are yours, quoted word for word; no person has reviewed this entry.
- **Where it is written:** this sheet, with dated notes in item 432's and item 470's rows; TASKS items 215 and 263, and the "Waiting on the owner" table's row 77; and the list of items without rows in `docs/requirements/README.md`.

### The framebuffer mapped write-combining (item 476): decided by the Founder session, 2026-12-05

The R&D Lead tried, on a branch of its own, mapping the framebuffer write-combining where it had been uncached. The Founder session decided on your behalf (item 440) that it goes into production, and the coordinating session put the question for the ADR changes it needs.

| # | Question | Answer |
|---|---|---|
| 476, answered | Map the framebuffer write-combining in production, with the changes to ADR-0021, ADR-0005 Amendment 12, ADR-0013 and the cost rows CL14 and CL65? | **"yes, with W1 to W7"**: the Founder session's seven conditions. A text that goes beyond them comes back as a new question (items 479 and 480) |

- **The evidence it rested on,** all `virt`, GitHub's runners, never hardware: on AMD guests (Zen 3 and Zen 4) a console line fell from about 5 ms to 0.2 ms, and a hand-over's clear or a frame from about 100 ms to under 1 ms; whole boots fell from 43 s to 38 s; on the Intel guest nothing changed, because nothing was slow there; every proof passed in six KVM jobs and one TCG job. QEMU's software processor does not model memory types, so it shows nothing about write-combining either way. One correction went with it: the R&D branch's package run on GitHub's Mac (47499127360) failed on "wait timing", the busy-host case that became TASKS item 278, not a fault of write-combining.
- **The seven conditions (W1 to W7):**
    1. An explicit SFENCE where a processor that held the framebuffer gives it back, rather than relying on a reading of the SDM about draining write-combining buffers.
    2. Each application processor writes its PAT before it loads the kernel's tables, and `check_pat` keeps requiring entry 1 to be write-combining on every processor.
    3. One fence after a whole clear, not one after each piece.
    4. Every writer fences before it releases the console's lock, before a hand-over and before a halt, held by a gate or a proof; a plant without the fence, and one without the PAT entry, must fail, and the plants must compile.
    5. The firmware's MTRR type for the framebuffer's range is read, the effective type worked out from the vendors' tables and printed, and nothing claimed for hardware.
    6. ADR-0021's cost and G1, ADR-0005 Amendment 12, the PAT rule, ADR-0013's text and control, and CL65 change together, each figure labelled "virt, GitHub's runner" with its processor.
    7. An independent AI review of the PAT, paging and fence code, recorded as such: no person has reviewed it.
- **Rulings that came with it,** agreed by the Founder session the same day: the PAT rule lives in ADR-0021 Amendment 1, worded for every processor (entry 1 is write-combining, entries 0 and 3 keep their types, `check_pat` enforces it), so that a later user such as a GPU aperture can cite it; ADR-0005 Amendment 12 gets a dated note rather than a new amendment; CL14 changes with CL65; and the R&D Lead's two reports go to `docs/research/` with their CI run numbers and no local paths.
- **Built** by TASKS item 274, in batch 19 (pull request 274, merged 2026-12-06), after three rounds of independent AI review.
- **Performance cost** (ADR-0018 V3): ADR-0021 Amendment 1's. Its write-combining figures are owed from batch 19's CI run (item 479, term 5).
- **Checked against:** `CLAUDE.md` 7.10 §14, §52, §53 and §72; ADR-0021, ADR-0005 Amendment 12 and ADR-0013; items 440 and 446. The check was made by the coordinating session and the Founder session. No person has reviewed it.
- **Where it is written:** this sheet; ADR-0021 Amendment 1 and its row A21-Am1 in `docs/requirements/adr-0021.md`; ADR-0005 Amendment 12's note of 2026-12-06; ADR-0013; TASKS item 274; the cost rows CL14 and CL65.

### A host finding on GitHub's Mac waived for one merge (item 477): decided by the Founder session, 2026-12-06

Batch 18's second part (pull request 271) was ready, and its package test failed on GitHub's Mac on "wait timing" alone. The Founder session decided on your behalf (item 440).

| # | Question | Answer |
|---|---|---|
| 477, answered | May pull request 271 merge while the package's test on GitHub's Mac fails "wait timing"? | **Yes, as a known host finding (TASKS item 278), under five conditions.** The merge word came separately, after the Founder session read the runs at the exact head |

- **What was seen:** the same check failed the same way in three of the last four macOS package runs, on one runner image and one QEMU: all four APIC-timer runs late under a hypervisor, a scheduler run "stalled, run again", then lost ticks in wait timing's last run. Windows and both Linux package jobs were green. A rerun of `main`'s own macOS job (run 47474111909, `136db4c2`) then failed the same way, so the failure comes from GitHub's arm64 Mac host and is on `main`'s code too.
- **The conditions:**
    1. The waiver covers only the macOS job's "wait timing", in the form seen. Any other macOS failure blocks the merge, and Windows and both Linux package jobs must be green at the same head.
    2. The x86-64 run at the head is fully green (it was: run 47585288529, 36 jobs).
    3. The merge request says that the package's own macOS hash is not shown at that head, and that evidence across hosts for macOS rests on `images-on-macos` until TASKS item 278 lands.
    4. TASKS item 278 goes first in batch 19, and no tester receives the alpha's next file before it lands. Its contract comes to the Founder session before any code, tells a slow host from real lost ticks, keeps a control where real lost ticks fail, and never passes wait timing because the host was slow.
    5. TASKS item 278 has an owner other than lane A, which stays on TASKS item 274. The Founder session named the keeper.
- **Done:** pull request 271 merged at `357531cb` on 2026-12-06, at the head the word named, with a comment carrying condition 3's points before the merge.
- **Its cost:** one merge with a red job, named. **The alternative** was to hold the batch until TASKS item 278 was built on it, with the alpha's next file and batch 19 waiting.
- **Performance cost** (ADR-0018 V3): none, by construction. It is a rule of merging.
- **Checked against:** `CLAUDE.md` 7.10 §1 ("Report verified completion"), §72, §74 and §76; items 430 and 440. The check was made by the coordinating session and the Founder session. No person has reviewed it.
- **Where it is written:** this sheet; TASKS item 278; pull request 271's comment; and the list of items without rows in `docs/requirements/README.md`.

### "Not measured", never a pass (item 478): decided by the Founder session, 2026-12-06

The coordinating session put TASKS item 278's contract, revision 2, and later two points of the tester's words. The Founder session decided both on your behalf (item 440).

| # | Question | Answer |
|---|---|---|
| 478, answered | May the keeper build TASKS item 278 by its contract, revision 2? And may the first page's legend explain the `?` mark, and step 3 of the testers' guide say what it means? | **Yes, with amendments A to C; and yes to both points** |

- **What the contract holds:** "could not measure" is possible only where the processor reports a hypervisor (CPUID leaf 1, ECX bit 31, TASKS item 266's gate) and the boot shows its own sign of a slow host; anywhere else a run disturbed to the end fails, as before. No bound of wait timing is loosened. The gating boots still require a pass, and only the package's test accepts the words. Controls show real lateness and interrupts held off on a quiet host still failing.
- **The amendments:**
    - **A. The tester's words** do not say "not a failure of Arnava", which nobody can know of a check that was not measured. They say that the check could not be measured because the computer was too busy at the time, that it is not counted as passed, and that running the alpha again on an idle computer may measure it.
    - **B. Visibility:** the package's test prints "not measured: wait timing" in its job's summary; every batch merge request names each host that gave it; and the same host at three batch heads in a row comes back to the Founder session.
    - **C.** TASKS item 278's entry says that `main`'s second attempt passed and hid the first, and that a rerun's green is never evidence.
- **The two points:** the first page's legend gains the row "A ? means not measured: see the result." (the Founder session's first choice, one longer row, was to be used only if it fit the screen's width); and step 3 of `docs/ALPHA_TEST_GUIDE.md` says what a question mark means, in the keeper's sentence.
- **Built** by TASKS item 278, in batch 19 (pull request 274, merged 2026-12-06). No host gave "not measured" at batch 19's head.
- **Performance cost** (ADR-0018 V3): none on any path the kernel runs after its proofs. A boot on a slow host keeps measuring as it did, and its verdict names the check.
- **Checked against:** `CLAUDE.md` 7.10 §1 (truthful claims), §68, §72 and §76; ADR-0013; items 440, 471 and 472. The check was made by the coordinating session and the Founder session. No person has reviewed it.
- **Where it is written:** this sheet; TASKS item 278; `docs/design/ALPHA_SCREENS.md`; `docs/ALPHA_TEST_GUIDE.md`; and the list of items without rows in `docs/requirements/README.md`.

### ADR-0021 Amendment 1's texts accepted (item 479): decided by the Founder session, 2026-12-06

Lane A brought the revised texts of ADR-0021 Amendment 1 for TASKS item 274, which went beyond item 476's seven conditions in places. By item 476's own rule they came back as a question, and the Founder session decided it on your behalf (item 440).

| # | Question | Answer |
|---|---|---|
| 479, answered | Do TASKS item 274's revised texts land as ADR-0021 Amendment 1? | **Yes, under item 476, on six terms** |

- **The six terms:**
    1. **The PAT value in each start-up slot's data page,** written by the trampoline before paging, is accepted on its merits, though it crosses the stop line set at the slots' layout: it is the review's own smallest fix, and the only route that keeps AMD's rule that every processor's PAT is the same (APM Vol. 2 §7.8.6) as written. The slots' number, places and pages are unchanged, and so is ADR-0004 H1.
    2. **An independent AI review** of the change, by a subagent that wrote none of it, before it lands: the trampoline's write and the slot's word (a late processor on a retired slot included), the take-back's request and fence on every online processor, and the fence gate.
    3. **`boot-late-ap` passes** with the PAT value, and `check_pat` covers every processor that comes online late.
    4. **PAT entries 2 and 4 to 7** stay as the firmware left them, for the recorded reason: every processor takes the boot processor's whole value, so they stay identical.
    5. **The figures:** the amendment lands Accepted with its figures marked "owed". The write-combining figures from the batch head's CI run come in a records pull request under item 430 after the merge, citing the run's id. That run is 47693779102; the figures are still owed.
    6. **A large page over mixed MTRR types** (Intel SDM Vol. 3A §14.11.9) gets a tracked entry, not only a sentence: TASKS item 279.
- **Later rulings on the same piece,** under this item, the same day: on AMD, the reason the TLBs hold nothing stale is the instructions that flush them on a processor's way into paging, beside Intel's INIT; a processor whose PAT is not the kernel's after its write is stopped before it comes online and named in the PAT proof's failure, never shown only as fewer processors; only refusals for the PAT count there, and every other refusal keeps TASKS item 250's handling; the fence gate refuses `mem::forget` of the drawing guard; and the refused processor's line names the missing entry when the boot processor's own value lacks it.
- **Built** by TASKS item 274, in batch 19 (pull request 274, merged 2026-12-06).
- **Performance cost** (ADR-0018 V3): ADR-0021 Amendment 1's; figures owed (term 5).
- **Checked against:** `CLAUDE.md` 7.10 §1 ("Review sensitive boundaries independently"), §14, §24 and §72; ADR-0004 H1, ADR-0008 C7, ADR-0021; items 440 and 476. The check was made by the coordinating session and the Founder session. No person has reviewed it.
- **Where it is written:** this sheet; ADR-0021 Amendment 1 and its row A21-Am1; ADR-0008 C7's note; TASKS items 274 and 279; `docs/hardware/FIRST_BOOT_CHECKLIST.md`.

### The framebuffer's pages claimed against a second mapping (item 480): decided by the Founder session, 2026-12-06

TASKS item 274's third review found that the kernel now claims the framebuffer's pages, so `map_mmio` refuses any range over them. The coordinating session asked whether a dated note in ADR-0021 should say so, since it binds a later display driver. The Founder session decided it on your behalf (item 440).

| # | Question | Answer |
|---|---|---|
| 480, answered | Does ADR-0021 gain a dated note after Amendment 1, leaving its accepted words as they are, on the claim of the framebuffer's pages? | **Yes, with one change of wording** |

- **What the note says:** the kernel claims the framebuffer's pages when it installs its address space, so `map_mmio` refuses any range over them. A second, uncached mapping would give write-combining pages two memory types. Intel does not support that and says the result can be undefined (SDM Vol. 3A §14.12.4); AMD's manual forbids only mixing cacheable and uncacheable types on one page, and counts both write-combining and uncached as uncacheable (APM Vol. 2 §7.8.7). On both, writes through a second mapping would fall outside any drawing, so no fence would bound them. A display driver that maps a range over those pages needs the rule changed first, by a decision of its own.
- **How it was settled:** the Founder session's first text left the manual's section to be filled from the review. The review cited none for this case, so the coordinating session read both manuals that day, in memory, and found the vendors differ; the note states both. The Founder session's one change: it is Intel that declines to support the practice, not its manual.
- **Why it rode with the code:** the claim exists only once TASKS item 274's code is in. On `main` alone the note would describe something `main` did not do. It landed in batch 19 (pull request 274, merged 2026-12-06).
- **Performance cost** (ADR-0018 V3): none, by construction. The claim is made once, at boot.
- **Checked against:** `CLAUDE.md` 7.10 §1 (truthful claims), §52 and §55; ADR-0021 Amendment 1; items 440 and 476. Both manuals were read on 2026-12-06 and are paraphrased, not quoted. The check was made by the coordinating session and the Founder session. No person has reviewed it.
- **Where it is written:** this sheet; ADR-0021's note of 2026-12-06 after Amendment 1, and its row A21-Am1; TASKS item 274.

### An IPI sent only after the stores it announces (item 481): decided by the Founder session, 2026-12-06

TASKS item 276's independent AI review noticed that the kernel writes the x2APIC's interrupt command register with a bare WRMSR. The coordinating session numbered it TASKS item 281 and asked when it should be done. The Founder session decided on your behalf (item 440).

| # | Question | Answer |
|---|---|---|
| 481, answered | May TASKS item 281 go to lane A right after TASKS item 276's review round, before TASKS item 272? | **Yes, with three additions** |

- **Why first:** a possible silent gap in ordering on the TLB shootdown's path weighs more than a gap the boot's verdict already reports, and the alpha's own virtual machines are where it would bite. Step 1 was a read: had the manuals not allowed the reordering, the task would have ended with a ledger entry and no code. Both manuals allow it.
- **The additions:**
    1. A gate holds that nothing but `send_ipi` writes the x2APIC's interrupt command register (MSR 830H), with a second planted control: a bare write to it elsewhere, which the gate must catch.
    2. One sequence on both vendors, MFENCE then LFENCE before the write, unless AMD's manual plainly asks for something else; the fence stays even where AMD needs none, and the cost row CL70 goes in.
    3. Any path through the older, memory-mapped interface is read as well. The kernel has none.
- **Built** on lane A's branch and cleared by the coordinating session on 2026-12-06, after one independent AI review; it lands in batch 20 and was not on `main` when this entry was written.
- **Performance cost** (ADR-0018 V3): CL70, an MFENCE and an LFENCE before each IPI, unmeasured and owed. It comes with the code.
- **Checked against:** `CLAUDE.md` 7.10 §2 (P0), §24 and §58; ADR-0008 C7; the research ledger's entry on the APIC timer's period (Intel SDM Vol. 3A §13.12.3; AMD APM Vol. 2 §16.11.2); item 440. The check was made by the coordinating session and the Founder session. No person has reviewed it.
- **Where it is written:** this sheet; TASKS item 281 and ADR-0008's note of 2026-12-06, which come with the code; and the list of items without rows in `docs/requirements/README.md`.

### Transient Scheduler Attacks on AMD's processors (item 482): decided by the Founder session, 2026-12-06

AMD published on 2026-11-10 that Zen 5 processors are affected by Transient Scheduler Attacks, with an update of its guidance for operating systems. Lane A wrote ADR-0017 Amendment 3 from the Chief Researcher's ledger and the guidance's local copy, and the coordinating session put it. The Founder session decided it on your behalf (item 440).

| # | Question | Answer |
|---|---|---|
| 482, answered | Accept ADR-0017 Amendment 3 as lane A wrote it, with the recommended answer to each of its three questions? | **Yes, with the coordinating session's three changes and conditions D to G** |

- **What it decides:** the kernel reads AMD's four bits for the attacks from the CPUID leaf it already keeps and prints one line for each processor. Where an AMD processor of family 19h or later needs it, a VERW at ring 0 runs before every return to ring 3, at the end of every NMI and machine check, and before every halt. Without the bit that says VERW clears the processor's buffers, VERW still runs, but the boot says the attacks are not mitigated and the speculation proof fails. It never says "protected".
- **The three questions:** accept points 1 to 9 (yes); run VERW even without that bit and fail the proof (yes, as written: family 19h never sets the bit, even with its microcode updated); VERW before the return from an NMI or a machine check, which AMD does not ask for (yes).
- **The coordinating session's changes:** a quoted phrase put in plain words; the cost row numbered CL71; and two rules for the build (VERW changes a flag, so its assembly never says it keeps the flags, item 110; and the exit reads its decision with no second instruction slipping in).
- **Conditions D to G:**
    - **D.** STI's interrupt shadow covers only the next instruction, so the VERW comes before the STI, with interrupts off until the halt: `cli; verw; sti; hlt`; `halt()` becomes `cli; verw; hlt`; the gate holds each STI next to its HLT, with a control.
    - **E.** At the exit only SWAPGS may stand between the VERW and the IRETQ; nothing is read below the stack pointer; the decision is a per-processor or a single system-wide word, the build's choice recorded; the gate lists the instructions exactly.
    - **F.** The alpha's page treats the failure as expected only under a hypervisor whose host does not pass the bit, never without one, and names the remedy there. The check, the count and the verdict do not change.
    - **G.** Family 19h is outside the declared scope (ADR-0009 Amendment 1), bench only, and named so in the threat model; any later way back to ring 3 is held to the gate when it is built; the start-up page's park loop takes its VERW with a selector of the GDT it holds.
- **What the Founder session checked:** the local copy of AMD's guidance, read in memory, agrees with the text on the bits and their places, on VERW clearing only at ring 0, on the places it is needed, on family 19h never setting the bit, and on VERW as the only mitigation. The speculation proof already fails as "expected here" under KVM, so this adds no red job in CI.
- **Status:** the amendment's text lands with this sheet's entry. The code is TASKS item 272, lane A's, in its review round and not on `main` when this entry was written.
- **Performance cost** (ADR-0018 V3): CL71, unmeasured and owed.
- **Checked against:** `CLAUDE.md` 7.10 §2 (P0), §3, §17, §24 and §58; ADR-0009 Amendment 1, ADR-0013, ADR-0017; items 110, 440 and 474's rule on quoting AMD's documents. The check was made by the coordinating session and the Founder session. No person has reviewed it.
- **Where it is written:** this sheet; ADR-0017 Amendment 3 and its row A17-Am3 in `docs/requirements/adr-0017.md`; the cost row CL71; the Chief Researcher's ledger `docs/research/2026-12-05-amd-sb-3055-tsa.md`; TASKS item 272, which comes with the code.

### The repository's rename waits for the attorney's result (item 483): your answer, 2026-12-07

The Founder session asked you in person, at about 02:23 UTC on 2026-12-07: "Should the repository rename wait for the trademark attorney's result?"

| # | Question | Answer |
|---|---|---|
| 483, answered | Should the repository rename wait for the trademark attorney's result? | **"Yes, wait"** |

- **What it settles:** TASKS item 263 was held until you said whether the rename waits for the attorney's result on the name's availability (item 475). It now waits for that result. On the day it still needs your go, since the rename is a setting of your account. If the attorney says no, the name is looked at again and nothing is renamed (item 470).
- **What it does not change:** item 432, the files and identifiers, still waits for the attorney's answer and your word, and runs no earlier than the usage week that begins on 2026-12-09 at 16:00 UTC. The rename still comes before the developer alpha is announced. No session renames anything.
- **Performance cost** (ADR-0018 V3): none, by construction. It is a decision of naming.
- **Checked against:** `CLAUDE.md` 7.10 §1 ("Reserve the owner's decisions"), §76 and §79; items 432, 440, 470 and 475. The coordinating session wrote this entry from the Founder session's report of your question and your answer, quoted word for word in it, and the Founder session confirmed both from its own record. The answer is yours, quoted word for word; no person has reviewed this entry.
- **Where it is written:** this sheet, with a dated note in item 470's row; TASKS item 263, and the "Waiting on the owner" table's row 77; and the list of items without rows in `docs/requirements/README.md`.

### No task is stopped in the middle by the usage limit (item 484): your words, 2026-12-07

You told the Founder session in person, at about 03:40 UTC on 2026-12-07:

> "No need to save usage, use wisely, what I meant is no task or session shouldn't be interrupted in middle due to usage, that is why I asked for usage limits, if we can use 100% usage in 3 days in a week of weekly limit that is fine. but task should not go out 100% usage limit to be stopped in middle"

| # | What | Answer |
|---|---|---|
| 484, answered | How should the sessions use each week's usage? | **Your words above.** The Founder session made them a rule the same day, under item 440 |

- **What it means:** pace does not matter, and the whole weekly limit may be used early. The one rule is that no task or session is stopped in the middle by the limit.
- **The rule** (the Founder session, under item 440): before each step, a session reads the weekly and the 5-hour figures.
  - **Below 80%:** a new task may start.
  - **From 80% to 88%:** no new task starts. A task in flight goes on only if it can finish; otherwise it stops at a clean point.
  - **At 88% or more:** no new step starts. Steps in flight finish, and each session stops at a clean point.
  - **In the 5-hour window,** the same figures mean a pause until that window resets, not a stop.
  - **Above 80%,** at most three sessions run at once. With six running, the weekly figure once moved about 5 points in half an hour (2026-12-03), so the room above 88% has to cover every step in flight.
  - **A clean point before every long run:** a local commit, or the hand-over file written, before any build, boot matrix or wait for CI.
- **What it withdraws:** the daily ceilings the Founder session had set for this week, and its cap of three sessions at any figure.
- **What it does not change:** extra usage is never used without your word; at most four lanes and one keeper, and the machine's turn in rule 6's order (item 442).
- **Performance cost** (ADR-0018 V3): none, by construction. It is a rule of working.
- **Checked against:** `CLAUDE.md` 7.10 §1 ("Coordinate bounded work"), §79, and §80 ("Do not assume unlimited execution, token availability or background activity", "Do not silently incur external expenses"); items 440 and 442. The coordinating session wrote this entry from the Founder session's message, which quotes your words word for word, and the Founder session confirmed them from its own record. The words are yours, quoted word for word; no person has reviewed this entry.
- **Where it is written:** this sheet; `docs/engineering/CONTEXT_PROTOCOL.md` §2, the paragraph on the week; and the list of items without rows in `docs/requirements/README.md`.

### An AI review in Anthropic's cloud for sensitive batches, on its free runs only (items 485 and 486): your words, 2026-12-07

You told the Founder session in person on 2026-12-07, first:

> "there is ultrareview option check that instead of Human review i prefer this, But check how many times we can use this in a month, what do you think?"

To its question "Record ultrareview as the review for sensitive batches, with a person still signing §3's check?" you answered "Yes, record it". You then said "Use 3 free runs, every month that would be good." The Founder session told you that the free runs are given once and never renewed, and asked whether, from January, three runs a month might be paid from your usage credits. You answered "Free runs only".

| # | Question | Answer |
|---|---|---|
| 485, answered | Record ultrareview as the review for sensitive batches, with a person still signing §3's check? | **"Yes, record it"** |
| 486, answered | May ultrareview's runs be paid from your usage credits once the free ones are used? | **"Free runs only"** |

- **What ultrareview is,** from Anthropic's documentation, which the Founder session read on 2026-12-07: a review of a pull request by several AI agents in Anthropic's cloud. Only you can start one, by typing `/code-review ultra <PR number>`; no session can. The free runs are three, given once and never renewed. A change may hold at most 500 files and 8,000 changed lines. Nothing is posted to the pull request, and `--post` is not used.
- **No paid runs (item 486).** Usage credits are never spent on it. Changing that is your decision again, in person.
- **Which batches are sensitive:** those that touch a file allowed `unsafe`, any assembly, the system-call, IPC or capability paths, cryptography, the loader and the boot's chain of trust, speculation hardening, or the IOMMU and DMA. The coordinating session's merge request says so.
- **Which ones the free runs look at:** item 487, below, decides this. One run goes on the root of trust and two are kept in reserve. That replaces the Founder session's first plan: PR 282 first, then `security/crypto` alone, then a third. Once the runs are used, sensitive batches have their own tasks' AI reviews alone, and their records say so.
- **The merge does not wait for it.** If you are there when the merge request comes, the run comes before the merge word; otherwise it runs on the merged pull request. Each finding is checked first, then becomes a TASKS item with its severity, an owner and a regression check.
- **How it is recorded:** "AI review (ultrareview), started by the owner, <date>, <n> findings", in the task's review record and in `SOURCE_PROVENANCE.md`. It is never called a human review, and `CLAUDE.md` §1's "say so when no person has" stands.
- **What it does not change:** a person still signs `CLAUDE.md` §3's similarity check before the first driver written from notes on Linux is published (decision item 121). Every task keeps its own independent AI review.
- **Performance cost** (ADR-0018 V3): none, by construction. It is a rule of review.
- **Checked against:** `CLAUDE.md` 7.10 §1 ("Review sensitive boundaries independently"; "Reserve the owner's decisions": external spending), §3, §80 ("Do not silently incur external expenses"); items 121, 440 and 484. The coordinating session wrote this entry from the Founder session's messages, which quote your words; it has not read them where you gave them. The words are yours, quoted word for word; no person has reviewed this entry.
- **Where it is written:** this sheet; `docs/engineering/CONTEXT_PROTOCOL.md` §3, point 6; and the list of items without rows in `docs/requirements/README.md`.

### One ultrareview run on the root of trust, two kept, and the rest read by the project's own sessions (item 487): your words, 2026-12-07

You told the Founder session in person on 2026-12-07:

> "Then review entire code base and designs, documentation and entire repository under 1 ultrareview, keep two for safe side. what do you think?"

The Founder session told you that one run reads at most 500 files and 8,000 changed lines, and `main` holds about 535,000 lines, so no single run can read the whole repository. It asked: "Use the one ultrareview on the signature-checking code, and our sessions for the rest?" You answered "Yes, both".

| # | Question | Answer |
|---|---|---|
| 487, answered | Use the one ultrareview on the signature-checking code, and our sessions for the rest? | **"Yes, both"** |

- **The one run: the root of trust.** It covers three parts, 32 files and 7,830 lines:
  - `security/crypto/src`, 28 files;
  - the ONBF verifier's source, `runtime/onbf/verify/src`, 3 files;
  - the loader's `boot/uefi/src/trust.rs`.

  The Founder session made draft PR 287 to carry them. It is never merged, and it carries `[skip ci]`. Its base is `main` at `2643bb5a` without those files; its head is `main`'s tree. You start the run, and the Founder session checks each finding before it becomes a TASKS item.
- **Two runs kept** in reserve. They are used as items 485 and 486 say, on the free runs only.
- **The rest of the repository** is read by the project's own AI sessions in TASKS item 287:
  - its code in five areas, at one pinned commit;
  - its designs and documents against the code.

  Each finding is checked by a second reader before it gets a number. The coordinating session wrote that task's contract, the Founder session approves it, and the Founder session starts its sessions on 2026-12-09 or later. Its records say that AI sessions did the review and that no person reviewed it.
- **What it changes:** items 485 and 486's plan for the free runs, as their entry above now says. Nothing else in them.
- **The run, 2026-12-07:** AI review (ultrareview), started by the owner, 2026-12-07, 1 finding (nit). The Founder session confirmed the finding and gave it no task of its own. The files are ONBF crates, so under TASKS item 287's condition C1 the finding's text is kept outside the repository until every clean-room task has ended. The Founder session closed draft PR 287 and kept both review branches. Two free runs remain.
- **Performance cost** (ADR-0018 V3): none, by construction. It is a rule of review.
- **Checked against:**
  - `CLAUDE.md` 7.10 §1 ("Review sensitive boundaries independently"; "say so when no person has"), §3 and §80;
  - items 440, 484, 485 and 486.

  The coordinating session wrote this entry from the Founder session's messages, which quote your words; it has not read them where you gave them. The words are yours, quoted word for word; no person has reviewed this entry.
- **Where it is written:** this sheet; TASKS item 287; and the list of items without rows in `docs/requirements/README.md`.

### What comes after the alpha (items 488 to 495): decided by the Founder session under item 440, 2026-12-07

The Founder session ruled on the CTO session's page `docs/AFTER_THE_ALPHA.md` (TASKS item 260) as R260-1 to R260-8, numbered here as items 488 to 495. Each is "decided by the Founder session under item 440" (part 1: ADR acceptance and changes inside approved scope), except item 493's legal part, which item 440 part 4(b) keeps with you. You were told at the end of that turn, and you may overturn any of them.

| # | Question | Answer |
|---|---|---|
| 488, answered | Is the page the plan after the alpha? | **Yes,** with the changes in items 489 to 492. Its order stands: typed input, then text and simple controls, then an installer onto a virtual disk. Its sizes stay "estimate, not a promise". The page lands at the CTO session's blob `b0409f16`, after those changes |
| 489, answered | Who decides its three interfaces (key input and its right; text; storage and the right to format)? | You, **or the Founder session under item 440.** Each comes as an ADR or an amendment, through the coordinating session, numbered; you are told and may overturn it |
| 490, answered | Must typed input first build the SDK's diagnostics interface, as TASKS item 270's page says? | **No.** Nothing accepted says so. The key-input interface is a kernel interface reached through `origin.core` with a capability given at a program's start, as ADR-0021 G2 does for the display, so it does not overtake Diagnostics, which ADR-0011 N14 step 4 makes the first service domain (S4-5). If the key-input ADR makes input a service, S4-5 is built first, and S4-5 comes before the storage interface if that is a service. TASKS item 270's bullet is replaced by a link to the page and that sentence when 270 lands |
| 491, answered | What must the key-input ADR say? | PS/2 first, on QEMU's q35 machine. A key event carries the USB HID Usage Tables' keyboard-page usage ID, never a PS/2 scan code, with the layout applied above the driver. The ADR also says how the secure attention key is kept from every program, and the threats of the capability. virtio-input and a physical machine's keyboard are not now |
| 492, answered | One ADR for text and the first controls, with Arabic at M8? | **Yes.** Arabic and bidirectional text are designed in from the start (UAX #9, Arabic joining and shaping), even though they are built with M8. The font covers Arabic or the ADR names the one that will. Unicode's data and test files are recorded with their licence and revision. The checks by a person who reads Hindi and one who reads Telugu are a person's sign-off, which you arrange (item 440 part 4(c)) |
| 493, answered in part | What format is the system partition? | **Technical part, decided:** FAT16 from ECMA-107, short names only, for an installation medium and for task 6's first version on QEMU's virtual disk. Task 6's first test is whether QEMU's firmware starts from such a GPT disk; if not, task 6 stops and reports. Physical machines are decided later. **Legal part, yours:** whether to accept the agreement that opens Microsoft's "EFI FAT32 File System Specification" 1.03, after an attorney has read it. It is on your list in `TASKS.md`, "Waiting on the owner" |
| 494, answered | Are the page's tasks 6 and 7 accepted? | **Yes, as written.** Task 7 is always called an installer onto a virtual disk under QEMU, never "the installer" (CLAUDE.md §21) |
| 495, answered | What starts now? | **The key-input ADR draft, and only that.** It is ADR-0022; the coordinating session assigned it to the HCI Architect session. The Chief Security Architect session rules on its threats before it goes to the Founder session. The text ADR and the storage ADR follow, in that order; none of the page's seven tasks starts before its ADR is decided |

- **What no session does (item 493):** download, copy or read past the agreement of Microsoft's FAT32 specification, or accept the SD Association's terms, until your word.
- **Performance cost** (ADR-0018 V3): none, by construction. These are decisions of plan and scope; each ADR they call for states its own cost.
- **Checked against:** `CLAUDE.md` 7.10 §1 ("Reserve the owner's decisions"), §16, §21, §48, §51, §52 and §58; ADR-0011 N14 and Amendment 2; ADR-0021 G2; items 440, 457 and 484. The coordinating session wrote this entry from the Founder session's ruling file of 2026-12-07. No person has reviewed it.
- **Where it is written:** this sheet; TASKS items 260 and 270 and the owner's list in `docs/engineering/TASKS.md`; `docs/AFTER_THE_ALPHA.md`; and the list of items without rows in `docs/requirements/README.md`.

### "Not checked" for a network that is not QEMU's own, the tester's pages, and the roadmap's typed input and the words a start file may hold (items 496 to 500): decided by the Founder session under item 440, 2026-12-07

The Founder session decided these under item 440 (part 1: ADR acceptance and changes inside approved scope). You were told at the end of its turn, and you may overturn any of them.

| # | Question | Answer |
|---|---|---|
| 496, answered | Is ADR-0013 Amendment 5 accepted: a network card's proof that receives an OFFER or ACK that is not QEMU's own network's answers "not checked", never passed and never failed, while no OFFER in time stays failed? | **Yes, as the coordinating session proposed it, with three conditions.** N1: every boot of the default scenario (CI, `boot-test`, `boot-matrix`, `package-test`) must pass the proof, so "not checked" fails there, and a control plants a misread of the offered address in that scenario; only TASKS item 288's boot on 192.0.2.0/24 expects it. N2: the line names no address, mask, router or MAC that the peer sent. N3: on the tester's path it is named, never passed, and the result ends "Please report it." Also accepted: before the OFFER's check, the card sends only the DISCOVER and parses only DHCP |
| 497, answered | How do the tester's pages hold TASKS items 269, 282 and 288 in their 24 rows? | **The HCI Architect session's reading, whole.** On a last page past 24 rows, five things give way in order: the empty row before "The full record is in…", the rows under NOT MEASURED, the text under an expected failure, the text under another failure, and the names. The result, the marks, "Please report it" and "NEVER use this version for real data" never give way. The first page's "How long it takes depends on your computer." becomes "Its network check runs only on QEMU's own network." "Not checked" has words of its own, and its legend row becomes "A ? means not measured or not checked: see the result." A network that is not QEMU's own takes every "(expected here)" away, under TASKS item 253's rule |
| 498, answered | Does TASKS item 270's roadmap say that typed input first builds the SDK's diagnostics interface? | **No.** Section 3 item 3 keeps its three headings, links `docs/AFTER_THE_ALPHA.md`, and takes item 490's sentence in place of that line; TASKS item 260's note there is corrected in the same commit. It lands with TASKS item 270, after the records pull request that brings the page |
| 499, answered | May TASKS item 269's start files hold "wrong" in its refused timer's lines, which the no-calming-words test of 2026-12-04 refuses? | **Yes, in three lines only:** the quote of the kernel's failure line and the two condition lines in `start.sh` and `start.cmd`, each matched as a whole line by its exact text, with a comment saying why. A control puts the same word on another line, and the test must fail. Row 2 is reworded with no word of the list, with no exception |
| 500, answered | May TASKS item 282's results hold "expected here", which the same test refuses in a result that is no good one? | **Yes, in two exact mark forms only:** "(expected here)" and "(N of them expected here)", in a result or failure line of a result that ends "Please report it." Nowhere else, and never in prose. The test checks both the form and that ending, and a control puts the mark in a result without that ending, which must fail. 282's words stay |

- **Why items 499 and 500 keep the rule of 2026-12-04:** it exists so that nobody asked to report hears that nothing is wrong. A quoted failure word, a condition that prints nothing, and a mark on one failure inside a result that asks for a report tell nobody that. Every other use of a word of the list still fails.
- **Performance cost** (ADR-0018 V3): item 496's is a few comparisons once a boot (cost row CL72); items 497 to 500 have none, by construction.
- **Checked against:** `CLAUDE.md` 7.10 §1 ("Discover and report capabilities truthfully"; "Protect diagnostic data"), §52, §58, §61 and §72; ADR-0013 R3 and Amendment 4; items 278's rule (477, 478), 440, 472, 488 to 495; the Chief Security Architect's ruling R1 to R6. The coordinating session wrote this entry from the Founder session's messages of 2026-12-07. No person has reviewed it.
- **Where it is written:** this sheet; ADR-0013 Amendment 5 and its row A13-Am5 in `docs/requirements/adr-0013.md`; TASKS items 269, 282 and 288; `developer-tools/xtask/src/package_test.rs`'s test, when lane B builds items 499 and 500; `docs/design/ALPHA_SCREENS.md`; and the list of items without rows in `docs/requirements/README.md`.

### Typed input from the keyboard, ADR-0022 (items 501 to 510): items 501 to 509 decided by the Founder session under item 440, and item 510 by you, 2026-12-07

The Founder session decided items 501 to 509 under item 440 (part 1: ABI decisions and ADR acceptance). You were told at the end of its turn, and you may overturn any of them. Item 510 is a reading of a licence, close to item 440 part 4(b), so it was yours, and you answered it yourself the same day. The draft was written by the HCI Architect session and read by the coordinating session (P1 to P11) and the Chief Security Architect (KB1 to KB13 and three changes, confirmed at `be4ec5a4`).

| # | Question | Answer |
|---|---|---|
| 501, answered | Is typed input a kernel interface, reached through `origin.core` from a kernel object, with a right given at a program's start (ADR-0022 I1)? | **Yes.** It is not a service, so it does not overtake Diagnostics in ADR-0011 N14's order (item 490) |
| 502, answered | One holder at a time, and the keyboard follows the display until the compositor exists (I2)? | **Yes.** One keyboard object for each loan; the keys are taken back when the display's loan closes |
| 503, answered | The event, version 1: 16 bytes, the HID usage page and usage, the time in microseconds, for the holder alone (I3)? | **Yes** |
| 504, answered | Repeats as one kind of event: from the keyboard for PS/2, from the kernel for USB at M10 (I5)? | **Yes** |
| 505, answered | Is the secure attention key Control, Alt and Delete: a way out until the compositor, not a trusted path, with no first-party prompt for a secret before then (I4)? | **Yes.** The program escaped from is not lent the keyboard or the display again in that boot. How to send the chord on each host, a Mac keyboard included, is owed with K3 before any page mentions it (KB7) |
| 506, answered | One queue of 64 events, repeats dropped first, and an invariant that keeps room for every release (I7)? | **Yes** |
| 507, answered | At a loan's end, are the events still queued for it dropped or kept for the old holder (I2)? | **Dropped.** The old handle's read answers `loan_ended`. The HCI Architect, the coordinating session and the Chief Security Architect all recommended it |
| 508, answered | ADR-0005 Amendment 14: object type `keyboard` 8, start role `keyboard` 8, status `loan_ended` -15, `KEYBOARD_RIGHTS` = read and wait, and one step of `user-abi`? | **Yes.** Each is the next free value; they are checked again on every branch when K3 lands them |
| 509, answered | Does the controller translate, so that scan code set 1 arrives (I5)? | **Yes**, with the Pause fix (K1) |
| 510, answered by you | Is the USB-IF *HID Usage Tables* 1.7's notice read as allowing the code to hold the usage numbers it needs ("use as reasonably necessary to implement"), with no copy of the Tables in the repository? | **Yes.** Your own answer, given in person to the Founder session on 2026-12-07: "Yes, use them". The question you were shown: "May our code use USB-IF's published key numbers under their 'use to implement' licence?" You were told that nothing is accepted or signed either way, that the code holds only the usage numbers it needs, and that the repository keeps no copy of the Tables. TASKS item 289's K1 no longer waits on it |

- **Performance cost** (ADR-0018 V3): ADR-0022's, owed: budget B27 (100 µs at p99 from the interrupt to the holder's read, a hypothesis) and ledger row CL73.
- **Checked against:** `CLAUDE.md` 7.10 §1 (roles 14, 19, 61 and 65; "Deny by default"), §10, §42, §48, §52, §58; ADR-0005 and its Amendments 7, 12 and 13; ADR-0011 N14; ADR-0021; items 440 and 488 to 495. The coordinating session wrote this entry from the Founder session's messages of 2026-12-07, and item 510's answer from your own words in the Founder session's transcript. No person has reviewed it.
- **Where it is written:** this sheet; ADR-0022; ADR-0005 Amendment 14; the rows A22-I1 to A22-I7 and A05-Am14; `docs/ROADMAP.md`'s M8; TASKS item 289 in `docs/engineering/TASKS.md`; `docs/engineering/PERFORMANCE_BUDGETS.md` (B27, CL73).

### The router in "not checked"'s check (item 511): decided by the Founder session under item 440, 2026-12-07

Under `restrict=on`, the setting the tester's start line uses, QEMU's network offers no router. TASKS item 288's check, as ADR-0013 Amendment 5 first wrote it, required the router 10.0.2.2. So every tester's boot would have read "not checked", and N1 would have failed `package-test`. Lane A found this with QEMU's own packet dump. The Chief Security Architect changed its condition R1, and the Founder session accepted the change.

| # | Question | Answer |
|---|---|---|
| 511, answered | Does the check accept a router of 10.0.2.2 or none, with the ACK held to the OFFER the same way? | **Yes.** The router read from the OFFER and the ACK is 10.0.2.2 or none, as `dhcp::parse` reads it. Any other router ends the exchange. The address, mask and server identifier stay exact, and the ACK's must equal the OFFER's. R4 holds: the check is no boundary, and every unicast still goes only to 10.0.2.2. Amendment 5's sentence is corrected to match, and this correction lands before TASKS item 288's code |

- **Performance cost** (ADR-0018 V3): none, by construction. It is one comparison more in CL72's check, once a boot.
- **Checked against:** `CLAUDE.md` 7.10 §1 ("Discover and report capabilities truthfully"), §58; ADR-0013 Amendment 5 (item 496) and its conditions N1 to N3; the Chief Security Architect's conditions R1 to R6; RFC 2132 §3.5, the router option. The coordinating session wrote this entry from the Chief Security Architect's ruling and the Founder session's message of 2026-12-07. No person has reviewed it.
- **Where it is written:** this sheet; ADR-0013 Amendment 5; the row A13-Am5; TASKS item 288; `docs/engineering/SECURITY_FINDINGS.md` (SF-1).

### The fuzz findings' key, the page's note, and the names in cargo-vet's locks (items 512 to 514): decided by the Founder session under item 440, 2026-12-07

The Founder session decided all three under item 440. You were told at the end of its turns, and you may overturn any of them.

| # | Question | Answer |
|---|---|---|
| 512, answered | Who holds the private key that CI's fuzz findings are sealed to (TASKS item 290's FZ2)? | **You do.** Keys are yours (item 440 part 4(e)). No session makes, holds, sees or enters the private half; lane C commits only the public certificate you give it, once the Founder session has checked it against your fingerprint. **C1:** the key is made on your Mac with what is already installed; anything that would need a download comes to you first. **C2:** a decrypted finding is saved in a folder lane C names, inside `~/work/origin-os` but outside every tracked tree, and is never committed or posted until its fix lands; then it becomes a regression seed (TASKS item 285's S4). **C3:** a lost key is replaced by a new pair; a finding sealed to the old key is found again by rerunning its target, and stays open until then. You already have the steps, tried first with a throwaway key |
| 513, answered | On the alpha's first page, does the note "One X is expected in this row." stay once a check has ended not checked? | **No: it goes from every row then, and every X stays,** in the HCI Architect's words (a) to (c). Before that, the notes stand as they did. A note beside a result with no "(expected here)" mark would promise what the last page does not say; a note that vanishes is the smaller fault. TASKS item 282's test checks it on four machines, with a control |
| 514, answered | May `supply-chain/*/imports.lock` carry the imported audit sets' reviewer fields (`who`: a name, usually with an e-mail address) and crates.io publisher entries, as cargo-vet writes them (TASKS item 214's Q14)? | **Yes, scoped, with seven conditions.** Only in those files, only as cargo-vet writes them, never edited by hand (Q14-1). Copied nowhere else: records give set names and counts only (Q14-2). `supply-chain/NOTICE.md` says what the locks hold, under each set's licence, and that a named person may ask privately, through SECURITY.md's route, to be removed (Q14-3). You read each request; an accepted one is a reviewed PR that drops the person's audits or the whole set, and git history is not rewritten (Q14-4). CONTEXT_PROTOCOL §4 names this one exception (Q14-5). The identifier scan and the keeper's pre-push scan share one exception list, with a control (Q14-6). The coordinating session reads the first lock in full before it is committed (Q14-7). Item 422 (3) requires the lock, and the reviewers published these fields so that other projects would import them |

- **Performance cost** (ADR-0018 V3): none, by construction. Items 512 and 514 touch only CI and records; item 513 is one condition on the first page, once a boot.
- **Checked against:** `CLAUDE.md` 7.10 §1 ("Protect diagnostic data"; "Discover and report capabilities truthfully"), §4, §5, §6, §60 and §61; items 19, 422, 440, 472, 485 and 496; CONTEXT_PROTOCOL §4; SECURITY.md; the Chief Security Architect's rulings FS1 to FS8 and FR1 to FR4 on TASKS item 290. The coordinating session wrote this entry from the Founder session's messages and notes of 2026-12-07. No person has reviewed it.
- **Where it is written:** this sheet; TASKS items 214, 282 and 290; CONTEXT_PROTOCOL §4 (item 514); `supply-chain/NOTICE.md` when TASKS item 214 lands; `docs/design/ALPHA_SCREENS.md` (item 513); and the list of items without rows in `docs/requirements/README.md`.

### The name's application waits, and a second name goes to the attorney's search (item 515): your words, 2026-12-08

You told the Founder session in person on 2026-12-08: "Arnava not completed or moved forward with attorney I asked him to wait, I am thinking of using [a second name]". The Founder session asked: "Will you ask the attorney to search [the second name] in classes 9 and 42?"

| # | Question | Answer |
|---|---|---|
| 515, answered | Will you ask the attorney to search the second name in classes 9 and 42? | **"Yes, I'll ask him"** |

- **What it records:** ARNAVA has not been completed or moved forward with the attorney, and you asked the attorney to wait. A second name is to be searched in classes 9 and 42. The Founder session asked that the search cover operating-system software in class 9 and software design and development in class 42. The second name stays out of the repository until you say otherwise, as Arnava did until item 449.
- **What it does not change:** item 475 stands as written. What its ₹4,700 covered is open with you. Items 431, 435 and 449 stand until you choose. Nothing is renamed: TASKS item 263, item 432's renaming of files and identifiers, and TASKS item 215's tool stay held, and item 483's wait now covers whichever name the attorney's result supports. No new public text names either name. What is already public stays as it is: README's banner and the site from PR 131. No mark is called cleared, filed or registered, and no ® is used.
- **Performance cost** (ADR-0018 V3): none, by construction. It is a decision of naming.
- **Checked against:** `CLAUDE.md` 7.10 §1 ("Reserve the owner's decisions") and §76; items 431, 432, 435, 436, 440, 449, 470, 475 and 483. The coordinating session wrote this entry from the Founder session's report of your words, quoted word for word in it, with the second name left out. The words are yours, quoted word for word but for the second name; no person has reviewed this entry.
- **Where it is written:** this sheet, and the list of items without rows in `docs/requirements/README.md`.

### The TSA boot line under a hypervisor, and point 4 of ADR-0017 Amendment 3 (item 516): decided by the Founder session under item 440, 2026-12-08

The Chief Researcher's ledger of 2026-12-05 (§5 and §6) found two places where ADR-0017 Amendment 3 and the kernel's boot line said more than AMD's guidance does. First, point 4 said that without AMD's microcode VERW clears nothing. AMD says only that the mitigation needs the microcode first. Second, under a hypervisor, the line called family 1Ah without VERW_CLEAR "NOT mitigated". A guest cannot tell a host without the microcode from a hypervisor that hides the bit. Lane A wrote the new text under TASKS item 292, and the coordinating session recommended it as written. The Founder session decided it under item 440. You were told at the end of its turn, and you may overturn it.

| # | Question | Answer |
|---|---|---|
| 516, answered | Accept lane A's text for ADR-0017 Amendment 3's point 4: AMD's own claim in place of "clears nothing", the boot line's three cases, and the limit for family 1Ah outside AMD's model ranges? | **Yes, as written** |

- **What it decides:**
  - On AMD's family 1Ah, open to a variant and without VERW_CLEAR, under a hypervisor: the boot line says the mitigation cannot be confirmed, as the hypervisor may hide the bit, and that if the host lacks AMD's microcode, the remedy is the host's.
  - Bare metal keeps "not mitigated" with its remedy, and family 19h keeps condition G's text.
  - Only the words change. VERW, the system-wide word, the verdict and the proof are as item 482 decided.
  - The limit is written in by name: a family-1Ah processor outside AMD's ranges that reports none of the bits gets VERW and a wrong verdict, which costs time and not protection.
- **Tester words:** none. The line reaches the serial log only, not the alpha's page or START-HERE. If either ever shows it, its words come to the Founder session first (item 472).
- **Performance cost** (ADR-0018 V3): none, by construction. One more bit in each processor's record, written once at boot.
- **Checked against:**
  - `CLAUDE.md` 7.10 §1 ("Discover and report capabilities truthfully"; "Require evidence for accuracy"), §24 and §58;
  - ADR-0017 Amendment 3 and item 482's conditions F and G;
  - the Chief Researcher's ledger, §4 to §6, at `c28fd72f`, which was read for it, and no AMD document.

  Lane A wrote this entry from the coordinating session's message of 2026-12-08 reporting the Founder session's word. No person has reviewed it.
- **Where it is written:** this sheet; ADR-0017 Amendment 3's point 4 and its note; the row A17-Am3; TASKS item 292.

### Windows-built images may differ until Cargo changes (item 517): your words, 2026-12-09

The Founder session asked you in its chat on 2026-12-09, after TASKS item 294 named why a package built on Windows has other bytes: "Accept that Windows-built images may differ until Cargo changes?"

| # | Question | Answer |
|---|---|---|
| 517, answered | Accept that Windows-built images may differ until Cargo changes? | **"Yes, accept the limit"** |

- **What it records:** TASKS item 32's scope, the same bytes whatever machine builds the images, narrows to Linux and macOS hosts.
  - Windows hosts are outside it until a §15 toolchain upgrade shows that Cargo has changed. Cargo 0.101.0 hashes each path package's folder, relative to the workspace, as text with the host's separator, into the `-C metadata` it passes to the compiler (TASKS item 294).
  - Release and tester images are built on Linux. A package built on Windows is for testing only, and nobody is given one.
  - The kernel's source paths, which a Windows host writes with `\` (TASKS item 294's first cause), are deferred with it. Both causes are fixed together when Cargo changes.
- **What it does not change:** item 32's approach; TASKS item 46's comparison of a Linux and a macOS host on every run; `package.yml`'s job that compares the hosts' packages. A report to Cargo upstream stays your choice, on your list at low priority, and no session posts one.
- **Performance cost** (ADR-0018 V3): none, by construction. It is a limit of scope, and nothing is built.
- **Checked against:** `CLAUDE.md` 7.10 §1 ("Reserve the owner's decisions"; "Report verified completion"), §4, §15 and §75; TASKS items 31, 32, 46 and 253; the Founder session's rulings of 2026-12-09. Lane C wrote this entry from the coordinating session's report of your words, which are quoted word for word. The words are yours, quoted word for word; no person has reviewed this entry.
- **Where it is written:** this sheet; TASKS items 32 and 294; SOURCE_PROVENANCE's entry for TASKS item 294; the scope changes in `docs/requirements/README.md`, and rows S75-05, S75-06 and S75-07.

### CPU accounting's 10% clause "not measured", let through by the package's test alone (item 518): decided by the Founder session, 2026-12-09

TASKS item 295's five full starts on GitHub's Mac came to the Founder session, which chose among lane A's remedies 2 to 4 on your behalf (item 440), as it decided items 477 and 478 for TASKS item 278.

| # | Question | Answer |
|---|---|---|
| 518, answered | The CPU accounting proof's 10% clause ended "not measured" in two of five starts on GitHub's Mac: which remedy, 2, 3 or 4? | **4: the package's test alone lets it through, under three conditions; remedies 2 and 3 refused** |

- **What was seen:** run 48214637904 (job 147999223314), five starts with 2 processors on one macOS arm64 runner. Three said "true" and two "not measured". Both of those had TASKS item 278's signs of a slow host earlier in the same boot. In the windows that held, the switch path was about 1% of a run; the windows that went over were 54% to 88% stalls, and 5 of the 8 went over, in clusters.
- **Refused:** remedy 2, taking the measured switch path out of the unseen time, which would not have brought those windows under; and remedy 3, a third window before a 2 s window, where the windows over came in clusters. The 10% clause and the twentieth's limit stay as they are.
- **The conditions:**
    1. The kernel is unchanged; only xtask's `package-test` changes.
    2. `package-test` accepts "within 10% not measured" only where the same line's 1% clause is true, its busy clause is true, and one of item 278's signs, read by the one function item 278 uses, comes earlier in the same boot. Anything else fails, "false" with a sign included.
    3. `boot-test`, the boot matrix and the kernel-log check still fail "not measured".
    4. It is shown as item 278's checks are: "not measured: CPU accounting" on the job's page and its last line, counted apart from the passes.
    5. Seven host tests, each with a control, on lines written for them.
    6. No new macOS control is pushed; the evidence on CI is the next batch's package jobs, each named.
- **Built** by lane A in TASKS item 295's second part, on `claude/lane-a-r295-4`. Not on `main`.
- **Performance cost** (ADR-0018 V3): none in the kernel. It is a rule of a test runner.
- **Checked against:** `CLAUDE.md` 7.10 §1 ("Report verified completion"), §72 and §76; items 440, 477 and 478. The check was made by the coordinating session and the Founder session. Lane A wrote this entry from the coordinating session's record of the Founder session's word. No person has reviewed it.
- **Where it is written:** this sheet; TASKS item 295; and the list of items without rows in `docs/requirements/README.md`.

### The product's name: Intuence, applied for and public (items 519 to 522): your words, 2026-12-09

You told the Founder session in person on 2026-12-09, in four steps:

1. "Attorney told, Intuence is available", and later: "they searched in Trademark registry and confirmed Intuence is available".
2. "Yes, adopt it", in answer to "Adopt Intuence as the product name, going public only after the filing?"
3. "Trademark Intuence is submitted to registry".
4. "Yes, publish", in answer to "Publish Intuence and start the rename?", and then: "always refer and use Intuence Operating System instead Intuence OS".

| # | Question | Answer |
|---|---|---|
| 519, answered | Adopt Intuence as the product name, going public only after the filing? | **"Yes, adopt it"** |
| 520, answered | (your report, not a question) | **"Trademark Intuence is submitted to registry"** |
| 521, answered | Publish Intuence and start the rename? | **"Yes, publish"** |
| 522, answered | (your instruction, not a question) | **"always refer and use Intuence Operating System instead Intuence OS"** |

- **What it records:**
  - **519:** Intuence is the product's name, adopted after the attorney's search of the Trademark Registry found it available, in your words. Until item 521 it was kept out of the repository.
  - **520:** an application for Intuence has been submitted to the registry. No application number is recorded here. The wordmark in pull request 319 was drawn after the application was submitted, so the application does not include it. What the application covers is not recorded here.
  - **521:** the name is public from 2026-12-09. The rename runs as TASKS item 263 under item 432's contract, with TASKS item 215's tool, once the contract's changes for the new name are accepted. README, the roadmap's overview, `docs/ARCHITECTURE.md` and the banner already use it (pull requests 318 and 319).
  - **522:** the product's full name is **Intuence Operating System**, and "Intuence OS" is never written. The editions stay Intuence Desktop and Intuence Server unless you say otherwise.
- **What it does not change:**
  - Item 515's second name stays out of the repository. Publishing this name releases no other.
  - Nothing here claims a registration, and no registration symbol is used.
  - History stays as written: past decision entries, your quoted words, archived directive revisions, logs, and the names in commits and branches.
  - Until the rename lands, the repository's address, crates, paths and identifiers keep their present names, and no new text is written in the earlier names.
  - Renaming the GitHub repository or organisation, domains and handles are your own acts (item 440 part 4(e)). No session does them.
- **The wordmark** in `assets/branding` was drawn by an AI session, not by a designer.
- **Performance cost** (ADR-0018 V3): none, by construction. It is a decision of naming.
- **Checked against:** `CLAUDE.md` 7.10 §1 ("Reserve the owner's decisions") and §76; items 431, 432, 435, 436, 440, 449, 470, 475, 483 and 515. The coordinating session wrote this entry from the Founder session's reports of your words, which are quoted word for word. The words are yours, quoted word for word; no person has reviewed this entry.
- **Where it is written:** this sheet; README; the list of items without rows in `docs/requirements/README.md`. TASKS item 263 carries the rename when it starts.
- **Carried out,** 2026-12-10: the rename's run, TASKS items 215 and 263, pull request 335, merged under item 441 as `dc90a72e`. The code, the documents and the bytes now use Intuence Operating System, under item 432's contract and the rulings of items 527 and 528. On 2026-12-11 the repository's description, its topic and the project board followed, on your word (item 538).

### The formats' names and the repository's address (items 523 and 524): your words, 2026-12-10

The Founder session put two points of the rename's contract (TASKS item 263) to you, and you answered it in person on 2026-12-10.

| # | Question | Answer |
|---|---|---|
| 523, answered | Point 4 of the rename's contract: what are the native formats called after the rename? The Founder session recommended a set of names beginning with "i". | **"Brand-free names"** |
| 524, answered | Point 9: which address does the repository take? The Founder session recommended `vighnesha-os/intuence`. | **"vighnesha-os/intuence"** |

- **What it records:**
  - **523:** the native formats get names that carry no product name, so a later rename of the product never changes a format again.
    - It replaces item 461's set, which had replaced item 424 (6).
    - Item 462 (3)'s rule for a new file type's extension falls with item 461. The new rule comes with the new set.
    - The set is a new design, decided before the rename runs. The Chief Researcher gathers candidates checked against the public lists on the day, and the Founder session brings you a numbered recommendation.
    - Until then, the rename's tool and its rehearsal take the formats' names as a parameter, and **the rename does not run on `main`**.
  - **524:** the repository's address becomes `vighnesha-os/intuence`.
    - You rename it yourself (item 440 part 4(e)), on a quiet `main` after batch 25 has landed. The pull request that changes the address in the tree follows at once.
    - Neither `origins` nor `origin-os` is created again.
- **What it does not change:**
  - Today's formats, their names and their bytes stay as they are until the rename runs with the new set.
  - Past decision entries stay as written, apart from the notes on items 461 and 462 (3) that point here.
  - No session renames the repository or the organisation.
- **Performance cost** (ADR-0018 V3): none, by construction. These are decisions of naming.
- **Checked against:**
  - `CLAUDE.md` 7.10 §1 ("Reserve the owner's decisions": ABI and format decisions are yours);
  - items 424, 432, 440, 461, 462, 521 and 522.

  The coordinating session wrote this entry from the Founder session's report of your answers, which are quoted word for word. The answers are yours, quoted word for word; no person has reviewed this entry.
- **Where it is written:** this sheet; the list of items without rows in `docs/requirements/README.md` (523 as owed, with item 526). TASKS item 263 carries the rename, and the set is item 526.

**Carried out (item 524), 2026-12-10:** you renamed the repository in two steps, to "Intuence" first, then to lower-case "intuence" by your choice when asked, as this item spells it. GitHub redirects both old names. The address pull request changed the live links, and this sheet and the QA reports keep the old address as records. The Founder session set the shared clone's `origin` once.

**Carried out (item 523), 2026-12-10:** ADR-0001 Amendment 2 records item 526's set (pull request 333, `e367cfe8`), and the rename's run applied it (pull request 335, `dc90a72e`).

### ADR-0022 Amendment 1: where the keyboard loan's record may be dropped (item 525): decided by the Founder session, 2026-12-10

An independent AI reading of TASKS item 289's K3 fixes found that the code no longer matched one sentence of ADR-0022 I2. The Founder session decided the amendment on your behalf (item 440), as it decided items 501 to 509.

| # | Question | Answer |
|---|---|---|
| 525, answered | ADR-0022 I2 says the kernel's record of a keyboard loan's object is dropped on the keyboard's thread. A loan that begins before that thread's round must close the ended loan's record itself (TASKS item 289, U1 (c)). Should I2's sentence say so? | **Yes, in the coordinating session's wording** |

- **What it changes:**
  - I2's sentence now reads that the record is dropped on the keyboard's thread, or, when a loan begins before the thread's round after the last loan's end, by the lender once its locks are released.
  - ADR-0022 carries it as Amendment 1.
- **Why:**
  - Without that close, the ended loan's `readable` signal was never raised, and a program waiting on it slept for good.
  - The lend already dropped a replaced record away from the thread before the fix (at `aac69892`), by overwriting it inside both of its locks with interrupts off. It now drops it after its locks, with interrupts on.
- **What it keeps:** the substance of I2 and of P11. The interrupt handler never takes or drops a reference.
  - It narrows where a record may be dropped, and does not reverse your yes (item 510) or items 501 to 509.
- **The reading:** one AI agent, commissioned by the coordinating session, read the code by hand and ran nothing. It found no lost wake-up, double close, deadlock or copy fault. The Founder session read the same change and found nothing further. **No person has reviewed this change.**
- **Performance cost** (ADR-0018 V3): None, by construction: each ended loan's record is closed once, by whichever of the thread's round and the next loan's lend takes it out, with the same store and wake (`close_record`). The lend's close runs at most once for each loan that begins before that round, after its locks are released. Nothing is added to the interrupt handler, the system-call entry, the scheduler's switch or the tick, so CL73 is unchanged.
- **Checked against:** `CLAUDE.md` 7.10 §1 ("Review sensitive boundaries independently"), §13 and §52; ADR-0022 I2, I4 and P11; items 440 and 501 to 510.
- **Where it is written:** this sheet; ADR-0022's Amendment 1; the matrix's row A22-Am1 (`docs/requirements/adr-0022.md`); TASKS item 289's K3 entry.

### The formats' brand-free set (item 526, yours; item 527, the Founder session's under item 440), 2026-12-10

The Chief Researcher gathered candidates for item 523 and checked each against four public lists of file extensions and a web search, with its sources read on 2026-12-09 and 2026-12-10. The Founder session recommended the brief's set, with one change: `.drvpkg` for driver packages in place of the brief's `.driver`, because Apple's documentation uses `.driver` for Core Audio plug-in bundles. You were told why in the question, and answered it in person on 2026-12-10.

| # | Question | Answer |
|---|---|---|
| 526, answered | Accept the brand-free set below for the native formats, with `.drvpkg` for driver packages? | **"Accept the set (Recommended)"** |
| 527 (1), answered | The signatures' ML-DSA contexts? | `vnbf/1/<role>`, and the three roles that began "origin-" begin "system-", as the brief says. Decided by the Founder session under item 440 |
| 527 (2), answered | How does a new native file type get its extension (item 462 (3)'s rule, which fell with item 461)? | As the brief's §4 says: no product name, at least four characters, in lower case, checked on the day against the four lists and a web search. Decided by the Founder session under item 440 |
| 527 (3), answered | What are the container's tools and crates called? | They follow its letters: `vnbf-pack`, `vnbf-format`, `vnbf-merkle`, `vnbf-sig-1`. Decided by the Founder session under item 440 |
| 527 (4), answered | Do OCBOR-1, OKC and OSS-1/OSS-1R lose the old letters too? | Yes. Lane C proposes names in the rename's rehearsal, checked as part (2) says, and the Founder session rules on them. Decided by the Founder session under item 440 |
| 527 (5), answered | What are the types called for people? | Without a product name: Program, Shared Library, Application, Software Installer, Driver Package. Decided by the Founder session under item 440 |
| 527 (6), answered | Where is the set written? | ADR-0001 Amendment 2, written by the rename, replaces Amendment 1's names in N1 to N3 and cites the brief, which comes to `docs/research` as its research. `CLAUDE.md` 7.11's table of formats uses the set, and its text comes to you first. Decided by the Founder session under item 440 |

**The set:**

| Profile | Today | The set |
|---|---|---|
| The container | ONBF | **VNBF**, "Verified Native Binary Format". Its header is `89 56 4E 42 46 0D 0A 1A` |
| The magics and the label | `ONBFSIG1`, `ONBFKEY1`, `ONBFTKEY` | `VNBFSIG1`, `VNBFKEY1`, `VNBFTKEY`; the label `VNBF-MERKLE-1` |
| EXE | `.ose` | `.program` |
| LIB | `.osl` | `.shlib` |
| APP | `.oapp` | `.sealedapp` |
| PKG | `.osi` | `.installer` |
| DRV | `.od` | `.drvpkg` |
| KRN and SYS | `.onbf` | `.vnbf` |
| SYM | `.osym` | `.syms` |
| Interface sources | `.oidl` | `.iface` |

- **What it keeps:**
  - Every magic and header keeps its length, so no offset moves.
  - `format_major` stays 1, because nothing has shipped.
- **When:** the set is applied once, by the rename (TASKS item 263, under item 432's contract). Until then the code, the tests and the alpha's package use today's names.
- **The four lists are incomplete,** as the brief's own controls show. So "no hit" is not proof that a name is unused, and each name also had a web search.
- **Performance cost** (ADR-0018 V3): none, by construction. These are decisions of naming. Each magic keeps its length.
- **Checked against:**
  - `CLAUDE.md` 7.10 §1 ("Reserve the owner's decisions": format decisions are yours), and its table of native formats;
  - ADR-0001 and its Amendment 1;
  - items 424, 432, 440, 461, 462, 463 and 523.

  The coordinating session wrote this entry from the Founder session's report, which quotes your answer word for word. The answer to 526 is yours, quoted word for word; no person has reviewed this entry.
- **Where it is written:** this sheet; the matrix's list of items without rows, as owed until ADR-0001 Amendment 2 is in the tree. Rows A01-N1 to A01-N4 then name it.
- **Carried out,** 2026-12-10: ADR-0001 Amendment 2 records the set and rulings 527 (1) to (6) (pull request 333, `e367cfe8`); its rows are A01-V1 to A01-V4. The rename's run applied them (pull request 335, `dc90a72e`).
- **A count corrected, 2026-12-10:** 527 (1) says "the three roles" that began "origin-". There were four (roles 3 to 6): `system-driver-attest`, `system-kernel`, `system-release` and `system-boot-program`. The count was a slip, confirmed by the Founder session the same day. The ruling's text above is left as given.

### The rename's rulings (item 528, the Founder session's under item 440), and IntuenceFS's magic (item 529, yours), 2026-12-10

Lane C rehearsed the rename (TASKS item 263) on scratch copies, with item 526's set. It found points the set leaves open, and the Founder session ruled on them under item 440. The last one, IntuenceFS's on-disk magic, replaces your item 427, so it came to you.

| # | Question | Answer |
|---|---|---|
| 528 (1), answered | In what order do the rename's records land? | `CLAUDE.md` 7.11 with its matrix rows first, in a pull request of its own (item 106), after your reading. Then the run's pull request, after batch 26, your renaming of the repository (item 524) and the address pull request. Decided by the Founder session under item 440 |
| 528 (2), answered | What do OCBOR-1, OKC and OSS-1/OSS-1R become (item 527 (4))? | **VCBOR-1** ("the VNBF CBOR profile"), **VKC** ("Key Certificate") and **VSUITE-1 / VSUITE-1R**: lane C's proposal, with a web search on 2026-12-10. Item 527 (2)'s lists and its four-character minimum are for file extensions only, not for these names. Decided by the Founder session under item 440 |
| 528 (3), answered | What does OIDL become? | The Chief Researcher checked candidates first, and part (9) names it. Decided by the Founder session under item 440 |
| 528 (4), answered | What does the rename keep? | (a) the QA reports' package file names, as records of the files tested; (b) the AML oracle's lower-case side, which reads as the English word; (c) the public index's sentence on the earlier names, reworded by hand to name Arnava OS too; (e) the directive's quoted statements in the matrix, until 7.11. Decided by the Founder session under item 440 |
| 528 (5), answered | What happens to the fixed-width bytes that hold the old name? | Brand-free, chosen by function: the GPT partitions' names "System A", "System B" and "Boot-proof scratch"; the IPC proof's text and fill; the disk pattern; the AML oracle's OEM ID and the RSI breadcrumb, never a company's or product's name, nor QEMU's "BOCHS " or "OEMID ". IntuenceFS keeps its name, and its magic goes brand-free by your word (item 529). Every changed label is remade once, with one AI review of them all. Decided by the Founder session under item 440 |
| 528 (6), answered | May an identifier read as the name shortened to "OS" (item 522)? | No. `ORIGIN_OS_TYPES_CONTROL` becomes `OS_MEMORY_TYPES_CONTROL`, ADR-0002 Amendment 7's term. After the run, the name's gate refuses the shortened name everywhere, with no exceptions: in prose, in capitals with an underscore, and in lower case with one. Decided by the Founder session under item 440 |
| 528 (7), answered | How is the old name's possessive written? | "The system's" by default, and "the project's" where the subject is the project's work. No article stands before the full name. Lane C reads by hand the cases in `docs/engineering`, `docs/research` and `SOURCE_PROVENANCE.md`. Decided by the Founder session under item 440 |
| 528 (8), answered | The key certificate's signing context, `vnbf/1/okc` (errata O2)? | `vnbf/1/vkc`, following its name, remade with the other labels. Decided by the Founder session under item 440 |
| 528 (9), answered | What is the interface language called? | **VIDL**, "Versioned Interface Definition Language", from the Chief Researcher's brief. Its crate and tool are `vidl`, and its label is `vidl.interface.v1`, followed by the same NUL. `oidl_rt` becomes `vidl_rt`, and `oidl-fingerprint 2` becomes `vidl-fingerprint 2`. IFDL was refused: it is FIDL with two letters swapped, and Fuchsia is a reference only under `CLAUDE.md` §3. Decided by the Founder session under item 440 |
| 528 (10), answered | What are the interface names called? | `system.kernel`, `system.directory` and `system.core`, in place of `origin.kernel`, `origin.directory` and `origin.core`. They are hashed into the interfaces' IDs, so a later rename must never change one, for item 523's reason. Other identifiers follow the rename's rule 3. Decided by the Founder session under item 440 |
| 528 (11), answered | How are the changed labels, fingerprints and IDs made? | Once, in the run's remake, with the other labels and one AI review of them all. Decided by the Founder session under item 440 |
| 529, answered | IntuenceFS's 8-byte magic, in place of item 427's `ORIGINSF`? | **"NATIVEFS (Recommended)"** |

- **What 529 changes:**
  - Only the magic's eight bytes change, by an amendment to ADR-0006. No field, offset or CRC range moves.
  - Version 0 never ships, so nothing migrates.
  - The filesystem keeps the name IntuenceFS.
  - Your second choice was VOLUMEFS.
- **The checks behind it** (the Chief Researcher's brief of 2026-12-10, as you were told):
  - file(1)'s 2,858 tests at offset 0;
  - Wikipedia's lists of file signatures and of filesystems;
  - a web search.

  As with item 526, "no hit" is not proof that a name is unused.
- **When:** all of these are applied once, by the rename (TASKS item 263, under item 432's contract). Until then, the code and the tests keep today's names and bytes.
- **Performance cost** (ADR-0018 V3): none, by construction. These are decisions of naming, and each fixed field keeps its length.
- **Checked against:**
  - `CLAUDE.md` 7.10 §1 ("Reserve the owner's decisions") and §3;
  - ADR-0001 and its Amendment 1, ADR-0002 Amendment 7, ADR-0006 Amendment 1 and ADR-0011;
  - items 427, 432, 440, 461, 522, 523, 526 and 527.

  The coordinating session wrote this entry from the Founder session's reports, which quote your answer to 529 word for word. The answer to 529 is yours, quoted word for word; no person has reviewed this entry.
- **Where it is written:** this sheet, and the matrix's list of items without rows, as owed:
  - 528 until ADR-0001 Amendment 2 is in the tree;
  - 529 until ADR-0006 Amendment 2 is.
- **Readings of 528 (5), 2026-12-10,** by the Founder session under item 440:
  - the partitions' names: "User data" for the user-data partition, and "Boot-proof scratch" for the boot proof's scratch partition. "System B" is kept for ADR-0006's second deployment, when it is built;
  - 528 (5) covers every fixed-width value that spells an earlier product name once decoded, not only text. Each takes a value chosen by function, listed in pull request 335's description, for example the frame proof's RAM pattern `MEMPAT` and the relocated test table's magic `RELOCTBL`;
  - the boot banner, which the rename's tool reads inside its archive, says "Intuence Operating System" once, as display text (item 522).
- **A reading of the rename's rules, 2026-12-10,** by the Founder session under item 440:
  - the tester's file names are those the tool makes, and the package's ZIP follows the public name, `intuence-operating-system-…`;
  - dated records are kept whole under both earlier names: `TASKS.md`, the QA reports and the review records, each with one dated head line pointing to the map of earlier names. The name's gate still checks their new or changed lines, and an open TASKS entry is updated when it is next worked on, not by the tool;
  - living documents were renamed: `QA.md`, `CONTEXT_PROTOCOL.md`, the roadmap, `SOURCE_PROVENANCE.md`, ADR-0001, ADR-0013 and the requirements README.
- **Carried out,** 2026-12-10: the rename's run, pull request 335, merged under item 441 as `dc90a72e`, applied 528 (1) to (11), the readings above, and item 529's `NATIVEFS`. AI reviews read the remade labels in TASKS item 263's rounds 13 to 15 (round 13's list had gaps, which round 14 filled). The dated note at the top of ADR-0006 records 529 (pull request 333, `e367cfe8`).
- **What the reviews did not cover:** values that must match state outside the repository. The issue mirror's marker was one, and it stopped the mirror on `main` until TASKS item 300 mended it (pull request 337, `89dd6fe2`, 2026-12-11).

### CPU accounting on one processor: each thread's run and wait against its processor's busy time (item 530): decided by the Founder session, 2026-12-10

TASKS item 297's start on GitHub's Mac came to the Founder session, which chose among lane A's options on your behalf (item 440), as it decided item 518 for TASKS item 295.

| # | Question | Answer |
|---|---|---|
| 530, answered | On a start with one processor, the CPU accounting proof's busy clause says "not run", so item 518's condition (b) can never hold there, and a start there whose 10% clause is "not measured" always fails the package's test: which option, 1, 2 or 3? | **2: on one processor, each thread's run and wait against its processor's busy time, which stands for (b); option 1 refused, option 3 the fallback only** |

- **What was seen:** pull request 323's run 48452592434, attempt 1 (job 148832325802, at `b7b37f64`), the package's start on GitHub's Mac with one processor under QEMU's software processor. In both windows each thread ran unseen for 5.6% to 7.3% of its run, over the twentieth, and 65% to 94% of that was the host's stalls. Three of item 278's signs came earlier in the same boot. Attempt 2 passed with the clause measured.
- **Refused:** option 1, more windows on one processor, on remedy 3's figures: the windows that went over came in clusters, and this boot went over in both. Option 3, amending item 518 to take "not run" on one processor, stays the fallback only. The 10% clause and the twentieth's limit stay as they are.
- **The ruling:**
    1. On one processor only, each thread's run and wait over the window come to the processor's busy time over it, each thread judged by itself, within a tick stated in the code and in the line as 10000000 ns. On two processors or more the busy clause is unchanged.
    2. On a start with one processor, this clause, measured and true, stands for item 518's condition (b). The rest of item 518 is unchanged: (a), the 1% clause true; (c), a sign of a slow host before the line; its term 3, every boot of ours refusing "not measured"; and its term 4, "not measured" counted apart and never a pass.
    3. The clause holds the scheduler's own accounts against one another; only the 10% clause holds them against the thread's own measure. That is the trade item 518 already took on two processors.
    4. Five planted controls, each in a scratch copy, compiling and passing Clippy, none committed: C1 to C3 and C2b, and C4, end to end on a local start with one processor: the 10% clause forced "not measured" in both windows and one of item 278's signs planted before it, which the package's test lets through as "not measured: CPU accounting", counted apart, with the new clause true; with C2's under-count planted as well, refused; with the sign removed, refused.
    5. Clearing under R3: one job of five starts with one processor on GitHub's Mac, on a control branch that never lands (`ci-control/t297`). Each start needs the new clause measured and true, the 1% clause true, and the package's test passing it. The 10% clause may read either way, but every "not measured" is counted and reported with its figures and the signs before it. If any start fails, the clearing fails and goes to the Founder session before any rerun, and the clause is never changed to fit. This is the Founder session's reading of R3 for this task only. It does not change R3 for a change to a timing clause itself.
- **Built** by lane A in TASKS item 297, on `claude/lane-a-t297`. Not on `main`.
- **Performance cost** (ADR-0018 V3): none on any scheduler path, by construction. The change is in the proof's own code, and it reads nothing new.
- **Where it is written:** ADR-0020's note of 2026-12-10 under S23; rows A20-S14 and A20-S23 name it.

### The public site says Intuence Operating System now (item 531): your words, 2026-12-10

The Founder session asked you on 2026-12-10 whether the public site should change to the new name now, before the rename (TASKS item 263) runs. You answered it:

> "Yes, update the site"

| # | Question | Answer |
|---|---|---|
| 531, answered | Should the public site say Intuence Operating System now, before the rename runs? | **"Yes, update the site"** |

- **Carried out** by the Founder session's pull request 328 (`docs/site-intuence`), merged under item 430 on 2026-12-10 as `083fab10`. The site's title, pages and social card say "Intuence Operating System", with the Intuence wordmark and icon. Its one sentence on the earlier names now names Arnava OS too (ruling 528 (4)). The site's deploy from `main` passed the same day.
- **What it does not change:** the rename itself still runs as TASKS item 263. The Arnava image files stay in the repository (the rename's rule 6); the site no longer publishes them.
- **Performance cost** (ADR-0018 V3): none, by construction. It is a change to the public site.
- **Checked against:** `CLAUDE.md` 7.10 §1 ("Reserve the owner's decisions"); items 430, 519 to 522 and 528. The coordinating session wrote this entry from the Founder session's message, which quotes your words; it has not read them where you gave them. The answer is yours, quoted word for word; no person has reviewed this entry.
- **Where it is written:** this sheet; the list of items without rows in `docs/requirements/README.md`.

### Keep working this week without checking usage (item 532): your words, 2026-12-10

You told the Founder session in person, at about 09:30 UTC on 2026-12-10:

> "keep working, don't check usage this week"

| # | What | Answer |
|---|---|---|
| 532, answered | (your instruction, not a question) | **Your words above.** The Founder session made them a rule for the week the same day, under item 440 |

- **What it sets aside, until the weekly reset on 2026-12-16 at 16:00 UTC:** item 484's reading of the weekly and 5-hour figures before each step, and its 80% and 88% points. No session checks usage before a step this week.
- **What still holds:** the critical path comes first, and no work is started only to fill the week. At most three working sessions run besides the coordinating and Founder sessions.
- **After the reset,** item 484's rule returns as written, unless you say otherwise.
- **Usage past the weekly limit:** the Founder session reported that you gave these words knowing it is enabled for your account. Item 484 says it is never used without your word; the Founder session reads these words as that word for this week. The coordinating session asked you on 2026-12-10, in its own chat, to confirm that reading, and no answer is recorded.
- **Performance cost** (ADR-0018 V3): none, by construction. It is a rule of working.
- **Checked against:** `CLAUDE.md` 7.10 §1 ("Coordinate bounded work"), §79, and §80 ("Do not silently incur external expenses"); items 440, 442 and 484. The coordinating session wrote this entry from the Founder session's message, which quotes your words; it has not read them where you gave them. The words are yours, quoted word for word; no person has reviewed this entry.
- **Where it is written:** this sheet; the list of items without rows in `docs/requirements/README.md`. `docs/engineering/CONTEXT_PROTOCOL.md` §2 is unchanged, since the rule lapses at the reset.

### AMD-Vi's routing of I/O APIC pins (item 533): decided by the Founder session, 2026-12-10

TASKS item 296's contract (lane A's `t296-contract.md`, 2026-12-10) came to the Founder session, which ruled on its six questions on your behalf (item 440).

| # | Question | Answer |
|---|---|---|
| 533, answered | Under AMD-Vi no I/O APIC pin is routed, so the keyboard's IRQ 1 is "not supported" there: how are the pins routed through AMD-Vi, and how is it shown (Q1 to Q6)? | **As recommended, Q1 to Q6, with conditions F1 to F6** |

- **The answers:**
    1. Q1: the IRTE's index is the pin's vector, in an interrupt table of the I/O APIC's own DeviceID, taken from its IVRS special device entry. An allocator was refused.
    2. Q2: a level-triggered pin is refused, with its reason. Its end of interrupt would need RqEoi and the vector mapped back to the pin.
    3. Q3: a PCI function that shares a special device's DeviceID, by its own or by its alias, is refused attach and interrupts. The pin route goes ahead.
    4. Q4: the boot proof's step 4 lends the I/O APIC's table to another DeviceID, and no PIT interrupt may arrive.
    5. Q5: a run under KVM on a control branch, `ci-control/t296`, which the coordinating session pushes once after the identifier scan. It never lands and is never deleted.
    6. Q6: an amendment to ADR-0007, and a dated note on ADR-0022 I5.
- **The conditions:**
    - **F1.** The redirection entry's destination 0 does name a real target: APIC ID 0 is usually the boot processor. Under IntCtl 10b the IOMMU takes the destination from the IRTE. Were the entry ever not remapping, its message would reach APIC ID 0 with 0x41 or 0x45, vectors the kernel handles. This goes in the code's comment, the amendment and threat T18.
    - **F2.** Each device table entry changes in one 64-bit write. Then the entries and the interrupt tables of both DeviceIDs are invalidated, ending with COMPLETION_WAIT, before the 100 ms window opens. After the return, the lent DeviceID's whole 256-bit entry must read back equal to what it held before, and the line says so. Control C296-8 leaves that DeviceID remapping after the return, and the read-back catches it.
    - **F3.** If no DeviceID qualifies, step 4 fails with its reason. It is never skipped, and never "not measured".
    - **F4.** T18 records the forged requester ID window as a limit for hardware qualification, and the hand-over says which builds run the pin proof.
    - **F5.** The amendment says where the pass bits come from (the IVRS's DTE setting byte), which ones QEMU's setting leaves, and what passing NMI, INIT and ExtInt messages would mean. The proof's first line reads the pass bits back.
    - **F6.** The amendment and I5's note are drafted as files, with the code's hand-over.
- **F2's reading, the Founder session's, 2026-12-10.** Lane A found that blocking the I/O APIC's own entry for step 4's window would drop a key's interrupt and stop the keyboard controller for the rest of the boot, since IRQ 1 is routed before the proof. So step 4 takes form (a): the I/O APIC's own entry remaps through a second table, a copy without the pin's IRTE, while the original is lent. Its claim is the source check itself: the I/O APIC's messages are served only by its own DeviceID's table, which lacks the pin's IRTE, while a table that holds it present hangs off another DeviceID. With these conditions:
    - the copy is made, compared and switched in under the pin-routing lock, and no route changes while the table is lent;
    - the I/O APIC's entry is restored, with its 256-bit read-back;
    - control C296-9: a copy that keeps the pin's IRTE fails the proof;
    - the second table is never freed, and its size (4 KiB) is stated;
    - after the restore, the copy's IRTEs are cleared, and both DeviceIDs' entries and tables are invalidated with COMPLETION_WAIT;
    - F4 widened: the lent table holds the keyboard's IRTE 69 as well, so T18 names vectors 0x45 and 0x41;
    - the pin's route, its rewrite and its release always name the original table, never the copy.

  The relayed reading reached lane A late. Lane A had built to it from the coordinating session's notes, then checked the code against the relayed text. For "no route changes", it added a guard: while a table is lent, no IRTE of it and neither DeviceID's entry is written, and step 4 shows a rewrite refused.
- **The code's read, the Founder session's, 2026-12-10.** It read the code under item 440 and accepted it in substance, with lane A's departures from the contract, on three conditions:
    - **R1.** A lend or return that fails part-way keeps the lend's guard, unless both entries are known written back and invalidated. Control C296-11 shows it.
    - **R2.** Neither the keyboard's route nor the pin proof may claim a compatibility-format route where the IOMMU remaps: each refuses, and the proof fails. Control C296-7 shows it.
    - **R3.** This entry's wording.

  Under F6 it accepted Amendment 3, with one sentence added for R1, and the note on I5 as drafted.
- **Built** by lane A in TASKS item 296, on `claude/lane-a-t296`. Not on `main`.
- **Performance cost** (ADR-0018 V3): none after boot. IRQ 1 under AMD-Vi takes the one IRTE lookup every MSI already takes. The I/O APIC's table and the copy are 4 KiB each, kept for ever.
- **Where it is written:** ADR-0007 Amendment 3 and a dated note on ADR-0022 I5, committed with the code; rows A07-A7, A22-I5, S24-05 and S32-08 name it; THREAT_MODEL_IOMMU T18. Lane A drafted this entry from the coordinating session's messages and notes, for that session to check. No person has reviewed it.

### The rename's three documents: CLAUDE.md 7.11, ADR-0001 Amendment 2 and the MIT licence's line (items 534 to 536): your words, 2026-12-10

The Founder session put three recommendations to you on 2026-12-10, after it had read each document and checked its fixes (item 527 (6)). Its message, as sent:

> The rename has three documents that need your decision. I've read each one, and the fixes I asked for are made and checked.
>
> **1. The rules file, CLAUDE.md 7.11. Recommend: accept.**
> - It renames the rules file for Intuence Operating System. Only names change, and every rule stays as it was.
> - It follows your naming rules:
>   - the full name is always written out, never shortened;
>   - "Intuence" appears only before Desktop, Server, SDK, UI, Compositor, Setup or IntuenceFS;
>   - "the system" or "the project" is used where the name isn't needed.
> - It also uses the format names you accepted: `.program`, `.shlib`, `.sealedapp`, `.installer` and `.drvpkg`, with the container called VNBF, and VIDL for the interface language.
> - The old version, 7.10, is kept as an archive.
> - The shortened name still appears in two places only: the decision sheet's word-for-word record of your instructions (items 519 to 522), and the checking tool that looks for it.
>
> **2. The format-names record, ADR-0001 Amendment 2, with two dated notes. Recommend: accept as drafted.**
> - It records the names you chose (items 523 and 526), plus the rules I set for them under item 440 (items 527 and 528).
> - It has four parts:
>   1. the extensions;
>   2. new identifying bytes at the start of every native file, spelling "VNBF";
>   3. how a future file type gets a name, with no product name in it;
>   4. the earlier rules, carried over with the new names.
> - One note goes at the top of the interface record (ADR-0011): the interface language is VIDL, and the interfaces are named `system.*`.
> - **One difference from what you were told:** item 529 said IntuenceFS's identifying bytes, `NATIVEFS`, would go in "an amendment" to the filesystem record (ADR-0006). It goes in as a dated note at the top of that record instead. The content is the same. If you'd prefer a formal amendment heading, say so and it will be written that way.
> - The requirements list gets four new rows. Three old rows for names that were never built stay, each marked as replaced.
>
> **3. The MIT licence's copyright line. Recommend: change it.**
> - It reads "Copyright (c) 2026 The Origin OS contributors". It is the only old name the rename leaves, because changing a copyright notice is yours to decide.
> - I recommend "Copyright (c) 2026 Intuence Operating System contributors".
> - That corrects what I told you earlier, which had "The" in front. Your rule allows no article before the full name.
> - If you'd like your attorney to look at it first, choose "Hold the licence line". It then stays as it is, and the rest goes ahead.
>
> On your yes, three pull requests land in this order: the format-names record first, then the rules file, then the rename itself. The rename's PR waits for its last fix round (the header bytes), which starts after batch 28 merges.

Its reply box asked "Accept all three as recommended?", with the buttons "Accept all three" and "Hold the licence line". You typed in its chat:

> "Accept all three"

| # | Question | Answer |
|---|---|---|
| 534, answered | Accept the rules file, `CLAUDE.md` 7.11, in which only names change? | **"Accept all three"** |
| 535, answered | Accept ADR-0001 Amendment 2, with its notes at the top of ADR-0011 and ADR-0006 and its rows, as drafted? | **"Accept all three"** |
| 536, answered | Change the MIT licence's copyright line to "Copyright (c) 2026 Intuence Operating System contributors"? | **"Accept all three"** |

- **What you accepted, by file** (sha256, as the Founder session checked them before it asked you; you read the summary above, not the files):
  - 534: `CLAUDE.md` 7.11, `3ffcb72b61f0edcfa31ce1188f19e09d83167dfd953d548109a6131c1377f1d9`, with its 17 directive files and the requirements README's line for item 522. 7.10 is kept as `docs/engineering/CLAUDE-v7.10.md`.
  - 535: Amendment 2, `44958dc8d411c151…`; the ADR-0011 note, `bb8d31b193475c76…`; the ADR-0006 note, `b16ef39eec94f26c…`; the rows, `5ee125956970bc3c…` (A01-V1 to V4 new; A01-N1 to N3 kept as `not-started`, each with "Replaced by ADR-0001 Amendment 2 (rows A01-V1 to V3); never built; kept because Amendment 1 is kept whole."; A06-M1 naming item 529). Point 2's "the earlier rules, carried over" is Amendment 2's V4 (Amendment 1's N4 to N7).
  - 536: `LICENSE-MIT` line 1 only. `LICENSE-APACHE` is unchanged.
- **Carried out:**
  - 535: this entry's records pull request, from `records/adr-0001-amendment-2`, which lands first. It landed as pull request 333, merged under item 430 on 2026-12-10 as `e367cfe8`.
  - 534 and 536: 7.11's records pull request, from `records/claude-7.11`, which lands second and carries `LICENSE-MIT`'s line with 7.11. The coordinating session changes neither `CLAUDE.md` nor a licence on another session's message, so it asked you in its own chat on 2026-12-10, "Land CLAUDE.md 7.11 and the LICENSE-MIT line as you accepted?". You answered there, at about 15:57 UTC: **"Yes, land both"**. The coordinating session read that answer where you gave it. It landed as pull request 334, merged under item 430 on 2026-12-10 as `b51a4c8f`. On that push, GitHub never gave the macOS images job a runner. It was not run again, since the tree equals the pull request's head, whose run passed that job (the Founder session's rule under item 441, for jobs given no runner).
  - The rename itself (TASKS item 263) lands third, after its fifteenth review round. It landed as pull request 335, merged under item 441 on 2026-12-10 as `dc90a72e`.
- **Performance cost** (ADR-0018 V3): none, by construction. These are records, names and a licence notice.
- **Checked against:** `CLAUDE.md` 7.10 §1 ("Reserve the owner's decisions"), §3, §6 and §79 (item 106); ADR-0001 Amendment 1; items 440, 519 to 529. The coordinating session wrote this entry from the Founder session's message, which quotes the text you read and your answer; it has not read them where you gave them. The answer is yours, quoted word for word; no person has reviewed this entry.
- **Where it is written:** this sheet; 535 in rows A01-V1 to V4 of `docs/requirements/adr-0001.md`; 534 in `CLAUDE.md` 7.11's Revision line and row H-04 of `docs/requirements/directive-00-header.md`, and until 7.11 lands as owed in `docs/requirements/README.md`; 536 in that README's list of items without rows.

### The issue mirror may write again after the rename (item 537): your answers, 2026-12-10

The issues workflow's apply job writes TASKS items to GitHub's issues with the workflow's own token, and runs on `main` only while a repository variable is `true`. The rename (pull request 335) changed that variable's name from `ORIGIN_ISSUES_APPLY` to `INTUENCE_ISSUES_APPLY`. Setting a repository variable is yours (item 440 part 4).

On 2026-12-10, before pull request 335 merged, the coordinating session's reply box asked you in its own chat "Will you set INTUENCE_ISSUES_APPLY to true once PR 335 merges?", with the buttons "Yes, after the merge" and "Leave it off for now". You answered there:

> "Yes, after the merge"

When it later asked you to tell it once the variable was set, you answered there:

> "It's set"

| # | Question | Answer |
|---|---|---|
| 537, answered | Will you set `INTUENCE_ISSUES_APPLY` to true once pull request 335 merges? | **"Yes, after the merge"**, then **"It's set"** |

- **Carried out by you:** the coordinating session and the Founder session each read the repository's variables afterwards. `INTUENCE_ISSUES_APPLY` is `true`, last updated at 22:56:43 UTC on 2026-12-10, before pull request 335 merged. It is the variable created on 2026-12-05, renamed, and `ORIGIN_ISSUES_APPLY` is no longer listed.
- **What followed:**
  - The first push after the rename, `dc90a72e`, stopped in the plan, before any write. The bot's 158 issues still began with the marker from before the rename, so the mirror read none of them as its own (TASKS item 300).
  - With TASKS item 300 on `main` (pull request 337, `89dd6fe2`, 2026-12-11), the first run (48697536393) planned 1 create and 158 edits. Its apply created TASKS item 300's issue and moved 149 issues to the new marker, 150 writes, each read back as written. The last 9 follow on the next push to `main`.
- **Performance cost** (ADR-0018 V3): none, by construction. It is a repository setting.
- **Checked against:** `CLAUDE.md` 7.11 §1 ("Reserve the owner's decisions") and §79; items 440 and 528; TASKS items 150, 263 and 300. The coordinating session asked you, and read your answers where you gave them. The answers are yours, quoted word for word; no person has reviewed this entry.
- **Where it is written:** this sheet; the list of items without rows in `docs/requirements/README.md`.

### The repository's description, its topic and the project board carry the new name (item 538): your words, 2026-12-11

On 2026-12-11 the coordinating session told you in its own chat that three of your GitHub settings still carried earlier names, and suggested new texts:
- the repository's description, "Arnava OS": the public site's title, "Intuence Operating System: original, open and written in Rust";
- the topic `origins-os`: `intuence-operating-system`;
- the project board's title and description, "ORIGINS OS".

Its reply box asked "Will you update the repo description, topic and project board title to the new name?", with the buttons "Yes, I'll update them" and "Not now". You typed there:

> "Take care all of these"

| # | Question | Answer |
|---|---|---|
| 538, answered | Will you update the repository's description, its topic and the project board's title to the new name? | **"Take care all of these"** |

- **What it records:** you asked the coordinating session to make the three changes, which are otherwise yours (item 440 part 4).
- **Carried out** by the coordinating session the same day with `gh`, each read back:
  - the repository's description: "Arnava OS" became "Intuence Operating System: original, open and written in Rust";
  - the topic `origins-os` became `intuence-operating-system`, and the other four topics are unchanged;
  - project board 1's title "ORIGINS OS" became "Intuence Operating System", and its short description now begins "Intuence Operating System work: …", with the rest unchanged. The board stays public, and its Status options keep their IDs.
- **What it does not change:** no other setting, key or account.
- **Performance cost** (ADR-0018 V3): none, by construction. These are settings of names.
- **Checked against:** `CLAUDE.md` 7.11 §1 ("Reserve the owner's decisions"); items 440, 522 and 524; the board's rename of 2026-11-30, on your words "Yes, rename them". The coordinating session asked you, and read your answer where you gave it. The words are yours, quoted word for word; no person has reviewed this entry.
- **Where it is written:** this sheet; the list of items without rows in `docs/requirements/README.md`.

### The cloud threads read the rest of areas A, C and E (item 539): your words, 2026-12-11

On 2026-12-11 the Founder session asked you, in its own chat, whether the cloud threads in your Claude Project should read the units that their first-pass files of TASKS item 287 listed as unread in areas A, C and E, under item 287's same contract and pinned at `4f1fe3c3` (its ruling 8 of that day). You typed there:

> "Yes, keep reading"

| # | Question | Answer |
|---|---|---|
| 539, answered | Should the cloud threads read the units their first passes left unread in areas A, C and E, under TASKS item 287's contract, pinned at `4f1fe3c3`? | **"Yes, keep reading"** |

- **What it records:** the second passes of areas A, C and E. All three were read the same day, by AI sessions only, and numbered as TASKS items 317 to 321 (areas E and C) and 322 to 329 (area A). Item 330 came from the same Project's build-check thread.
- **What it does not change:** areas B and D are not started. Item 287's contract, its exclusions and its condition C1 stand.
- **Performance cost** (ADR-0018 V3): none, by construction. Reading changes no code.
- **Checked against:** `CLAUDE.md` 7.11 §1 ("Reserve the owner's decisions"); items 440 and 487. Given in the Founder session's chat and relayed by it to the coordinating session, which did not see it typed. The words are yours, quoted word for word as relayed; no person has reviewed this entry.
- **Where it is written:** this sheet; the "What is left" line of `docs/engineering/REVIEW_2026-12-09_README.md`; the list of items without rows in `docs/requirements/README.md`.

### TASKS item 287's review goes to threads in your Claude Project (item 540): your words, 2026-12-11

Earlier on 2026-12-11, in the Founder session's chat, you typed:

> "We have projects option in Claude code, check with them and assign work"

| # | Question | Answer |
|---|---|---|
| 540, your text | — (your instruction) | **"We have projects option in Claude code, check with them and assign work"** |

- **What it records:** your instruction to give TASKS item 287's review to threads in your Claude Project. The Founder session did so. Areas A, E and C were read there on 2026-12-11, a first pass and then a second, and copied into the repository from the threads' previews.
- **What it does not change:** item 287's contract, its exclusions and the clean room. The Project's settings stay yours: its network settings deny QEMU's download site, so its threads could not boot QEMU, and the Founder session changes none of them.
- **Performance cost** (ADR-0018 V3): none, by construction.
- **Checked against:** `CLAUDE.md` 7.11 §1; items 440 and 487 (the one ultrareview run, and the rest of the repository to the project's own sessions). Given in the Founder session's chat and relayed by it to the coordinating session, which did not see it typed. The words are yours, quoted word for word as relayed; no person has reviewed this entry.
- **Where it is written:** this sheet; the "Who read A, E and C" paragraph of `docs/engineering/REVIEW_2026-12-09_README.md`; the list of items without rows in `docs/requirements/README.md`.

### QEMU's download site in your Claude Project (item 541): your words, 2026-12-11

The Project's build-check thread reported that the Project's network settings deny `download.qemu.org`, so its threads could not boot QEMU. Asked "Allow download.qemu.org in the cloud Project, so its QEMU boots can run?", you typed, on 2026-12-11 in the Founder session's chat:

> "I'll allow it"

and then, in the same chat:

> "check cloud task status and add download.qemu.org to allow list, if it is not"

| # | Question | Answer |
|---|---|---|
| 541, answered | Allow `download.qemu.org` in the cloud Project, so its QEMU boots can run? | **"I'll allow it"** |

- **What it records:** you asked for the setting in the Founder session's chat, and the Founder session carried it out at your request on 2026-12-11. The cloud environment the Project uses keeps its network access limited. `download.qemu.org` is its one allowed domain, and package managers stay allowed. Nothing else was changed. Any other cloud session on that environment gets the same allowance.
- **What it changes:** once the host is allowed, the Project's threads may run QEMU boots. Their results are evidence under emulation, like CI's, and never evidence of hardware (CLAUDE.md §74).
- **What it does not change:** TASKS item 287's contract and exclusions, area B's, and the clean room's apply to the Project's threads as to every session.
- **Performance cost** (ADR-0018 V3): none, by construction. It changes no code.
- **Checked against:** `CLAUDE.md` 7.11 §1 ("Reserve the owner's decisions") and §74; items 440 and 540. An account's setting is yours (item 440); this one was changed at your own request. Given in the Founder session's chat and relayed by it to the coordinating session, which did not see it typed. The words are yours, quoted word for word as relayed; no person has reviewed this entry.
- **Where it is written:** this sheet; the list of items without rows in `docs/requirements/README.md`.

### Intel's manuals and the NVMe specifications you downloaded, used freely (item 542): your words, 2026-12-12

The Chief Researcher session's list of specification terms, of 2026-12-11, left two questions for you, and for an attorney if you chose: Intel's patent licence-back term, in the Software Developer's Manual and with it in the VT-d specification; and the NVMe specifications' notice and acknowledgment, for NVMe Base 2.4, the NVM Command Set 1.3 and NVMe over PCIe Transport 1.4, which about 30 files on `main` cite without an acknowledgment line. On 2026-12-12, in the Founder session's chat, you typed:

> "Intels manuals and NVMe specifications, I downloaded use them freely"

| # | Question | Answer |
|---|---|---|
| 542, your text | May the project's sessions use the Intel manuals and the NVMe specifications you downloaded? | **"Intels manuals and NVMe specifications, I downloaded use them freely"** |

- **What it records:** the Founder session's reading under item 440, beside your words:
  1. Every session may read and use the Intel Software Developer's Manual, the VT-d specification and the three NVMe specifications to design, implement and test. The VT-d specification and the three NVMe specifications are your own downloads, in the specifications folder; the Software Developer's Manual has no copy there, and sessions read it in memory from Intel's own addresses. The decision covers the Software Developer's Manual however a session reads it, from Intel's own addresses in memory or from a local copy: "manuals" is that manual's own name, the question put to you was its patent term, and how a session fetches a document does not change its terms. The VT-d specification is covered with it, as the Intel document in the folder (the Founder session's ruling of 2026-12-12, under item 440, from the Chief Researcher session's note that the folder holds no copy of the manual). None of this waits on an attorney. The two questions above are closed by your decision, and no line is added to the files that cite these specifications.
  2. "Freely" means use. It does not loosen what a public repository requires: the documents stay out of the repository, in the git-ignored specifications folder (`CLAUDE.md` §17); sessions paraphrase them and cite them by section, and copy no text, tables or figures from them; and no session files or plans a patent.
  3. It covers those documents only. AMD's APM stays paraphrase-only, with no quotation; AMD's IOMMU specification stays under item 474's answer; USB4 stays closed until M10; the UEFI and ACPI specifications and AMD's processor programming references are unchanged.
- **Performance cost** (ADR-0018 V3): none, by construction. It changes no code.
- **Checked against:** `CLAUDE.md` 7.11 §1 ("Reserve the owner's decisions"), §3 and §17; items 440 and 474. A question of a document's terms is yours (item 440). Given in the Founder session's chat and relayed by it to the coordinating session, which did not see it typed. The words are yours, quoted word for word as relayed; no person has reviewed this entry.
- **Where it is written:** this sheet; the list of items without rows in `docs/requirements/README.md`.

### The 1M context window, then the 1M context window only (item 543): your words, 2026-12-12

On 2026-12-12, in the Founder session's chat, you typed:

> "While reading and processing use 1M context window"

and later the same day, in the same chat:

> "now onwards use 1M context window only"

| # | Question | Answer |
|---|---|---|
| 543, your text | — (your instruction) | **"While reading and processing use 1M context window"**, then **"now onwards use 1M context window only"** |
| 543, confirmed | Keep Opus 5.5's compaction window at 1,000,000, or put it back to "auto"? | **"Keep it"** |

- **What it records:** the Founder session's reading under item 440, for every session and every lane's brief:
  1. A specification's whole chapter or table is read in one pass and processed, for a design or a check, in the same context. A volume too large to hold whole, such as the larger volumes of Intel's Software Developer's Manual, is read a whole chapter at a time, and the provenance entry names the chapters read. The rules of item 542 do not change: specifications come from the local specifications folder, are read in memory, are paraphrased only, and nothing is copied.
  2. Every session runs Claude Opus 5.5 with the 1M context window. No session is started on, or switched to, another model to save cost.
  3. A subagent inherits its session's model, with no override of its own. No agent type pinned to a smaller model is used unless its window is first shown to be 1M.
  4. A cloud session is used only once its window is shown to be 1M, since it does not read the Mac's settings.
  5. No other session changes your global settings.
- **What was found and changed.** Every session had the 1M window, but Claude Opus 5.5's sessions compacted their context early, at about 200K to 372K tokens. In your Claude Code settings, that model's automatic compaction window was left to choose itself, while every other model's was 1,000,000 tokens. To carry out your second instruction, the Founder session set that one value to 1,000,000 (item 440); you did not name the setting, and the Founder session told you of the change the same day in its chat; the model, the effort level and every other setting are unchanged. It then asked you there, having told you what changed, that you had not named it, that long sessions use the plan's allowance faster, and that running sessions were not yet shown to take it: "Do you want to keep the 1M setting, or should I put it back to "auto"?" You typed:

  > "Keep it"

  That is your confirmation of the change, since your settings are yours (item 440, part 4). Whether sessions already running take the new value without a restart is not yet confirmed: the Founder session confirms it from the size of the next compaction before anyone says it works.
- **Performance cost** (ADR-0018 V3): none to the system, by construction. It changes no code.
- **Checked against:** `CLAUDE.md` 7.11 §1 ("Reserve the owner's decisions") and §16; items 440, 532, 540 and 542. Given in the Founder session's chat and relayed by it to the coordinating session, which did not see it typed. The words are yours, quoted word for word as relayed; no person has reviewed this entry.
- **Where it is written:** this sheet; the list of items without rows in `docs/requirements/README.md`.
