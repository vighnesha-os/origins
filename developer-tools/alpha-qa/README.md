# alpha-qa

QA's driver for the alpha's package (TASKS items 258 and 302). It starts a package that is
already built as a tester starts it, with the package's own `start.sh`, and writes each test of
[`docs/engineering/QA.md`](../../docs/engineering/QA.md) as passed, FAILED, not run, or for a
person, with what it saw.

It is a host tool, never part of Intuence Operating System. It is std only: no third-party crate
and no first-party one. It builds nothing, and `cargo xtask` never calls it. It runs on macOS and
on Linux. Elsewhere it compiles, says so, and exits non-zero.

## What it does

- It unpacks the ZIP file with the system's own tool (`ditto` on macOS, `unzip` on Linux), and
  names files by SHA-256 from the system's own tool (`shasum` or `sha256sum`).
- It starts `start.sh` with a stand-in for `qemu-system-x86_64` first in `PATH`. The stand-in is
  this program under QEMU's name. It records QEMU's command line and process number. It replaces
  `-monitor none` with a monitor on a Unix socket in the tool's own temporary folder. It makes at
  most one change the test asks for, and then it becomes the real QEMU, which keeps its process
  number.
- It reads the machine's screen four times a second through that monitor (`screendump`), once a
  second on a screen larger than the start file's 1280 by 800, which shows no page, and
  reads it into letters with the font's glyphs in
  [`tests/fixtures/letters.txt`](tests/fixtures/letters.txt). It compares the two pages with
  [`docs/design/ALPHA_SCREENS.md`](../../docs/design/ALPHA_SCREENS.md) letter by letter. Only the
  numbers and the words the page gives as cases may differ.
- It reads `intuence-log.txt`, and holds the pages against it.
- A last page counts once it stands still: two readings in a row the same, or one taken after
  the record has its last line, which the kernel writes only once it has drawn that page. QEMU's
  picture can be taken while a page is being drawn, with rows half there.
- It times page 1, the marks, the picture and the last page. The picture is timed as the
  longest it stood unchanged, from its first reading to the first that differed: before it, the
  screen can stand in one colour for a time while the test program holds the display. C2 lists
  each screen between page 1 and the last page, with the record's last line at the time.
- A start whose last page must be read is made as `sh start.sh` makes it, in a window, with
  the stand-in keeping QEMU's window off the screen (`-display none`). A headless start ends
  within a second of its last page; this one stays on it until the tool ends it through the
  monitor. When none of a headless start's readings falls on its last page, D2 to D5 are "not
  run" for it, not failed.
- **It never fills the screen.** Whenever the start file asks QEMU for `full-screen=on`, the
  stand-in gives QEMU `-display none` instead, whatever its group asked for. The `fullscreen`
  group runs the start file in a terminal of its own, made by the system's `script`, and
  types its answers and Control+C there, as a person does. It never sends a signal to the
  group that `script` makes. A QEMU left there is asked to quit through its own monitor.
- **The timer group holds QEMU back** as a busy computer does. It sends STOP and then CONT,
  again and again, to the start's own process group, which QEMU is in (C4). It begins from
  QEMU's first moment, from the kernel's first line, or once the kernel has measured its
  timer's rate. As report 5's driver did, it lets QEMU go once the record has the timer's
  verdict ("interrupts at 100 Hz" or "timer is wrong"), or 60 s after the start began.
  Whatever happens, it sends CONT at the end, before the start is ended. It
  does not use the monitor's `stop`: that halts QEMU's processor clock but not its real-time
  clock, which no computer does, and the kernel's clock check then fails. Each wait counts
  from its own signal, as report 5's driver did, so the cycle drifts a little: one kept
  exactly to the clock lines up with the kernel's 50 ms measuring window and spoils every
  one. Its moment counts only a record written since the start began, never the start
  before's.

## What it never does

- **C1.** The stand-in never runs itself. The real QEMU's path is resolved before the stand-in
  goes into `PATH`. A path that is the stand-in, by its canonical path or by device and inode, is
  refused.
- **C2.** It changes no setting of the computer: not its network, sleep, display, firewall or
  privacy settings. B7 takes the network away from the start's own processes only, with
  `sandbox-exec`. Nothing is woken, unlocked, clicked or photographed, and F4 is never run.
- **C3.** D7 reads only QEMU's window, found by the process number that the stand-in recorded.
  Only its width and height in points, and the main display's size, leave `osascript`. No
  window's name is read. If the screen is locked, asleep or not on the console, D7 is "not run".
- **C4.** It signals only the process groups that it started itself. It never kills or looks
  for a process by its name, so another QEMU on the computer is never touched. That includes a
  start that an earlier run left running (see [A run cut short](#a-run-cut-short)): it is ended
  only while it can be shown to be the group that run started.
- **C5.** A plant's anchor must stand exactly once in its file, or the plant is refused by its
  name. Plants go only into a `git archive` copy outside every worktree, from a clean tree. The
  copy's own repository, which `cargo xtask package` needs, holds nothing of the person's (see
  [The plants](#the-plants)).
- **C6.** The fixtures hold no value of the computer they were made on. The person's own values
  (user name, home folder, computer names, network addresses, serial number) are read into
  memory to be looked for, and a result names only the kind of value found, never the value.
  They are not looked for inside the project's own public address, which the package's source
  of `START-HERE.txt` gives (`developer-tools/alpha-package/src/START-HERE.txt`, read from the
  folder the tool runs in): a user name can stand in the name of a GitHub organisation.
- **C7.** Results go to `--out`, which must be outside every worktree. Beside each start's
  terminal words, `terminal-<start>.txt`, it keeps that start's record, `record-<start>.txt`.
  Neither `results.txt` nor the pictures and records it keeps are ever committed.
- It opens no network port and uses no network. It writes nothing outside `--out`,
  `--into` and the system's temporary folder, where its own folders begin with `alpha-qa-` and
  are deleted.

## Running it

```bash
cargo build --release -p alpha-qa
```

```bash
target/release/alpha-qa run --package <file>.zip --out <folder outside the repository> start window
```

Build it optimised: unoptimised, a reading of the screen takes longer than the quarter of a
second between readings, and a headless start's last page, which stands less than a second,
can fall between two. Each result of C1 says how often the screen was read at least. Even
optimised, page 1's last marks come less than a reading apart before the picture, so the
marks page 1 shows are held against the record only as far as they were seen.

Run it from the repository's root. It reads `docs/design/ALPHA_SCREENS.md` there when it runs,
or the file `--screens` gives. Nothing compiles the document in: the merge rule (TASKS item 229)
keeps documents out of programs, since a change to a document alone runs only `check`. This
crate's tests read the document too, and `check` runs them.

`alpha-qa help` gives every option, and `alpha-qa list` every group, its tests and the plants.
A real run belongs inside `cargo xtask exclusive`, with each step given a time limit.

### A run cut short

Each start runs in a process group of its own, so a run that is stopped, killed or ended by an
error leaves its start running. A start in a window stays on its last page, with QEMU, until
something ends it. So each start's group is noted in the results' folder, in `noted-groups`, as
soon as it starts. The note has when the group's first process began, and QEMU's process and
when it began, by `ps`. The note is removed once the start is done and its group is gone.

The next run with the same `--out`, before anything else, ends each noted group that is still
running and still the one that run started, and its first lines say so. A noted group is ended
only while its first process, or its QEMU, is still in it, each known by its number and the
second it began. A group's number goes to no other group while one process of it lives, but
once the group is gone its number can. A group that cannot be shown to be the tool's is left
alone, and the line says so.

A start in a terminal of its own (`fullscreen`) is noted too, but its group is that of
`script`. QEMU runs in a group that `script` makes, which this tool never signals. Ending the
noted group ends `script`. Whether QEMU then ends with the terminal `script` made for it has
not been checked.

## The groups

| Group | Tests |
|---|---|
| `file` | A1 (against the `.lines.txt` file beside the package, if there is one), A3, A5 |
| `start` | One headless start: B1 and B4 without a window, E8, E9, H1 to H3, and its pages where a reading falls on them. Three starts in a window kept off the screen: C1 to C3, D1 to D5 each, G1. Then G2 and F3 |
| `window` | B1 in a window, D7 at the window's first size, F1 ended from outside, F2 both ways, G3, G4 |
| `machine` | B2, B3 with made-up versions, B4 as user 0, B5, B6, B7, D9, E1 to E5. E3 and E5 never end by themselves: each is ended at its limit as a person ends it, and its terminal is read. E5 runs with `--headless`, ended by Control+C's signal, and in a window, closed through QEMU's monitor |
| `long` | D6: the last page watched for ten minutes, with QEMU's window kept off the screen |
| `timer` | The timer (TASKS item 267), report 5's rows. QEMU is held back 15 ms of every 20 from the kernel's measured rate (three starts) and from QEMU's first moment (five starts), the last of each without the test disk. Each must reach a last page that reads right. Two starts held back 55 ms of every 60 are written as notes and not counted: that is far slower than anything the texts promise |
| `fullscreen` | A start that fills a Mac's screen (item 473), with QEMU's window replaced by none. Refused with `--headless` and without a terminal. Stopped before Enter by a "no", by the input's end and by Control+C. After Enter, Control+C on page 1 and on the last page. On macOS only |
| `faults` | E6, E7, E11 and the last page's other cases, on a package built from a planted copy |
| `compare` | A4: the SHA-256 of two files built from one commit |

## The plants

`alpha-qa plant --source <clean checkout> --into <new folder> <names>` copies the checkout's
commit with `git archive`, applies the plants named, and writes `QA-PLANTS.txt`. Build that copy
with `cargo xtask package`, and run the `faults` group on its file with the same `--plant`.
`alpha-qa plant --check <checkout>` says whether every anchor stands exactly once.

`cargo xtask package` builds only a checkout whose tracked files are those of its commit, and it
names that commit as the package's source. So `plant` makes the copy a repository of its own,
in the copy's own `.git`, with one commit of everything in it:

- **Under a made-up name only:** `alpha-qa <alpha-qa@example.invalid>`, as author and as
  committer, at the fixed time 2000-01-01 00:00 UTC, so the same copy has the same commit each
  time.
- **Shut off from the person's own Git:** every git command the tool runs, the reads of the
  checkout included, has every `GIT_` variable taken away: `GIT_DIR`, `GIT_WORK_TREE`,
  `GIT_INDEX_FILE`, `GIT_OBJECT_DIRECTORY`, `GIT_ALTERNATE_OBJECT_DIRECTORIES` and the rest. So a
  tool started from a hook or inside a worktree cannot write into that repository. Then it gets
  no global or system settings (`GIT_CONFIG_GLOBAL` is `/dev/null` and `GIT_CONFIG_NOSYSTEM` is
  set), no optional lock, and the made-up name and time. The copy's commands also get no signing
  of commits or tags, no credential helper, no template, and hooks only from an empty folder of
  the tool's own, which goes when `plant` ends.
- **Only in its own repository:** after `git init`, the copy must be git's top and its `.git`
  git's folder, or nothing is committed. Every git command names its folder with `-C`.
- **The checkout is only read:** its status, its commit and `git archive`, with no optional lock,
  so not even `status` writes its index. A checkout with anything uncommitted, or a folder inside
  a worktree as the copy, is refused, as before. A file that only the person's own global
  settings ignore counts as uncommitted.
- **Never the project's:** it has no remote and is never pushed. It goes when the copy is deleted.

**What a plant's package names as its source** is that commit, the copy's own, and not the
project's. `cargo xtask package` writes the commit in two places only: the package's name, which
is its ZIP file's and its folder's (`intuence-operating-system-<version>-<12 digits of the
commit>-not-for-publication`), and the line `# Source: commit <commit>` of its `MANIFEST.txt`. No
image in the package holds it. So a plant's package is never taken for a real one:

- its name carries a commit that is no commit of the project's: a first commit by `alpha-qa`,
  dated 2000-01-01;
- like every package, its name says it is not for publication;
- it is written only into the copy's own `target/package`, and goes when the copy is deleted.

The project's commit stands in `QA-PLANTS.txt` and in the copy's commit message. Such a package
is for QA alone, and is never published.

| Plant | Test | What |
|---|---|---|
| `fail-one` | E6 | the rasterizer's check fails |
| `fail-seven` | E6 | seven checks fail, the two examples among them |
| `fail-isolation`, `fail-messages` | E6 | one example's check fails |
| `remapped-fails` | E6 | the remapped interrupt's check fails |
| `panic-starting` | E7 | a panic while page 1 is up |
| `panic-page-two` | E7 | a panic once the last page is up |
| `never-ending` | E11 | the rasterizer's check never ends |
| `kvm` | D3 | the record and the pages as if under KVM |

E11 reads TASKS item 264's begin lines (`intuence-kernel: begins: `, with a run's names joined by
"; "): the last must name the rasterizer alone. D9 above 1280 by 800 reads item 264's reason in
the record: a result that ends ", as expected here.", and one `alpha: FAILED: ` row for each
check the verdict names as failed, marked "(expected here)" and with its text. Both forms are
taken from item 264's records, and no real start of a package built with item 264 has been read
by this tool yet.

## For a person

The tool does not run these. Each result says so:

- **A2**: whether the unpacked folder plainly shows the one thing to start.
- **C4**: the time from opening the tester's page to the last page.
- **D7**: making the window larger and smaller. The tool reads its first size only.
- **D8**: clicking into the window and out again.
- **E10**: reporting a fault as the page says.
- **F1**: closing the window by its button and answering QEMU's question. The tool ends it from
  outside, through QEMU's monitor.
- **A filled screen**, as a person sees it. Whether the page fills a Mac's screen, and
  Command+Tab and then Control+C, are a person's to see. The tool never fills the screen.
- **F4**: letting the computer sleep. The tool never does this.
- **The paste lines (item 472)**: the tool opens no port to fetch from, so these are "not run".

## What its results are not

Each result is what one start on one computer showed. A run in QEMU qualifies no hardware
(CLAUDE.md §74). One AI session wrote this tool, and no person has reviewed it.
