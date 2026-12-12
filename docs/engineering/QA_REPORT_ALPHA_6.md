# QA report 6: the alpha's package of `main` after TASKS items 305 and 327, on macOS

> 2026-12-09: the product's name became Intuence Operating System (owner items 519 to 522), and its formats took new names (owner items 523 and 526 to 529). Entries written before the rename keep the earlier names; [EARLIER_NAMES.md](EARLIER_NAMES.md) gives each one's new form.

| | |
|---|---|
| **File** | `intuence-operating-system-0.1.0-dev-21283c48bd44-not-for-publication.zip`, 19,944,787 bytes. SHA-256 `492f26acbfbee720bed32691e81ca9a1c88be0d9601865bb2f08f8c6fd33a4e1` |
| **Its `MANIFEST.txt`** | SHA-256 `a55e5c72b260c25c746dd577c47503747fa306c3d6a0ce992d9091a6776205cb` |
| **Compared first** | Built here from `21283c48bd44fa2a083de071b54d85df4ac9f352` with `cargo xtask package`, in two clean folders: the same file both times. **GitHub built `817f517a`, not `21283c48`:** "Test the package" runs only where the package can change, and `21283c48` changes five documents and no file of the package. So the file of `817f517a` was built here too: `a6e4d8a681725125541aa401a58b40ff32aa7996e1368dbab0d382ed042aa522`, the number that GitHub's jobs on Linux and macOS built ([run 48934246297](https://github.com/vighnesha-os/intuence/actions/runs/48934246297)). File by file, it differs from the file tested in `MANIFEST.txt`'s line for the commit and in the names alone, which is what `QA.md`'s rule 1 allows. Windows built another file there, `39d5526fb3a37e8486cbdaa3f01fd260725a8d6103aeb909eb43da0e823c9476` (owner item 517). **The file tested is the one built here from `21283c48`** |
| **Result** | **No pass.** By `QA.md`'s rule 3, the package passes only when every test passes on macOS. The whole list was run on macOS alone, since the kernel changed. **Two tests failed.** **E3, by `QA.md`'s words:** a processor below the baseline is refused by the kernel, which names what it lacks, and not by the loader before the kernel runs. **E5 with `--headless`,** which `START-HERE.txt` offers: a start that the kernel refuses never ends by itself there, and Control+C then says only "Stopped.", without the reason that a window gives. That is a fault of the start file, and E3 has it too. In a window E5 passes. E2 now passes (TASKS item 261), and E5's and E11's words and records are there (TASKS item 264). D7, F4, B3 with a real QEMU 9.0, the small screen of D9 and a real full screen were not run, and seven tests wait for a person |
| **The tool** | `developer-tools/alpha-qa` at `5ae8e7583fc9616ad6bcebad83a8b956a655b0c0` (TASKS item 302), its first run of every group. It counted 18 FAILED. Four of them stand: E3 with two processors, and E5 with 64 and 96 MiB. The other 14, and E11's "not run", are the tool's own faults, or came from reading the screen too slowly. Each was done again by scripts or by hand, and is given below as what was seen then. **The tool's faults are listed under their own heading.** Nothing of the tool was changed for this report |
| **Not the final file** | TASKS item 334 changes `START-HERE.txt` in batch 32, so the file that `main` makes after it differs in more than its commit lines. By `QA.md`'s rule 1 that is a new file |
| System | macOS 27.0.1, Apple M1 Max, QEMU 11.1.3 from Homebrew, on mains power. QEMU emulates the processor on this Mac, so no time here says anything about a real one. **The screen was locked,** and nobody woke it: so D7 was not run. No start filled the screen |
| Who and when | TASKS item 258, part 2, on 2026-12-12, 06:57 to 09:11 UTC: one AI session (lane D), by the tool and scripts, in eight turns of the Mac. The tool made 79 starts, and scripts 10 more. Nine files were built for a fault, one of them twice. **No person has tried the package, and no person has reviewed this report or the tool** |
| Not independent | The two example programs (TASKS item 256) and the tool (TASKS item 302) are lane D's own |

The tests are those of [`QA.md`](QA.md). The earlier reports hold for their files only. The fifth, [`QA_REPORT_ALPHA_5.md`](QA_REPORT_ALPHA_5.md), is the one compared with here.

## What is different from the fifth file

- **Changed:** the kernel, the loader, `start.sh`, `start.cmd`, `START-HERE.txt` and `MANIFEST.txt`, and every name: the package is `intuence-operating-system-…` and its record `intuence-log.txt` (TASKS items 215 and 263).
- **In the kernel**, among others:
  - 87 checks, where the fifth file had 85.
  - TASKS item 261: a machine without a network card no longer fails the IOMMU's check.
  - TASKS item 264: a start that stops says in its record what it was doing ("begins:" lines), and too little memory is the record's last line. Above 1280 by 800 the page is the kernel's screen of lines, a published limit (the Founder session's ruling of 2026-12-11).
  - TASKS item 305: a program that sets TF and makes a system call goes on. The record says "#DB at the system-call entry: 0" here.
  - TASKS item 327's first piece, on machine checks. Nothing here raises one.
  - TASKS items 103, 269, 273, 282, 288, 289, and 291 to 297.
- **In the start files:** too little memory and a refused timer have sentences of their own when the start ends early (TASKS items 264 and 269).

## What the changes did here

### What went better

- **E2 passes.** Without a network card: "Not tested. No network card of a kind it knows was found.", a result that asks for a report and names "network", and no check failed for it but the expected one.
- **E11 passes on its record.** In a start whose rasterizer's check never ends, the record's last line is `intuence-kernel: begins: rasterizer`.
- **E5's words are there.** With 64 MiB the record's last line is `intuence-kernel: too little memory: 47 MiB free as the checks began, and they need 104 MiB`, and the screen of lines shows it.
- **The slowest timer start ended well.** Held back 55 ms of every 60 from the kernel's first line, the kernel measured 62,535 kHz, which is right, and came to its last page after 92.9 s, "as expected here". In the fifth report the same start measured 23% too high and refused.

### What is the same

- **The pages, letter by letter.** Page 1 and the last page match the screens' page in every start of the package as it is that was read: headless, three in a window kept off the screen, a second start, from a moved folder, after two broken off, and with `--full-screen`. Only the number of checks differs, which the list allows.
- **The result** is "86 of 87 checks passed. 1 FAILED, as expected here.", with "FAILED: speculation controls (expected here)" and QEMU's software processor's text.
- **The parts named as missing:** without the test disk, "disk"; without the network card, "network"; with a blank disk, "disk", and it is still blank afterwards.

### The timer (TASKS item 267)

This is the package as it is. The tool stopped QEMU and let it go on, again and again, from the moment named.

| Stopped, then let go | From | Starts | What came |
|---|---|---|---|
| 15 ms, then 5 ms | Once the kernel had measured its timer's rate | 3, one of them without the test disk | All three came to a last page that reads right, after 38.5 to 38.7 s. The rate: 62,510 to 62,529 kHz, where 62,500 is right |
| 15 ms, then 5 ms | QEMU's first moment | 5, one of them without the test disk | All five came to a last page that reads right, after 50.3 to 62.3 s. The rate: 62,498 to 62,501 kHz |
| 55 ms, then 5 ms | Once the kernel had measured its timer's rate | 1, not counted | "timer is wrong", as in the fifth report. It was a start in a window, which waits until the window is closed: the tool ended it at its limit |
| 55 ms, then 5 ms | The kernel's first line | 1, not counted | The right rate, 62,535 kHz, and the last page after 92.9 s: "86 of 87 checks passed. 1 FAILED, as expected here." |

**A computer that gives QEMU 5 ms in every 60** is far slower than anything that the texts promise, so QA does not count the last two rows against the list.

## Every test

| # | Result | What was seen |
|---|---|---|
| A1 | **passed** | `shasum -a 256` gives the number above, and so does the file of lines for the page |
| A2 | **for a person** | One folder, with `START-HERE.txt` in it, and `start.sh` the only file that can be run |
| A3 | **passed** | Eleven files, ten checksums that match, the licences and the notices. None of the kinds of value looked for about this person and computer, outside the project's own public address |
| A4 | **passed** on macOS | The same file from two folders. GitHub's Linux jobs built `817f517a`'s file, which is the same as the one built here from that commit (above) |
| A5 | **passed** | It starts from a folder named `పరీక్ష, కొత్త` |
| B1 | **passed** | One line starts it, `sh start.sh`, in a window or with `--headless` |
| B2 | **passed** | Without QEMU, and without its firmware: one plain message each, and nothing started |
| B3 | **not run** with a real 9.0 | A QEMU that says it is 8.2.2 is refused, with the version it needs. With made-up 9.0.4 and 10.2.1 it goes on |
| B4 | **passed** | No question on its terminal, and no port. With a made-up user number of 0 it refuses, in words |
| B5 | **passed** | One bit changed in each of the ten files that the manifest lists, in turn, and the kernel taken away: each time the file is named, and nothing starts. A checksum changed in `MANIFEST.txt` itself: the file it is for is named, and nothing starts *(by hand: the tool changed a letter of the manifest's first line instead, below)*. A changed kernel with its number in the manifest is refused by the loader |
| B6 | **passed** | Two at once from two folders: both end as they should. A second from one folder is refused, and the first goes on |
| B7 | **passed** | With no network allowed to the start's own processes: the same result, after 34.8 s |
| C1 | **passed** | Page 1 after 2.1 s in three starts, and 2.3 s in a window |
| C2 | **passed** | At most 3.9 s without a new mark. The picture stood 7.9 to 10.3 s |
| C3 | **passed** | The last page after 34.7 to 36.0 s, in a window or without |
| C4 | **for a person** | |
| D1 to D3 | **passed** | Both pages, letter by letter, in every start of the package as it is that was read |
| D4 | **passed** for the last page. **Not run** in full for page 1's marks | Each statement of the last page has its line in the record. Page 1's marks were read up to 86 of 87 in the headless start and 76 in the others: its last marks come less than a reading apart before the picture. So the marks were held against the record only as far as they were seen |
| D5 | **passed** | *(Lane D's own programs.)* Both results, whole and once, and "Worked" for both |
| D6 | **passed** | 600 s on the last page: it had not changed once, and the record had not grown |
| D7 | **not run** | The screen was locked |
| D8 | **for a person** | |
| D9 | **passed** up to 1280 by 800, and above it. **Not run** below 640 by 400 | 640 by 480 and 800 by 600: both pages from the top left, at the font's own size, which is the largest that fits. 1920 by 1080, twice: the kernel's screen of lines, whole, and "86 of 87 checks passed. 1 FAILED, as expected here." with the failed check's row and its text. **A third start at 1920 by 1080**, while the tool read its screen four times a second, came to "85 of 87 checks passed. 1 FAILED (expected here), 1 not measured. Please report it.", and "NOT MEASURED: CPU accounting" with the sentence that the computer had too much else to do. At 640 by 360, QEMU's own firmware left the screen black and wrote no line in 150 s, so the package was never reached. The start file always gives 1280 by 800 |
| E1 | **passed** | No disk: "Not tested.", a request for a report, and "disk" named. A blank one: "Read only.", the same request, and it is still blank |
| E2 | **passed** | See above (TASKS item 261) |
| E3 | **failed** by `QA.md`'s words | With Westmere's processor and with `qemu64`, the loader starts the kernel. The kernel names the processor and then stops: "this CPU is below the x86-64-v3 baseline … missing: AVX AVX2 FMA F16C BMI1 BMI2 LZCNT MOVBE XSAVE AVX state in XCR0 (0x0): CPU baseline failed". `QA.md` asks for the stop before the kernel runs. What a tester sees is a screen of lines that ends with what the processor lacks: no black screen, and no start in a circle. With `--headless` the start never ends by itself, and Control+C then says only "Stopped." (below). In a window, closing it gives the rows on what to keep, and the screen has the reason |
| E4 | **passed** | Without SMAP, the kernel refuses to start and says so on the screen |
| E5 | **passed** in a window. **Failed** with `--headless` | With 64 MiB the kernel stops, and the record's last line is `too little memory: 47 MiB free as the checks began, and they need 104 MiB` (TASKS item 264). The screen of lines shows it in its first row. **In a window,** closing it gives "It ended before Intuence Operating System had finished. Its record, intuence-log.txt, says it had too little memory: 47 MiB free as its checks began, where they need 104 MiB." **With `--headless`** the start never ends by itself, and Control+C gives "Stopped." alone (below). With 96 MiB it stops the same way, and its record says 79 MiB free *(by scripts: the tool's own reading of E5 is below)* |
| E6 | **passed** | One failure, seven, and each example's: the rows, the counts and the record agree. Seven failures and the expected one make eight: five rows, then "And 3 more FAILED. The end of the full record names them all." Each example reads "FAILED. It did not show what it should. The system went on.", the screens' page's words *(by hand: the tool did not read the result's second row, below)* |
| E7 | **passed** | A panic while it starts, and one just after the last page is drawn: its lines take the screen, and the record has them. In the second, the last page stood too short a time for a reading, so that it was up is known from the record, where its result comes before the panic |
| E8, E9 | **passed** | 633 lines, complete, with the release in it, and none of the kinds of value looked for |
| E10 | **for a person** | |
| E11 | **passed** | The dots stop, page 1 still says how to leave, Control+C ends it, and the record's last line names the rasterizer *(on a file planted by hand, below)* |
| F1 | **for a person** | Ended from outside, through QEMU's monitor as closing its window does: nothing is left |
| F2 | **passed** | Closed while page 1 was up, and Control+C: nothing runs on, and the record is readable up to there |
| F3 | **passed** | Nothing of ours or of QEMU's outside the folder |
| F4 | **not run** | It would put the Mac to sleep |
| G1 to G4 | **passed** | The same pages each time, the record of the start before kept whole, a start after two that were broken off, and one from a moved folder |
| H1 to H3 | **passed** | No new port, no file but the package's own and QEMU's firmware, nothing sent |

**A filled screen (item 473):** refused with `--headless` and without a terminal, each in words. Stopped before Enter by "no", by the input's end and by Control+C: "Stopped. Intuence Operating System was not started." After Enter, Control+C on page 1 and on the last page: "Stopped." and the three rows on what to keep, or the result. The tool gave QEMU no window, so whether the page fills a Mac's screen is a person's to see.

**The times, beside the fifth report's.** Each is from this Mac alone, where QEMU emulates the processor.

| | Report 5 | This report |
|---|---|---|
| Page 1 | 2.1 to 2.4 s | 2.1 to 2.3 s |
| The longest stretch without a new mark, the picture left out | 4.2 s | 3.9 s |
| The picture | 8.0 to 8.1 s | 7.9 to 10.3 s |
| The last page | 33.2 to 35.6 s | 34.7 to 36.0 s |

**The two times in the texts hold:** half a minute to a minute, and stuck after 2 minutes without a new dot.

## Faults of the start file

**A start that the kernel refuses never ends by itself with `--headless`, and Control+C then says only "Stopped."** `START-HERE.txt` offers `sh start.sh --headless` ("without a window. It ends when it has finished."). In such a start the kernel stops after its last line and never writes the line that the start file waits for. So the terminal keeps "It is running without a window, and ends when it has finished. To leave before, press Ctrl+C.", and nothing more comes. With 64 MiB (E5) and with Westmere's processor (E3), Control+C after 90 and 50 s gave "Stopped." alone, while the record's last line held the reason. In a window, closing it gives `start.sh`'s rows for a start that ended early (its `unfinished`): for too little memory a sentence with the record's figures, and otherwise what to keep. Control+C with `--headless` does not call them. For lane B, whose file it is.

## The tool's own faults

The tool (TASKS item 302) ran every group here for the first time. Fourteen of its FAILED and one "not run" were its own faults, or came from reading a screen too slowly for what it waited for. None of those is a fault of the package. Each was done again by scripts or by hand, and the table above gives what was seen then. **None is mended in this report:** the tool is frozen at `5ae8e758` for batch 32, and its repairs are proposed to the coordinating session.

| Test | The tool's result | Why | What was done instead |
|---|---|---|---|
| B5, `MANIFEST.txt` | FAILED | It changes the first hexadecimal letter of the file, which is a letter of the product's name in its first line, a comment. The start rightly goes on | A digit of the first checksum changed by a script: refused, and `START-HERE.txt` named |
| D3 and E6, five planted failures | FAILED | The result is longer than its row and goes on in the next, as the screens' page says it must (its section on the four new results). The tool does not read the second row. It also knows no `z`, `;` or `§` in the font | Each last page held against its record by hand |
| E7, a panic once the last page is up | FAILED | The panic comes at once after the page is drawn, so no reading of four a second fell on the page | The record: its result comes before the panic |
| E11 | not run | The plant's endless loop (`loop { black_box(proof) }`) let the compiler drop all that follows the rasterizer's check, so `cargo xtask package` refused the image | The loop's condition hidden from the compiler (`while black_box(true)`), in the plant's own copy and its own commit. Then the tool's `faults` group on that file |
| D9, 640 by 360 | FAILED | QEMU's firmware stays black at that size and writes no line, so the package is never reached. The tool counts that against the package | Written as not run |
| D9, 1920 by 1080 | FAILED | "1 not measured" in its one start. Its reading of a 6 MB screen four times a second may have made the Mac too busy | Two more starts, read once a second, with the records kept |

**E5:** the tool's two FAILED stand, for `--headless`. It could not show why: it ends a start at its limit with SIGTERM and not with Control+C's signal, makes no start in a window, and keeps no record for each start. Four starts by scripts showed it, each with its record and its last screen kept: two with `--headless`, one ended at its limit and one by Control+C's signal, and two in a window, closed through QEMU's monitor.

## GitHub's runs, which are not QA's

[Run 48934246297](https://github.com/vighnesha-os/intuence/actions/runs/48934246297) of "Test the package", at `817f517a`, all five jobs green. It is the project's own test, `cargo xtask package-test`, and not this list. Each job's log is kept by QA, outside the repository.

| System | QEMU | Processor | Finished in | Without disk, IOMMU and second processor |
|---|---|---|---|---|
| Ubuntu 24.04 | 11.1.3, as the boot tests pin it | Through KVM, and then the software processor | 37.1 s and 38.2 s | "86 of 87 checks passed. 1 FAILED. Please report it." |
| Ubuntu 24.04 | Ubuntu's own 8.2.2 | Through KVM. Its software processor was refused, in words | 38.9 s | The same |
| macOS | 11.1.4 from Homebrew | Software | 42.4 s | The same |
| Windows Server | 11.1.0 | Software. This is not Windows 10 or 11 | 36.1 s | The same |

In all four, `--full-screen` was refused where there can be none, the lines for a tester fetched and compared the file, and a changed kernel was refused twice. On Windows the job could not test ending a start, since that system sends a start file no signal. **No person has run the package on Linux or on Windows.**

## Not run, and not shown

- **D7,** since the screen was locked; and making the window larger and smaller, which is a person's.
- **D9 below 640 by 400** (above).
- **QEMU's own full screen** on this Mac, by the coordinating session's rule. Command and Tab by a person in a filled screen.
- **A desktop Windows or Linux,** with a person at it. GitHub's servers are another table, and are not Windows 10 or 11.
- **KVM.** This Mac has none, so its last page was seen here only from a kernel built to believe it: "86 of 87 checks passed. 1 FAILED, as expected here.", with KVM's own text for "speculation controls". Where the fifth file failed two checks under it, this one fails one.
- **TASKS item 305's trap** on a real processor: here the record says "#DB at the system-call entry: 0", from QEMU's software processor.
- **A real QEMU 9.0,** VirtualBox, and F4.
- **The lines a tester pastes** (item 472): the tool opens no port to fetch from. GitHub's jobs ran them.
- **No person has reviewed the code, the tool,** or this report.

## What a stranger would stumble over

- **The headless start that does not end** (above).
- **The screen of lines starts again at its top when it is full.** With 64 MiB the line about too little memory stands in the first row, with a row of marks below it, and the older lines go on beneath. A tester has to know to look at the top.
- **`QA.md`'s E6 quoted "Intuence Operating System went on."** for a failed example. The screens' page and the package say "The system went on." `QA.md` is mended in this commit.

## How it was done

- **The tool,** `alpha-qa` at `5ae8e758`, built optimised, ran every group: `file`, `start`, `window`, `machine`, `long`, `timer`, `fullscreen` and `compare` on the file, and `faults` on nine files built from copies of `21283c48` with one fault each (`alpha-qa plant`, each copy a repository of its own under a made-up name). Each plant's anchor stood exactly once in `21283c48`.
- **Scripts did what the tool could not:**
  - six starts that keep their records and screens: D9 at 640 by 360 and twice at 1920 by 1080, E3, E5, and B5's checksum, which stopped before QEMU, as it should;
  - E5 and E3 with `--headless` ended by Control+C's signal;
  - E5 and E3 in a window, closed through QEMU's monitor. A first try stopped before QEMU, by the script's own fault: its stand-in did not pass the start file's question about QEMU's windows through;
  - E11's plant mended by hand.

  Their stand-in for QEMU changes one thing, as the tool's does, and never fills the screen.
- Every run was inside `cargo xtask exclusive`, each step under a time limit. Results and records are QA's own, outside the repository.
