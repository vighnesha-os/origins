//! TASKS item 250 (ADR-0008 C7 and its correction): a boot of its own in which four processors give no
//! answer in time, no INIT reaches them, and each goes on later. It passes only if each stops by itself and
//! the machine goes on as if they had never been there.
//!
//! **The build.** This module is in the kernel only with `--cfg origin_late_ap`, which `cargo xtask
//! boot-late-ap` gives into a target directory of its own. No other image holds it: the bench gate's F1
//! keeps the flag's name to its listed files, and F2 refuses this module's text, "late processor boot", in
//! every image a normal build makes.
//!
//! **What happens** (`origin_frame::smp::late`), on nine processors:
//!
//! - **CPU 1** counts in the park drill's loop, and the INIT that ends the drill is lost. It is told to stop.
//! - **CPU 2** waits in real mode, before it has read its start-up data. It goes on once two processors that
//!   were started after it are online, while the next is being started.
//! - **CPU 3** waits there until this module lets it go on, after the last start-up.
//! - **CPUs 4 to 6** come online, each from the same start-up slot, which is the fourth.
//! - **CPU 7** has that slot after them. It sets itself up and is late with its answer alone.
//! - **CPU 8** finds no slot left, and is never started.
//!
//! **What is judged.** [`run`] looks at what the four have left: each said that it stopped, and the first
//! three have not recorded their speculation controls, which a processor does as it sets itself up. The boot
//! then goes through all its proofs to its verdict, and xtask judges the whole of it: every proof passes but
//! the one that all the enabled processors are online, and the one no boot under QEMU passes. So the other
//! four processors, their memory and their stacks are as they were. This comes before the scheduler's
//! proofs, so that the processor that waits in real mode takes no host time from what they measure.
#![forbid(unsafe_code)]

use core::fmt::Write as _;

use crate::console::Console;
use crate::cpu::rdtsc;
use crate::smp;

/// The start of every line this build prints, which F2 looks for in every other image.
const LINE: &str = "origin-kernel: late processor boot";

/// The CPU indexes of the processors that are late, in the order they are given up on.
const LATE: [u64; 4] = [1, 2, 3, 7];

/// How many of them, the first ones, have set up nothing of their own when they stop.
const UNTOUCHED: usize = 3;

/// How long one of them may take to say that it stopped, once nothing holds it.
const WAIT_SECONDS: u64 = 10;

/// Lets the last of them go on, and says what became of the four.
pub(crate) fn run(com1: &mut Console, online: &smp::Online, tsc_hz: u64) {
    let wait_for = |count: usize| {
        let begin = rdtsc();
        while stopped() < count && rdtsc().wrapping_sub(begin) < WAIT_SECONDS * tsc_hz {
            core::hint::spin_loop();
        }
        stopped()
    };
    let before = wait_for(LATE.len() - 1);
    let held = smp::late::release_last();
    let after = wait_for(LATE.len());
    let named = smp::given_up().map(|(index, _, _)| index).eq(LATE);
    let set_up = |index: &u64| origin_frame::speculation::recorded(*index as usize).is_some();
    let (first, at_its_answer) = LATE.split_at(UNTOUCHED);
    let untouched = !first.iter().any(set_up);
    let sound = named
        && held
        && before == LATE.len() - 1
        && after == LATE.len()
        && untouched
        && at_its_answer.iter().all(set_up);
    let _ = writeln!(
        com1,
        "{LINE} (TASKS item 250): {} processors were given up on and no INIT reached them: CPU 1 in the park drill's loop, CPU 2 and CPU 3 before they had read their start-up data, CPU 7 at its answer; {before} of them had stopped by themselves while CPU 3 was still held, and {after} have now that it was let go on; the first three have set up nothing: {untouched}; {} processors are online{}",
        smp::given_up().count(),
        online.cpus().len(),
        if sound {
            ""
        } else {
            "; late processor boot failed"
        }
    );
}

/// How many of the processors given up on have said that they stopped.
fn stopped() -> usize {
    smp::given_up().filter(|&(_, _, stopped)| stopped).count()
}
