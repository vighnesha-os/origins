# Research ledger: a single-step trap across SYSCALL without FRED

| | |
|---|---|
| Date | 2026-12-12 |
| Question | Without FRED, does a SYSCALL run with RFLAGS.TF set leave a single-step trap that is delivered in ring 0 at the system-call entry (LSTAR), before its first instruction? This is the premise of finding A-1 of TASKS item 287's review: SF-19 in `docs/engineering/SECURITY_FINDINGS.md`, fixed by TASKS item 305 |
| Method | The Chief Researcher's reading of 2026-12-11, in the note `chief-researcher-t287-a1-a6-premises-2026-12-11.md` in the Founder session's notes. On 2026-12-12 it re-read Intel's SDM Vol. 3, revision 093, from the owner's local copy (`325384-093-sdm-vol-3abcd.pdf`, SHA-256 `77919be3…`, the same file as on 2026-12-11) in memory with nothing saved: Vol. 3B §20.3.1 whole (PDF pp. 679–682) and Vol. 3A §8.3.2 to §8.3.3 (pp. 274–275). The CI figures in §2 are role 16's, passed on by the coordinating session on 2026-12-12. The Chief Researcher did not read the run's logs. Vendor text is paraphrased; nothing is quoted |
| Rulings | None here. Role 16's ruling on SF-19 is cited in §5 |
| Reviewed by | **No person has reviewed this ledger.** |
| Other sources | None. No source of QEMU, KVM or any operating system was opened (CLAUDE.md §3) |

## 1. The inference of 2026-12-11

- **The review's route was wrong.** The review named MOV SS. Vol. 3A §7.8.3 and Vol. 3B §20.3.1.4 say that an instruction loading SS drops the single-step trap that would follow it. It does not hold the trap back past the next instruction. Only a data breakpoint the SS load hits is held back that way.
- **The simpler route was an inference.**
  - SYSCALL starts with TF set, and clears TF only through IA32_FMASK as part of its own execution.
  - §20.3.1.4's rule was read as covering it: a single-step trap follows an instruction during whose execution TF is found set.
  - §8.3.3 says that with FRED, no single-step trap is pending after SYSCALL, among other instructions, even when it runs with TF set. This was read as a contrast with IDT delivery.
  - Together they gave a trap pending after SYSCALL, delivered at CPL 0 with RIP at LSTAR.
- **No vendor sentence states the case without FRED.** AMD's APM Vol. 2 revision 3.46 and Vol. 3 revision 3.39 describe neither SYSCALL with TF set nor its single-step outcome.

## 2. What CI observed

**The run.** Pull request 393's run at `75b99489` (TASKS item 305), merged as `main` `817f517a`.
- Each job that boots on a real processor ran the kernel as a KVM guest, with a planted program that sets TF with `popfq` and runs `syscall` as the next instruction.
- The boot proof prints N, the number of ring-0 #DB resumes at the system-call entry.

| Processor | Signature, stepping | The identification ledger's name and scope | Boots | N |
|---|---|---|---|---|
| Intel Xeon Platinum 8573C | 06_CFH, 2 | Emerald Rapids; outside the declared scope | 58 | 0 in all 58 |
| Intel Xeon 6975P-C | 06_ADH, 1 | Granite Rapids; outside the declared scope | 58 | 0 in all 58 |

- In every boot the program went on.
- TF came back to the program in the RFLAGS that SYSCALL saved in R11, which the kernel restored with IRETQ. The program then ended by its own #DB in ring 3.
- Under QEMU's software processor, N was also 0 in every boot (TASKS item 305's entry). That is a model, not hardware evidence.

## 3. What this does to the inference

**It reads against it.** On these two Intel processors, seen from a KVM guest, a SYSCALL run with TF set left no trap for ring 0 at the entry. The outcome the 2026-12-11 note expected did not appear.

**The SDM's text allows either outcome** (re-read on 2026-12-12):
- **Which TF value counts.** §20.3.1.4 ties the trap to TF being found set while an instruction executes. It does not say which value decides for an instruction that clears TF itself, as SYSCALL does through FMASK. The 2026-12-11 reading took the value at the instruction's start. The observation fits the value the instruction leaves.
- **INT n.** The same section says INT n, INT3 and INTO clear TF. It also suggests single-stepping an INT n to step into an interrupt handler. It does not say plainly whether a trap is then taken at the handler's first instruction.
- **§8.3.3's list.** It names SYSCALL in one list with INT n, INT3 and INTO, which clear TF under IDT delivery too. So its statement about FRED need not mark a difference from IDT delivery for each instruction it lists. The 2026-12-11 note gave it more weight than it carries.

The 2026-12-11 inference was therefore one reading the text admits, not one it requires. The CI figures favour the other reading on these two processors. Neither the text nor these figures settle the case.

## 4. Limits

- **KVM guests, not bare metal.** How the hypervisor handles a guest's #DB was not checked. No hypervisor source or documentation was read, so whether it could hide or alter such a trap is not known here.
- **Outside the scope.** Neither processor is in the declared scope (ADR-0009 Amendment 1). The identification ledger, `docs/research/2026-11-12-cpu-identification-table.md`, marks both signatures outside it.
- **No AMD processor** has run the program, and AMD's manuals describe neither case.
- **No vendor statement.** Intel's and AMD's errata and specification updates were not read for this question.
- **Two models,** one stepping each, 58 boots each.

## 5. Where it stands

- **Role 16's ruling.** Role 16 ruled SF-19 Medium after pull request 393 merged, and did not close it (`SECURITY_FINDINGS.md`, the Rulings, 2026-12-12, as the coordinating session reported it).
  - It closes on a boot that prints N = 1 and goes on, with the control C305-1 stopping the processor on the same machine.
  - Or it closes on a vendor's statement of the case.
- **The fix stays.** TASKS item 305's fix is kept as defence, as its entry provides when every run shows N = 0.
- **What would settle the question:**
  - a statement from Intel or AMD about SYSCALL run with TF set, without FRED;
  - or the planted program run on bare metal, on in-scope Intel and AMD processors.
