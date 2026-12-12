# The alpha's screens: the exact words

TASKS item 259, part 1, for item 255. 2026-12-03, by an AI session, against batch 15 at `d9b23ca0`. No person has reviewed it. Nothing in it has been tested with people; **(A)** marks each guess about them.

**These are the pages of the next package** (owner item 472), as the Founder session accepted them and as they are built. Those of the first package are in this file's history, up to `24071ccd`. The five files in `framekernel/src/alpha_page/` are the five blocks marked `text` below, word for word, and `cargo xtask limits-gate` holds them to it.

**Size:** 80 columns by 25 rows of printable ASCII. The text uses rows 1 to 24; the console's cursor bar needs row 25. It is drawn from the top left corner, at the largest whole-number scale that fits: on QEMU's usual 1280 by 800 pixels that is exactly 80 by 25, in letters twice today's size. One below 640 by 400 pixels shows today's screen instead. **So does one larger than 1280 by 800,** whole: the kernel draws the hidden log at the largest screen that shows the pages, and no larger (`LARGEST` in `framekernel/src/alpha.rs`). The start file's firmware always gives 1280 by 800, and full screen does not change that size, so no start that the texts describe meets it. *(A published limit, decided by the Founder session on 2026-12-11 under owner item 440. Until then this page said that a larger screen stays empty around the pages. Why the result asks for a report there is TASKS item 264's.)*

## Three cases, and what the kernel must know for each

| Case | When | What the pages say |
|---|---|---|
| **(a) QEMU's software processor** | The hypervisor's own CPUID leaf names it. The processor offers none of the controls, on every processor of the machine. "speculation controls" is the only check that failed, every check ran, and every part of the package's machine was there and worked (below) | One X is expected |
| **(b) KVM** | That leaf names KVM. Only these failed, and every check ran: "remapped I/O APIC", by the two steps that KVM always fails and no other; and "speculation controls", where something is not offered, everything that the kernel sets there read back as set, and all processors are alike in it. It does not set every control that a processor offers (ADR-0017). If "remapped I/O APIC" failed alone, nothing is asked of those controls, since their own check passed. Every part of the package's machine was there and worked (below) | One X is expected, or two |
| **(c) Anything else** | No hypervisor, another one (but for VERW_CLEAR alone, below), one more failure, a check that did not run, a control that the kernel set and that did not read back, two processors that differ in a failed "speculation controls", or a part of the package's machine that failed, was not found, was only read or was not tested | The word "expected" stands nowhere on the last page, and the person is asked to report it |

The leaf chooses words and nothing else. The verdict, the counts and the record stay as they are, and a machine that names itself wrongly gets a wrong sentence and no better result.

*Accepted, not built yet (TASKS item 282, 2026-12-07):* one more failure, or a check not measured, will no longer take "expected" away from a failure that this machine expects. Case (c) then keeps that failure's mark, and still asks for a report. A network that is not QEMU's own (TASKS item 288) is case (c), with no mark at all. The words are under "Accepted, not built yet", after case (c).

## Page 1: the limits, with the progress under them

Drawn before the first check, and left there until the last has ended. So it can be read in peace, and a person whose start hangs still sees how to leave. Here in case (a), while it runs:

```text
  Intuence Operating System 0.1.0-dev, build 0        A development snapshot

  This is an early test version of a new operating system, not a product.
  * NEVER use it for real data.
  * Use it only in a virtual machine. It has never fully started elsewhere.
  * AI tools wrote almost all of it. No person has reviewed it line by line.
  * Its signature uses a test key that anyone can use. To check your copy,
    compare the file's SHA-256 with the published one.

  It will start, check itself, show the result and stop. Nothing you type or
  click does anything yet. Its network check runs only on QEMU's own network.
  Before the result, a test program draws a picture for about 8 seconds.
  The full record is in intuence-log.txt, in the folder you unpacked.
  To leave at any time, close this window.
  In a Mac's full screen: press Command+Tab, then Control+C in the terminal.

  Running 84 checks. A dot means passed. An X means FAILED: see the result.
  A ? means not measured or not checked: see the result.
  1 Memory             .....
  2 Clocks             ......
  3 Processors         ....X..........   One X is expected in this row.
  4 Programs           ............
  5 Disk and network
  6 Other parts
```

- **The note stands beside its row,** where the X will be and where the owner looked. It is there before the first dot of that row.
- **All six names stand there from the start,** and no longer one by one. So the note can be there early, and a person sees how many rows are still to come.
- **In case (b)** the same note stands beside row 5, in the same column. It stands beside row 3 too if the first processor's record says that something is not offered. Then that X must come, and the note never says "may":

```text
  3 Processors         ....X..........   One X is expected in this row.
  4 Programs           .........................................
  5 Disk and network   .....X.           One X is expected in this row.
```

- **In case (c)** there is no note. If page 1 had one and something else fails as well, the last page is that of case (c).
- **The note promises one X and no more.** It goes once another check of its row has failed, once the check that it means has passed, and once any check has ended not checked. So it never stands beside an X that it does not mean, and never promises what the last page will not say.

## The last page: the result, which stays until the window is closed

### In case (a)

```text
  Intuence Operating System 0.1.0-dev, build 0        A development snapshot

  RESULT: 83 of 84 checks passed. 1 FAILED, as expected here.

  Intuence Operating System has started, checked itself and finished.
  Programs   Worked. Programs that broke a memory rule on purpose were ended.
  Isolation  Worked. One example program could not change another's memory.
  Messages   Worked. Two example programs talked, and every answer was right.
  Disk       Worked. Test data was written to a virtual disk and read back.
  Network    Worked. It got a small file, from QEMU and not the internet.
  Picture    Worked. A test program drew the picture you saw.

  FAILED: speculation controls (expected here)
    QEMU's software processor has none of the guards that keep one program
    from learning another's secrets by timing. So this check always fails on
    it, and programs are not fully protected from each other.

  The full record is in intuence-log.txt, in the folder you unpacked.
  It calls this result "degraded", because not every check passed.
  To leave, close this window. If you are asked whether to quit, say yes.
  In a Mac's full screen: press Command+Tab, then Control+C in the terminal.
  NEVER use this version for real data.
```

### In case (b), with both failures

This is one of the longest pages: 24 rows, as many as a last page can have. With one failure, only that one's rows stand there, and the first line says `83 of 84` and `1 FAILED`.

```text
  Intuence Operating System 0.1.0-dev, build 0        A development snapshot

  RESULT: 82 of 84 checks passed. 2 FAILED, as expected here.

  Intuence Operating System has started, checked itself and finished.
  Programs   Worked. Programs that broke a memory rule on purpose were ended.
  Isolation  Worked. One example program could not change another's memory.
  Messages   Worked. Two example programs talked, and every answer was right.
  Disk       Worked. Test data was written to a virtual disk and read back.
  Network    Worked. It got a small file, from QEMU and not the internet.
  Picture    Worked. A test program drew the picture you saw.

  FAILED: remapped I/O APIC (expected here)
    With KVM, QEMU's filter for one kind of device signal lets through what
    it should stop. So this check always fails with KVM.
  FAILED: speculation controls (expected here)
    At least one guard that keeps a program from learning another's secrets
    by timing is missing here, so programs are not fully protected.

  The full record is in intuence-log.txt, in the folder you unpacked.
  It calls this result "degraded", because not every check passed.
  To leave, close this window. If you are asked whether to quit, say yes.
  In a Mac's full screen: press Command+Tab, then Control+C in the terminal.
  NEVER use this version for real data.
```

### In case (c)

The page is the same but for these rows, here with "speculation controls" as the only failure:

```text
  RESULT: 83 of 84 checks passed. 1 FAILED. Please report it.

  FAILED: speculation controls
    These guards keep one program from learning another's secrets by timing.
    At least one is missing here, or could not be confirmed, so programs are
    not fully protected from each other.

  The full record is in intuence-log.txt, in the folder you unpacked.
  It calls this result "degraded". START-HERE.txt says how to report it.
```

- **That text names no remedy:** a processor that lacks a control in hardware gets nothing from an update (the Founder session's words under owner item 472, 2026-12-07).
- **With no hypervisor, VERW_CLEAR alone has a text of its own on AMD's family 1AH or later** (decision item 482, condition F; the same words under item 472). Such a processor that does not report VERW_CLEAR fails "speculation controls" against the Transient Scheduler Attacks (ADR-0017 Amendment 3). Where VERW_CLEAR is all that is missing, the text's three rows are `These guards keep one program from learning another's secrets by timing.`, `One is not confirmed: the processor does not report it. An update of the` and `computer's firmware may add it.` They name firmware alone, since Intuence Operating System loads no microcode itself. Where anything else is missing as well, the text is the one above. Under any hypervisor, as CPUID leaf 1 says, whose host may not pass VERW_CLEAR on, the failure is expected where VERW_CLEAR is all that is missing: on QEMU's software processor the text is its own, and under KVM or any other hypervisor it is the KVM one above (the review of TASKS item 272, its seventh finding, 2026-12-06). With no hypervisor it is never expected.
- **AMD's family 19H has its own text** (the same review, its sixth finding; the same words under item 472): AMD says that family never reports VERW_CLEAR, even after an update, so whether its VERW clears anything cannot be confirmed, and the family is outside the declared scope. With no hypervisor, and VERW_CLEAR all that is missing, the text's three rows are `These guards keep one program from learning another's secrets by timing.`, `One cannot be confirmed: this family of processors never reports it,` and `even after an update. This system is not made for this family.` The Founder session accepted these words and the 1AH ones above for the owner; no person has read them.
- **"remapped I/O APIC" has one row here:** `The filter for one kind of device signal did not show all that it must.`
- **More than two failures:** no check has a text, and the list is as it is today, with six rows at most.
- **Checks that did not run:** `RESULT: 70 of 84 checks passed. 2 FAILED, 12 did not run. Please report it.`
- **All passed, in every case:** `RESULT: all 84 checks passed.` There is no failure, no row about "degraded" and no request to report.
- **The picture failed.** It comes after the checks and is not one of them, and it fails nowhere without a fault. So no failure is expected beside it. If every check passed, the row is `RESULT: all 84 checks passed, but the picture FAILED. Please report it.`, and the one about the record is `START-HERE.txt says how to report it.` *(The building session's words, after the review. The Founder session has not read them.)*
- **A part that was not tested.** A check passes on a machine that has nothing for it to test, and the picture needs a screen. The package's machine always has every part, so there it is a fault, and nothing is expected beside it. The parts are the disk, the network and the picture, which have rows of their own, and seven that have none: device protection (the IOMMU), a second processor, device interrupts, disk interrupts, the firmware's tables, the loader's random value, and the full record itself. TASKS item 253's sixth part lists every check that passes untested, and why each is one of these or not. With a failed check the result is as above, with "Please report it." If every check passed: `RESULT: all 84 checks passed, but a part was not tested. Please report it.`, and the same row about the record. The part's own row says which and why, as below. The seven have their names in the record and in the terminal alone, as the result asks for the report. *(The coordinating session's words, after QA's second and third readings on 2026-12-04. The seven names are the building session's.)*

### An expected failure beside another one (TASKS item 282)

*The HCI Architect's words, which the Founder session accepted under item 440 on 2026-12-07. Lane B built them the same day, after TASKS item 269 (`marked_by` and `expected_here` in `framekernel/src/alpha_page.rs`).*

Before, one switch decided both the mark "(expected here)" on the rows and ", as expected here." in the result, and anything else that was wrong turned it off. Take a slow Mac: "speculation controls" fails, as it always does on QEMU's software processor, and "wait timing" is not measured. The first page had said "One X is expected in this row", but the last page said nothing of it and asked for a report.

- **The rule.** A failed check keeps "(expected here)", on its row and in the result, whenever this machine expects it. Another failure, or a check not measured, no longer takes the mark away. Four things still take every mark away, as in case (c): the package's whole machine was not there, a part did not work, a check did not run, or a fact was never collected. Every result in which anything else is wrong still ends "Please report it."
- **The result.** Only a part in brackets is added after the count. Every other word stays as it is. With 85 checks:

| What failed | The result |
|---|---|
| Nothing | `all 85 checks passed.` (as today) |
| Nothing, and 1 check not measured | `84 of 85 checks passed. 1 not measured. Please report it.` (as today) |
| Only expected checks | `84 of 85 checks passed. 1 FAILED, as expected here.` (as today). Under KVM: `83 of 85 checks passed. 2 FAILED, as expected here.` |
| Only expected checks, and 1 not measured | `83 of 85 checks passed. 1 FAILED (expected here), 1 not measured. Please report it.` Under KVM: `82 of 85 checks passed. 2 FAILED (expected here), 1 not measured. Please report it.` |
| One expected check and one not | `83 of 85 checks passed. 2 FAILED (1 of them expected here). Please report it.` |
| The same, and 1 not measured | `82 of 85 checks passed. 2 FAILED (1 of them expected here), 1 not measured. Please report it.` |
| Only checks that are not expected | `84 of 85 checks passed. 1 FAILED. Please report it.` (as today) |
| The same, and 1 not measured | `83 of 85 checks passed. 1 FAILED, 1 not measured. Please report it.` (as today) |

- **The rows under it.** A failed check that this machine expects has "(expected here)" after its name, and its machine's text (QEMU's software processor's, or KVM's), even when the result asks for a report. The row about the record follows the result. One that asks for a report keeps `It calls this result "degraded". START-HERE.txt says how to report it.`
- **Why brackets.** They repeat the mark of the rows just below, so the eye matches the two. "Please report it" then means the result as a whole. A sentence of its own, such as "The failure was expected here.", would stand just before "Please report it." and make "it" read as the expected failure. **(A)** That a person reads the brackets so, and still reports.
- **Why "here",** and not "on this computer": the failure is expected of the virtual machine, not of the person's computer. "On this computer" would tell a Mac's owner that their own Mac lacks the guards.
- **No new result ends with `expected here.`** The start files and `is_good` take a result that ends with `as expected here.` as one that needs no report. `was expected here.` ends with the same letters.
- **The four new results are longer than their row:** up to 103 columns with `  RESULT: ` before them. So each goes on in the next row, and the page must still fit in its 24 rows.
- **Not changed:** "did not run", and the words for a failed picture or a part that was not tested, stand without "expected", as above. So does AMD's family 1AH or 19H with no hypervisor: nothing is expected there, and the result asks for a report, since the project wants to hear of a start on a real computer.
- **Where "expected here" may stand** (owner item 500): only as "(expected here)" or "(N of them expected here)", in the result or on a failure's row, and only in a result that ends "Please report it." The calming-words test (`nobody_who_is_asked_to_report_hears_that_nothing_is_wrong`) takes out those two forms there and nowhere else, so the word anywhere else on a page that asks for a report still fails it.

### A network that is not QEMU's own, and pages that fit their 24 rows (TASKS items 288, 269 and 282)

*The HCI Architect's words, which the Founder session accepted under item 440 on 2026-12-07, the legend's change included. Lane B built the pages' part with TASKS item 282 the same day, on lane A's tally (TASKS item 288's "not checked"), held the first page to its 24 rows with the new sentence and legend, and counted every variant of the last page again. What finds such a network and records the check as not checked is TASKS item 288's, in the same batch.*

TASKS item 288 holds the network card's check to QEMU's own network. On any other network the kernel stops after the first DHCP offer, sends nothing more, and does not count the check as passed. Two things follow for the pages: each must say so, and each is already full.

**The first page.** It has 24 rows, after TASKS item 269 gave back the empty row above "The full record is in...". So the network's sentence takes the place of "How long it takes depends on your computer.", and its paragraph keeps three rows:

```
  It will start, check itself, show the result and stop. Nothing you type or
  click does anything yet. Its network check runs only on QEMU's own network.
  Before the result, a test program draws a picture for about 8 seconds.
```

- **The sentence that goes was the weakest one on the page.** The dots show how far the start has come, and START-HERE.txt gives the times. The row about the picture stays word for word.
- **"QEMU's own network"** is the same phrase on both pages and in the kernel's line. START-HERE.txt says it as "no network but the one QEMU makes for it".
- **The legend under "Running":** `  A ? means not measured or not checked: see the result.` A check that was not checked has the same mark as one not measured, since the page has no row for a new mark's legend.

**A check not checked.** It has its own words, and not "not measured", whose text ("The computer had too much else to do...") is untrue of a network that is not QEMU's. It is counted as TASKS item 278 counts "not measured": never as passed, never as failed, and named.

- **The result:** `84 of 85 checks passed. 1 not checked. Please report it.` It comes after "not measured" and before "did not run": `... 1 FAILED, 1 not measured, 1 not checked. Please report it.`
- **The row Network:** `Not checked. Not QEMU's own network, so it sent nothing more.` "Nothing more" is true: the DISCOVER went out before the check, and nothing after it.
- **The failure list:** `  NOT CHECKED: network card`, one row with no text under it, because the row Network above says why.
- **No "(expected here)" beside it.** A network that is not QEMU's means that the package's whole machine was not there, which takes every mark away, as in case (c). The result asks for a report in any case.
- **No note on the first page either.** Once a check has ended not checked, "One X is expected in this row." goes from every row when the ? appears. The last page will call nothing expected, so the first page does not promise it. The X stays, and the ? and its legend send the person to the result.

**When the last page would pass 24 rows,** it gives way as TASKS item 269's section below says (owner item 497). The likeliest page that does not fit, on QEMU's software processor, has "speculation controls" expected and "wait timing" not measured. With TASKS item 282's result in two rows it has 26 rows, after step 1 it has 25, and after step 2 it has 23. So the person still reads why "speculation controls" was expected. The row NOT CHECKED never gives way: it is one row, and it names what the result counts.

**(A)** That a person who meets a full page misses nothing they need: what gave way is in the terminal or the record. **(A)** That "not checked" and "not measured" read as two different things that both ask for a report. **(A)** That a person who sees the note go as the ? appears waits for the result, and does not take the X for a new fault.

### What a start was doing, too little memory, and a screen above 1280 by 800 (TASKS item 264)

*Lane A's words, which the Founder session accepted under item 440 on 2026-12-11 with two changes: the start files' third sentence, and the need rounded up to a whole MiB. Lane A built them the same day (`begins` and the memory lines in `framekernel/src/bootproof.rs`, the record's rows in `framekernel/src/alpha_page.rs`, and `start.sh` and `start.cmd`).*

QA's first report (`QA_REPORT_ALPHA_1.md`) found that a check writes its lines when it ends, so a start that stops inside one names the check before it; that a start with 64 or 96 MiB names the checks that failed and not that the memory was too little (E5); and that on a screen above 1280 by 800 the result asks for a report without saying why (D9).

- **As each check begins,** the record has one line, and the page none: `intuence-kernel: begins: NVMe`. Where one run decides several checks, one line names them all, joined by "; ": `intuence-kernel: begins: preemption; scheduler fairness`. A start that stops inside a check names it last. The line is written before the check's clock starts, so no figure changes.
- **Too little memory.** As the checks begin, where the memory free then is below what they need:

  `intuence-kernel: memory: too little for the checks: 79 MiB free as they begin, and they need 104 MiB`

  Where the start then stops, or a check fails that is not expected here, the record's last line says it again, after the refusal or the record's other lines. The software processor's expected X alone never brings it:

  `intuence-kernel: too little memory: 79 MiB free as the checks began, and they need 104 MiB`

  The need is measured, not derived: the free memory of the least machine with which every check passed, compared to the KiB, so that machine is never called short. It is printed rounded up to a whole MiB, and the figure free rounded down, so a shortfall never reads as enough.
- **The terminal,** for a start that ended so, in place of the rows for a start that ended early, as for a refused timer (TASKS item 269):

```
It ended before Intuence Operating System had finished. Its record, intuence-log.txt,
says it had too little memory: 79 MiB free as its checks began, where they need 104 MiB.
It was started with 96 MiB. The start file gives it 512 MiB: start it again from the start file, unchanged.
```

  The third row only where the start file's `-m` is not the 512 MiB it came with. The package refuses a start file whose hash in `MANIFEST.txt` has changed, so a tester meets it only by changing both.
- **The last page,** where such a start reaches it and a check failed that is not expected here: one row under the parts' rows, and the result asks for a report as before.

```
  Memory     Too little: 79 MiB free as the checks began, and they need 104 MiB.
```

- **A screen above 1280 by 800** (QA's D9). There the kernel's lines are the screen, a limit this page publishes. The result now calls the software processor's failed "speculation controls" expected, as the pages do: `86 of 87 checks passed. 1 FAILED, as expected here.` The record has each failed check's row of the last page, with its text, one line each, written by the function that writes the page's rows: `intuence-kernel: alpha: FAILED: speculation controls (expected here). QEMU's software processor has none of the guards …`. On that screen this is the reason, as the last lines. The start files print the result and the parts, as before, and not these rows.
- **(A)** That a tester who reads "too little memory" starts the package again as it came, and does not report it.

### A start without a window that stops before its result (TASKS item 338)

*Lane C's words, which the Founder session accepted under item 440 on 2026-12-12 with six conditions:*
- *the loader's row asks for a report if the start ends so again;*
- *QEMU's version in a row is always the person's own;*
- *TASKS item 22's refusal of a processor maps to the processor's rows;*
- *a fault's row is the fault's words, then its place, on one row, cut to 76 characters with "...";*
- *the 2-minute rule is measured first on the slowest host;*
- *the HCI Architect reads this section.*

*The HCI Architect asked for nine changes the same day. The Founder session accepted them, with two rulings of its own:*
- *the fault's words come before its place;*
- *the first memory map's refusals and an invalid boot info join the stop lines.*

*It then accepted lane C's row for those lines, and the HCI Architect's three points on it: QEMU's version in it, the window after an invalid boot info, and TASKS item 264's row where the memory was changed.*

*Lane C built them in `start.sh` and `start.cmd`. `start.cmd` has never been run on Windows: its tests read its text.*

QA's sixth report found two faults:
- A start without a window never ended by itself when the system stopped before its result: a kernel that refused its processor (E3), or had too little memory (E5).
- Ctrl+C then said only "Stopped.".

In a window, closing it gave the right rows. The record's last line had the reason in both cases.

- **Why it did not end.** The system never turns the machine off. Where it stops early, it writes why in the record and halts, and QEMU goes on running. Where the loader refuses, it hands the machine back to the firmware, which goes on to its next way to start.
- **How the start file knows now.** It looks in the record, once a second, for a line after which neither the system nor its loader goes on. Three seconds after one comes, it ends QEMU, prints the rows below, and ends with status 1. The lines are these, each also a failure of every boot test, so no start that passes has one:

| What happened | The line |
|---|---|
| A check the system cannot go on without failed, its memory or its timer among them | `intuence-kernel: boot refused: ` |
| The processor lacks what the system needs (E3) | `: CPU baseline failed` |
| The processor, refused by the loader (TASKS item 22) | the loader's line, once item 22 has it |
| A fault in the system's own code | `intuence-kernel: panic: `, and an exception's `intuence-kernel: rsp ` |
| The memory map, or the start-up information, that the loader handed it could not be used | `intuence-kernel: the memory map needs more page tables than can be counted`, `intuence-kernel: no usable region can hold the `, `intuence-kernel: frame allocator: TooManyReserved`, `intuence-kernel: frame allocator: BitmapTooSmall`, `intuence-kernel: invalid boot info: ` |
| The loader refused the kernel | `intuence-boot: kernel rejected` |
| A fault in the loader's own code | `intuence-boot: panic: ` |

- **Nothing new for 2 minutes.** A record that has not grown for 2 minutes is of a start that is stuck, by START-HERE.txt's own rule: "no new dot has come for 2 minutes". Without a window nobody can see the dots, so the start file ends it.
  - It is one figure, which START-HERE.txt and both start files take from one place.
  - A stop with none of the lines above ends this way, with those rows.
  - A start that is stuck but still writes lines does not end by itself, and Ctrl+C still ends it.
- **The figures.** `cargo xtask package-test` measures the longest time a normal start's record stays the same, sampled once a second, and prints it.
  - **On this Mac,** an Apple M1 Max with QEMU 11.1.3's software processor, it was 7 seconds, against the 2 minutes.
  - **CI's macOS arm64 package job** is the slowest host, and its figure is read from the pull request's own run. It must be 30 seconds or less, by the Founder session's condition.
  - No one has measured it on every computer the package is for, and a slower one may be ended early.
- **A window is never ended by the start file.** In a window, the system shows its record when it stops, and the person reads why there. Where its loader refuses, the firmware goes on, and its own screens may take the place of the loader's line. After an invalid boot info, the system stops before it can draw, so the window shows no page and only the record says why. Either way the person closes the window, and the rows below then come in the terminal, as they do without a window.
- **Ctrl+C,** in start.sh, without a window as in a full screen: the result, if the start had one, or else "Stopped." and the rows below. Its status is 130. start.cmd is written to do the same, and has never been run on Windows.

**The terminal.** Where the record has the timer's or the memory's line, their rows come, and not these. After Ctrl+C, "Stopped." comes first. The names, the words of a fault and QEMU's version are the record's and the person's own.

The processor (E3, and the loader's refusal of it once item 22 has one), under KVM:

```
It ended before Intuence Operating System had finished. Its record, intuence-log.txt,
says the processor it was given lacks what Intuence Operating System needs: AVX2 FMA.
That is your computer's own processor, through KVM. Start it again as before, with --software
after start.sh. If that ends so too, please keep intuence-log.txt and report it. START-HERE.txt says how.
```

and with QEMU's software processor, in place of the last two rows:

```
It was given QEMU's software processor, which should have all that Intuence Operating System
needs. Please keep intuence-log.txt and report it, with your QEMU's version, 9.2.0.
START-HERE.txt says how.
```

Another check it cannot go on without:

```
It ended before Intuence Operating System had finished. Its record, intuence-log.txt,
says what failed that it cannot go on without: kernel heap. So it stopped.
Please keep intuence-log.txt and report it. START-HERE.txt says how.
```

A fault in its own code. The row from the record has the fault's words first and then its place, as "panic: <words> (at <file:line:col>)". Rust writes the words on the line after the place, and only that one line is joined, unless it is the system's or the loader's own. Without words, the row is the fault's own line: "panic: panicked at <file:line:col>". The row is cut to 76 characters with "...". For an exception, the row is the line that names it.

```
It ended before Intuence Operating System had finished: it stopped on an error in its own
code. Its record, intuence-log.txt, says:
  panic: index out of bounds: the len is 3 but the index is 7 (at framekern...
Please keep intuence-log.txt and report it. START-HERE.txt says how.
```

```
  exception 14 (#PF page fault) at rip 0x77, error code 0x2
```

The memory map, or the start-up information, could not be used. Where the start file gives the machine other memory than it came with, TASKS item 264's third row follows, as it does for too little memory:

```
It ended before Intuence Operating System had finished: it could not use what its loader
handed it. Its record, intuence-log.txt, says:
  no usable region can hold the 1234-page frame bitmap and table pool
Please keep intuence-log.txt and report it, with your QEMU's version, 9.2.0. START-HERE.txt says how.
It was started with 96 MiB. The start file gives it 512 MiB: start it again from the start file, unchanged.
```

The loader refused the kernel:

```
It ended before Intuence Operating System had started: its loader refused the kernel
it was given. Unpack the ZIP file again.
If it ends so again, please report it. START-HERE.txt says how.
```

A fault in the loader's own code: as for the system's, with "It ended before Intuence Operating System had started: its loader stopped on an error in its own code."

Nothing new for 2 minutes, without a window only:

```
It ended before Intuence Operating System had finished: nothing new came in its record,
intuence-log.txt, for 2 minutes, so the start file ended it. Please keep intuence-log.txt,
which says how far it came, and try again: each start is a new one.
If it happens again, please report it. START-HERE.txt says how.
```

Ctrl+C without a window, where the record gives no reason:

```
Stopped.
It had not finished. Its record, intuence-log.txt, says how far it came.
```

**The first row of a start without a window:** "It is running without a window, and ends when it has finished or has stopped. To leave before, press Ctrl+C."

**START-HERE.txt:**
- in the row for `--headless`: "without a window. It ends by itself, with its result or with why it stopped.";
- in "If something goes wrong": "Close the window, or leave the full screen as in 3. Without a window, it ends by itself after 2 minutes with nothing new in its record. Then start again: the next start is a new try.";
- **at most 80 characters wide as testers read it** (QA's seventh report, at the Founder session's word under item 440). The name and the version have the title's line to themselves, and "A development snapshot, not for publication" is the next line. The rule under them is as long as the longer of the two. The paragraph on QEMU's version is wrapped again, with no word changed.

All three are written on top of PR 396's change to that file.

- **(A)** That a person who reads the processor's rows under KVM tries `--software` before reporting it.
- **(A)** That a fault's one row is enough for a report, since the record has the rest.
- **(A)** That a person whose start was ended after 2 minutes tries again before reporting it.

## What the kernel fills in. Every other word is fixed

| On the page | From |
|---|---|
| `Intuence Operating System` | One constant, written once and used everywhere on both pages. Not `intuence_version::PRODUCT`: the files still carry the earlier names, and the name's last word is the owner's |
| `0.1.0-dev`, `0` | `intuence_version::VERSION` and `BUILD` |
| `84` and the counts | `Proof::ALL.len()`, and the tally: passed, failed and, if any, `, 6 did not run`. They add up to the total |
| "expected", and the notes on page 1 | `alpha_page::known`: who runs the processor, what each processor recorded of the speculation controls, and what the filter's check saw (TASKS item 253, the sixth part). Never the name of the machine, and never a person's word |
| Dots and X | Each `Tally::record`. Row 1 starts at `Backtrace`, 2 at `ApicTimer`, 3 at `Iommu`, 4 at `Preemption`, 5 at `Pcie`, 6 at `Vfs` |
| Each failure | One row, with what is withheld in brackets, as the log has it: `FAILED: NVMe (no storage)`. From `Proof::name` and `Consequence::Withdraw`, in boot order, `speculation controls` last. Only that one and `remapped I/O APIC` have a text, for each case its own. Both are left out when more than two checks failed |
| More than six failures | The sixth row is `And 4 more FAILED. The end of the full record names them all.` |

| Line | What it says, and when |
|---|---|
| Programs | `Worked.` with its text: `RustProgram` passed. If it fails, the boot is refused |
| Isolation, Messages | `Worked.` with its text: the proofs "the isolation example" and "the messages example" passed, each for its own line (item 256). Failed: `FAILED. It did not show what it should. The system went on.` |
| Disk | `Worked.` with its text: `Nvme` passed, and `storage::on_pattern_disk` and `storage::writable` both say yes. If only `Nvme` passed: `Read only. It is not a prepared test disk, so nothing was written.`, or, with no `storage::geometry`, `Not tested. No disk of a kind it knows was found.` |
| Network | `Worked.` with its text: item 255's new result says so, and the launcher gives the card QEMU's own network alone. With no card, which is not a failure: `Not tested. No network card of a kind it knows was found.` So that result needs three answers, not two |
| Picture | `Worked.` with its text: item 240's check read the picture back from the screen. No picture in the build: no line |
| Any of them | It did not run: `Not run, because an earlier check failed.` Disk, Network or Picture failed: `FAILED. Intuence Operating System went on without it.` |

**When it cannot go on:** a panic, a refused boot and an unrecoverable exception clear the page and show today's lines, with nothing added, and at today's size only if that puts no report at risk. The loader's lines, before page 1, stay as they are.

**English only.** The font has no other letters. Telugu and Hindi need fonts we may ship and a text engine that joins and places their letters (`CLAUDE.md` §51), and neither exists. Their letters drawn one to a cell would be wrong.

## As built (TASKS item 255, 2026-12-03, and item 253's sixth part, 2026-12-04)

By the AI sessions that built the pages. The words are the ones above: the kernel's own tests compare them with the five blocks of this document, kept word for word in `framekernel/src/alpha_page/` (`cargo xtask limits-gate` holds those files to this document), and one more sentence was the coordinating session's. What the page says or does that this document left open, or that is now otherwise:

- **The checks are 84:** the counts come from the table, as above.
- **Which screens:** at least 640 by 400 pixels and at most 1280 by 800, since the hidden log has a place in memory for every pixel of it. Any other shows today's screen. QEMU's own size, which every boot test has, is 1280 by 800.
- **No cursor bar.** Row 25 is empty.
- **When a row appears:** all six names and the notes stand there before the first mark. A mark comes when its check ends.
- **The kernel's own lines are never seen,** not even for a moment: from its first line the log is drawn into memory. The loader's lines stay on the screen until the kernel draws page 1 over them.
- **A check that draws on the screen** (question 2): the console's checks draw into the hidden log. After a program had the display, the page is drawn whole again with the next check that ends.
- **The last page comes after the picture,** and waits for the screen if a processor is late in giving it back.
- **The last page's result is in the record too,** in the same sentence from the same function, on a line of its own before the record's last one: `intuence-kernel: alpha: RESULT: 83 of 84 checks passed. 1 FAILED, as expected here.` The start files print it in the terminal at the end, with the names of the checks that failed under it, and judge nothing themselves. So a person whose window is closed, or who started without one, reads the same as on the page. The verdict in the record comes before the picture, and cannot say that the picture failed.
- **The parts that did not work are in the record too,** on a line of their own under the result's, only if there is one: `intuence-kernel: alpha: did not work, or was not tested: disk, second processor`. First come the rows Disk, Network and Picture that do not begin with "Worked", as `disk`, `network` and `picture`. After them come those without a row: `device protection`, `second processor`, `device interrupts`, `disk interrupts`, `firmware tables`, `random value from the loader` and `full record`. The start files print it under the failed checks: `Did not work, or was not tested: disk, second processor`.
- **A late timer in the terminal.** `Your computer was probably busy or slow, so some checks took longer. That is no fault.` stands under the two results that say that nothing is wrong, and under no other: `all 84 checks passed.`, whole, and one that ends with `as expected here.` A result that asks for a report has nothing beside it that calms, and neither has one that is cut or mixed with another line.
- **A check not measured** *(TASKS item 278, 2026-12-06, under owner item 478's amendment A: the building session's words, which the Founder session accepted the same day)*. Only "wait timing" can be one, and only where a hypervisor runs the processor and the start showed earlier that its computer was slow. Its mark on the first page is `?`, and the row under the legend says what it means: `A ? means not measured: see the result.` (since TASKS item 288, `A ? means not measured or not checked: see the result.`, above). The Founder session chose that row: the legend's own row has no room for it within 80 columns, so it stays word for word. The result counts it apart and asks for a report: `RESULT: 83 of 85 checks passed. 1 FAILED, 1 not measured. Please report it.` A result longer than its row goes on in the next one. Under it, with the failures, stands `NOT MEASURED: wait timing`. When no more than two checks failed or were not measured, two rows follow it: `The computer had too much else to do at the time to measure this check.` and `It is not counted as passed. A start on an idle computer may measure it.` The record has `intuence-kernel: alpha: not measured: wait timing` under its result, and the start files print the same row and its two rows under theirs. Nothing calming stands beside it, so the word "busy" is not used.
- **The row on a Mac's full screen** is on both pages, because a Mac hides the window's buttons there and "close this window" cannot be done as it stands. It speaks only of a Mac, where Command and Tab are right. (A): that a person finds it in time, and that the two keys work when a person presses them; only a program has pressed them (CI).
- **Picture, not tested:** "Not tested. It has no screen that this picture can be drawn on."
- **When it cannot go on:** the whole log takes the page's place, at today's size, once the reason is on the serial port. One case leaves page 1: a report that fails in its turn on a processor that has no number yet.
- **What the log says of drawing** (the times and sections of the console's checks) is of memory in this version, and not of a screen.
- **The limits** are in one file, `framekernel/src/alpha_limits.txt`, each with the rows of the requirements matrix it rests on and their states. `cargo xtask limits-gate`, part of `check`, fails when one of those states changes, until a person or a session has read the sentence again.

## Seen on the screen (2026-12-04)

The session that wrote these pages looked at three pictures of them as built, from QEMU at 1280 by 800: page 1 with four rows of progress, the test program's picture, and page 2. Both pages say what is written above, in the places it gives them.

**One change, on row 18.** The Founder session saw an X under "Processors" and nothing that said why. On the development Mac, by item 255's timings, about 20 seconds of checks and then the picture come before the result. So the row now sends the reader there. It is as wide as the old one, and no row moves. It is true on every machine: the result names each failed check or, past six rows, says where they all are. It promises no reason, since only one check has a text. If the start cannot go on, the log takes the page's place, as before.

**What may still confuse a first-time tester, worst first (A).** None of it holds up the package:

1. **The window may be taller than the screen.** It needs 800 rows of pixels and its frame, and a common laptop has 768. The progress and "To leave" are at the bottom. Try it on such a screen (QA's D7), or have QEMU fit its window.
2. **Is a FAILED normal here?** *(Answered in the next version: the pages themselves say it, above.)* It depends on the processor that the start file chose, which the terminal shows. For the tester's page: "On a Mac and on Windows, a normal start shows one X, in the row Processors, and ends with 1 FAILED: speculation controls. On Linux, look at the line "Processor:" in the terminal. With KVM, a normal start shows one X in the row Disk and network, for remapped I/O APIC. It can show a second one in the row Processors, for speculation controls. Without KVM it is as on a Mac. Please report any other X." *(Changed on 2026-12-04. It said that Linux can show one or none, before the package had been started there. In CI run 47278680600, under KVM, 83 of 84 checks passed with QEMU 11.1.3 on an Intel processor, and 82 of 84 with Ubuntu's 8.2.2 on an AMD one. So the run does not show whether QEMU or the processor makes the difference for speculation controls.)*
3. **The picture can pass for the desktop,** and then it is gone. For the tester's page: "A sunset over water fills the window for about 8 seconds. It is a test picture, and nothing in it can be clicked."
4. **Nobody can see how much is left.** "Programs" takes most of the time and is one long row of dots. The tester's page gives QA's two times (question 5). In a later version, the row could also show how many checks are still to come.
5. **"Isolation Worked" reads as one phrase,** because a single space separates them. *(It has one more column in the next version.)*

## The words that the owner's start asked for (owner item 472, 2026-12-04)

**Why:** on 2026-12-04 the owner started the package twice. Both starts were as they should be, 83 of 84, and the owner asked whether we know that a check fails under "Processors". So an X that must come looked like a fault. A click in the window also took the mouse pointer, and nothing in the window said how to get it back. That is one person's start and no usability test.

### What went, and why

| What | Why |
|---|---|
| Page 1: "the code" became "it", and a limit may be 76 columns wide, not 75 | "by line." stood alone on a row. It freed a row |
| Page 1: the limit on real data is first, with NEVER in capitals. The last page has the capitals too | It looked like any other line. It stays one sentence in `alpha_limits.txt`, so `START-HERE.txt` gets the same |
| Last page: the result is alone between two empty rows, and the programs, disk and network come before the failure | "1 FAILED" drew the eye before anything that worked |
| Last page: the network's address and pings, and that it talked only to the virtual machine program | One row, not two. What a person may worry about stays: it did not reach the internet. The record has the rest |
| Last page: "Intuence Operating System went on." | "has started, checked itself and finished" says it, above |
| Last page: the row about "degraded" moved down, to the record that uses the word | Near the top it was one more bad word without a reason. Now it has one |
| Last page: one more space before every "Worked" | "Isolation Worked" read as one phrase |

### The mark stays an X

I looked for another mark for "not offered by this processor", and recommend none. The check did fail, and the last page, the record and the count all say FAILED. A softer mark would need a third sign in the row that explains the marks, and would make a missing protection look like a small thing. Whether a failure was expected is a separate fact, and words say it better than a sign.

### The pointer's row, which went

The accepted words had a row on both pages, `Mouse pointer gone? Press Control+Option+G (Mac) or Ctrl+Alt+G (PC).`, to go if the package's machine never takes the pointer. The Founder session ruled when that is shown: the pointer is free and visible on all three systems. It went on 2026-12-04, and nothing else changed.

**What was seen,** in QEMU's own windows on GitHub's runners, with the firmware alone in them (runs 47323334485, 47325823565 and 47327712674). On each, the same clicks and movements came from a program:

| System and window | The machine as it was | With the tablet that the package's machine has now |
|---|---|---|
| macOS 26, QEMU 11.1.3's own window | The second click took the pointer: it was hidden and stayed where it was. Control, Option and G gave it back | It left the window freely. It was hidden inside, and `show-cursor=on`, which the start file now gives, showed it there too |
| Ubuntu, QEMU 8.2.2, GTK's window | The first click took it and hid it. Ctrl, Alt and G gave it back | Free and visible |
| Windows Server, QEMU 11.1.0, GTK's window | The same | Free and visible |
| Ubuntu, QEMU 8.2.2, SDL's window, which a start file takes where QEMU has no GTK | The first click took it and hid it. Ctrl, Alt and G gave it back in one run, and not in the one before | Free. Hidden inside, and visible with `show-cursor=on`, which the start files give SDL too |

- **On a Mac the window's title still speaks of releasing the pointer** while it is inside, and so does SDL's, which a start file takes where QEMU has no GTK. So the start file says in its own window that the pointer can leave, whatever the title says, and names the keys for a QEMU that takes it all the same.
- **Larger, and back.** GTK's window changes by a quarter with each Ctrl, Alt and plus or minus. On a Mac, Zoom To Fit and then the green button fill the screen, the pointer stays free and visible, and a second press of the green button leaves the full screen. In that run (47327712674) a program pressed it through macOS's accessibility interface, as a screen reader does, with the pointer in the middle of the screen. No mouse was on it, and nobody looked whether it could be seen. So it does not say that the buttons come back for a mouse. Two later runs tried that, and they did not (item 473, below). The window is small then (640 by 432 on that runner's screen), and a drag at its corner sizes it. SDL's window did not change with those keys. Ctrl, Alt and F filled the screen with it, in one run at the first press and in the other only after the second, and no run showed it come back. So the start files name no way for SDL. *(Since item 473 a Mac's start file names another start in place of the View menu, below.)*
- **No person's hand was in it.** That is the owner's step on the new file, and QA's D8.

### A start that fills a Mac's screen (item 473)

In the owner's full screen the page stayed small in the middle, with the file before and with this one. So a Mac has a start of its own for it, `sh start.sh --full-screen`, and no text names the View menu any more. The window stays the default.

- **Before it fills the screen,** in the terminal, which it then hides. These are the last lines there while it waits for Enter, with no timer. Only an empty line is Enter:

  - `In full screen, a Mac hides the window's buttons.`
  - `To leave, press Command+Tab to come back to this window, and then Control+C.`
  - `Press Enter, and it fills your screen. To stop now, press Control+C.`

- **Stopped before Enter:** `Stopped. Intuence Operating System was not started.` Every refusal ends in the same words.
- **Control+C once the screen is filled:** the result, as after closing the window. If the system had not finished: `Stopped.`, and under it the three lines that follow a closed window, which ask whether something went wrong and for the record. `Stopped.` and `Stopped. Intuence Operating System was not started.` must stay different, because only the second one says that nothing was started.
- **The normal start on a Mac,** in place of the View menu's line: `To see it fill your screen, close that window and start it again, with --full-screen after start.sh.` and `Please do not click its green button: it does not make the page larger, and it hides the window's buttons.` Whoever presses the green button no longer sees the terminal, and has to know it before. The line is a request alone and names no way back, since nobody has shown one from there (the Founder session, 2026-12-05). The HCI Architect would give one as soon as it has been seen to work: Command and Tab back to the terminal, and then Control and C.
- **Where no screen can be filled,** one sentence each, which says what to do:
  - with `--headless`: `Please leave one out: --full-screen fills the screen, and --headless has no window.`
  - in another window than the Mac's: `Please start this without --full-screen, which has been tried only in QEMU's own window on a Mac.`
  - without a terminal: `Please start this in Terminal: --full-screen waits until you press Enter there.`
  - on Windows: `Please start this without --full-screen, which has been tried only on a Mac.`
- **`START-HERE.txt`** says the same in its point 3 and in its list of options.

**One way to leave, and not two.** The texts first had a second one: the mouse at the very top of the screen until the buttons come back, and then the red one. On GitHub's Mac a program's mouse brought Terminal's buttons back in that way, and not QEMU's, so it was taken out on 2026-12-05. Command and Tab, and then Control and C, worked there twice, by a program's keys. Both runs are in TASKS item 253's seventh part. No text sends a person to the red button now, and a test holds that.

The words are the HCI Architect's, and nobody has tested them with people. Nobody has pressed Command and Tab there by hand in a test. That is a person's step, as the pointer is.

### The system's pages in a filled screen (TASKS item 269)

Both pages said only "close this window", where a Mac hides the window's buttons (QA's fourth report, point 2). The kernel cannot know whether QEMU's window fills the screen: the start files give QEMU nothing that says so, and the machine is the same in both starts. So one row stands below the line for a window on both pages, and speaks only of the case that it names:

`  In a Mac's full screen: press Command+Tab, then Control+C in the terminal.`

- **In a window,** and on Linux and Windows, it names a case that is not there. "Mac's" keeps it off GTK's full screen, where Command+Tab would be wrong.
- **The keys are written as the terminal writes them** before Enter, so a person sees them a second time. The words are the HCI Architect's (2026-12-05).
- **Rows:** the first page has 24, as it had with TASKS item 278's row under the legend: the empty row above the record's line went, so the description, the record and both ways out stand together (layout (A), which the coordinating session ruled on the HCI Architect's reading, 2026-12-07). A last page would have 25 in 7,128 of the 1,639,440 variants that the tests draw, among them the likeliest one on QEMU's software processor: "speculation controls" failed and "wait timing" not measured. Those give way, as below, and the tests hold every page to 24.
- **Not shown:** Command+Tab pressed by a person. The row says nothing of a normal start after the green button, and no text or record claims it as a way back from there.

**What gives way on a full last page** (owner item 497, which the Founder session ruled under item 440 on the HCI Architect's reading, 2026-12-07; `GiveWay` in `framekernel/src/alpha_page.rs`). The words are the HCI Architect's. These give way, first to last, and only as far as the page needs:

1. The empty row between the failure list and "The full record is in...". Without it, that row reads a little as part of the list, so it goes only where a row is needed.
2. The two rows under NOT MEASURED. The terminal prints them anyway.
3. The text under a failure marked "(expected here)". The mark, which stays, says what the text would.
4. The text under a failure that is not expected.
5. The names, which fold into "And N more FAILED".

These never give way: the result, the six rows of what worked, the marks, the row about the record, the row that says how to report, the rows on leaving, and "NEVER use this version for real data."

- **A page that fits stays exactly as it is.** A test draws each variant as it would be with nothing given way and as the kernel draws it, and finds the two the same wherever the first fits.
- **With TASKS item 269 alone, step 1 was enough** for every one of the 1,639,440 variants that the tests then drew: 7,128 had 25 rows and lost only the empty row above the record's line.
- **Counted again with TASKS items 282 and 288** (2026-12-07): 3,247,992 variants, those of before and each again with the network card's check not checked where it passed. 3,221,713 fit as they are, 21,501 give way at step 1, 4,770 at step 2 and 8 at step 3. None reaches step 4 or 5, which only tests that give a page fewer rows reach.
- **Step 2** is reached by a result in two rows beside a failure and a check not measured, as on the likeliest page above. The person still reads the failure's text; the terminal has the rows under NOT MEASURED.
- **Step 3's eight** are one page: KVM whose processors offer every control, or a wrong mix of them, with the filter's check failed as expected beside "speculation controls" not expected. Its result takes two rows: `2 FAILED (1 of them expected here). Please report it.` The filter's two rows of text give way, and its mark stays. The text under "speculation controls", which is to be reported, stays.

### What lane B had to know or measure, and the answers

1. **Is the first processor's record there before row 3 begins?** Yes: the boot processor records what it offers while it loads its tables, before the first check ends. Only the very first drawing, with no mark on it, can come before that.
2. **Does `irq::prove_remapped` say that only KVM's two steps failed?** It does now, to these pages alone: every other step held, the interrupts came through both times that they had to be stopped, no fault was recorded, and they came back (`Filter::of`). Its verdict and its lines in the log stay as they were.
3. **The long page had 24 rows,** and has 23 without the pointer's. It has 24 again since TASKS item 269, with the row for a Mac's full screen.

**(A)** That people read a note beside the row they look at; that "expected" calms them and hides nothing; that they read "+" between keys as "together", and "PC" as Linux and Windows.

## Questions and needs, with what I recommend

1. **Answered.** The Founder session read what the pages claim in public and accepted it on 2026-12-03, under item 440, for building and for our own testing: who wrote the system, the test key (until item 268 is decided), the failed check shown and explained, and the name. It changed page 1's first sentence. Publishing stays the owner's word.
2. **Lane B:** some checks draw on the screen (the console's own, and item 239's). Draw the current page again, whole, after each.
3. **Answered on 2026-12-04:** the machine has a tablet, and the pointer is never taken (above). **Lane B:** a click in QEMU's window can capture the mouse; its help gives Ctrl+Alt+G to free it. I recommend a launcher that never captures it; otherwise both pages need a row.
4. **Lane B:** the log's name is yours, if the launcher and both pages use the same one.
5. **QA (258) and the tester's page (257):** how long a start takes, and after how long without a new dot it is stuck. The screen says neither.

## Why

- **Show what is happening, and how much is done once a wait passes 10 seconds:** Nielsen, [heuristic 1](https://www.nngroup.com/articles/ten-usability-heuristics/) (1994, reviewed 2024) and [response times](https://www.nngroup.com/articles/response-times-3-important-limits/) (1993, updated 2014). The dots count checks, not time.
- **No meaning by colour alone, no text that times out, strong contrast:** [WCAG 2.2](https://www.w3.org/TR/WCAG22/) (2024-12-12), criteria 1.4.1, 2.2.1 and 1.4.3. The console's text has 14.1 to 1, and 4.5 is the least. WCAG is for the web: it guides this, and no conformance is claimed.
- **(A)** That newcomers read page 1, follow the dots, know "pings" and "SHA-256", are not alarmed by one or two `FAILED` in a normal start, and take the picture for what page 1 said it is.

All read on 2026-12-03. No other system's screens were looked at.
