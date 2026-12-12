# QA: a build tested as a user meets it

| | |
|---|---|
| What | TASKS item 258, part 1: the test list, what VirtualBox needs, and where it can run. Documents only: when it was written, no package existed and no test had been run. **The runs have reports of their own,** one for each package tested: [`QA_REPORT_ALPHA_1.md`](QA_REPORT_ALPHA_1.md), [`QA_REPORT_ALPHA_2.md`](QA_REPORT_ALPHA_2.md) and [`QA_REPORT_ALPHA_3.md`](QA_REPORT_ALPHA_3.md) (2026-12-04), [`QA_REPORT_ALPHA_4.md`](QA_REPORT_ALPHA_4.md) (2026-12-05), [`QA_REPORT_ALPHA_5.md`](QA_REPORT_ALPHA_5.md) (2026-12-07) and [`QA_REPORT_ALPHA_6.md`](QA_REPORT_ALPHA_6.md) (2026-12-12, the first with the tool `developer-tools/alpha-qa`, TASKS item 302) and [`QA_REPORT_ALPHA_7.md`](QA_REPORT_ALPHA_7.md) (2026-12-12, a check of TASKS item 334's texts, which claims no pass), all on macOS alone |
| Written | 2026-12-03, by lane D, an AI session. No person has reviewed it |
| Held by | Lane D. The package and its screens are lane B's (TASKS items 253 and 255). The two example programs are lane D's own (item 256), so lane D is not independent on them: the Founder session's start covers them too |
| The screens' words | [`docs/design/ALPHA_SCREENS.md`](../design/ALPHA_SCREENS.md) (item 259), "the screens' page" below. It is final, and the tests use its exact words. A word on the screen that differs from it is a failure of one of the two, and QA does not choose which |

## How a package passes

1. **The pass names one file by its SHA-256.** A changed file is a new file, and the whole list is run again.
   **One exception, and only on the coordinating session's word:** the file that `main` makes once a tested file is merged. For it:
   1. It is built from `main`'s merge commit in a clean folder, and every file in it is compared with the one tested, byte for byte.
   2. The only differences allowed are the ZIP's name, the folder's name, and `MANIFEST.txt`'s lines for the commit. Anything else that differs means the whole list again.
   3. One start with its window, to the last page, and the last page read by QA's script.
   4. The report gets a dated line with the new commit, the new SHA-256, and what was compared.
2. **The result is written,** in `docs/engineering/`, one file for each package tested. It gives the file's SHA-256; each system with its version, its processor and its QEMU version; each test as **pass**, **fail** or **not run**, with what was seen; and who ran it.
3. **"Not run" is never a pass.** The package passes only when every test of this list passes on macOS, and CI's package jobs on Linux and Windows (`package.yml`) each start the file as a tester would, come to the verdict and pass. On those two systems the jobs count, and nothing else:
   - **Linux's two jobs** count for the file under test only where their SHA-256 is its own. The job "the same bytes on each host" holds them equal to macOS's.
   - **Windows's job** builds a file of other bytes (owner item 517), so it counts for that system and its start file. The result names the file it started.
   - **The record is kept.** The result names each run and job, and QA keeps each job's log with its evidence on the day it reads it, since GitHub's logs expire. The logs stay out of the repository, because they hold the runners' own names.
   - **Said plainly:** the result and the tester's page say that no person has run it on Linux or on Windows.

   A test that cannot run on macOS says why, and the pass says so in its first lines. Whether that is enough is the Founder session's decision, not QA's.
   *(The Founder session, 2026-12-11, under owner item 440. Until then this rule asked for every test on all three systems. No rental and no VirtualBox is used for it.)*
4. **A failure goes to the package's owner** with the file's SHA-256, the system, the steps, what was seen and the log. QA does not repair what it tests.
5. **The tester has the tester's page and nothing else:** no source tree, no Rust, no help from this project's notes. Where the page does not say what to do, that is a failure of the page.

## The test list

Each test says what is done, what must be seen, and what counts as a failure. Each runs on macOS. On Linux and Windows, rule 3 says what counts.

### A. The file

| # | Done | Must be seen | A failure is |
|---|---|---|---|
| A1 | Work out the file's SHA-256 with the system's own tool, as the page says | The value the page gives | Another value, or a step that does not work as written |
| A2 | Unpack it with what the system brings | One folder, with one thing in it that is plainly the one to start | Files scattered beside it, a tool the page does not name, or a warning from the system that the page does not explain |
| A3 | Read every file's name and look into each text file | The release identity; our licences; every other notice the package owes; checksums that match | A missing notice; a checksum that does not match; a private key; a person's name, user name, home folder or computer name |
| A4 | Build the package twice from its commit, on Linux and on macOS | The same SHA-256 both times, and the file under test | Any difference |
| A5 | Unpack it into a folder whose name has a space and letters of another script (Telugu), and start it there | It starts as in B1 | It does not start, or it writes somewhere else |

### B. The start

| # | Done | Must be seen | A failure is |
|---|---|---|---|
| B1 | On a system with QEMU installed as the page says, follow the page from its first line | One command or one double-click starts it. A window opens and the first page is in it | More steps than the page gives, an error, or no window |
| B2 | Start it on a system without QEMU | One plain message: what is missing, and where to get it. Nothing else happens | A message from the shell alone, a window that closes at once, or silence |
| B3 | Start it with the oldest QEMU the page allows, and with today's newest | As B1, both times | It fails, or the page names no oldest version |
| B4 | Start it as an ordinary user | No request for an administrator's password, and no question from the firewall | Either of them |
| B5 | Change one byte in each file that starts, one at a time, and start it | It stops and says in words that the file is damaged | It starts as if nothing had happened, or stops with nothing said |
| B6 | Start it twice at once | Both run, or the second says plainly that it cannot | One damages the other's log or disk, or one hangs |
| B7 | Start it with the computer's network turned off | As B1. A result that needs the network says so | It hangs, or it reports a fault in itself |

### C. How long it takes

Times are taken with a clock, from the command or double-click, three runs on macOS. The slowest counts, and all are recorded. The times that CI's jobs on Linux and Windows print are recorded beside them, as the runners' own. **A time on QEMU's software processor says nothing about a real one.**

| # | Done | Must be seen | A failure is |
|---|---|---|---|
| C1 | Time until page 1 is on the screen | The time, recorded. What stands in the window before that is written down too: QEMU's and the firmware's own picture, and the loader's lines | Page 1 comes later than the tester's page says |
| C2 | From page 1 to page 2, time the longest stretch without a new dot, X or row. The test program's picture is timed on its own: page 1 says "about 8 seconds" | The time, recorded | A stretch as long as the tester's page calls "stuck", or a picture that stays less than 6 or more than 12 seconds |
| C3 | Time until the last page | At most 120 s, which is `boot-test`'s own limit for a boot. **Provisional:** no slow PC has been measured | Over the limit |
| C4 | From opening the tester's page to the last page, for someone who has QEMU | Under ten minutes (`docs/ALPHA_PLAN.md`) | Over it |

**The two figures that no screen says** are QA's to give (the screens' page, question 5). Both come from QA's runs on macOS and CI's jobs on Linux and Windows (rule 3), by a rule fixed now, before there is anything to measure:

- **How long a start takes:** from the fastest to the slowest of all runs, each rounded outwards to a half minute, with the kinds of computer they ran on. A range and not a mean, since a tester has one computer.
- **After how long without a new dot it is stuck:** three times the longest stretch C2 found on any system, and at least two minutes, rounded up to a whole minute. Three times, because a tester's computer may be slower than ours, and calling a slow start stuck costs more than a minute's wait. At least two minutes, because a check can wait up to 30 seconds for each thing it tests before it says that it failed. **Both numbers are my judgement, and no slow computer has been measured.**
- **Until then, no page of ours gives either figure.** If the tester's page is inside the package, writing them in makes a new file, and the list is run again on that one.

### D. What is on the screen

| # | Done | Must be seen | A failure is |
|---|---|---|---|
| D1 | Take a picture of page 1 and hold it, letter by letter, against the screens' page | The same words. Only the version, the build, the number of checks and the dots may differ. The sentence on the picture is there only if the build draws one (item 240) | Any other difference, or a check that begins before the page is drawn |
| D2 | Watch while it starts, and take a picture just before page 2 | Page 1 stays. Below it the rows "1 Memory", "2 Clocks", "3 Processors", "4 Programs", "5 Disk and network" and "6 Other parts" come one after another, each when its first check begins, and a dot or an X comes as each check ends | A line of the log, a row or dot all at once at the end, a letter from something else left on the page (two checks draw on the screen), or page 1 gone |
| D3 | Take a picture of page 2 and hold it against the screens' page: its words, its table of what each line says and when, and the order | The same words, for what happened in this run | Any other difference. A line for something that did not run and is called "Worked" |
| D4 | Hold every statement on page 2 against the log of the same run, and the dots of page 1 too | Each has its line in the log, with the same result. The dots are the checks that passed, the Xs those that failed, and with those that did not run they add up to the number page 1 gives. "FAILED" rows are the log's failed checks, in its order | A statement that the log does not bear out, or a failed check in the log that the page leaves out |
| D5 | Look for the two example programs' results in the log and on page 2 | In the log "isolation: result: works…" and "messages: result: works…", each whole and once. On page 2 "Isolation Worked. One example program could not change another's memory." and "Messages  Worked. Two example programs talked, and every answer was right." | A result missing, broken or twice, or a "Worked" without the programs' own lines in the log. *(Lane D's own programs)* |
| D6 | Leave page 2 for ten minutes | It is still there, unchanged, as its first lines say | It goes away, or the window closes |
| D7 | Read every page at the window's first size, and after making the window larger and smaller | Every word can be read, and none is cut off | A cut or unreadable word |
| D8 | Click into the window and come out again | The pointer is never caught: the screens' page asks the launcher for that (its question 3). If it can be caught, both pages and the tester's page say how to free it, and that works | The pointer stays caught, and nothing says how to free it |
| D9 | Start it on a screen smaller than 640 by 400 pixels, and on the largest that the computer has | Small: today's screen of lines, whole. Up to 1280 by 800, the start file's own size: the two pages from the top left corner, at the largest whole size that fits. Larger: today's screen of lines, whole, and a result that names its reason (a published limit, the screens' page; TASKS item 264) | A page that is cut off, or no text |

### E. When something fails

The faults below need no changed file. Each is made with the command's own options, where the package lets a tester set them, or by running the package's QEMU command with one thing changed. A fault that can be shown only with a changed kernel is tried on a file of its own, built for that, named by its own SHA-256 and never given to anyone.

| # | Done | Must be seen | A failure is |
|---|---|---|---|
| E1 | Take the test disk away. Then give it a blank disk without our mark | It goes on. Page 2 says "Not tested. No disk of a kind it knows was found." Then "Read only. It is not a prepared test disk, so nothing was written.", and the blank disk is still blank, byte for byte. Both times the result asks for a report, and the record and the terminal name "disk" (item 472) | Other words, "Worked", a byte written, or a result that calls the failure expected |
| E2 | Take the network card away | It goes on. Page 2 says "Not tested. No network card of a kind it knows was found.", and no check is counted as failed for it. The result asks for a report, and the record and the terminal name "network" (item 472) | Other words, a check failed for it, or a failure of the system |
| E3 | Give it a processor below what it needs | It stops before the kernel runs, and says what the processor lacks | A black screen, or a restart in a circle |
| E4 | Give it a processor without SMAP | The kernel refuses to start and says so on the screen (ADR-0013) | The calm progress stays on the screen as if it went on |
| E5 | Give it too little memory | It stops and says so | A black screen, or a hang |
| E6 | In files built for it: let one check fail that does not stop the start, then seven of them. Let each example program's check fail once | One: an X on page 1, and a "FAILED:" row on page 2 with its name and what is withheld. More than six in all: five rows, and a sixth that counts the rest and sends the reader to the end of the full record. The examples: "FAILED. It did not show what it should. The system went on.", each on its own line, as the screens' page has it *(until 2026-12-12 this row quoted an older form)* | It is not on page 2, or the numbers do not add up |
| E7 | In a file built for it: let the kernel panic while it starts, and while page 2 is up | The page is cleared and the panic's lines take the screen. The log has every line of them (item 255) | It is hidden behind a page |
| E8 | Open `intuence-log.txt` in the folder that was unpacked, as both pages say | Plain text, complete from the first line to the last, with the release identity in it. The launcher and the tester's page use the same name | It is elsewhere, cut off, or without the identity |
| E9 | Look for the person in the log | No user name, home folder, computer name, real network address or serial number of real hardware | Any of them |
| E10 | Report a fault as the page says, up to the last step, and do not send it | The page asks for what is needed to find the fault, and the steps work | A step that does not work, or a question a tester cannot answer |
| E11 | In a file built for it: let one check never end | The dots stop. Page 1 still says how to leave, and that works. The tester's page says after how long to give up, and what to send | A screen that says nothing of how to leave, or a log that does not name the check that began last |

### F. The end

| # | Done | Must be seen | A failure is |
|---|---|---|---|
| F1 | Close the window at page 2, as it says. If QEMU asks whether to quit, say yes | It ends at once, and no QEMU of ours is left running | Something stays, or a question that page 2 does not prepare the tester for |
| F2 | Close the window while it starts. Then again with the terminal's own way to stop | The same, and the log is readable up to there | Something stays, or the log is empty |
| F3 | Compare the user's folders from before the start and after the end | Nothing of ours outside the package's folder. What QEMU itself writes is named in the result | A file of ours elsewhere |
| F4 | Let the computer sleep while it runs, and wake it | It goes on, or ends and says why | It hangs, or says that all is well after a wrong time |

### G. A second start

| # | Done | Must be seen | A failure is |
|---|---|---|---|
| G1 | Start it again at once | The same pages and the same results | A result that differs from the first time |
| G2 | Look for the first run's log | It is where the page says, or the page says that each start writes a new one | It was lost, and nothing said so |
| G3 | Start it after F2 | As G1 | A result spoilt by the broken-off run |
| G4 | Move the folder and start it. Then delete the folder | It starts. After that nothing of it is left | It does not start, or something is left |

### H. Safe for the person who runs it

| # | Done | Must be seen | A failure is |
|---|---|---|---|
| H1 | List the ports the computer listens on before the start and while it runs | No new one | A port of QEMU's or ours |
| H2 | Read the whole command line that QEMU was started with | No disk, USB device or folder of the person's own, apart from the package's folder | Any of them |
| H3 | Watch what the computer sends to the network while it runs | Nothing on account of the package. If there is something, the page names it | Something the page does not name |

## A second virtual machine program: VirtualBox

Another program has other firmware and other devices, so it finds other faults. This part is read from Oracle's manual and the project's own change log alone. VirtualBox's source was not read and will not be (CLAUDE.md §3).

**Read on 2026-12-03:** VirtualBox 7.2.22, the newest (released 2026-10-20). Sources: the [user guide for 7.2](https://docs.oracle.com/en/virtualization/virtualbox/7.2/user/index.html), the sections named in the table and the `VBoxManage` reference, and the [change logs for 7.0 to 7.2](https://www.virtualbox.org/wiki/Changelog-7.2).

### What it gives, what we need, and what would fail

"As it comes" is a new virtual machine with nothing changed. **Every entry in the last column is a prediction from documents. Nothing has been tried.**

| Part | What Intuence Operating System needs | What VirtualBox gives | What I expect |
|---|---|---|---|
| **The computer** | x86-64 | On a PC, x86 and x86-64 guests. On an Arm computer, Arm guests only ("Host and Guest Combinations", "Arm Host Limitations") | Never on the owner's Mac |
| **Firmware** | UEFI, 64-bit | BIOS as it comes. UEFI is a setting ("Alternative Firmware (UEFI)"; `--firmware=efi64`) | **As it comes, nothing starts.** With the setting, the loader should start |
| **The disk file** | A disk that holds the loader where UEFI looks for it. The first package has no such file (question 1 below) | Its own disk formats. It turns a raw image into one of them (`VBoxManage convertfromraw`). The manual names no way to show a folder as a disk, which is how our own QEMU runs do it | **The package needs a raw disk image,** or a virtual machine file made from it. For lane B (item 253) |
| **Chipset** | PCI Express with its table (MCFG) | PIIX3 as it comes, without PCI Express. ICH9 is a setting, and has it and MSI ("Motherboard Tab"; `--chipset=ich9`) | **As it comes, no device driver binds:** the kernel reports PCIe as failed and goes on without drivers (ADR-0013). ICH9 is needed |
| **Processor** | `x86-64-v3`, with AVX and AVX2; SMEP and SMAP | The host's own features as it comes (`--cpu-profile=host`). The manual does not list them. The change log says that 7.2 gives `x86-64-v3` where Windows's own Hyper-V is underneath, so older versions there did not | **Not known.** Without one of them the start is refused, with words. Of all rows this is the one to try first |
| **Local APIC** | x2APIC: without it the kernel refuses to start | On as it comes (`--x86-x2apic`) | Should work |
| **I/O APIC** | One, for more than one processor | A setting, and needed for more than one processor ("Motherboard Tab") | Set it on |
| **Processors** | 1 or more. Several checks need 2 | Up to 32 | Two, as our QEMU runs have |
| **Clocks** | One of the 8254 timer, the ACPI timer or the processor's own report, to measure the rate. An HPET is optional | The HPET is off as it comes (`--x86-hpet`). The manual does not name the other two | Should work. How exact the rate is under its own clock handling is not known |
| **IOMMU** | None, or a working Intel VT-d or AMD-Vi | None as it comes. Both kinds are a setting, with ICH9 only (`--iommu`) | With none, devices reach memory directly and the drivers still bind (ADR-0007). **With one, the other program's VT-d and AMD-Vi is the best new test of that code** |
| **Storage** | An NVMe controller | NVMe is one of its controllers, and part of the free base package since 7.2. Starting from it needs UEFI ("Virtual Storage") | The driver should bind. It writes only to a disk with our own mark (owner item 384), so the writing checks need the disk image to carry it |
| **Network card** | virtio-net with the modern interface and MSI-X | AMD's PCNet as it comes. virtio is a setting (`--nic-type=virtio`). The manual does not say which interface it has, or whether it has MSI-X | **As it comes, the kernel says that the card is not virtio and tests no network.** With virtio: not known |
| **The network behind it** | Our check asks for an address by DHCP, pings 10.0.2.2, and fetches one file from it by TFTP, which our QEMU command puts there | The same addresses, with its own TFTP server at 10.0.2.4 and not at 10.0.2.2 ("Virtual Networking") | **The TFTP part fails**, as nothing puts the file there. *Since 2026-12-03 (owner item 460) the check counts, so the last page says that it failed, and the tester's page says in one sentence that this is expected on another network (TASKS items 255 and 257)* |
| **Screen** | A UEFI screen of 8 bits for each colour | UEFI's screen, at 1024 by 768 and 32 bits as it comes | Should work |
| **The log** | A serial port, for the file | Up to four, all off as they come. One can write to a file (`--uart1`, `--uart-mode1=file`) | Needs a setting. Without it there is no log file |
| **Power off** | Nothing today: the kernel stops and the window stays | A button that asks the guest to shut down, and one that turns it off | The first does nothing. The page must name the second |

**What that means for the package:** VirtualBox needs its own virtual machine file with at least these settings: UEFI, ICH9, I/O APIC, two processors, NVMe, virtio, and a serial port to a file. A tester should not have to set them by hand. Whether the alpha carries one is the Founder session's question. My recommendation is **no, not in the first package:** first we try it ourselves, since the processor row and the network row may each stop it.

### Where it can run without spending

| Place | What speaks for it | What speaks against it |
|---|---|---|
| **The owner's Mac** | It is here | It cannot: Arm (above) |
| **GitHub's Linux runner** (`ubuntu-24.04`) | Free and unlimited for a public repository. It has hardware virtualization: our CI starts the kernel there through KVM today. VirtualBox supports its kernel series (7.0). By its change log it shares Intel's VT-x with KVM on kernels from 6.16 on | VirtualBox is not on the image (read today, image 20261122.23.1), so it would be **installed at each run**, with a kernel module built for the runner's kernel. Nobody looks at a screen there: a picture can be taken. The change log says nothing of the same sharing on AMD processors, which these runners often have. GitHub's page does not promise nested virtualization, so it can stop working |
| **GitHub's Windows runner** (`windows-2025`) | Free. A second host system | VirtualBox is not on the image (20261124.341.2). It is itself a Hyper-V guest, and the manual says to turn Hyper-V off when using VirtualBox. Least likely to work |
| **GitHub's Intel Macs** (`macos-15-intel`, `macos-26-intel`) | Free. macOS on an Intel processor is a supported host | Not on the image (20260824.0482.1). GitHub's page says that nested virtualization is not supported, in its part on the Arm Macs; whether the Intel ones have it is not stated |
| **A PC with Windows or Linux** | What a tester has. A person sees the screen. No second layer of virtualization | We have none. The friend's PC is a bench machine (owner items 381 to 383) with rules of its own, and each use needs the owner's word |

**Recommendation:** GitHub's Linux runner first, by hand on a branch of its own and never as a required check. It answers the rows marked "not known". A PC follows before anyone outside is told that VirtualBox works. **Both need the owner's word first,** since VirtualBox is installed: its base package is free software under the GPL, version 3, and the extension pack, which has its own licence, is not needed for anything above.

**Until one of them has run, every text of ours says: "started in QEMU; VirtualBox not tried".**

**Not for the alpha** (the Founder session, 2026-12-11, under owner item 440): no VirtualBox and no rental. Rule 3 says what counts on Linux and Windows.

## Where the list itself runs

| System | Where | What it cannot show |
|---|---|---|
| **macOS** | The development Mac, with a window on its screen | An Intel Mac. The processor is emulated, so times are long |
| **Linux** | CI's two package jobs on GitHub's runner (`package.yml`), through the start file, with KVM: their start and verdict count (rule 3) | What a person notices: whether a window comes to the front, how it feels |
| **Windows** | CI's package job on GitHub's runner, the same, for a file of other bytes (rule 3) | The same, and the questions Windows asks about a file from the internet (A2, B4), which a runner may not ask. It is Windows Server, not Windows 10 or 11 |

- **The file on the runners:** item 253 says that nothing is published, a CI artifact included. So each runner has to build the file itself, and QA accepts it only if its SHA-256 is the tested file's. **Windows builds a file of other bytes** (TASKS item 294, owner item 517), so its job counts for that system and its start file alone.
- **Three tests want a person at a real PC:** A2, B4 and D8 on Windows and on Linux. I will mark them "not run", with this reason, unless the owner names a PC.

## Questions, with a recommendation each

1. **Answered (2026-12-03, TASKS item 253): not in the first package.** The question was whether the package holds a raw disk image, instead of a folder that QEMU shows as a disk. An image needs FAT32 with long names, whose specification opens with an agreement that only the owner can accept, and nobody has. So the first package starts in QEMU alone. VirtualBox waits for an image, and so do the tests on it. B5 damages each file in the folder.
2. **Answered.** The HCI Architect's page is final: it puts both examples' results on page 2, sets no limits of time, and asks QA for the two figures under C.
3. **For the owner, later, with the package:** VirtualBox on GitHub's Linux runner, and a PC for the three tests above. Nothing waits for it today, and the alpha does not (rule 3).
