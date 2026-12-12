//! Whether a machine check can be resumed (TASKS item 327): the decision `cpu::machine_check` takes
//! from IA32_MCG_STATUS, IA32_MCG_CAP and each bank's IA32_MCi_STATUS (Intel SDM Vol. 3B §16.3),
//! with the registers read and written there. Pure, so it is tested on the build host.
//!
//! The kernel reads at most [`MC_BANKS`] banks. A processor whose MCG_CAP reports more has banks
//! the kernel never reads, and a bank it never reads may hold an uncorrected error: such a machine
//! check is never resumed.
#![forbid(unsafe_code)]

use core::fmt;

/// IA32_MCG_STATUS: the interrupted instruction can be restarted (RIPV).
const MCG_RIPV: u64 = 1 << 0;
/// IA32_MCG_STATUS: a machine check is in progress (MCIP). Left set, the next machine check shuts
/// the processor down, so the handler clears it before it resumes.
pub const MCG_MCIP: u64 = 1 << 2;
/// IA32_MCG_CAP: the number of banks, bits 7:0.
const MCG_COUNT: u64 = 0xFF;
/// IA32_MCi_STATUS: the bank holds an error (VAL).
const MC_VAL: u64 = 1 << 63;
/// IA32_MCi_STATUS: the error was not corrected (UC).
const MC_UC: u64 = 1 << 61;
/// IA32_MCi_STATUS: the processor's context may be corrupt (PCC).
const MC_PCC: u64 = 1 << 57;
/// The most banks the kernel reads: banks 0 to 31.
pub const MC_BANKS: u32 = 32;

/// Why a machine check cannot be recovered from.
#[derive(Debug)]
pub struct FatalMachineCheck {
    /// IA32_MCG_STATUS (0 if the processor has no machine-check MSRs).
    status: u64,
    /// What else the report says. An enum, not more fields: the type stays the size it was, so
    /// `cpu::dispatch`, which holds one, keeps its instructions (TASKS item 327).
    cause: Cause,
}

/// What a fatal machine check's report says beyond IA32_MCG_STATUS.
#[derive(Debug)]
enum Cause {
    /// Nothing more: no machine-check MSRs, or MCG_STATUS without both RIPV and MCIP.
    Status,
    /// The first bank read whose error was not corrected or left the context corrupt.
    Bank { bank: u64, status: u64 },
    /// MCG_CAP's count, above [`MC_BANKS`]: banks the kernel does not read.
    Unread { banks: u64 },
}

impl FatalMachineCheck {
    /// The report for a processor without machine-check MSRs (CPUID.1:EDX.MCA clear).
    pub fn without_mca() -> Self {
        FatalMachineCheck {
            status: 0,
            cause: Cause::Status,
        }
    }
}

impl fmt::Display for FatalMachineCheck {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "IA32_MCG_STATUS {:#x}", self.status)?;
        match self.cause {
            Cause::Status => {}
            Cause::Bank { bank, status } => write!(f, ", bank {bank} IA32_MCi_STATUS {status:#x}")?,
            Cause::Unread { banks } => write!(
                f,
                ", MCG_CAP reports {banks} banks, more than the {MC_BANKS} the kernel reads"
            )?,
        }
        write!(f, ", not recoverable")
    }
}

/// Decides a machine check from IA32_MCG_STATUS (`mcg_status`) and IA32_MCG_CAP (`mcg_cap`), with
/// `bank_status(i)` reading bank `i`'s IA32_MCi_STATUS. Resumable, with the mask of the banks that
/// hold an error (bit `i` for bank `i`, for the caller to clear), only if:
/// - no bank read holds an error that was not corrected or that left the context corrupt;
/// - MCG_CAP's count is at most [`MC_BANKS`], so every bank was read;
/// - MCG_STATUS has both RIPV and MCIP set.
///
/// Anything else is fatal, and the report names the first of those that failed, in that order: a
/// bad bank is the error itself, so it is named before the count. `bank_status` is called once for
/// each bank from 0 below the lesser of MCG_CAP's count and [`MC_BANKS`], in order, and for no
/// other: the caller may read the registers it is asked for.
pub fn assess(
    mcg_status: u64,
    mcg_cap: u64,
    mut bank_status: impl FnMut(u32) -> u64,
) -> Result<u32, FatalMachineCheck> {
    let banks = mcg_cap & MCG_COUNT;
    let mut valid = 0;
    let mut bad = None;
    for bank in 0..MC_BANKS.min(banks as u32) {
        let status = bank_status(bank);
        if status & MC_VAL == 0 {
            continue;
        }
        valid |= 1 << bank;
        if status & (MC_UC | MC_PCC) != 0 && bad.is_none() {
            bad = Some((bank, status));
        }
    }
    let cause = if let Some((bank, status)) = bad {
        Cause::Bank {
            bank: u64::from(bank),
            status,
        }
    } else if banks > u64::from(MC_BANKS) {
        Cause::Unread { banks }
    } else if mcg_status & (MCG_RIPV | MCG_MCIP) != MCG_RIPV | MCG_MCIP {
        Cause::Status
    } else {
        return Ok(valid);
    };
    Err(FatalMachineCheck {
        status: mcg_status,
        cause,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// MCG_STATUS of a machine check the processor can restart from.
    const RESUMABLE: u64 = MCG_RIPV | MCG_MCIP;
    /// A bank holding a corrected error.
    const CORRECTED: u64 = MC_VAL | 0x5;

    /// `assess` over a machine whose banks hold `held` (every other bank reads 0), with the banks
    /// it asked for, in order.
    fn run(
        mcg_status: u64,
        mcg_cap: u64,
        held: &[(u32, u64)],
    ) -> (Result<u32, FatalMachineCheck>, Vec<u32>) {
        let mut asked = Vec::new();
        let decided = assess(mcg_status, mcg_cap, |bank| {
            asked.push(bank);
            held.iter()
                .find(|(at, _)| *at == bank)
                .map_or(0, |(_, status)| *status)
        });
        (decided, asked)
    }

    /// The report of a fatal decision, or a failed test.
    fn report(decided: Result<u32, FatalMachineCheck>) -> String {
        match decided {
            Ok(valid) => panic!("resumed, with the banks {valid:#x} to clear"),
            Err(fatal) => fatal.to_string(),
        }
    }

    #[test]
    fn more_banks_than_the_kernel_reads_is_never_resumed_and_none_past_31_is_read() {
        for count in [33, 64, 255] {
            let (decided, asked) = run(RESUMABLE, count, &[(3, CORRECTED)]);
            assert_eq!(asked, (0..32).collect::<Vec<_>>(), "count {count}");
            assert_eq!(
                report(decided),
                format!(
                    "IA32_MCG_STATUS 0x5, MCG_CAP reports {count} banks, more than the 32 the kernel reads, not recoverable"
                )
            );
        }
    }

    #[test]
    fn thirty_two_banks_resume_with_the_ones_holding_an_error_to_clear() {
        let (decided, asked) = run(RESUMABLE, 32, &[(0, CORRECTED), (31, CORRECTED)]);
        assert_eq!(decided.ok(), Some(1 | (1 << 31)));
        assert_eq!(asked, (0..32).collect::<Vec<_>>());
    }

    #[test]
    fn a_bad_bank_is_named_before_the_count() {
        let (decided, _) = run(RESUMABLE, 33, &[(5, MC_VAL | MC_UC | 0x11)]);
        assert_eq!(
            report(decided),
            "IA32_MCG_STATUS 0x5, bank 5 IA32_MCi_STATUS 0xa000000000000011, not recoverable"
        );
    }

    #[test]
    fn an_uncorrected_error_or_a_corrupt_context_is_fatal_and_the_first_is_named() {
        let pcc = MC_VAL | MC_PCC;
        let (decided, _) = run(
            RESUMABLE,
            10,
            &[(2, CORRECTED), (4, pcc), (7, MC_VAL | MC_UC)],
        );
        assert_eq!(
            report(decided),
            format!("IA32_MCG_STATUS 0x5, bank 4 IA32_MCi_STATUS {pcc:#x}, not recoverable")
        );
        // A bank without VAL holds no error, whatever its other bits say.
        let (decided, _) = run(RESUMABLE, 10, &[(4, MC_UC | MC_PCC)]);
        assert_eq!(decided.ok(), Some(0));
    }

    #[test]
    fn without_restart_ip_or_machine_check_in_progress_it_is_fatal() {
        for status in [0, MCG_RIPV, MCG_MCIP] {
            let (decided, _) = run(status, 10, &[(1, CORRECTED)]);
            assert_eq!(
                report(decided),
                format!("IA32_MCG_STATUS {status:#x}, not recoverable")
            );
        }
    }

    #[test]
    fn no_banks_resume_with_none_read() {
        let (decided, asked) = run(RESUMABLE, 0, &[]);
        assert_eq!(decided.ok(), Some(0));
        assert!(asked.is_empty());
    }

    #[test]
    fn mcg_caps_bits_above_the_count_are_not_banks() {
        // Bits 8, 9 and 24, which are not the count, over a count of 10.
        let (decided, asked) = run(
            RESUMABLE,
            (1 << 8) | (1 << 9) | (1 << 24) | 10,
            &[(9, CORRECTED)],
        );
        assert_eq!(decided.ok(), Some(1 << 9));
        assert_eq!(asked, (0..10).collect::<Vec<_>>());
    }

    #[test]
    fn a_processor_without_machine_check_registers_says_so_as_before() {
        assert_eq!(
            FatalMachineCheck::without_mca().to_string(),
            "IA32_MCG_STATUS 0x0, not recoverable"
        );
    }
}
