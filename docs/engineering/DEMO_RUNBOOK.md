# Demo runbook: one boot in a virtual machine

| | |
|---|---|
| Task | TASKS item 232 |
| Written | 2026-12-01, by an AI session, from `main` at `c4868dd7` (its code is `bf161847`) |
| Review | No person has reviewed this file |
| How it was checked | Each line below was read in the code that prints it, and its example was copied from a real boot's log: CI run 46613339014, job 142523891908 ("boots on QEMU's software CPU"). Nothing was built or booted to write this file, and its author did not run the commands in "Steps" |

This file says how to record a short demonstration of the system booting, and what the recording may claim. It is a plan for a recording. No recording exists yet.

## The caption

Show this on screen for the whole recording:

> A virtual machine on QEMU's software processor, not physical hardware.

The recording shows one boot under QEMU and OVMF on the development Mac. The processor is emulated in software, and the disk, the network card and the firmware are QEMU's. Nothing in it is evidence about a physical machine.

## What the recording shows

It shows the "kernel boot" scenario of `cargo xtask boot-test`. The tool prints each line the loader and the kernel write to the serial port, and keeps them in `target/xtask/boot-test-kernel-boot.log`. One boot prints about 450 lines. Point at the lines below, in this order.

### 1. The loader checks the kernel's signature

```text
origin-boot: TEST trust store: this loader trusts a development key and must never ship
origin-boot: kernel signature verified: origin-kernel, Ed25519 and ML-DSA-87 both good, key ID c9388f3299714395...
origin-boot: kernel verified: 10 sections, boot info 0.8, entry RVA 0x39000
```

- **What it shows:** before it starts the kernel, the loader verifies the kernel image's signature with two algorithms, and both must be good.
- **Say this too:** the key is a development key. The loader's own first line says so. No release key exists yet.
- **Where it is in the code:** `boot/uefi/src/main.rs`, at "B2: verify it". The loader calls `kernel::verify`; a refusal prints "kernel rejected" and stops the boot. The "signature verified" line is printed only after that call returns with a signer. This scenario runs with developer mode off (`boot_scenario_markers` in `developer-tools/xtask/src/main.rs`), so an unsigned image is refused.
- **Not read for this file:** the body of `kernel::verify`, and the signature code it calls.

### 2. More than one processor, with preemption

```text
origin-kernel: SMP: 2 of 2 enabled processors online; trampoline identity pages removed true
origin-kernel: preemptive multitasking: 4 non-yielding threads on 2 CPUs all ran, in 507 ms
```

- **What it shows:** the kernel started every processor the firmware enables. (Since TASKS item 250, 2026-12-05, the first line ends `; the kernel's own tables map none of the start-up pages: true`.) On each one, two threads that never give up the processor both made progress, so the kernel took the processor away from each in turn.
- **Where it is in the code:** `framekernel/frame/src/smp.rs` prints the count of processors online beside the count the firmware enables. `framekernel/src/sched.rs` prints the second line only if, on every processor, both threads counted and enough switches between them happened.
- **The machine:** two processors unless `ORIGIN_QEMU_SMP` names another count (`developer-tools/xtask/src/settings.rs`).

### 3. Two user processes exchange messages

```text
origin-kernel: ipc: ping-pong: two ring-3 processes on CPU 0 (APIC ID 0) and CPU 1 (APIC ID 1) exchanged 1000 messages each way, every one checked in ring 3; the processes blocked in wait_one 1053 and 1023 times, and 2062 wake-ups crossed processors
```

- **What it shows:** two processes in user mode, each on its own processor, sent each other 1,000 messages through the kernel. Each waited for the other and was woken from the other processor.
- **Where it is in the code:** `framekernel/src/ipc_proof.rs`, just above the line. The proof passes only if both processes ended with exit status 0, each reported the full number of rounds, they blocked at least once, and wake-ups crossed processors.
- **Not read for this file:** the two user programs. "Every one checked in ring 3" is the kernel line's own wording.

### 4. The NVMe disk reaches memory through the IOMMU

```text
origin-kernel: IOMMU: unit 0: queued invalidation on (256 descriptors); empty root table at 0x5000, context and IOTLB caches invalidated; interrupt remapping on (256 entries, 32-bit x2APIC destinations, compatibility format blocked); translation on (GSTS 0xc7000000): every device's DMA faults until its driver attaches it; 0 stale fault(s) cleared
origin-kernel: IOMMU: translated DMA: the NVMe controller (00:02.0, source ID 0x0010) read LBA 2048 into IOVA 0x4000f000, which its domain maps to physical 0x3428000 (not the same address): 8 of 8 blocks landed in that physical page; consistent true
origin-kernel: IOMMU: blocked DMA: IOVA 0x4000f000 unmapped (IOTLB invalidated page-selectively, reads and writes drained), the same read completed with status type 0 code 0x0, and the page kept its canary true; fault recorded: source ID 0x0010, write at 0x4000f000, reason 0x5 (write to a page not mapped writable); consistent true
```

- **What it shows:** the disk controller reaches memory through the IOMMU's mapping, on the one page this check uses. A read into a mapped page arrived. The same read, after the kernel took the mapping away, did not change the page, and the IOMMU recorded the controller's attempt as a fault.
- **Where it is in the code:** `framekernel/src/storage.rs`, at "Blocked DMA" and the step above it. The first line holds only if all 8 blocks match their pattern and the address the device used is not the physical address. The second holds only if the page still holds its fill, the mapping is gone, and a fault from that controller is recorded.
- **Say this too:** the controller is QEMU's NVMe model and the IOMMU is QEMU's model of Intel VT-d.

### 5. The last line reads "degraded"

```text
origin-kernel: boot verdict: degraded: 77 of 78 proofs passed; failed: speculation controls
```

- **What it shows:** the kernel judges its own boot against 78 checks (`framekernel/src/bootproof.rs`) and says which failed.
- **Why it says "degraded":** QEMU's software processor offers none of the speculation controls, and the kernel reports that as a failed check. This is kept on purpose (decision item 154, ADR-0017).
- **Caption for this line:** "Degraded is expected here: the emulated processor has no speculation controls, and the kernel says so."

## Evidence from real processors, which is not in the recording

The same boots also run in CI as a KVM guest on real processors. Cite this by run and job. Do not show it as part of the recording, and do not describe the recording as a KVM boot.

- CI run 46613339014, on `bf161847`, job 142523891860 ("boots on a real CPU (ubuntu-26.04)"): 28 boots end "degraded: 76 of 78 proofs passed; failed: speculation controls, remapped I/O APIC", and 8 end "degraded: 77 of 78 proofs passed; failed: speculation controls". The job's few other boots are scenarios that withhold something on purpose.
- ADR-0013's table records the remapped I/O APIC failure as seen on every boot under KVM's split irqchip.
- The devices and the firmware in those boots are still QEMU's.

## What the recording must not claim

- That anything ran on physical hardware. On a physical machine only the loader has run, on rented bench servers (`docs/STATUS.md`, the Rule row).
- That the kernel is signed with a release key, or that UEFI Secure Boot is in use.
- That a person has reviewed the code. None has.
- A filesystem a user can use, a program loaded from a signed file on disk, a graphical desktop, an installer. None of these exists.
- Any speed, or any comparison with another system (CLAUDE.md §53).
- More than these lines say. The verdict is "degraded", and the recording says so.

## Steps

1. **Take a clean checkout** of `main` at a named commit, and run `bash developer-tools/toolchain/verify.sh`.
2. **Do a dry run first:** `cargo xtask boot-test`. It builds the loader and the kernel, boots every scenario and checks what each prints. It waits by itself for its turn on the machine if another session is running a heavy command.
3. **Compare** `target/xtask/boot-test-kernel-boot.log` with the lines above. Numbers such as times, addresses and the key ID may differ. If a line's wording differs, the recording follows the log, and this file is corrected before anything is shown to anyone.
4. **Record** the terminal while the command runs, with the caption on screen. Then open the log and stop on each of the five groups of lines.
5. **Keep with the recording:** the commit, the output of `qemu-system-x86_64 --version`, the Mac's model, and the log file.
6. **The owner makes the recording.** No session publishes it: anything shown outside the project goes through the CEO session and the owner.
