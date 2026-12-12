# The requirements matrix

CLAUDE.md §1 makes 100% coverage of approved requirements the completion target, "measured against a versioned requirements matrix". This directory is that matrix. The owner decided its shape on 2026-11-12 (decision items 191 to 196, and items 221 to 223 for three things that building it added), and `cargo xtask requirements-gate`, which is part of `cargo xtask check`, holds it to the rules on this page.

| | |
|---|---|
| Directive revision | 7.11 |
| Version | The matrix is versioned with the repository: a commit's matrix is checked against that commit's directive, ADRs and tree. |
| The figure | Printed by `cargo xtask requirements-gate`, and not written here, so it cannot go stale. |
| Evidence so far | Host tests, QEMU, and guests under KVM in CI. On a physical machine only the system's loader has run: three boots of a rented bench server on 2026-11-20, outside the declared scope (`docs/hardware/records/2026-11-20-latitude-m4-metal-small.md`). The kernel is not shown to have run there, and no row's evidence is that record (CLAUDE.md §74; decision item 233). |
| Review so far | The fields of every row are Claude's judgement. No person has reviewed the matrix, or anything it describes. |

## What a row is

One row for each statement of CLAUDE.md, and one for each decision of an accepted ADR (item 191). The tables here are the only copy (item 192): nothing generates them, and they are changed by hand.

**A statement of the directive** is found by rule, outside fenced code:

- a line of the header that starts with a bold label;
- a body row of a table;
- a list item, bulleted or numbered (a numbered item keeps its number);
- a paragraph that is not a lead-in.

A lead-in is a paragraph that ends with a colon. It is joined in front of each item of the list after it, or of the one paragraph after it: "Implement:" and "- Controller discovery." are the statement "Implement: Controller discovery." A paragraph that is only a bold label joins the paragraph after it. A lead-in with a code block after it is a statement by itself.

**A decision of an ADR** is a heading `### X1. Title` or `## Decision N: title`, a paragraph `**X1. Title.**` under "Decisions", a row `| X1 | … |` of a table with a `#` column and a "Decision" column, a numbered item under "Approved defaults", or an amendment that holds none of these. Only an ADR whose status is Accepted is read.

A row quotes what it stands for. A statement is quoted whole, so a change to it anywhere is seen. A decision is quoted by its title (item 223): its heading, its question, its leading bold phrase or its first sentence. The gate fails when a statement or a decision has no row, and when a row quotes what its source no longer says.

The specifications, the threat models and ADR-0013's list of boot proofs are cited by rows and are not split into rows. Neither are the decision sheet's items: rows name them (see "Decision items").

## The files

| File | Holds |
|---|---|
| `directive-NN-<name>.md` | The statements of one PART of the directive, in the directive's order. `00` is the header and `21` the final rules. |
| `adr-NNNN.md` | The decisions of one ADR, in the ADR's order. |
| `README.md` | These rules, the directive's revision, the scope changes and the decision items without rows. |
| `specifications.md` | The specifications, standards and protocols the project relies on, each with the rows that rest on it. It holds no rows of the matrix: the progress page reads it (owner item 374). |

## The columns

| Column | What it holds |
|---|---|
| ID | `H-01` (header), `S33-07` (§33), `P9-01` (the opening of PART IX), `F-12` (final rules), `A05-C4` (ADR-0005's C4; `def4` is an approved default and `Am1` an amendment that is one decision). An ID is never used again: a new row of a section takes the number after the highest that section has had. |
| Requirement | The statement, whole, or the decision's title. A `\|` in it is written `\\|`. |
| Kind | `build`: something to build or deliver. `rule`: a standing rule on how the work is done. `info`: the statement asks for nothing; its row is kept and not counted. |
| Scope | The edition, then the environment its acceptance must be shown in: `both`, `desktop`, `server` or `eng` (the project's own process, tools and records), then `/`, then `host`, `emu`, `virt` or `hw`. `-` for an `info` row. |
| Owner | The number of the one accountable role in CLAUDE.md §1. |
| State | See "The states". `-` for an `info` row. |
| Implementation | Paths from the repository's root, separated by `, `. Each must exist. |
| Acceptance | What must pass for the row to be done. A row that is not started may have none (item 195). Many rows share one criterion today: see "Acceptance criteria". |
| Evidence | References the gate can find in the tree, separated by `, ` (item 194). See "Evidence". |
| Env | Where the row's evidence ran: the strongest environment that all of it has run in, of `host` (tests and tools on the development host), `emu` (QEMU's software processor), `virt` (a guest on a real processor under KVM, with QEMU's devices and firmware), `hw` (a physical machine). |
| Review | Who reviewed the implementation: `none`, `agent` (an AI reviewer, recorded in the tree) or `person:<name>`. |
| Limitations | What is missing, or what the evidence does not show. |
| Decided by | The decision items that approved or changed the row. For a decision of an ADR these may be the items that accepted its whole ADR. `-` where the text is older than the decision sheet or no item touched it. |

## The states

| State | Means | The row must have |
|---|---|---|
| `not-started` | Nothing is in the tree for it. For a `rule`: nothing in the tree checks it, though the rule binds. | No implementation, evidence, environment or review. |
| `not-verified` | Something is in the tree, and no evidence for it that the gate can find. | An implementation and acceptance criteria. No evidence. |
| `partial` | Part of it is implemented, with evidence. | An implementation, acceptance criteria, evidence, an environment, and limitations that say what is missing. |
| `built` | Implemented, with evidence, but short of the row's scope or of its acceptance criteria. Evidence from QEMU, for a row whose scope is hardware, is this. | The same as `partial`. |
| `done` | Its acceptance criteria pass within its declared scope (item 193). | An implementation, acceptance criteria, evidence, and an environment at least as strong as its scope's. |
| `removed` | A decision took it out of scope. The row stays (item 196). | The decision item, and a line under "Scope changes" that names the row. |

The coverage figure is the `done` rows over the counted rows, with `built`, `partial`, `not-verified` and `not-started` printed beside it. `info` and `removed` rows are not counted. `partial` and `not-verified` are not in the owner's first six answers. They were added while the matrix was built, from the task's brief ("a requirement with no evidence in the tree is 'not started' or 'not verified'"), and the owner accepted them as decision item 221. Neither counts as coverage.

No kernel, loader or driver row can be `done` today: their scope is hardware, and their evidence is QEMU's and CI's virtual machines.

## Evidence

| Reference | Found when |
|---|---|
| `file:<path>` | The path exists. |
| `test:<file>::<name>` | The file holds `fn <name>(`. |
| `proof:<name>` | `framekernel/src/bootproof.rs` names a boot proof `"<name>"`. |
| `xtask:<command>` | `developer-tools/xtask/src/main.rs` has the command `cargo xtask <command>`. |

- The gate checks that evidence exists. Whether it passes is `cargo xtask check` and the boots.
- `virt` rests on CI's jobs that run `cargo xtask boot-matrix` under KVM (`.github/workflows/ci.yml`). Their results are in CI and in `docs/STATUS.md`, not in the tree's files.
- Under KVM the boot tests forgive three things that QEMU cannot show there, or that assume a software processor's timing: the last two steps of the VT-d pin proof and steps 3 and 4 of the AMD-Vi one (TASKS item 296), a small step of the TSC, and uneven fair shares (`kvm_forgives` in `developer-tools/xtask/src/main.rs`). They also do not ask there that a sender waited for a full virtio-net ring (ADR-0013 Amendment 4). QEMU's software processor proves those. A row whose proofs run in both says `virt`.
- A row whose evidence ran on hardware names its record: a file under `docs/hardware/records/` that holds a table with a row for each of Machine, Firmware, Source revision, Date and Result. The gate reads it. No other file under `docs/hardware/` is a record, the shortlist of machines to buy among them. The first record, `2026-11-20-latitude-m4-metal-small.md` (rental B, a bench server outside the declared scope), is named by no row, and no row is `done` on it (decision item 233).
- `agent` in the Review column means a record of a review covers the row's implementation: `docs/engineering/PRE_MERGE_REVIEW_2026-11-09.md`, `REVIEW_S3-5A_2026-11-10.md`, `REVIEW_S3-5B_2026-11-10.md`, `REVIEW_H2-STACKS_2026-11-10.md`, `REVIEW_T58_2026-11-14.md` (ADR-0008 Amendment 1's rows, D1 to D8, as built by TASKS item 58, and ADR-0013 Amendment 2's row, F9's fix), `REVIEW_T59_2026-11-14.md` (the S33 rows of the NVMe driver as TASKS item 59 left it at `97250ed`), `REVIEW_T63_B1_2026-11-14.md` and `REVIEW_T63_B2_2026-11-14.md` (ADR-0019's rows A3, A5 and Amendment 1, as built by TASKS item 63), `REVIEW_T171_2026-11-27.md` (rows S33-01, S33-10, S39-02, S39-04 and S61-07 as TASKS item 171 changed them), `REVIEW_T92_2026-11-20.md` (row A20-S1, the thread records, as TASKS item 92 built them), `REVIEW_T93_2026-11-21.md` (rows A20-S2 and A20-S3, the pin and the witness, as TASKS item 93 built them), `REVIEW_T94_2026-11-21.md` (rows A20-S6 and A20-S23, the FPU format and its proof, TASKS item 94), `REVIEW_T95_2026-11-21.md` (rows A20-S4 and A20-S5, the moves between the tables of contexts, TASKS item 95), `REVIEW_T96_2026-11-22.md` (rows A20-S1, A20-S2, A20-S4 to A20-S6, A20-S20, A20-S23 and S26-15, the move, its proofs and pinned mode as TASKS item 96 built them, though not its later floor fix), `REVIEW_T97_2026-11-21.md` (rows A20-S8, A20-S9, A20-S23, S27-03 to S27-05 and S27-10, the domains and equal capacity, TASKS item 97), `REVIEW_T98_2026-11-23.md` (rows A20-S5, A20-S7, A20-S10, A20-S23, A20-Am1, S26-07, S27-03 and S27-06, the idle pull, the kick and the ask, TASKS item 98), `REVIEW_T106_2026-11-22.md` (rows A20-S9, A20-S17, A20-S23, S27-04 and S27-10, the hardware's capacity and heat and its proof, TASKS item 106), `REVIEW_T100_2026-11-28.md` (rows A20-S2, A20-S11, A20-S23, S25-09 and S26-08 as TASKS item 100 built them; the eight before it were added to this list by TASKS item 101) and `REVIEW_T99_2026-11-29.md` (rows A20-S7, A20-S10, A20-S23, S26-07, S27-05 and S27-06 as TASKS item 99 built them, two reviews: the change and its answers), `REVIEW_T148_2026-11-29.md` (rows A20-S7 and A20-Am1's two-alone case as TASKS item 148 rebuilt it), `REVIEW_T194_2026-11-29.md` (row A20-S7's kick case as TASKS item 194 rebuilt it), `REVIEW_T203_2026-11-30.md` (row A20-S7's periodic pull, with the processors' ticks spread and the pass-over, as TASKS item 203 built them; two reviews and their answers), `REVIEW_T207_2026-11-30.md` (row A20-S7's kick case as TASKS item 207 placed its wake-ups), `REVIEW_T208_2026-11-30.md` (row A20-S7's count of the looks a stale published word drew, as TASKS item 208's part 1 built it), `REVIEW_T213_2026-11-30.md` (row A20-S7's kick case as TASKS item 213 made its verdict see the placement), `REVIEW_T239_2026-12-03.md` (rows A21-G1, A21-G2, A21-G3 and A05-Am12, the lent display and the stop before the last report, as TASKS items 239 and 242 built them; two reviews and their answers), `REVIEW_T240_2026-12-03.md` (rows A21-G2, A21-G4, A21-G5 and A05-Am12, the first frame a program draws, as TASKS item 240 built it; one review and its answers), `REVIEW_T255_2026-12-03.md` (row A13-Am4, the network card's proof in the verdict, as TASKS item 255 built it; two reviews and their answers), `REVIEW_T244_2026-12-04.md` (rows A05-K5, A05-K6 and A05-K9, the sealed images, as TASKS items 244 and 245, part 2, built them; one review and its answers), `REVIEW_T250_2026-12-05.md` (rows A08-C7, A03-K6, S24-06 and S24-07, the start-up slots and the processor that comes late, as TASKS item 250 built them; one review and its answers), `REVIEW_T274_2026-12-06.md` (row A21-Am1, the framebuffer mapped write-combining, as TASKS item 274 built it at `a016d4f0`; one review and its answers, whose fixes at `3efd6db3` were not reviewed again) in the same directory, or the two reviews of task 18b that `docs/engineering/TASKS.md` records. All are AI reviewers' work. The first read the code as it stood on 2026-11-09 and lists the files no reviewer opened: rows built from those files, and rows for work that came later with no review of its own, say `none`. Code the first review read and that has changed since, the move of the privileged code into the framework crate among the changes, has had no second reading.
- The second step-3 batch's work (memory objects, the kernel stacks' region and its slide, the kernel's random-number generator, events, ports and `clock_read`) is recorded in `docs/STATUS.md` under QEMU's software processor only. Its rows say `emu`, and so does a row that names one of its proofs beside older ones.

## Acceptance criteria

A row past `not-started` has acceptance criteria (item 195), and today most rows share theirs. The gate prints how many different criteria the rows have between them and how many rows the commonest one serves. When the matrix was brought up to the second step-3 batch, the 594 rows past `not-started` had 111 different criteria, and one sentence served 276 of them: "Its boot proofs pass on each declared machine (§74), and each of its negative controls fails the boot." That sentence says where a kernel row must be shown, and not what must be shown for that row. "Implement: Flushes." cannot be judged done by it.

A row gets a criterion of its own when the task that will finish it writes its contract (CLAUDE.md §78). The contract's acceptance conditions name the rows they complete, and each of those rows takes the condition that is its own, in place of the shared sentence. A row whose scope is hardware is not to be marked `done` on the shared sentence alone.

## What the rows do not quote

A row quotes a statement. The directive's headings, its code blocks (§8's `rust-toolchain.toml` and §81's tree) and its tables' header rows are not statements, and no row quotes them. They are held another way, so that what a row is stays as item 191 decided it: for each PART the gate takes those lines in order, with the fences and the rules between sections, and compares their SHA-256 with the one recorded here. A change to a heading or a code block fails the gate until someone has read it against that PART's rows and recorded the new digest. `00` is the header and `21` the final rules. With the rows' quotes, this holds every line of the directive that is not blank.

| Part | Headings and code blocks |
|---|---|
| 00 | 15ec2fef65ba78504dd581e830114ffa9b226115b57fdd11f94a44367f349c7a |
| 01 | 9574396467ce88db554ffc3f9463d575fadd2d4a78e739c7e2f9c8ab2f8e252f |
| 02 | 0fc357074d398a6a92b6df22615f45314c45c5218725249180c24150b0e8bf5f |
| 03 | 1baf9227f92dd3bb22eca681e089e4dc495584d04debad70ce4a0bb5edbecc6e |
| 04 | 0c31aadbb4e67324b30a914452e8fb910f3ae2910c0c95da512ec18a0d316935 |
| 05 | 2140b77afe72fa01aa4932cdadae16700e20cbf334c88a583414f21558acbbc6 |
| 06 | 0727dd4c05d1e5b9d06349d50ea10275424260949f1e0e5ede3f1f11c53db918 |
| 07 | 76eafee36394c6391c5b2645005aa7d409b69ec228a71df1539c7ae7aaf8489d |
| 08 | c1fae620c99305460bdca8acb6ba87ed048b5010af7be38c6bd656d6368a0268 |
| 09 | 82b0285f9a3046002a19fc5f06bd1386050dd1ee2bc01f557c5defb219c84f9e |
| 10 | 0332334d8453b7c9744f2b6d02989dba8eac20c6880b621b3005de136bfba630 |
| 11 | 7e08edbdda7b69aa4fe9f29df35881cd940900621b344903f2a5d54f167b6062 |
| 12 | ba9a64354cfa536144fc4db510b3bafa08f7214027919fc7b174ecd84806fa13 |
| 13 | 7672b9b030938006495901222993d738724455d8bfb74ebb62e86ad386edc551 |
| 14 | 224a445a3fd7c0c441625ad45f722e4665a5fdecdb5bd03c01365a3278345c99 |
| 15 | 37f071277ab5a139f0bd8a81c41771dbf2e55211ea5c3ffab97d0e970ad295c8 |
| 16 | ff95730353156b1a0c4288535e73052866023a6a4e6429980358a1cd61e75fc2 |
| 17 | 3f01f61de978143238058df16eb60f850d0cb390330e486d2b0ddb154051c193 |
| 18 | af0e96c63ae7f0bfaef4a84e4a42d28aca30db85f5307839391b2e79ae2ee372 |
| 19 | 4bc703e94e3122c59df2beb2c93b9a2f0d02109d4d6874472255dcb036f5e5f4 |
| 20 | 85e1453a710b02df34d8760c6d774d407ec4b617b87af3f798d0a69e5e685388 |
| 21 | 6670da65798f7994914b091f524374f1eb2308d2fd8e26efadd7074ffe3caf45 |

## The rows that move the figure

Two cells move the figure by themselves. A row marked `info` leaves the count, and a row marked `done` joins the rows that are covered. The gate does not judge either cell, so each takes two edits: the row's own, and its ID in the lists here. A row that is `done` or `info` and is not listed fails the gate, and so does a listed row that is not.

| List | Rows |
|---|---|
| done | H-05 |
| done | S1-03, S5-01, S5-10, S6-01, S6-02, S6-03, S6-04, S6-05, S6-06, S6-07, S6-08, S6-09, S6-10, S6-11, S6-13, S6-17, S6-18, S6-19, S8-01, S8-02, S8-04, S8-06, S8-08, S9-11, S10-04, S10-06, S11-01, S11-02, S12-01, S13-01, S13-12, S13-14, S13-15, S17-03, S17-26, S18-16, S18-17, S59-03, S59-13, S60-03, S60-11, S62-01, S62-16, S62-17, S72-08, S79-04, S82-19, S84-07, S84-11, S84-12 |
| done | F-01 |
| done | A08-D5, A15-D8, A18-V2, A18-V3, A18-V5, A18-V8 |
| info | H-01, H-02, H-03, H-04, H-09, H-10 |
| info | S1-01, S1-02, S1-07, S1-75, S1-102, S4-01, S4-02, S4-03, S4-04, S4-05, S4-06, S4-07, S4-08, S4-09, S4-10, S4-11, S4-12, S4-13, S4-14, S4-15, S5-02, S7-01, S12-03, S14-12, S17-24, S49-30, S63-07, S71-12, S77-01, S79-01, S80-02, S82-18 |
| info | P9-01 |
| info | F-42 |
| info | A03-K2, A05-F19, A05-G10, A06-F6, A09-H8, A11-N11, A12-C5, A12-C7, A13-R8, A16-Am2, A17-Z11 |

## Decision items

Every answered item of `docs/engineering/OWNER_DECISIONS.md` is named in the "Decided by" cell of at least one row, or is listed here (item 191). `none` means the item asks for nothing that a row could carry. `owed` means its rows are owed: the text that holds its decision is not in this tree yet (the owner accepted this kind of entry as decision item 222).

| Item | Rows | Why |
|---|---|---|
| 18, 145 | none | Each is a permission to download named specifications and test vectors once. |
| 292 | none | The acceptance of an independent similarity check in place of CLAUDE.md §3's read-and-write split, for one test-only fixture (TASKS item 40). A record of a deviation. |
| 22 | none | A permission to push one branch and open one pull request. |
| 23 | none | A comparison of two AMD manuals with AMD's own copies, done once. |
| 70, 161 | none | How pull requests are offered: at 100 commits, and pull request 15 at 76. A rule of process that no statement of the directive or decision of an ADR carries. |
| 350 | none | The rental policy after rental F: one more bench rental (rental G), then a pause until two questions free testing cannot answer can share one rental, or a machine in the declared scope is available. A rule of spending that no statement of the directive or decision of an ADR carries. |
| 351 | none | A confirmation that CLAUDE.md §3 and items 91 to 97 stand: vendor-contributed Linux driver code is read only as a reference, never used directly. It changes no statement. |
| 354 | none | The owner's instruction of 2026-11-22: no more bench rentals, which replaces item 350's pause. Rental I was stopped before anything was bought, and the ledger stays at eight rentals, $6.48. A rule of spending that no statement of the directive or decision of an ADR carries. |
| 356 | none | Where the progress page lives and how it is found: linked from `README.md`, and moved to the repository root by TASKS item 137. A rule of where a generated page is kept, which no statement of the directive or decision of an ADR carries. |
| 357 | none | How the progress page is laid out: clean and clear, with the four states as separate percentages, built by TASKS item 137. A rule of how a generated page reads, which no statement of the directive or decision of an ADR carries. |
| 369 | none | GitHub milestones M0 to M13 and "Server edition", with no due dates, each linking to its exit tests in `docs/ROADMAP.md`. A view of the roadmap, which no statement of the directive or decision of an ADR carries. |
| 370 | none | One GitHub Projects board, created by the owner, that shows the generated issues by state. A view of the backlog, which no statement of the directive or decision of an ADR carries. |
| 371 | none | Issue forms, a pull request template and labels by type and area. A rule of how outside contributions arrive, which no statement of the directive or decision of an ADR carries. |
| 372 | none | A code of conduct, the Contributor Covenant 2.1, with the contact address the owner chose for reports (its note of 2026-11-26). A rule of the project's community, which no statement of the directive or decision of an ADR carries. |
| 373 | none | GitHub Discussions switched on, for questions. A repository setting, which no statement of the directive or decision of an ADR carries. |
| 374 | none | The progress page shows each specification, standard and protocol the project relies on, with its requirement rows by state, built by TASKS item 151. A rule of what a generated page shows, which no statement of the directive or decision of an ADR carries. |
| 380 | none | A decision not to adopt nine proposed test tools and practices (cargo-nextest, static_assertions, trybuild, rstest, mockall, insta, Criterion, cargo-mutants for now, `custom_test_frameworks`) and bolero beyond item 375. No statement of the directive or decision of an ADR carries a tool that is declined. |
| 167, 190 | none | How task 18b and the randomized model of its policy land: through pull request 16. Rules of process. |
| 224–228, 231–236, 343 | none | How rented bench machines are used: the provider, the budget cap, who signs up and holds the credentials, the order of the rentals, how Intuence Operating System boots there (items 231 and 236), what is kept and where, what a bench record may claim, no self-hosted runner, and rentals through Latitude's API (`docs/research/2026-11-12-first-bare-metal-boot.md`); item 343, a second bench board, was accepted and then withdrawn the same day. Rules of process for bench equipment, which ADR-0009 A1 keeps outside the declared scope. |
| 409–413, 416 | none | `AGENTS.md`, the working instructions for every AI tool: the file and its pull request, its code owners, a gate on it (TASKS item 210), a folder's own file, and its first section, "Ethics come first" (item 416, its text accepted by pull request 94's merge). Rules of how agents work in the repository, which no statement of the directive or decision of an ADR carries. |
| 417, 418, 425 | none | When and how the owner switches on TASKS item 150's issue mirror: once TASKS item 215's rename is on `main` (item 425, in place of item 417's "once batch 12 is on `main`"), through the repository variable `INTUENCE_ISSUES_APPLY`, after the first read-only plan is read, with a second run that plans nothing. A repository setting and its steps, which no statement of the directive or decision of an ADR carries. |
| 419, 420 | none | What the public index publishes and when: each records pull request proposes the additions to `files.json`, source and documents only, and one catch-up pull request after batch 12. A rule of publication, which no statement of the directive or decision of an ADR carries. |
| 431–436 | none | The product's name changes again after a trademark search: a chosen name subject to a lawyer's check, kept out of the repository until it is filed; the rename after the lawyer, with pull request 99 closed; `main` unfrozen for batch 13; how the name is written. Decisions of naming and process. CLAUDE.md's header carries the name, and changes with the rename's revision (item 432). |
| 437 | none | Under KVM, a boot may pass when delivery's pulled phase saw no crossing, while each `boot-matrix` run still needs one (TASKS item 221). A rule of a test runner, which ADR-0013's delivery row and ADR-0020's note of 2026-11-25 describe and no requirement row carries. |
| 438, 439, 440, 441 | none | How the sessions work together, with a Founder session deciding on the owner's behalf within limits the owner confirmed (440, the owner's instruction; 438 and 439 decided by the Founder session under it); branch protection on `main`, the owner's setting, with `check` the one required check. The Founder session gives the word for merges to `main` (441, the owner's answer). Rules of process and a repository setting, which no statement of the directive or decision of an ADR carries. |
| 442, 443, 444, 445 | none | How the sessions are run (442) and four funding decisions (443), decided by the Founder session under item 440; the authorship facts published (444) and the framekernel credit with VNBF §8's editorial fix (445), the owner's answers. Rules of process and publication, which no statement of the directive or decision of an ADR carries. |
| 448 | none | What an EXE's manifest and sections hold, for the first program (VNBF erratum EX3), decided by the Founder session under item 440. An erratum to the format's specification, which rows S43-01 to S43-13 follow and no statement of the directive or decision of an ADR carries. |
| 449 | none | The new name published in the README, which ends item 436's privacy, before the rename (item 432). A decision of publication, which no statement of the directive or decision of an ADR carries. |
| 451 | none | The downloads for the similarity checks of TASKS item 224, allowed by the owner; no new report for the reserved-memory test crate, decided by the Founder session; and Asterinas's source not asked about until checks 1 to 5 are done. Rules of process, which rows S6-12 and S6-16 rest on and no new requirement carries. |
| 452 | none | Three points of the program format that errata EX2 and EX3 left open: the suite of the role `system-boot-program`, an EXE's `build_id` checked, and the rules of nested maps (VNBF errata EX4 to EX6), decided by the Founder session under item 440. Errata to the format's specification, which rows S43-01 to S43-13 follow and no statement of the directive or decision of an ADR carries. |
| 453 | none | The owner's signed statement of how the project was written, published as `docs/AUTHORSHIP.md`. A decision of publication, which no statement of the directive or decision of an ADR carries. |
| 455 | none | The order of work, with a developer alpha first, and which documents-only pull requests need no word of their own (item 430 made more exact). A direction of the work, which no row carries. |
| 456 | none | The owner's direction for the product, and two new roles: QA, held by lane D, and an HCI Architect (TASKS items 258 and 259). Their rows come with the next revision of the directive, whose text the owner accepts. |
| 457 | none | Six answers on how people use the system: disk sharing, no start without installing, installing without sight, WCAG 2.2 AA as the aim, three languages, and a trial on paper. Aims for rows that exist (§21, §23, §50, §51, §72), which the roadmap's notes to M8 and M9 name. |
| 458 | none | The reference files that the records missed, and Asterinas's framework directory, compared by the CTO session alone: the owner's answer, and an exception to item 94 for this check. A rule of process, as item 451's. |
| 459 | none | The corrected statement of authorship and the seventh comparison report, signed by the owner. A decision of publication, as item 453's. |
| 466 | none | The repository's "Sponsorships" setting switched on, and two lines of the public Sponsors profile corrected to what the alpha will do: the owner's answer. A decision of publication, as item 453's. |
| 467 | none | Pull request 128 merged before its last checks had ended, on the owner's word, and item 430's rule for a file that no build, test or workflow reads. A rule of process, as item 430's. |
| 469 | none | The public site brought up to date under the name Intuence Operating System, and three more monthly tiers on the Sponsors page: the owner's words. A decision of publication, as item 453's. |
| 470 | none | The repository's new address, once the attorney says that the name is fine: the owner's answer. A decision of naming, as item 435's. |
| 472 | none | What the alpha's package changes before it is published: the Founder session's answer. Texts and files of a development snapshot, and no requirement of the matrix changes. |
| 473 | none | A start of the alpha's package that fills a Mac's screen: the Founder session's answer. An option of a start file of a development snapshot, as item 472's. |
| 474 | none | AMD's IOMMU specification kept under its agreement, with stricter rules for reading and quoting it: the owner's answer. A rule of process, as item 458's. |
| 475 | none | The owner's application to register the name Intuence Operating System in class 42, reviewed, confirmed and paid, with the attorney's report on availability still to come, and the owner's go for the repository's rename: the owner's words. A decision of naming, as item 470's. |
| 477, 478 | none | A host finding on GitHub's Mac waived for one merge (477), and wait timing on a slow host ending "not measured", never a pass, with the tester's words for it (478): the Founder session's answers. Rules of merging and of a test runner, as item 437's, which TASKS item 278 and ADR-0013 describe and no requirement row carries. |
| 481 | none | An IPI sent only after the stores it announces are visible, with a gate on the one place that sends it: the Founder session's answer. A rule of the code that ADR-0008's note of 2026-12-06 carries with TASKS item 281, under ADR-0008 C7, whose row does not change. |
| 483 | none | The repository's rename waits for the trademark attorney's result on the name, and still needs the owner's go on the day: the owner's answer. A decision of naming, as items 470 and 475. |
| 484 | none | No task or session is stopped in the middle by the usage limit, and pace does not matter: the owner's words, made a rule by the Founder session under item 440. A rule of working, which no row carries. |
| 485 | none | Ultrareview, an AI review in Anthropic's cloud that only the owner starts, is the deeper review for sensitive batches; a person still signs §3's similarity check, and it is never called a human review: the owner's answer. A rule of review, which no row carries. |
| 486 | none | Ultrareview runs on its free runs only, never on usage credits: the owner's answer, which narrows item 485. A rule of review and of spending, which no row carries. |
| 487 | none | One ultrareview run goes on the root of trust, through draft PR 287, which is never merged; two are kept; and the project's own AI sessions read the rest of the repository in TASKS item 287: the owner's answer, which narrows items 485 and 486. A rule of review, which no row carries. |
| 488 | none | `docs/AFTER_THE_ALPHA.md` is the plan after the alpha, with the changes of items 489 to 492: the Founder session's decision under item 440. A decision of plan, which no row carries until its tasks have ADRs. |
| 489 | none | The interfaces after the alpha are decided by the owner or by the Founder session under item 440, each as a numbered ADR: the Founder session's decision. A rule of process, as item 440's. |
| 490 | none | Typed input does not wait for the SDK's diagnostics interface; ADR-0011 N14's order stands: the Founder session's decision under item 440. It changes no accepted text, so no row moves. |
| 491 | none | What the key-input ADR must say: the Founder session's decision under item 440. Its rows come with ADR-0022. |
| 492 | none | One ADR for text and the first controls, with Arabic designed in from the start: the Founder session's decision under item 440. Its rows come with that ADR. |
| 493 | none | FAT16 from ECMA-107 for the first system partition on QEMU's disk: the Founder session's decision under item 440. Accepting Microsoft's FAT32 agreement stays the owner's, after an attorney. Its rows come with the storage ADR. |
| 494 | none | The installer onto a virtual disk under QEMU, and its name: the Founder session's decision under item 440. Its rows come with the storage ADR. |
| 495 | none | The key-input ADR draft is the one piece that starts now: the Founder session's decision under item 440. A decision of order, which no row carries. |
| 497 | none | How the tester's pages hold TASKS items 269, 282 and 288 in their rows: the Founder session's decision under item 440. Words and layout of a development snapshot's pages, which no row carries. |
| 498 | none | TASKS item 270's roadmap links the page after the alpha and drops "the diagnostics interface first": the Founder session's decision under item 440. It changes no accepted text, so no row moves. |
| 499 | none | Three exact lines of TASKS item 269's start files may hold "wrong", with a control: the Founder session's decision under item 440. An exception to a test of a development snapshot's words, which no row carries. |
| 500 | none | Two exact mark forms, "(expected here)" and "(N of them expected here)", in TASKS item 282's results, with a control: the Founder session's decision under item 440. An exception to the same test, which no row carries. |
| 512 | none | The private key that CI's fuzz findings are sealed to is the owner's alone, with three conditions on making it, keeping a decrypted input and replacing a lost key: the Founder session's decision under item 440. A rule of keys and of process, which TASKS item 290 carries and no row does. |
| 513 | none | Page 1's note "One X is expected in this row." goes from every row once a check has ended not checked: the Founder session's decision under item 440. Words of a development snapshot's page, as item 497's. |
| 514 | none | `supply-chain/*/imports.lock` keeps the imported audit sets' reviewer and publisher fields as cargo-vet writes them, under seven conditions: the Founder session's decision under item 440. A rule of records, which CONTEXT_PROTOCOL §4 and TASKS item 214 carry and no row does. |
| 515 | none | The name's application has not moved forward with the attorney, who was asked to wait, and a second name, kept out of the repository, goes to the attorney's search in classes 9 and 42: the owner's words. A decision of naming, as items 470, 475 and 483. |
| 518 | none | The CPU accounting proof's 10% clause may end "not measured" in the package's test alone, where its 1% clause and busy time held and a sign of a slow host came before it, never a pass: the Founder session's answer. A rule of a test runner, as items 477 and 478's, which TASKS item 295 describes and no requirement row carries. |
| 519 | none | Intuence is the product's name, adopted after the attorney's search of the Trademark Registry: the owner's words. A decision of naming, as item 515. |
| 520 | none | An application for Intuence has been submitted to the registry: the owner's report. A record of a legal step, which no row carries. |
| 521 | none | The name is public, and the rename runs as TASKS item 263 under item 432's contract: the owner's words. A decision of naming and of order, which no row carries. |
| 522 | none | The product's full name is always Intuence Operating System, never shortened: the owner's words. A rule of naming, which no row carries. |
| 524 | none | The repository's address becomes `vighnesha-os/intuence`, renamed by the owner on 2026-12-10, in two steps: the owner's words. A decision of naming, which no row carries. |
| 531 | none | The public site says Intuence Operating System now, before the rename runs: the owner's words. Carried out by pull request 328. A decision about the public site, which no row carries. |
| 532 | none | Until the weekly reset on 2026-12-16, no session checks usage before a step: the owner's words. A rule of working for one week, which no row carries. |
| 536 | none | The MIT licence's copyright line becomes "Copyright (c) 2026 Intuence Operating System contributors": the owner's words. A decision on a licence notice, which no row carries. |
| 537 | none | The owner sets `INTUENCE_ISSUES_APPLY`, the issue mirror's switch, after the rename: the owner's words. Carried out by the owner. A repository setting, which no row carries. |
| 538 | none | The coordinating session renames the repository's description, its topic and the project board to Intuence Operating System: the owner's words. Carried out on 2026-12-11. Settings of names, which no row carries. |
| 539 | none | The cloud threads read the units their first passes of TASKS item 287 left unread in areas A, C and E: the owner's words, given in the Founder session. Done the same day. A review's reading, which no row carries. |
| 540 | none | TASKS item 287's review goes to threads in the owner's Claude Project: the owner's words, given in the Founder session. Done on 2026-12-11. How a review is staffed, which no row carries. |
| 541 | none | The owner allows `download.qemu.org` in the cloud Project, so its threads may boot QEMU: the owner's words, given in the Founder session, which set it at the owner's request on 2026-12-11. An account's setting, which no row carries; the boots are evidence under emulation only. |
| 542 | none | The Intel manuals and the NVMe specifications the owner downloaded are used freely by every session: the owner's words, given in the Founder session, read under item 440 as use only, paraphrased and cited by section, kept out of the repository. A decision on documents' terms, which no row carries. |
| 543 | none | Every session reads and works with the 1M context window, and only with it: the owner's words, given in the Founder session, read under item 440 as whole chapters in one pass, no cheaper model for sessions or subagents, and, to carry out that instruction, Opus 5.5's compaction window set to 1M by the Founder session (item 440) and confirmed by the owner. A rule of working, which no row carries. |

## Scope changes

One line for each approved change to what the product covers (item 196): the decision items, the date, what changed and the rows it touched. A row that a change took out of scope is `removed` and is named here. `A14-*` means every row whose ID starts with `A14-`.

| Item | Date | What changed | Rows |
|---|---|---|---|
| 1–4 | 2026-11-08 | IntuenceFS v0 is a read-only bring-up format that never ships in an approved release. Writing, crash consistency and integrity belong to a successor format with its own ADR (ADR-0006). | A06-* |
| 33–39 | 2026-11-09 | The SDK-only rule reaches every first-party client, not only the GUI: command-line tools, the shell, the terminal, the recovery console and system services (ADR-0011; CLAUDE.md 7.2, §48 and §70). | A11-N*, S48-*, S70-15 |
| 71–76, 81 | 2026-11-10 | Intuence Server is added: an edition of the same release with the full native desktop, a KVM guest as its first platform, administration through the native GUI, and four SDK areas of its own (ADR-0014; CLAUDE.md 7.3). | A14-S*, H-01, S49-26, S49-27, S49-28, S49-29, S74-17, S82-15, S82-16, F-12 |
| 78 | 2026-11-10 | Secure Boot defaults to the project's own keys, enrolled by users and OEMs. The first stage signed by Microsoft waits for an organisation that can hold that signature (ADR-0002 Amendment 1). | A02-B7, A02-Am1, S19-15 |
| 80 | 2026-11-10 | DisplayPort first. HDMI 2.1's high-rate modes wait until their licensing allows an open implementation (ADR-0015 D7). | A15-D7, S36-14 |
| 82–87 | 2026-11-10 | Every device standard is reached through the SDK in three layers, with dangerous operations behind rights of their own. Thunderbolt is part of the USB4 interface, radio drivers wait for a legitimate source, and USB4, Thunderbolt, Wi-Fi and Bluetooth come at M10 on physical hardware (ADR-0015). | A15-*, S31-17, S31-18, S31-19, S35-14, S54-19, S54-20, S82-17 |
| 88–90 | 2026-11-10 | The hardware scope narrows to Intel platforms of 2026 or later and AMD platforms of 2026 or later with Zen 5 or newer cores. Older machines are bench equipment. The kernel names the core generation and never refuses on it, which replaces ADR-0009 H2, and the installer's answer is decided at M9 (ADR-0009 Amendment 1). | A09-*, H-08, S24-18, S24-19, S24-20 |
| 117 | 2026-11-10 | "Administration only through the GUI" becomes "the GUI is always enough, and nothing needs a terminal". Remote desktop must exist before the Server edition ships, and unattended installs apply a signed provisioning document (ADR-0014 Amendment 1). | A14-A*, S48-14, S48-15, S48-16, S48-18 |
| 283–290 | 2026-11-13 | The kernel uses every processor the MADT enables, whatever the count: per-processor state is sized at discovery and no processor count is compiled in, which replaces C6's 64 indexes (ADR-0008 Amendment 1). | A08-C6, A08-D1, A08-D2, A08-D3, A08-D4, A08-D5, A08-D6, A08-D7, A08-D8 |
| 295–299 | 2026-11-14 | The whole operating system as SDK reaches the host tools and the layers above the kernel. The host tools become libraries that `xtask` calls, and the Developer SDK once Intuence Operating System hosts its own builds; §49 gains Intuence UI, Windows and display, Desktop shell, Settings, Time and Developer tools; the shell has no private interface; and a module shared between SDK domains gets a first-party interface (ADR-0011 Amendment 4; CLAUDE.md 7.9). | A11-T1, A11-T2, A11-T3, A11-T4, A11-T5, S49-32, S49-33, S49-34, S49-35, S49-36, S49-37, S49-38, S70-17 |
| 301–307 | 2026-11-14 | ACPI 6.6 is implemented as everything it asks of the operating system on x86-64. Its content for Arm, RISC-V and LoongArch processors and the compilers for ASL and the data tables' language are out of scope; the firmware's AML runs in a user-mode service; and no ACPI row is done until a machine in the declared scope runs it (ADR-0019). | A19-* |
| 316 | 2026-11-20 | ADR-0013 Amendment 3 ends. TASKS item 73 makes a reclaim whose shootdown stalls ask again instead of losing the stack, and the change that lands it (`c548658d`) removes `cargo xtask`'s report of lost stacks and its second run on the oversubscribed software-processor machines: a lost stack fails the boot on every machine (R8). | A13-Am3 |
| 517 | 2026-12-09 | The images are the same bytes whatever Linux or macOS host builds them. Windows hosts are outside that, because Cargo 0.101.0 hashes each path package's folder as text with the host's separator into `-C metadata`, until a §15 toolchain upgrade shows that Cargo has changed (TASKS item 294). Release and tester images are built on Linux. | S75-05, S75-06, S75-07 |

## What the gate checks, and what it does not

`cargo xtask requirements-gate` fails when:

- a file here is not a table with the columns above, or a cell holds a value the column does not allow;
- a row has no owner, or an owner that is not one of §1's roles;
- an ID is used twice, or a row is in the wrong file or out of its source's order;
- a statement or a decision has no row, or a row quotes what its source does not say;
- a row's state lacks what the table of states asks for, or names an implementation or evidence that is not in the tree;
- a row is `done` on evidence from a weaker environment than its scope, or says its evidence ran on hardware and names no record the gate can read;
- a row is `done` or `info` and the lists above do not name it, or they name a row that is not;
- a heading, a code block or a table's header in the directive is not as its PART's digest records it;
- an answered decision item is neither named by a row nor listed above, or a row names an item the sheet does not hold as answered;
- a `removed` row is not named by a scope change with its item;
- the revision at the top of this page is not the directive's;
- it read no row at all.

It does not check:

- whether an owner, a scope, a kind, acceptance criteria or a state is the right judgement. The figure moves with the kind and the state, and there it rests on review that has not happened: the lists above make such a change a second, visible edit, and no more;
- whether a row's criterion is its own: most are shared (see "Acceptance criteria");
- whether evidence passes, where it ran, beyond a hardware record's form, and who reviewed a row;
- whether the body of an ADR's decision changed under an unchanged title. The owner accepted this limit as decision item 223: whoever changes an ADR's decision brings its row up to date by hand.

## Changing the matrix

- **The directive changes.** The gate names each new statement, with the first cells of its row, and each row whose statement is gone. Change the quote of a statement that was reworded. Delete the row of a statement that was deleted, unless a decision took it out of scope: then mark it `removed`. Then change the revision at the top of this page.
- **An ADR is accepted or amended.** Add a row for each new decision to its `adr-NNNN.md`, or add the file.
- **The owner answers a decision item.** Name it in the row it decided, or list it above.
- **Work lands.** Change the row's state with the cells that state needs, and give the row the criterion its task's contract writes for it (CLAUDE.md §78). A row that becomes `done` is added to the list of done rows above.
- **A row's state changes, or the roadmap places a row or gives a milestone's state.** Run `cargo xtask progress` and commit `PROGRESS.md`, at the repository root, with the change: `cargo xtask check` refuses a page that is not the one the tree generates.
- **A heading or a code block of the directive changes.** Read the change against that PART's rows, then record the digest the gate prints.
- **Something runs on a machine.** Write its record under `docs/hardware/records/`, with the machine, its firmware, the source revision, the date and the result, and name it in the rows it is evidence for.
- **A state never goes up on memory.** It follows what the tree shows: `docs/STATUS.md`, the boot proofs, the tests and the gates.
