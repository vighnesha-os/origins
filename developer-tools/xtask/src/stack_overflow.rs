//! TASKS item 163 (owner item 379; row S72-11): `cargo xtask boot-stack-overflow`, a boot of its
//! own in which a kernel thread runs past the end of its stack into the unmapped page below it.
//! It passes only if the double-fault handler runs on its own interrupt stack and prints its
//! report (the kernel's `stack_overflow` module).
//!
//! The build is the kernel with one more flag, `--cfg intuence_stack_overflow` ([`CFG`]), given by
//! `toolchain::stack_overflow_config` alone, into `target/stack-overflow` ([`target`]). Its lines
//! all say "stack overflow boot" ([`MARKER`]): F2 (`reproducible::gate`) refuses that text in
//! every image a normal build makes, [`build`] requires it in this one, so the search is shown to
//! see it, and F1 (`bench::gate`) holds the flag's name to [`FILES`]. The kernel is signed with the
//! test key and booted by the verifying loader, as a release boots; the loader is the normal test
//! build.
//!
//! Two boots of the one image, each on a plain machine whose processors this command sets: four
//! processors, where the thread runs on CPU 3 and its double-fault stack is in the stack region;
//! and one, where it runs on the boot processor, whose double-fault stack is in the kernel's image.
//! Each is judged on its lines in order, on nothing following them, and on QEMU not having reset
//! the machine: under `-no-reboot` a triple fault, the processor's shutdown when a double fault
//! cannot be delivered, ends QEMU ([`check_text`]). `boot-matrix` runs it.

use std::path::Path;
use std::time::{Duration, Instant};

use crate::settings::{Settings, Topology};
use crate::{
    Capture, Completed, Loader, Result, STOP_EXCEPTION, Scenario, bench, cargo, qemu_boot_failures,
    read_file, run_scenario, run_step, toolchain,
};

/// The text every line of this build holds and no other image may (F2).
pub(crate) const MARKER: &[u8] = b"stack overflow boot";

/// The flag's name, which only [`FILES`] may hold (F1).
pub(crate) const CFG: &str = "intuence_stack_overflow";

/// The files that may name the flag, each for a reason (F1, as for the bench flag).
pub(crate) const FILES: &[(&str, &str)] = &[
    ("Cargo.toml", "the flag's check-cfg declaration"),
    ("framekernel/src/lib.rs", "the module's declaration"),
    ("framekernel/src/kernel.rs", "the report hook and the call"),
    (
        "framekernel/src/stack_overflow.rs",
        "the overflow, its report and its judges",
    ),
    (
        "developer-tools/xtask/src/toolchain.rs",
        "the one place the flag is given",
    ),
    (
        "developer-tools/xtask/src/stack_overflow.rs",
        "this command",
    ),
];

/// The function that gives the flag, which only [`CONFIG_FILES`] may name (F1, the review's
/// finding 6): a build that called it would carry the flag without naming it.
pub(crate) const CONFIG_FN: &str = "stack_overflow_config";

/// The files that may name [`CONFIG_FN`].
pub(crate) const CONFIG_FILES: &[(&str, &str)] = &[
    ("developer-tools/xtask/src/toolchain.rs", "its definition"),
    (
        "developer-tools/xtask/src/stack_overflow.rs",
        "its one caller",
    ),
];

/// The processor counts of the two boots: the last processor is the thread's.
const MACHINES: [u32; 2] = [4, 1];

/// The start of the kernel's lines in this build.
const LINE: &str = "intuence-kernel: stack overflow boot";

/// How long the output is read on after the last line: nothing may follow it.
const QUIET: Duration = Duration::from_secs(2);

/// Where this build goes, apart from every other build.
pub(crate) fn target() -> std::path::PathBuf {
    crate::target_dir().join("stack-overflow")
}

/// `cargo xtask boot-stack-overflow`: Clippy on the build, the build, and the two boots, with
/// how long each took. `INTUENCE_BOOT_TEST_ONLY` picks boots by label, as for `boot-bench`.
pub(crate) fn boot(base: &Settings) -> Result {
    let started = Instant::now();
    clippy_with(&target(), toolchain::stack_overflow_config()?)?;
    let building = Instant::now();
    let kernel = build()?;
    let built = building.elapsed().as_secs();
    let all: Vec<(Scenario, Vec<u8>)> = MACHINES
        .iter()
        .map(|&cpus| (scenario(cpus), kernel.clone()))
        .collect();
    let chosen = crate::select_scenarios(&all, &base.only)?;
    let mut times = Vec::new();
    for (scenario, kernel) in chosen {
        let cpus = MACHINES
            .into_iter()
            .find(|&cpus| label(cpus) == scenario.label)
            .ok_or("a stack-overflow scenario with no machine")?;
        let said = format!(
            "xtask: boot-stack-overflow: a plain machine of {cpus} processor{}, the thread on CPU {}",
            if cpus == 1 { "" } else { "s" },
            cpus - 1
        );
        println!("{said}");
        let settings = Settings {
            topology: Topology::Plain(cpus),
            ..base.clone()
        };
        let booting = Instant::now();
        run_scenario(scenario, kernel, &settings, Some(&said))
            .map_err(|e| format!("boot-stack-overflow with {cpus} processors: {e}"))?;
        times.push(format!(
            "{} {} s",
            scenario.label,
            booting.elapsed().as_secs()
        ));
    }
    println!(
        "xtask: boot-stack-overflow passed ({} of {} boots, in each a kernel thread's stack overflowed into its guard page and the double fault was reported from the double-fault stack of the thread's processor) in {} s: the build {built} s; {}",
        times.len(),
        all.len(),
        started.elapsed().as_secs(),
        times.join(", ")
    );
    Ok(())
}

/// The label of the boot on `cpus` processors, which `INTUENCE_BOOT_TEST_ONLY` matches. It has no
/// comma, which the filter splits on (the review's finding 4).
fn label(cpus: u32) -> &'static str {
    if cpus == 1 {
        "stack overflow on 1 processor"
    } else {
        "stack overflow on 4 processors"
    }
}

/// Clippy on the kernel built with `config`'s flag into `target`, which no other Clippy run sees.
pub(crate) fn clippy_with(target: &Path, config: Vec<String>) -> Result {
    let mut kernel = cargo();
    kernel
        .args(["clippy", "--package", crate::KERNEL_PACKAGE, "--target"])
        .arg(crate::KERNEL_TARGET)
        .arg("--target-dir")
        .arg(target)
        .args(config)
        .args(["--", "-D", "warnings"]);
    // The kernel includes the programs it carries, which xtask builds and names, as for its build.
    let kernel = crate::ring3::with_programs(&mut kernel, Some(target))?;
    run_step(kernel)
}

/// Builds, packs and signs the kernel with the flag, and returns the signed image. Fails unless
/// the unsigned image holds [`MARKER`] (F2's control).
pub(crate) fn build() -> Result<Vec<u8>> {
    build_with(
        &target(),
        &toolchain::stack_overflow_config()?,
        MARKER,
        "KERNEL.stack-overflow.VNBF",
    )
}

/// [`build_unsigned_with`], and signs the image as `signed`.
pub(crate) fn build_with(
    target: &Path,
    config: &[String],
    marker: &[u8],
    signed: &str,
) -> Result<Vec<u8>> {
    let unsigned = build_unsigned_with(target, config, marker)?;
    let (trusted, _) = crate::test_keys()?;
    crate::sign_kernel(&unsigned, &trusted, signed)
}

/// Builds the kernel with `config`'s flag into `target` and packs it. Fails unless the unsigned
/// image holds `marker`, the text F2 looks for in every other image.
///
/// It also makes `xtask/` in the repository's target folder, where [`crate::sign_kernel`] writes
/// the signed image. Every image this packs is signed next ([`build_with`], `alpha::build` and
/// `package`), and it is packed under `target`, not there. So when `boot-late-ap`,
/// `boot-stack-overflow`, `boot-panic`, `boot-alpha` or `package` is the first command in a fresh
/// target folder, nothing else has made that folder before the signed image is written (TASKS
/// item 280).
pub(crate) fn build_unsigned_with(
    target: &Path,
    config: &[String],
    marker: &[u8],
) -> Result<std::path::PathBuf> {
    let elf = crate::build_kernel_with(Some(target), config)?;
    let unsigned = crate::pack_kernel_to(&elf, &target.join("xtask").join(crate::KERNEL_IMAGE))?;
    if !bench::holds(&read_file(&unsigned)?, marker) {
        return Err(format!(
            "{} is an image of its own boot without the text \"{}\": F2's search in the normal images could not see its code",
            unsigned.display(),
            String::from_utf8_lossy(marker)
        ));
    }
    let signed_into = crate::target_dir().join("xtask");
    std::fs::create_dir_all(&signed_into).map_err(|e| format!("{}: {e}", signed_into.display()))?;
    Ok(unsigned)
}

/// The boot on a plain machine of `cpus` processors.
fn scenario(cpus: u32) -> Scenario {
    let cpu = cpus - 1;
    let mut failures = qemu_boot_failures();
    // The double fault is this boot's result, and its report's last line is the one that ends a start of the alpha's
    // package (TASKS item 338); a page fault's report would be the overflow reported without one, which
    // `boot_failures` already fails.
    failures.retain(|f| *f != "(#DF double fault)" && *f != STOP_EXCEPTION);
    failures.push("stack overflow boot failed");
    Scenario {
        label: label(cpus),
        loader: Loader::Verifying,
        markers: markers(cpus, cpu),
        failures,
        check: Some(check),
        stderr: vec![],
        capture: Capture::Com1,
        qemu_args: None,
        quiet: Some(QUIET),
        picture: None,
        built: Some(target()),
    }
}

/// The lines the boot must print, in order.
fn markers(cpus: u32, cpu: u32) -> Vec<String> {
    vec![
        format!(
            "{LINE} (TASKS item 163): a kernel thread on CPU {cpu} of {cpus}, on its own stack of 16 KiB, recursing toward the unmapped page below it"
        ),
        "intuence-kernel: exception 8 (#DF double fault) at rip ".into(),
        ", error code 0x0".into(),
        "intuence-kernel: rsp ".into(),
        format!("{LINE}: the double-fault report ran on CPU {cpu}'s double-fault stack (IST1), "),
        " bytes below its top".into(),
        format!("{LINE}: the deepest frame recorded was "),
        " bytes above the bottom of the thread's 16 KiB stack, ".into(),
        " levels down".into(),
    ]
}

/// The whole boot, as [`check_boot`] judges it.
fn check(done: &Completed, settings: &Settings) -> Result {
    check_boot(done.exited, &done.serial, settings.topology)
}

/// QEMU did not reset the machine, which under `-no-reboot` ends it, and [`check_text`] on its
/// serial output. A triple fault before the double-fault report's lines fails the boot earlier,
/// as a QEMU that exited before its markers; this is for one after them.
fn check_boot(exited: bool, serial: &str, topology: Topology) -> Result {
    if exited {
        return Err(
            "QEMU exited by itself: under -no-reboot that is the machine resetting, as a triple fault does when a double fault cannot be delivered".into(),
        );
    }
    let Topology::Plain(cpus) = topology else {
        return Err(format!(
            "boot-stack-overflow boots plain machines only, not {topology:?}"
        ));
    };
    check_text(serial, cpus)
}

/// After the first line of this build: exactly one exception report, the double fault's, the
/// figures within their stacks, and nothing after the last line.
fn check_text(serial: &str, cpus: u32) -> Result {
    let start = serial
        .find(&format!("{LINE} (TASKS item 163)"))
        .ok_or("no first line of the stack-overflow boot")?;
    let after = &serial[start..];
    let exceptions = after.matches("intuence-kernel: exception ").count();
    if exceptions != 1 {
        return Err(format!(
            "{exceptions} exception reports after the first line, where only the double fault's may be"
        ));
    }
    let cpu = cpus - 1;
    let ist = figure(
        after,
        &format!("{LINE}: the double-fault report ran on CPU {cpu}'s double-fault stack (IST1), "),
        " bytes below its top",
    )?;
    // `cpu::IST_STACK_SIZE`: the report's local lies inside the 16 KiB stack.
    if !(1..16 * 1024).contains(&ist) {
        return Err(format!(
            "the report's local is {ist} bytes below its stack's top, outside a 16 KiB stack"
        ));
    }
    let above = figure(
        after,
        &format!("{LINE}: the deepest frame recorded was "),
        " bytes above the bottom",
    )?;
    if above >= 4096 {
        return Err(format!(
            "the deepest frame recorded was {above} bytes above its stack's bottom, a page or more"
        ));
    }
    let levels = figure(
        after,
        " bytes above the bottom of the thread's 16 KiB stack, ",
        " levels down",
    )?;
    if levels == 0 {
        return Err("the recursion recorded no level below the first".into());
    }
    let last = after.rfind(" levels down").ok_or("no depth line")? + " levels down".len();
    let rest = after[last..].trim();
    if !rest.is_empty() {
        return Err(format!(
            "output followed the last line, where the boot must halt: {rest:?}"
        ));
    }
    Ok(())
}

/// The number between `before` and `after` in `text`.
fn figure(text: &str, before: &str, after: &str) -> Result<u64> {
    let start = text
        .find(before)
        .ok_or_else(|| format!("no line with {before:?}"))?
        + before.len();
    let end = text[start..]
        .find(after)
        .ok_or_else(|| format!("no {after:?} after {before:?}"))?;
    text[start..start + end]
        .parse()
        .map_err(|_| format!("{:?} is not a number", &text[start..start + end]))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A boot's output from the first line on, as the kernel prints it on a machine of `cpus`.
    fn passing(cpus: u32) -> String {
        let cpu = cpus - 1;
        format!(
            "intuence-kernel: exception 3 (#BP breakpoint) at rip image +0x1f20, error code 0x0\n\
             intuence-kernel: boot proofs ...\n\
             {LINE} (TASKS item 163): a kernel thread on CPU {cpu} of {cpus}, on its own stack of 16 KiB, recursing toward the unmapped page below it\n\
             intuence-kernel: exception 8 (#DF double fault) at rip image +0x2000, error code 0x0\n\
             intuence-kernel: rsp region rflags 0x10002 cs 0x8 rax 0x0 rbx 0x0 rcx 0x0 rdx 0x0\n\
             {LINE}: the double-fault report ran on CPU {cpu}'s double-fault stack (IST1), 1872 bytes below its top\n\
             {LINE}: the deepest frame recorded was 304 bytes above the bottom of the thread's 16 KiB stack, 53 levels down\n"
        )
    }

    #[test]
    fn a_boot_with_every_line_in_order_and_nothing_after_passes() {
        for cpus in MACHINES {
            let text = passing(cpus);
            assert_eq!(check_text(&text, cpus), Ok(()));
            // The markers are the lines' parts, in order.
            let mut at = 0;
            for marker in markers(cpus, cpus - 1) {
                let found = text[at..].find(&marker).expect(&marker);
                at += found + marker.len();
            }
        }
    }

    #[test]
    fn a_line_after_the_last_fails() {
        let text = passing(4) + "intuence-kernel: boot verdict: ...\n";
        assert!(
            check_text(&text, 4)
                .unwrap_err()
                .contains("followed the last line")
        );
    }

    #[test]
    fn a_second_exception_report_after_the_first_line_fails() {
        let text = passing(4).replace(
            "intuence-kernel: rsp ",
            "intuence-kernel: exception 14 (#PF page fault) at rip image +0x2000, error code 0x2\nintuence-kernel: rsp ",
        );
        assert!(
            check_text(&text, 4)
                .unwrap_err()
                .contains("2 exception reports")
        );
    }

    #[test]
    fn figures_outside_their_stacks_fail() {
        let deep = passing(1).replace("304 bytes above", "4096 bytes above");
        assert!(check_text(&deep, 1).unwrap_err().contains("a page or more"));
        let off = passing(1).replace("1872 bytes below", "16384 bytes below");
        assert!(
            check_text(&off, 1)
                .unwrap_err()
                .contains("outside a 16 KiB stack")
        );
        let flat = passing(1).replace("53 levels", "0 levels");
        assert!(check_text(&flat, 1).unwrap_err().contains("no level below"));
    }

    #[test]
    fn the_report_on_another_processor_s_stack_is_not_found() {
        // The four-processor boot's report on CPU 0's stack.
        let text = passing(4).replace("on CPU 3's double-fault", "on CPU 0's double-fault");
        assert!(check_text(&text, 4).unwrap_err().contains("no line with"));
    }

    #[test]
    fn a_machine_that_reset_or_is_not_plain_fails_whatever_it_printed() {
        let text = passing(4);
        assert_eq!(check_boot(false, &text, Topology::Plain(4)), Ok(()));
        assert!(
            check_boot(true, &text, Topology::Plain(4))
                .unwrap_err()
                .contains("QEMU exited by itself")
        );
        assert!(
            check_boot(false, &text, Topology::Smt)
                .unwrap_err()
                .contains("plain machines only")
        );
    }

    #[test]
    fn a_boot_without_the_first_line_fails() {
        let text = passing(4).replace("(TASKS item 163)", "");
        assert!(check_text(&text, 4).unwrap_err().contains("no first line"));
    }
}
