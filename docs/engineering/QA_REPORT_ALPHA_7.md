# QA report 7: TASKS item 334's texts in the package of `main` after batch 32, on macOS

> 2026-12-09: the product's name became Intuence Operating System (owner items 519 to 522), and its formats took new names (owner items 523 and 526 to 529). Entries written before the rename keep the earlier names; [EARLIER_NAMES.md](EARLIER_NAMES.md) gives each one's new form.

| | |
|---|---|
| **What this is** | **A check of TASKS item 334's texts, not an attempt at a pass.** The Founder session ruled it so (item 440). It covers the tests that read `START-HERE.txt` and the start, and the file's own checks. **No pass is claimed:** E3 cannot pass before TASKS item 22 lands. The whole list runs again on the first file after it |
| **File** | `intuence-operating-system-0.1.0-dev-85eac19d9eed-not-for-publication.zip`, 19,945,152 bytes. SHA-256 `ae993e869496f6260b1643ee55e88d942be88e4f2d6032b02041cb313e23410c` |
| **Its `MANIFEST.txt`** | SHA-256 `4a7a137491f2234fd14680e194265133a6dbcbc494dd16b9564b5a79a4f0d499` |
| **Compared first** | Built here from `85eac19d9eedb08fe6c834b274a599897cdd84e4` (batch 32, pull request 396) with `cargo xtask package`, in two clean folders: the same file both times. **GitHub's jobs on Linux, both of them, and on macOS built the same number** ([run 48960976318](https://github.com/vighnesha-os/intuence/actions/runs/48960976318)), **so by `QA.md`'s rule 3 they count for this file.** Windows built `0cdc66d30d95f67cb03ab41c7051b1cb5c6da9c94345b1614b079bd2e190d9a1` (owner item 517). `main`'s next commit, `9e33ddb2`, changes no file that the package is built from |
| **Against report 6's file** | File by file, it differs only in `START-HERE.txt` (TASKS item 334) and in `MANIFEST.txt`'s two lines, one for the commit and one for `START-HERE.txt`. The kernel, the loader, the start files, the test disk and the rest are the same bytes. So [`QA_REPORT_ALPHA_6.md`](QA_REPORT_ALPHA_6.md) holds for everything else, E3 and E5 with `--headless` failed among it |
| **What was found** | `START-HERE.txt` has TASKS item 334's two instructions as written, each line within 80 columns, and nothing else of it changed. Every test run here that the tool could read gave report 6's result: 45 passed. **The tool counted one FAILED, which is its own fault:** the headless start's last page stood less than a reading (below). D7 was not run, since the screen was locked |
| System | macOS 27.0.1, Apple M1 Max, QEMU 11.1.3 from Homebrew, on mains power. QEMU emulates the processor on this Mac. **The screen was locked,** and nobody woke it. No start filled the screen |
| Who and when | TASKS item 258, on 2026-12-12, 10:05 to 10:10 UTC: one AI session (lane D), with the tool `developer-tools/alpha-qa` as it is on `main` (TASKS item 302, `5ae8e758`), in two turns of the Mac. 10 starts. **No person has tried the package, and no person has reviewed this report or the tool** |
| Not independent | The two example programs (TASKS item 256), the tool (TASKS item 302) and TASKS item 334's texts are lane D's own |

The tests are those of [`QA.md`](QA.md).

## TASKS item 334's texts, as packed

Read back from the ZIP file, under "What this is":

```text
  Start this version only in QEMU, with its start file: never in another
  virtual machine program, and never on a computer itself. It has none of
  the protections that a real computer needs.
  Keep its files in the folder you unpack them to. Never copy them to the
  partition a computer starts from. Copied over that computer's own
  EFI\BOOT\BOOTX64.EFI, this version's boot file could start it on that
  computer, or stop the computer from starting its own system.
```

They replace report 6's two lines, "This version starts in QEMU only: in no other virtual machine program, and not on a computer itself."

- **Every other line of the source** stands in the packed file, in order, and no placeholder is left.
- **The seven lines are 45 to 73 columns.** Three other lines are wider than 80, as they were in report 6's file:
  - the title, 89;
  - the rule under it, 89;
  - the line that names QEMU's tested version, 88.

  All three are filled in from placeholders with the product's full name (below).

## The tests run

| # | Result | What was seen |
|---|---|---|
| A1 | **passed** | `shasum -a 256` gives the number above, and so does the file of lines for the page |
| A3 | **passed** | Eleven files, ten checksums that match, the licences and the notices. None of the kinds of value looked for, outside the project's own public address |
| A4 | **passed** | The same file from two folders, and the same number as GitHub's Linux and macOS jobs |
| A5 | **passed** | It starts from a folder named `పరీక్ష, కొత్త` |
| B1 | **passed** | `sh start.sh --headless`, and `sh start.sh` in a window: page 1 after 2.3 s, the last page after 35.9 s |
| B4 | **passed** | No question on its terminal, and no port |
| C1 | **passed** | Page 1 after 2.0 to 2.1 s in three starts |
| C2 | **passed** | At most 3.9 s without a new mark. The picture stood 7.9 to 8.0 s |
| C3 | **passed** | The last page after 34.6 to 34.7 s, and 35.9 s in a window |
| D1 to D5 | **passed** in three starts kept off the screen and one in a window. **Not run** for the headless start | Both pages, letter by letter, the examples' results, and every statement of the last page against the record. The headless start ends within a second of its last page, and this time no reading fell on that page: D3 to D5 are not run for it, and the tool's D2 "FAILED" for it is its own fault (below). Page 1's marks were read whole, 86 and one X of 87, in one start, and in part in the others |
| D7 | **not run** | The screen was locked |
| E8, E9 | **passed** | 632 lines, complete, with the release in it, and named in `START-HERE.txt`. None of the kinds of value looked for |
| F1 | **for a person** | Ended from outside, through QEMU's monitor as closing its window does: nothing is left |
| F2 | **passed** | Closed while page 1 was up, and Control+C: nothing runs on, and the record is readable up to there |
| F3 | **passed** | Nothing of ours or of QEMU's outside the folder |
| G1 to G4 | **passed** | The same pages again, the record of the start before kept as `START-HERE.txt` names it, a start after two broken off, and one from a moved folder |
| H1 to H3 | **passed** | No new port, no file but the package's own and QEMU's firmware, nothing sent |

**Not run, by the ruling:** the tool's `machine`, `long`, `timer`, `fullscreen` and `faults` groups, and the tests left to a person. They read neither `START-HERE.txt` nor anything that changed, and report 6 holds for them.

## The tool's own fault

**D2 for the headless start:** "page 1 had its six rows, and no last page came after it".
- The start ended by itself within a second of its last page, and none of the readings, four a second, fell on that page. The tool's README names this race.
- The tool then counts D2 as failed, where it should say "not run", as it does for D3 to D5.
- This is a ninth repair, T9, for TASKS item 302's second piece, beside T1 to T8 of report 6. It is the coordinating session's to number.

## GitHub's runs

[Run 48960976318](https://github.com/vighnesha-os/intuence/actions/runs/48960976318) of "Test the package", at `85eac19d`, all five jobs green. It is the project's own test, `cargo xtask package-test`.

| System | QEMU | Processor | Finished in | Without disk, IOMMU and second processor |
|---|---|---|---|---|
| Ubuntu 24.04 | 11.1.3, as the boot tests pin it | Through KVM, and then the software processor | 37.3 s and 36.2 s | "86 of 87 checks passed. 1 FAILED. Please report it." |
| Ubuntu 24.04 | Ubuntu's own 8.2.2 | Through KVM. Its software processor was refused, in words | 36.9 s | The same |
| macOS | 11.1.4 from Homebrew | Software | 47.0 s | "85 of 87 checks passed. 1 FAILED, 1 not measured. Please report it." |
| Windows Server | 11.1.0 | Software. This is not Windows 10 or 11 | 38.2 s | "86 of 87 checks passed. 1 FAILED. Please report it." |

In all four, `--full-screen` was refused where there can be none, the lines for a tester fetched and compared the file, and a changed kernel was refused twice. On Windows the job could not test ending a start. Each job's log is kept by QA, outside the repository. **No person has run the package on Linux or on Windows.**

## What a stranger would stumble over

- **Three lines of `START-HERE.txt` are wider than 80 columns** once the product's full name is filled in:
  - the title, `Intuence Operating System 0.1.0-dev, build 0: a development snapshot, not for publication`, at 89;
  - the rule of `=` under it, at 89;
  - `Intuence Operating System was tested with QEMU 11.1.3. Another version may work, and`, at 88.

  A terminal of 80 columns breaks them. They were so in report 6's file too, and are not TASKS item 334's. For lane B, whose file it is.

## How it was done

- **Two clean scratch checkouts of `85eac19d`** each built the package with `cargo xtask package`. A script held the file against report 6's, member by member.
- **The tool,** `alpha-qa` as `main` has it, ran its groups `file`, `start`, `window` and `compare`. A script then read `START-HERE.txt` from the ZIP file, held its source's lines against it, and measured every line.
- **GitHub's five job logs** were read with `gh` and kept.
- Every run was inside `cargo xtask exclusive`, each step under a time limit.
