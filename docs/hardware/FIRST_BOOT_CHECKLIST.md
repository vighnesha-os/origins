# The first boot on a machine in scope: a checklist

| | |
|---|---|
| Task | TASKS item 226 |
| Written | 2026-12-02, by an AI session, from `main` at `39554565` |
| Review | No person has reviewed this file |
| Status | A plan. No machine in the declared scope exists yet, and nothing here was run |
| Built from | `docs/ROADMAP.md` ("Before a first boot on a machine in scope", and M1's exit tests), `docs/hardware/SHORTLIST.md`, and the seven hardware records in `docs/hardware/records/` |
| Money | It proposes no rental and no purchase |

This file is for the day a machine in ADR-0009 Amendment 1's scope is first on the bench. Its aim is that one session's work captures everything roadmap exit test M1-5 asks for: M1-1 to M1-4 passing on a physical machine in scope, with a record under `docs/hardware/records/`.

## What the bench has shown so far

- **Only the loader has run on a physical machine.** The seven records are from rented bench servers, from 2026-11-20 to 2026-11-22, all outside the declared scope. They qualify nothing.
- **The loader stopped at `ExitBootServices` on the rented board.** The change made in answer (TASKS item 133: the boot info and the kernel stack as loader data) is shown under QEMU only, because the confirming rental was cancelled (decision item 354). So the first boot in scope is also that change's first test on hardware (`docs/STATUS.md`, the section on TASKS item 133).
- **The console was not at `0x3F8`.** The rented board redirected its console to COM2 at `0x2F8` (the record of rental H). The loader and the kernel take the UART from the firmware's SPCR table when it names one (TASKS item 84).

## Before the machine is chosen

`docs/hardware/SHORTLIST.md`, "What a first machine needs", is the list. Two points decide whether a first boot can be read at all:

- **Settle the serial path first.** A serial port the firmware names in its SPCR table, or a COM header at `0x3F8`. A management controller's serial-over-LAN may sit at an address the console does not reach. Without a serial line, a boot that stops shows only what reached the framebuffer.
- **Check that the IOMMU is exposed,** with a DMAR or IVRS table, and that the firmware lets its owner enrol Secure Boot keys.

## Before the first boot

The roadmap lists what must be closed, or accepted by the owner by name for that machine. Decision item 230's acceptance covers bench boots on rented servers only.

| Where | What | Closed, or accepted for this machine by item |
|---|---|---|
| `THREAT_MODEL_IOMMU.md` | T4's two windows, T5, T6, T8, T9 and T23 closed or accepted; T14 closed | |
| `THREAT_MODEL_SYSCALLS.md` | E12 (the nested NMI) and I2 (ADR-0017's controls read back on a processor in scope), before any claim about real hardware | |
| `THREAT_MODEL_ADDRESS_SPACES.md` | T10, which only hardware shows | |
| `THREAT_MODEL_SYSTEM.md` | "Any claim about real hardware": the IOMMU model's list, and ADR-0017's proofs on a processor in scope | |
| `ADR-0008-cpu-index.md`, C7's correction | TASKS item 250 (a processor that a lost INIT leaves running does no harm), before the kernel starts more than one processor | |

This file does not say which of these are closed today. Read each model on the day and fill the last column.

Also decide, and write into the record:

- **Secure Boot for this boot:** off, or on with this project's keys enrolled. The loader that verifies with the development key says so in its own first lines and must never ship.
- **How the boot medium is made.** I found no command that writes one for a physical machine; I looked only at the build tool's command names. The rental records' "Boot entry" rows say how each rental was started. Write the exact steps into the record.

## The boots to run, and what each must capture

Keep the serial line's whole output for every boot, from power-on to the last line, unedited.

| # | Boot | What it shows | What to capture |
|--:|---|---|---|
| 1 | The signed kernel with the verifying loader | M1-1: the loader reads the image, verifies it, places it and enters the kernel | The loader's lines: its banner, the UEFI revision, the image it read, the trust store it holds, "kernel signature verified", "kernel verified" |
| 2 | The same boot, continued | M1-2: the firmware's memory map, its ACPI root and its framebuffer reach the kernel, which validates them | The kernel's first lines, and that it did not print "invalid boot info" |
| 3 | The same boot, continued | M1-3: the lines reach the serial port the firmware names and the framebuffer | The serial log, and a photograph of the screen showing the same lines |
| 4 | A boot of a build with a planted kernel fault | M1-3: a kernel fault prints a report with a backtrace | The report as printed |
| 5 | A tampered image, a wrong key and a bad signature: three boots | M1-4: each is refused with its own message | Each refusal line, and that the kernel was not entered |

From boot 1, also capture what goes beyond M1, because it costs nothing more:

- the kernel's line naming the processor's generation and whether the machine is in the declared scope (CLAUDE.md §24);
- the IOMMU's lines, and the speculation controls' line, which is what `THREAT_MODEL_SYSCALLS.md`'s I2 needs;
- every boot proof's line, and the boot verdict with its counts;
- the line with the start-up slots' addresses, and any line that says a processor was "given up on" at its start-up. The boot then says near its end whether that processor came late and stopped by itself, or has not said so (TASKS item 250; ADR-0008 C7's as-built note). No test under QEMU can show the case of real system-management code.

## If the boot stops

Read the last line that printed, then use the bench builds in this order. Each exists, is never signed or shipped, and is described in `docs/STATUS.md` under its task:

1. The kernel-entry bench mode with breadcrumbs (`cargo xtask bench-build --kernel`; TASKS items 112 and 133).
2. The bisection mode (`cargo xtask bench-build --bisect`; TASKS item 131).
3. The minimal-program mode (`cargo xtask bench-build --minimal`; TASKS item 128).
4. The reset diagnostics (TASKS items 116 and 121).

## The record

Write it the same day, as a `.md` file with its `.log` beside it, with the fields the seven records use: Date, Machine, Firmware, Environment, Source revision, Boot entry, IOMMU, Speculation controls, Log, Result, Scope and "Not kept here".

- **Machine:** the model, the board, the processor with its CPUID family, model and stepping, the count of logical processors and the memory.
- **Firmware:** the vendor, version and date, the UEFI revision, the Secure Boot state and the console redirection.
- **Scope:** say by which rule of ADR-0009 Amendment 1 the machine is in scope.
- **Not kept here:** serial numbers, hardware addresses and other identifiers of the machine or its owner stay out of the repository. Check the log for them before it is committed.
- **Result:** what ran and what did not. One boot on one machine supports a claim about that machine and that build only. No row of the requirements matrix changes state except by its own acceptance condition.

## What the first boot can also settle

`docs/hardware/SHORTLIST.md`, "What only a first boot can confirm", lists them: the COM port's address, the DMAR or IVRS table's contents, x2APIC, the full `x86-64-v3` baseline, enrolling Secure Boot keys, and CET.

One of its lines may be out of date. It says the kernel refuses RMRR and IVMD entries. TASKS item 40 has since built identity maps for firmware-reserved memory. Read that task's entry before relying on either.

## Not known yet

- Which machine it will be, and who will be at the bench.
- Which of the threat models' items are closed.
- How the boot medium is made for a machine that is not a rental.
