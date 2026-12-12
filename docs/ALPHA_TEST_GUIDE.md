# Try Intuence Operating System's alpha: a guide for testers

**There is nothing to download yet,** and no date is set. When there is, the address and the file's checksum will stand here.

With QEMU already on your computer, the whole test should take less than ten minutes. If you need longer, please tell us, because then this page has a fault. Read only the lines for your own system, and "Report a fault" only if you have one.

## What it is

A **development snapshot, build 0**, of a new operating system: an early test version, not a product. It starts in a window on your Mac or PC, checks itself, shows the result and stops.

**What you must know first:**

- **Use it only in QEMU.** It has never fully started elsewhere.
- **Keep its files in the folder you unpack them to.** Never copy them to the partition a computer starts from, its EFI system partition. Copied over that computer's own `EFI\BOOT\BOOTX64.EFI`, this version's boot file could start it on that computer, or stop the computer from starting its own system.
- **Start it only with its start file, and do not change QEMU's command,** for example to connect the machine to your own network. Its network is QEMU's own private one, and nothing outside QEMU takes part in it. The system's network check runs inside its kernel, so with another command it would talk to a real network from there.
- **Never use it for real data.**
- **AI tools wrote almost all of it. No person has reviewed the code line by line.** The [statement of authorship](AUTHORSHIP.md) says more.
- **It trusts a test key that anyone can sign with.** The key's secret part is public, in the project's repository, so anyone could make a file that this build accepts. That is why it is a development snapshot and not a release: a release waits for the project's own keys. To check your copy, compare the file's SHA-256 with the published one.

**What it does:** it starts its own kernel on two processors, runs small test programs, and shows that a program which breaks a memory rule is ended while the rest goes on. It writes to a small test disk of its own and fetches one small file over a network inside QEMU.

**What it cannot do yet:** take anything you type or click, run your programs, keep your files, reach the internet, or be installed. There is no desktop.

## What you need

- **A Mac, or a PC with 64-bit Linux or Windows 10 or 11,** with about 1 GB of free memory.
- **[QEMU](https://www.qemu.org/download/) 9.0 or newer,** a free program that runs a computer inside yours, with its UEFI firmware. **Start this version only in QEMU, with its start file:** never in another virtual machine program, and never on a computer itself. It has none of the protections that a real computer needs.

The alpha is tested with QEMU 11.1.3, and on Windows with 11.1.0. Another version may work. On Linux that can be one older than 9.0, if the computer lends QEMU its own processor, through KVM. The start file says which version it found, and stops if that one is too old.

Getting QEMU can take longer than the test. It can also ask for your administrator password. **The alpha itself never needs that:** start it as an ordinary user.

**On a Mac,** type this in the Terminal app. It uses [Homebrew](https://brew.sh):

```bash
brew install qemu
```

If the answer is `command not found: brew`, install Homebrew first. Its page has the line to type, and asks for macOS 15 or newer. If it prints "Next steps" at the end, do them too.

**On Ubuntu:**

```bash
sudo apt install qemu-system-x86 qemu-system-gui ovmf
```

On another Linux the packages have other names. You need QEMU for x86-64 with its window, and the UEFI firmware called OVMF or edk2.

**On Windows,** QEMU's page leads to [a list of 64-bit installers](https://qemu.weilnetz.de/w64/) by Stefan Weil, sorted by date. Our tests use `qemu-w64-setup-20260811.exe`, in the folder `2026`. Install it in the folder that it proposes. That site calls QEMU for Windows experimental.

## Start it

### 1. Check the ZIP file

Work out its SHA-256, and compare it with the one at the top of this page. A different number means a damaged or different file: do not start it.

- **On a Mac,** open the Terminal app. Type `shasum -a 256` and a space, drag the ZIP file into the window, click in that window and press Enter.
- **On Linux,** do the same with `sha256sum`.
- **On Windows,** open Command Prompt. Type `certutil -hashfile` and a space, drag the ZIP file into the window, and click in that window. Type a space and `SHA256`, and press Enter.

**If macOS asks whether Terminal may access a folder,** such as Downloads, you can allow it, here and in step 3. The start file changes nothing outside its own folder. If you do not want that, or have already refused, move the ZIP file or the unpacked folder into your home folder and go on there.

**A folder and no ZIP file?** [Safari unpacks ZIP files](https://support.apple.com/guide/safari/download-items-from-the-web-sfri40598/mac) after it downloads them. To keep the ZIP file, choose Safari > Settings, click General, and turn off [Open "safe" files after downloading](https://support.apple.com/guide/safari/general-ibrw1072/mac). Then download it again. You can turn the setting on again afterwards.

### 2. Unpack the whole ZIP file

It does not start from inside it. On Windows, right-click the file and choose Extract All.

### 3. Start it

**On a Mac,** open the Terminal app. Type `sh` and a space, drag the file `start.sh` into the window, click in that window and press Enter.

**You can leave `start.command` alone.** A double-click on it does the same, but macOS will probably refuse it, because it does not know who made the file. Then use the Terminal, and change no setting of macOS for it. If macOS offers to move the file to the Bin, do not: without it the package counts as damaged.

**On Linux,** open a terminal in the folder, type `sh start.sh` and press Enter.

**On Windows,** double-click `start.cmd`, which Windows may show as `start`.

- **Windows may ask you first, or not start it,** because it does not know who made the file. If it does not start, open Command Prompt, drag the file into its window, click in that window and press Enter. Change no setting of Windows for it.
- **If Windows says that Smart App Control blocked something,** please stop there. [It cannot let a single program through](https://support.microsoft.com/en-us/windows/security/threat-malware-protection/smart-app-control-frequently-asked-questions), and it is not worth turning off for this test. Use another computer.

If something is missing, the start file says what it is and does not start the system.

## What you will see

1. **A few lines of text in the first window:** the limits above, your QEMU's version, and which processor is used. Leave that window open, because the result comes there too.
2. **A second window opens.** After some technical lines, it shows the first page: what this is, and how to leave.
   - **On a Mac** you can make it larger: choose Zoom To Fit in its View menu, and then change its size.
   - **On Linux and Windows,** with the QEMU named above, it is about 1280 by 825 pixels. If your screen is smaller, click in the window and press Ctrl, Alt and the minus key together: each time it gets smaller. The lines at the bottom, with the dots, must be in sight.
3. **Six rows of dots grow under the text.** Each dot is a check that passed. An X is one that failed. A question mark is a check that could not be measured, because the computer had too much else to do at the time. It is not counted as passed, and the last page asks you to report it. The window can go black for a moment while a check uses the screen.
4. **A sunset over water fills the window for about 8 seconds.** It is a test picture, and nothing in it can be clicked.
5. **The last page is the result, and it stays.** Read it, then close the window. The first window then shows the result once more.

**That is the whole test.** If it went as this page says, you need not report anything.

**How long it takes:** half a minute to a minute on the Mac where it was measured, with an Apple M1 Max. A slower computer needs longer.

This build still shows the project's earlier names: Intuence Operating System on its pages and in the name of its log file, and Intuence Operating System in the technical lines, the full record and the report form. They are the same system.

### If it does not get that far

- **Small technical lines take the page's place, and stay.** Then it could not go on.
- **No new dot comes for 2 minutes.** Then it is stuck. This figure comes from the same Mac.

In both cases close the window, copy `intuence-log.txt` to another folder, and [report it](#report-a-fault). Then you can start it again: each start is a new try.

### Is a FAILED line normal?

**One is, and with KVM on Linux there can be two.**

- **On a Mac and on Windows,** a normal start shows one X, in the row "Processors", and the last page has the line `FAILED: speculation controls`.
- **On Linux,** look at the line "Processor:" in the terminal. With KVM, a normal start shows one X in the row "Disk and network", and the last page has the line `FAILED: remapped I/O APIC`. It can show a second X in the row "Processors", with the line `FAILED: speculation controls`. Without KVM it is as on a Mac.

**The "speculation controls"** keep one program from learning another's secrets by timing. QEMU's software processor, which every Mac and every Windows PC uses here, has none of them, so the check always fails there.

**The check "remapped I/O APIC"** looks whether a filter for signals from devices stops what it must stop. KVM, Linux's fast way to run virtual machines, does not filter one kind of them. That is a known limit of KVM, and no fault of your computer.

With either, the full record calls the result "degraded".

**Please report any other X,** also `FAILED: network card`. The start file makes its own network inside QEMU, and yours has no part in it. Only a start on another network setup, with a QEMU command of your own, shows that check as failed, and that is expected for now. This page asks you not to start it that way. Without KVM, so on every Mac and every Windows PC, please report `FAILED: remapped I/O APIC` too: there it should pass.

If the first window says that your computer was probably busy or slow, you need not report that.

## Leave it, and remove it

- **To leave,** close its window. You can do that at any time. If you are asked whether to quit, say yes.
- **To remove it,** delete the folder and the ZIP file. It wrote nothing outside that folder.
- **QEMU stays until you remove it.** If you do not need it for anything else, use `brew uninstall qemu` on a Mac, or `sudo apt remove qemu-system-x86 qemu-system-gui ovmf` on Ubuntu. On Windows, uninstall it in Settings, under Apps.

**What it does on your computer:** it installs nothing, downloads nothing and sends nothing. The system in the window sees none of your disks, and its network ends inside QEMU.

## Report a fault

Please report it if:

- it did not start, or could not go on;
- no new dot came for 2 minutes;
- you saw an X that is not explained above;
- a page was cut off or could not be read;
- a step on this page did not work, or you did not understand it.

**Keep the file `intuence-log.txt`.** It is in the folder you unpacked, and says how far the start came. The next start renames it to `intuence-log-before.txt`, and the one after that replaces it. So copy it to another folder before you try again.

**What is in it:** what the system said while it started, the date and time, and which processor it was given. On Linux that can be your computer's own: its maker, its model numbers and its speed. Its network addresses are QEMU's own, and can stay. It should hold no name and no file of yours. Please look through it before you send it, because **a report is public.**

**Where:** the [bug report form](https://github.com/vighnesha-os/intuence/issues/new?template=bug_report.yml) on GitHub, for which you need a free account. The form was made for programmers, so this is what to write:

| Field | What to write |
|---|---|
| Title | A few words after "Bug:" |
| What happened | What you saw, and what you expected. **Then drag `intuence-log.txt` into this field** |
| How to reproduce it | "Double-click", or "sh start.sh". Leave out the folders before the file's name: they can hold your own name |
| Source revision | The long number after "commit" in the second line of `MANIFEST.txt` |
| Where it ran | "QEMU, software processor (TCG)" on a Mac and on Windows. On Linux, the line "Processor:" in the terminal says which: KVM or software |
| Environment details | Your system and its version, and your QEMU's version, which the first window shows. Leave out `rustc` |
| Output | If it did not start, the text in the first window. It can name your folders, and so your user name: take that out first |

**A way to attack the system** does not belong in a public report. [`SECURITY.md`](../SECURITY.md) says how to send it privately.

The project has one maintainer. Each report is welcome, and no answer by a certain date is promised.

## What has been tried, as of 4 December 2026

| Where | What |
|---|---|
| A Mac with an Apple M1 Max, QEMU 11.1.3 | An AI session tested the package with scripts. Started as this page says, it came to the result described above each time. **It has not passed yet.** Four tests failed, none of them on such a start, and others wait for a person. The window was too small to read in the first package, and now opens larger |
| The same Mac | One person, the project's owner, downloaded a package with Safari on that Mac on 4 December 2026 and started it twice in Terminal. Both starts came to the result described above. A double-click on `start.command` did not start it, and full screen left the page small. A click in the window took the mouse pointer away: pressing Control, Option and G together gives it back |
| GitHub's Mac, macOS 26, QEMU 11.1.3 | [An automatic test](https://github.com/vighnesha-os/intuence/actions/runs/47297710429/job/144921260305) ended with the result described above |
| Windows Server 2025, QEMU 11.1.0 | [An automatic test](https://github.com/vighnesha-os/intuence/actions/runs/47297710429/job/144921260319) ended with the result described above. An earlier package was also started there with its window. **Windows 10 and 11 have not been tried** |
| Ubuntu 24.04 | Two automatic tests ended with the result described above: [one with QEMU 11.1.3](https://github.com/vighnesha-os/intuence/actions/runs/47297710429/job/144921260437), with KVM and with QEMU's software processor, and [one with Ubuntu's own QEMU 8.2.2](https://github.com/vighnesha-os/intuence/actions/runs/47297710429/job/144921260482), with KVM. **On Linux its window has not been opened yet, and no other Linux has been tried** |

**The automatic tests ran on GitHub's computers, not on a tester's.** Each made the package itself from the same source code, and started it with its start file and without its window. A start took 36 to 49 seconds. They are in one run, number 47297710429.

**Not tried by a person yet:** a start on Windows or on Linux, and this page from its first line to its last. The project's own test comes first, and nobody outside is asked before it has passed.

**The package will change before it can be downloaded,** because of what its owner met (owner item 472): the window will say beside the dots which X is normal, `start.command` goes, a click will not take the mouse pointer away or the window will say how to get it back, and a larger window will be easier to get. This page changes with it.

An AI session wrote this page. No person has reviewed it yet.
