//! TASKS items 240 and 255: `cargo xtask boot-alpha`, the developer alpha's kernel, in five boots.
//!
//! The build is the kernel with one more flag, `--cfg intuence_alpha` ([`CFG`]), given by
//! `toolchain::alpha_config` alone, into `target/alpha` ([`target`]). It does all that the normal one does,
//! up to the verdict. It then launches the program that draws the first frame once more, and its picture
//! stays for 8 seconds, for a person to see. Its screen shows two pages in plain words
//! (`docs/design/ALPHA_SCREENS.md`), and the log that every other build draws there is drawn into memory, until
//! something ends the boot before the last page. The build is held apart from the normal image as the
//! stack-overflow boot's is ([`crate::stack_overflow`], whose build and Clippy it shares): its text, "alpha: the
//! picture" ([`MARKER`]), by F2 (`reproducible::gate`), which [`build`] shows can see it, and its flag's name,
//! with the one function that gives it, by F1 (`bench::gate`).
//!
//! **The first boot** is on the machine that the package's start script makes (TASKS item 253), and not on the
//! boot tests' own. It must say all that the kernel's boot says, in its order, with the picture's lines between
//! the verdict and the last one. QEMU is asked for what is on the screen four times, and the letters are read
//! back from its pixels:
//! - early, and after the programs that were lent the display have ended, the first page must be there, whole,
//!   with a dot or an X for each check that had ended by then, as the boot's verdict says they ended
//!   ([`check_first`]). The line at which the screen is looked at says how many that is at least, since the
//!   checks end in the order of their table. Beside the rows in which a check fails on this machine without a
//!   fault, and beside no other, stands the note that says so ([`known`]);
//! - while the picture stays, every pixel is compared with the frame this command draws itself, with the same
//!   crate as the kernel and the program ([`check_picture`]). At the size the frame's CRC is published for,
//!   which is QEMU's own, the CRC is asked of QEMU's picture too: a frame that had changed in that crate would
//!   be the same on both sides, and is not the same there;
//! - once the boot is over, the last page must be there, with what the verdict says ([`shows_last`]).
//!
//! The pages' text is `framekernel::alpha_page`'s on both sides, and its own tests hold it to the document.
//!
//! **The second boot** is the same on a machine whose hypervisor does not say who it is ([`unnamed`]). Its check of
//! the speculation controls fails as before, and no failure may be called expected: the last page must ask for a
//! report.
//!
//! **The third boot** is the same kernel on a processor without AVX2, which it must refuse: the screen must
//! then show the log, as any other build's does.
//!
//! **Two more boots** are of a kernel with the panic boot's flag too ([`crate::panic_boot::boot_alpha`]): the first
//! page is there, the kernel panics, and the report must be on the screen and not the page.
//!
//! `boot-matrix` runs it.

use alpha_package::emulator::Argument;
use alpha_package::machine::{Processor, arguments};
use framekernel::alpha_page::{
    self, Controls, Disk, Filter, Found, Host, Known, Others, Page, Picture,
};
use framekernel::bootproof::{Proof, Tally};
use framekernel::raster::{
    FIRST_FRAME_CRC, FIRST_FRAME_HEIGHT, FIRST_FRAME_WIDTH, Surface, first_frame,
};

use crate::settings::Settings;
use crate::{
    Accel, BOOT_VERDICT, Completed, HALT_LINE, Look, Looks, NOT_CHECKED, NOT_MEASURED, Result,
    Scenario, boot_scenario, check_kernel_log, disk, run_scenario, screen, stack_overflow,
    toolchain, verdict_failed_beyond,
};

/// The text of every line about the picture, which this build alone has: no other image may hold it (F2).
pub(crate) const MARKER: &[u8] = b"alpha: the picture";

/// The flag's name, which only [`FILES`] may hold (F1).
pub(crate) const CFG: &str = "intuence_alpha";

/// The files that may name the flag, each for a reason (F1, as for the bench flag).
pub(crate) const FILES: &[(&str, &str)] = &[
    ("Cargo.toml", "the flag's check-cfg declaration"),
    (
        "framekernel/src/lib.rs",
        "the module with the alpha's screen",
    ),
    ("framekernel/src/alpha.rs", "the alpha's screen"),
    (
        "framekernel/src/kernel.rs",
        "the last page, and the ends before it",
    ),
    ("framekernel/src/frame_proof.rs", "the picture's launch"),
    ("framekernel/src/bootproof.rs", "a check's dot"),
    (
        "framekernel/src/console.rs",
        "what the console draws on, and two ends",
    ),
    (
        "framekernel/src/irq.rs",
        "what the filter of the I/O APIC's interrupts did",
    ),
    ("framekernel/src/last_report.rs", "a report that fails"),
    (
        "framekernel/src/display.rs",
        "whether the display was lent since",
    ),
    (
        "framekernel/src/sched.rs",
        "the boot processor's scheduler, started once more",
    ),
    (
        "developer-tools/xtask/src/toolchain.rs",
        "the one place the flag is given",
    ),
    ("developer-tools/xtask/src/alpha.rs", "this command"),
];

/// The function that gives the flag, which only [`CONFIG_FILES`] may name (F1): a build that called
/// it would carry the flag without naming it.
pub(crate) const CONFIG_FN: &str = "alpha_config";

/// The files that may name [`CONFIG_FN`].
pub(crate) const CONFIG_FILES: &[(&str, &str)] = &[
    ("developer-tools/xtask/src/toolchain.rs", "its definition"),
    ("developer-tools/xtask/src/alpha.rs", "its one caller"),
];

/// How the kernel's line begins that says the picture is on the screen, and stays: the screen is looked at
/// as soon as it is there.
const STAYS: &str = "intuence-kernel: alpha: the picture is on the screen for 8 s: ";

/// The first look at the screen, at a line the check of the clocks prints: those before it have ended.
pub(crate) const EARLY: Look = (
    "intuence-kernel: clock: one RTC second lasted ",
    shows_first::<{ Proof::Clocks as usize }>,
);

/// When the screen is looked at while the boot goes on, and what accepts the picture. The second line is the
/// first frame's.
const DURING: [Look; 3] = [
    EARLY,
    (
        "intuence-kernel: first frame: every launched process and all they held are gone: heap ",
        shows_first::<{ Proof::FirstFrame as usize }>,
    ),
    (STAYS, check_picture),
];

/// Where this build goes, apart from every other build.
pub(crate) fn target() -> std::path::PathBuf {
    crate::target_dir().join("alpha")
}

/// `cargo xtask boot-alpha`: Clippy on the build, the build, its first boot on the package's machine, and the
/// others on the one the settings give.
pub(crate) fn boot(base: &Settings) -> Result {
    stack_overflow::clippy_with(&target(), toolchain::alpha_config()?)?;
    let kernel = build()?;
    let package = base.of_the_package();
    run_scenario(&scenario(&package), &kernel, &package, None)
        .map_err(|e| format!("boot-alpha: {e}"))?;
    let nameless = unnamed(&package);
    let another = Scenario {
        label: "the alpha's kernel under a hypervisor that does not say who it is",
        ..scenario(&nameless)
    };
    run_scenario(&another, &kernel, &nameless, None).map_err(|e| format!("boot-alpha: {e}"))?;
    let large = Settings {
        large_screen: true,
        ..package.clone()
    };
    run_scenario(&on_a_large_screen(&large), &kernel, &large, None)
        .map_err(|e| format!("boot-alpha: {e}"))?;
    // TASKS item 22: the loader refuses a processor below the baseline, one without a SIMD feature
    // and one without an integer feature the kernel is built with.
    for (missing, named) in REFUSED_PROCESSORS {
        let old = Settings {
            cpu: format!("{},{missing}", base.cpu),
            ..base.clone()
        };
        run_scenario(&refused(base, named), &kernel, &old, None)
            .map_err(|e| format!("boot-alpha: {e}"))?;
    }
    crate::panic_boot::boot_alpha(base).map_err(|e| format!("boot-alpha: {e}"))?;
    println!(
        "xtask: boot-alpha passed: the first page was on the screen with the checks that had ended; after the verdict a program's picture stayed for 8 s, with every pixel of the frame; then the last page said what the verdict says, and asked for a report under a hypervisor that does not say who it is; on a screen of 1920 by 1080 the record said that result and why each check failed; a processor without AVX2 and one without BMI2 were refused by the loader before it read the kernel; and a panic and a report that failed in its turn left the log on the screen"
    );
    Ok(())
}

/// Builds and packs the kernel with the flag, and returns where the unsigned image is. Fails
/// unless it holds [`MARKER`] (F2's control). The package signs it itself (`package`).
pub(crate) fn build_unsigned() -> Result<std::path::PathBuf> {
    stack_overflow::build_unsigned_with(&target(), &toolchain::alpha_config()?, MARKER)
}

/// [`build_unsigned`] and signs the image, which it returns.
fn build() -> Result<Vec<u8>> {
    let (trusted, _) = crate::test_keys()?;
    crate::sign_kernel(&build_unsigned()?, &trusted, "KERNEL.alpha.VNBF")
}

/// The kernel's boot, with what this build adds between the verdict and the last line.
pub(crate) fn scenario(settings: &Settings) -> Scenario {
    let mut scenario = boot_scenario(settings);
    let halt = scenario.markers.iter().rposition(|m| m == HALT_LINE);
    let at = halt.unwrap_or(scenario.markers.len());
    scenario.markers.splice(
        at..at,
        [
            format!(
                "{STAYS}{} pixels of {FIRST_FRAME_WIDTH} by {FIRST_FRAME_HEIGHT} read back, 0 of them not the frame's, and 0 words beside them not zero",
                FIRST_FRAME_WIDTH * FIRST_FRAME_HEIGHT
            ),
            format!(" ended; {}", crate::SCREEN_AGAIN),
            "intuence-kernel: alpha: the picture: worked".into(),
            alpha_page::RECORDED.into(),
        ],
    );
    Scenario {
        label: "the alpha's kernel",
        picture: Some(Looks {
            during: &DURING,
            end: shows_last,
            typed: &[],
        }),
        check: Some(check),
        built: Some(target()),
        ..scenario
    }
}

/// The screen of QA's test D9, above the largest that shows the pages (TASKS item 264).
const LARGE: (u32, u32) = (1920, 1080);

/// The package's machine on a screen of [`LARGE`], where the kernel's lines are the screen (TASKS item 264; QA's test
/// D9). The picture is drawn at that size, and the record says the result that this machine has and why each check
/// failed: as there are no pages, it is read from the record.
fn on_a_large_screen(settings: &Settings) -> Scenario {
    let (width, height) = LARGE;
    Scenario {
        label: "the alpha's kernel on a screen of 1920 by 1080",
        markers: vec![
            format!("intuence-boot: framebuffer: {width}x{height} at 0x"),
            format!("intuence-kernel: console: framebuffer {width}x{height} at 0x"),
            crate::BOOT_VERDICT.into(),
            format!(
                "{STAYS}{} pixels of {width} by {height} read back, 0 of them not the frame's, and 0 words beside them not zero",
                width * height
            ),
            "intuence-kernel: alpha: the picture: worked".into(),
            alpha_page::RECORDED.into(),
            HALT_LINE.into(),
        ],
        check: Some(the_record_says_why),
        built: Some(target()),
        ..boot_scenario(settings)
    }
}

/// Fails unless `done`'s record has, line for line, what the kernel writes after the verdict on the machine of
/// `settings`, and that is a good result: on QEMU's software processor, the one failure it expects, with its row.
fn the_record_says_why(done: &Completed, settings: &Settings) -> Result {
    check_kernel_log(done, settings)?;
    let record = record(&done.serial, settings.accel, WORKED)?;
    if let Some(line) = record
        .lines()
        .find(|line| !done.serial.lines().any(|had| had == *line))
    {
        return Err(format!("the record lacks {line:?}"));
    }
    let result = recorded(&done.serial)?;
    if !alpha_page::is_good(result) {
        return Err(format!(
            "on a screen of 1920 by 1080 the result is {result:?}"
        ));
    }
    println!(
        "xtask: on a screen of 1920 by 1080 the record says: {}",
        record.trim_end().replace('\n', " / ")
    );
    Ok(())
}

/// Fails unless the one look of `done`'s boot found the first page: it was the alpha's kernel.
pub(crate) fn first_page_was_there(done: &Completed) -> Result {
    let [early] = done.pictures.as_slice() else {
        return Err("the screen was not looked at once while the boot went on".into());
    };
    let (_, accepts) = EARLY;
    accepts(early).map_err(|e| format!("the first page, early: {e}"))
}

/// The processors below the baseline the alpha's boots are refused on (TASKS item 22): what QEMU's processor model
/// is given, and the name the loader's line gives it. AVX2 is a SIMD feature the kernel's baseline names; BMI2 is one
/// of the integer features the kernel is built with (CLAUDE.md §14), so the loader's refusal on it also shows that the
/// loader runs without it.
const REFUSED_PROCESSORS: [(&str, &str); 2] = [("-avx2", "AVX2"), ("-bmi2", "BMI2")];

/// What the loader prints when it refuses a processor, up to what it lacks (`intuence_boot_uefi::baseline`).
const LOADER_REFUSES: &str = "intuence-boot: this processor is below the x86-64-v3 baseline Intuence Operating System requires; missing:";

/// The boot on a processor below the baseline, without `named`: the loader refuses it before it reads the kernel,
/// so no line of the kernel's comes. The screen holds the firmware's console, which is not checked.
fn refused(settings: &Settings, named: &'static str) -> Scenario {
    let mut scenario = boot_scenario(settings);
    scenario.failures.extend([
        "intuence-boot: read ",
        "intuence-boot: exiting boot services",
        "intuence-kernel: ",
    ]);
    Scenario {
        label: "the alpha's kernel on a processor the loader refuses",
        markers: vec![
            LOADER_REFUSES.into(),
            format!(" {named}"),
            "; the kernel is not started".into(),
        ],
        check: Some(|done, _| refused_before_the_kernel(&done.serial)),
        quiet: Some(std::time::Duration::from_secs(2)),
        built: Some(target()),
        ..scenario
    }
}

/// Fails unless the loader said it refused the processor and nothing after it came from the kernel: no line of the
/// kernel's, and the loader never read its image or left the firmware.
fn refused_before_the_kernel(log: &str) -> Result {
    if !log.contains(LOADER_REFUSES) {
        return Err("the loader did not say it refused the processor".into());
    }
    for never in [
        "intuence-boot: read ",
        "intuence-boot: exiting boot services",
        "intuence-kernel: ",
    ] {
        if log.contains(never) {
            return Err(format!(
                "the loader refused the processor, and the log still holds `{never}`"
            ));
        }
    }
    Ok(())
}

/// The whole boot: the kernel's own checks, and what was on the screen each time it was looked at.
fn check(done: &Completed, settings: &Settings) -> Result {
    check_kernel_log(done, settings)?;
    let [early, late, picture] = done.pictures.as_slice() else {
        return Err(format!(
            "the screen was looked at {} times while the boot went on, and not {}",
            done.pictures.len(),
            DURING.len()
        ));
    };
    let tally = tally(&done.serial)?;
    let [(_, early_accepts), (_, late_accepts), _] = DURING;
    early_accepts(early).map_err(|e| format!("the first page, early: {e}"))?;
    late_accepts(late).map_err(|e| format!("the first page, later: {e}"))?;
    let known = if is_unnamed(settings) {
        Known::NOTHING
    } else {
        known(settings.accel, tally)
    };
    let first = |page, when| {
        check_first(page, tally, known).map_err(|e| format!("the first page, {when}: {e}"))
    };
    let (early, late) = (first(early, "early")?, first(late, "later")?);
    println!("xtask: the first page had {early} checks early, and {late} later");
    check_picture(picture)?;
    let last = done.screen.as_ref().ok_or("no screen dump was taken")?;
    check_last(last, tally, known)?;
    let shown = screen::page_rows(last)?;
    if is_unnamed(settings) {
        asks_for_a_report(&shown)?;
    }
    same_result(&done.serial, &shown)
}

/// The record's line with the result has what stands in the last page's row: `shown`, read from the screen. Of the
/// parts that did not work the record has no line, since [`check_last`] has found each of them on that page to have
/// worked.
fn same_result(serial: &str, shown: &[String]) -> Result {
    let recorded = recorded(serial)?;
    let parts = |line: &&str| line.starts_with(alpha_page::RECORDED_PARTS);
    if let Some(line) = serial.lines().find(parts) {
        return Err(format!(
            "the last page names no part that did not work, and the record says {line:?}"
        ));
    }
    let mut rows = shown
        .iter()
        .filter_map(|row| row.strip_prefix("  RESULT: "));
    match (rows.next(), rows.next()) {
        (Some(row), None) if row == recorded => Ok(()),
        row => Err(format!(
            "the record's result is {recorded:?}, and the last page's {row:?}"
        )),
    }
}

/// The last page's result, as the record has it: in one line, before the last line of all.
pub(crate) fn recorded(serial: &str) -> Result<&str> {
    let mut lines = serial
        .lines()
        .filter_map(|line| line.strip_prefix(alpha_page::RECORDED));
    match (lines.next(), lines.next()) {
        (Some(result), None) => Ok(result),
        (None, _) => Err("the record has no line with the last page's result".into()),
        _ => Err("the record has more than one line with the last page's result".into()),
    }
}

/// The result of the package's own start with `accel`, whose record is `serial` and whose disk, network card and
/// picture came to what is `found`, where each failure there was is one of that machine's own.
pub(crate) fn result(serial: &str, accel: Accel, found: Found) -> Result<String> {
    recorded(&record(serial, accel, found)?).map(String::from)
}

/// The lines that the kernel writes after the verdict in `serial`, on the machine that [`result`] says: the result, each
/// failure's row (TASKS item 264), the parts that did not work and the checks not measured.
pub(crate) fn record(serial: &str, accel: Accel, found: Found) -> Result<String> {
    let tally = tally(serial)?;
    let mut lines = String::new();
    alpha_page::write_recorded(&mut lines, tally, found, known(accel, tally))
        .map_err(|e| format!("the result: {e}"))?;
    Ok(lines)
}

/// The package's own machine ([`Settings::of_the_package`]), as its start files start it, with what `settings` add to
/// its processor or take away from it.
pub(crate) fn machine(settings: &Settings) -> Result<Vec<Argument>> {
    let mut machine = arguments(
        intuence_version::PUBLIC_NAME,
        match settings.accel {
            Accel::Tcg => Processor::Software,
            Accel::Kvm => Processor::Kvm,
        },
    );
    if settings.large_screen {
        // QA's test D9 (TASKS item 264): QEMU's VGA at a size of its own in place of the standard one.
        let (width, height) = LARGE;
        let at = machine
            .windows(2)
            .position(|pair| pair == [Argument::from("-vga"), Argument::from("std")]);
        let at =
            at.ok_or("the package's machine has no \"-vga std\" to give a screen of 1920 by 1080")?;
        machine.splice(
            at..at + 2,
            [
                "-vga".into(),
                "none".into(),
                "-device".into(),
                Argument::from(format!("VGA,xres={width},yres={height}")),
            ],
        );
    }
    let option = machine.iter().position(|a| *a == Argument::from("-cpu"));
    match option.and_then(|at| machine.get_mut(at + 1)) {
        Some(Argument::Text(cpu)) if settings.cpu.split(',').next() == Some(cpu) => {
            cpu.clone_from(&settings.cpu);
        }
        cpu => {
            return Err(format!(
                "the package's machine has the processor {cpu:?}, and the settings {:?}",
                settings.cpu
            ));
        }
    }
    Ok(machine)
}

/// `machine` whose hypervisor keeps its name to itself, as KVM and QEMU's software processor both can. Everything
/// else is the same.
fn unnamed(machine: &Settings) -> Settings {
    let keeps = match machine.accel {
        Accel::Tcg => "tcg-cpuid",
        Accel::Kvm => "kvm",
    };
    Settings {
        cpu: format!("{},{keeps}=off", machine.cpu),
        ..machine.clone()
    }
}

/// Whether `settings` are an [`unnamed`] machine's.
fn is_unnamed(settings: &Settings) -> bool {
    settings.cpu_lacks("tcg-cpuid") || settings.cpu_lacks("kvm")
}

/// Fails unless the last page, `rows`, asks for a report and calls nothing expected. The other tests ask the
/// kernel's own rule what the page must say. This one does not.
fn asks_for_a_report(rows: &[String]) -> Result {
    if let Some(row) = rows.iter().find(|row| row.contains("expected")) {
        return Err(format!("the last page calls a failure expected: {row:?}"));
    }
    let asks = |row: &String| row.starts_with("  RESULT: ") && row.ends_with(alpha_page::REPORT);
    if !rows.iter().any(asks) {
        return Err("the last page does not ask for a report".into());
    }
    Ok(())
}

/// What the kernel must know of the machine that `accel` gives it, whose checks came to `tally`: where
/// [`check_kernel_log`] has accepted the log, each failure there was is one of that machine's own.
pub(crate) fn known(accel: Accel, tally: Tally) -> Known {
    match accel {
        Accel::Tcg => Known {
            host: Host::Software,
            controls: Controls::None,
            filter: Filter::Otherwise,
        },
        Accel::Kvm => Known {
            host: Host::Kvm,
            controls: if tally.passed(Proof::SpeculationControls) {
                Controls::All
            } else {
                Controls::Some
            },
            filter: Filter::AsUnderKvm,
        },
    }
}

/// What a whole boot's checks came to, by its verdict: those it names as failed, those it names as not measured
/// (TASKS item 278) or as not checked (TASKS item 288), and the rest passed.
fn tally(serial: &str) -> Result<Tally> {
    let failed = verdict_failed_beyond(serial, &[])?;
    let unmeasured = verdict_unmeasured(serial);
    let unchecked = verdict_unchecked(serial);
    if let Some(name) = failed
        .iter()
        .chain(&unmeasured)
        .chain(&unchecked)
        .find(|name| Proof::ALL.iter().all(|proof| proof.name() != **name))
    {
        return Err(format!("the verdict names {name:?}, which is no check"));
    }
    let mut tally = Tally::new();
    for &proof in Proof::ALL {
        if unmeasured.contains(&proof.name()) {
            tally.record_unmeasured(proof);
        } else if unchecked.contains(&proof.name()) {
            tally.record_unchecked(proof);
        } else {
            tally.record(proof, !failed.contains(&proof.name()));
        }
    }
    Ok(tally)
}

/// The checks that the verdict in `serial` names as not measured (TASKS item 278): its list after
/// "not measured: ", which ends at the next list.
fn verdict_unmeasured(serial: &str) -> Vec<&str> {
    verdict_list(serial, NOT_MEASURED)
}

/// The checks that the verdict in `serial` names as not checked (TASKS item 288): its list after
/// "not checked: ", which ends at the next list.
fn verdict_unchecked(serial: &str) -> Vec<&str> {
    verdict_list(serial, NOT_CHECKED)
}

/// The verdict's list after "; `words`: ", up to the next "; ".
fn verdict_list<'a>(serial: &'a str, words: &str) -> Vec<&'a str> {
    let list = format!("; {words}: ");
    serial
        .lines()
        .find(|line| line.starts_with(BOOT_VERDICT))
        .and_then(|verdict| verdict.split_once(list.as_str()))
        .map(|(_, rest)| rest.split("; ").next().unwrap_or(rest))
        .map(|names| names.split(", ").collect())
        .unwrap_or_default()
}

/// The rows of the page that `write` writes, as [`screen::page_rows`] gives them.
pub(crate) fn rows(write: impl FnOnce(&mut Page) -> std::fmt::Result) -> Result<Vec<String>> {
    let mut page = Page::new();
    write(&mut page).map_err(|e| format!("the page: {e}"))?;
    let rows = page.cells().iter().take(page.rows());
    Ok(rows
        .map(|row| String::from_utf8_lossy(row).trim_end().to_string())
        .collect())
}

/// Fails unless `shown` is `expected`, and names the first row that is not.
fn same_rows(shown: &[String], expected: &[String]) -> Result {
    let row = (0..shown.len().max(expected.len())).find(|&k| shown.get(k) != expected.get(k));
    row.map_or(Ok(()), |k| {
        Err(format!(
            "the page's row {k} is not what it must be:\n  on the screen: {:?}\n  expected:      {:?}",
            shown.get(k),
            expected.get(k)
        ))
    })
}

/// The marks of the first page that is on the screen, one for each check that has ended: a dot, an X, or the mark of one
/// that was not measured (TASKS item 278). Fails unless the whole page is what the kernel writes for exactly those
/// checks, the first of their table, on a machine that is `known`, so a page that is half drawn, or lacks a mark
/// between two others, is none.
fn marks(shown: &[String], known: Known) -> Result<Vec<char>> {
    /// Where a row's marks begin.
    const MARKS: usize = 23;
    let empty = rows(|page| alpha_page::write_first(page, Tally::new(), known))?;
    let first = empty.iter().position(|row| row == "  1 Memory");
    let first = first.ok_or("the first page has no row for its first check")?;
    let of_rows = shown.iter().skip(first).map(|row| row.get(MARKS..));
    let marks: Vec<char> = of_rows
        .flat_map(|row| row.unwrap_or_default().split(' ').next())
        .flat_map(str::chars)
        .collect();
    let mut tally = Tally::new();
    for (&proof, &mark) in Proof::ALL.iter().zip(&marks) {
        // A check not measured has a mark of its own (TASKS item 278), and one not checked the same (TASKS item 288):
        // the first page is drawn alike for both.
        if alpha_page::UNMEASURED_MARK.starts_with(mark) {
            tally.record_unmeasured(proof);
        } else {
            tally.record(proof, mark == '.');
        }
    }
    same_rows(
        shown,
        &rows(|page| alpha_page::write_first(page, tally, known))?,
    )?;
    Ok(marks)
}

/// Whether the first page is on the screen with the marks of `ENDED` checks at least, as one of the machines has it
/// that there are. Which machine it is and what the marks say is for [`check_first`], once the verdict is known.
fn shows_first<const ENDED: usize>(image: &screen::Image) -> Result {
    let shown = screen::page_rows(image)?;
    let mut offers = Tally::new();
    offers.record(Proof::SpeculationControls, true);
    let machines = [
        known(Accel::Tcg, Tally::new()),
        known(Accel::Kvm, Tally::new()),
        known(Accel::Kvm, offers),
    ];
    let [software, kvm, kvm_with_all] = machines.map(|known| marks(&shown, known));
    let others = kvm.or(kvm_with_all).or(marks(&shown, Known::NOTHING));
    let marks = software.or_else(|e| others.map_err(|_| e))?;
    if marks.len() < ENDED {
        return Err(format!("{} checks, and {ENDED} had ended", marks.len()));
    }
    Ok(())
}

/// The first page of a boot whose checks came to `tally` in the end, on a machine that is `known`: how many of them
/// it had, each with the mark of what it came to.
fn check_first(image: &screen::Image, tally: Tally, known: Known) -> Result<usize> {
    let marks = marks(&screen::page_rows(image)?, known)?;
    for (&proof, &mark) in Proof::ALL.iter().zip(&marks) {
        let said = match mark {
            '.' => "passed",
            _ if alpha_page::UNMEASURED_MARK.starts_with(mark) => "was not measured or not checked",
            _ => "failed",
        };
        let verdict = if tally.passed(proof) {
            "passed"
        } else if tally.unmeasured(proof) || tally.unchecked(proof) {
            "was not measured or not checked"
        } else {
            "failed"
        };
        if said != verdict {
            return Err(format!(
                "the page says that the check of {} {said}, and the verdict that it {verdict}",
                proof.name()
            ));
        }
    }
    Ok(marks.len())
}

/// The last page, for the boot's verdict, as one of the machines has it that there are: which one it is, is for
/// [`check_last`].
fn shows_last(image: &screen::Image, serial: &str) -> Result {
    let tally = tally(serial)?;
    check_last(image, tally, known(Accel::Tcg, tally)).or_else(|e| {
        check_last(image, tally, known(Accel::Kvm, tally))
            .or(check_last(image, tally, Known::NOTHING))
            .map_err(|_| e)
    })
}

/// What a whole boot comes to on a machine that has what `boot-test`'s has: a prepared disk, QEMU's own network, and
/// a screen.
pub(crate) const WORKED: Found = Found {
    disk: Disk::Written,
    network_card: true,
    picture: Picture::Worked,
    others: Others::ALL,
    memory: None,
};

/// The last page of a boot whose checks came to `tally` on a machine that is `known` and has what [`WORKED`] says.
fn check_last(image: &screen::Image, tally: Tally, known: Known) -> Result {
    let expected = rows(|page| alpha_page::write_last(page, tally, WORKED, known))?;
    same_rows(&screen::page_rows(image)?, &expected).map_err(|e| format!("the last page: {e}"))
}

/// `image` against the frame, drawn here for its size, and its CRC against the published one.
fn check_picture(image: &screen::Image) -> Result {
    let size = |n: u32| i32::try_from(n).map_err(|e| format!("the picture's size: {e}"));
    let (width, height) = (size(image.width)?, size(image.height)?);
    if (width, height) != (FIRST_FRAME_WIDTH, FIRST_FRAME_HEIGHT) {
        return Err(format!(
            "the picture is {width} by {height}, and the frame's CRC is published for {FIRST_FRAME_WIDTH} by {FIRST_FRAME_HEIGHT}"
        ));
    }
    let mut frame = vec![0u32; image.width as usize * image.height as usize];
    let mut surface = Surface::new(&mut frame, width, height, width).ok_or("no such surface")?;
    first_frame(&mut surface);
    // Every pixel of the frame is opaque, so QEMU's three bytes of one are all there is to it.
    let shown: Vec<u32> = (0..image.height)
        .flat_map(|y| (0..image.width).map(move |x| (x, y)))
        .map(|(x, y)| 0xFF00_0000 | image.pixel(x, y))
        .collect();
    let wrong = || frame.iter().zip(&shown).enumerate();
    if let Some((at, (drawn, shown))) = wrong().find(|(_, (drawn, shown))| drawn != shown) {
        return Err(format!(
            "{} of QEMU's {} pixels are not the frame's; the first, at {}, {}, is {shown:#010x} and not {drawn:#010x}",
            wrong().filter(|(_, (drawn, shown))| drawn != shown).count(),
            frame.len(),
            at % image.width as usize,
            at / image.width as usize,
        ));
    }
    let bytes: Vec<u8> = shown.iter().flat_map(|pixel| pixel.to_le_bytes()).collect();
    let crc = disk::crc32(&bytes);
    if crc != FIRST_FRAME_CRC {
        return Err(format!(
            "the CRC of QEMU's picture is {crc:#010x}, and the frame's published one is {FIRST_FRAME_CRC:#010x}"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// TASKS item 278: the verdict's list of checks not measured, read apart from the failed ones.
    #[test]
    fn the_verdict_names_the_checks_not_measured_apart() {
        let serial = |verdict: &str| format!("before\n{BOOT_VERDICT}{verdict}\nafter\n");
        let total = Proof::ALL.len();
        let both = serial(&format!(
            "degraded: {} of {total} proofs passed; not measured: wait timing; failed: speculation controls",
            total - 2
        ));
        assert_eq!(verdict_unmeasured(&both), ["wait timing"]);
        assert_eq!(
            verdict_failed_beyond(&both, &[]).unwrap(),
            ["speculation controls"]
        );
        let read = tally(&both).unwrap();
        assert!(read.unmeasured(Proof::WaitTiming) && !read.passed(Proof::WaitTiming));
        assert!(!read.passed(Proof::SpeculationControls));
        assert!(!read.unmeasured(Proof::SpeculationControls));
        let passed = Proof::ALL
            .iter()
            .filter(|&&proof| read.passed(proof))
            .count();
        assert_eq!(passed, total - 2);
        let alone = serial(&format!(
            "degraded: {} of {total} proofs passed; not measured: wait timing",
            total - 1
        ));
        assert_eq!(verdict_unmeasured(&alone), ["wait timing"]);
        assert!(verdict_failed_beyond(&alone, &[]).unwrap().is_empty());
        let none = serial("degraded: 85 of 86 proofs passed; failed: speculation controls");
        assert!(verdict_unmeasured(&none).is_empty());
        let wrong = serial("degraded: 85 of 86 proofs passed; not measured: no such check");
        assert!(tally(&wrong).is_err());
    }

    /// TASKS item 288: the verdict's list of checks not checked, read apart from those not measured and those failed.
    #[test]
    fn the_verdict_names_the_checks_not_checked_apart() {
        let serial = |verdict: &str| format!("before\n{BOOT_VERDICT}{verdict}\nafter\n");
        let total = Proof::ALL.len();
        let all = serial(&format!(
            "degraded: {} of {total} proofs passed; not measured: wait timing; not checked: network card; failed: speculation controls",
            total - 3
        ));
        assert_eq!(verdict_unmeasured(&all), ["wait timing"]);
        assert_eq!(verdict_unchecked(&all), ["network card"]);
        assert_eq!(
            verdict_failed_beyond(&all, &[]).unwrap(),
            ["speculation controls"]
        );
        let read = tally(&all).unwrap();
        assert!(read.unchecked(Proof::NetworkCard) && !read.passed(Proof::NetworkCard));
        assert!(!read.unmeasured(Proof::NetworkCard));
        assert!(read.unmeasured(Proof::WaitTiming) && !read.unchecked(Proof::WaitTiming));
        assert!(!read.passed(Proof::SpeculationControls));
        let passed = Proof::ALL
            .iter()
            .filter(|&&proof| read.passed(proof))
            .count();
        assert_eq!(passed, total - 3);
        let alone = serial(&format!(
            "degraded: {} of {total} proofs passed; not checked: network card",
            total - 1
        ));
        assert_eq!(verdict_unchecked(&alone), ["network card"]);
        assert!(verdict_unmeasured(&alone).is_empty());
        assert!(verdict_failed_beyond(&alone, &[]).unwrap().is_empty());
        assert!(!tally(&alone).unwrap().passed(Proof::NetworkCard));
        let none = serial("degraded: 85 of 86 proofs passed; not measured: wait timing");
        assert!(verdict_unchecked(&none).is_empty());
        let wrong = serial("degraded: 85 of 86 proofs passed; not checked: no such check");
        assert!(tally(&wrong).is_err());
    }

    /// A screen dump of `width` by `height` pixels, each of `colour`.
    fn dump(width: u32, height: u32, mut colour: impl FnMut(u32, u32) -> u32) -> screen::Image {
        let mut ppm = format!("P6\n{width} {height}\n255\n").into_bytes();
        for (y, x) in (0..height).flat_map(|y| (0..width).map(move |x| (y, x))) {
            ppm.extend_from_slice(&colour(x, y).to_be_bytes()[1..]);
        }
        screen::parse_ppm(&ppm).unwrap()
    }

    /// The frame at its published size.
    fn frame() -> Vec<u32> {
        let mut frame = vec![0; (FIRST_FRAME_WIDTH * FIRST_FRAME_HEIGHT) as usize];
        let (width, height) = (FIRST_FRAME_WIDTH, FIRST_FRAME_HEIGHT);
        first_frame(&mut Surface::new(&mut frame, width, height, width).unwrap());
        frame
    }

    const SIZE: (u32, u32) = (FIRST_FRAME_WIDTH as u32, FIRST_FRAME_HEIGHT as u32);

    #[test]
    fn the_frame_passes_and_one_wrong_pixel_does_not() {
        let frame = frame();
        let at = |x: u32, y: u32| frame[(y * SIZE.0 + x) as usize];
        assert_eq!(check_picture(&dump(SIZE.0, SIZE.1, at)), Ok(()));
        let last = dump(SIZE.0, SIZE.1, |x, y| {
            at(x, y) ^ u32::from((x, y) == (SIZE.0 - 1, SIZE.1 - 1))
        });
        let problem = check_picture(&last).unwrap_err();
        assert!(problem.starts_with("1 of QEMU's "), "{problem}");
        assert!(problem.contains("at 1279, 799, is "), "{problem}");
    }

    #[test]
    fn a_screen_without_its_last_line_or_with_its_colours_reversed_fails() {
        let frame = frame();
        let at = |x: u32, y: u32| frame[(y * SIZE.0 + x) as usize];
        let short = dump(
            SIZE.0,
            SIZE.1,
            |x, y| {
                if y == SIZE.1 - 1 { 0 } else { at(x, y) }
            },
        );
        assert!(check_picture(&short).is_err());
        let reversed = dump(SIZE.0, SIZE.1, |x, y| at(x, y).swap_bytes() >> 8);
        assert!(check_picture(&reversed).is_err());
        // Another size than the published one is no frame to judge.
        assert!(check_picture(&dump(64, 48, |_, _| 0)).is_err());
    }

    #[test]
    fn the_boot_is_the_kernels_with_the_picture_before_its_last_line() {
        let settings = Settings::default();
        let (alpha, kernel) = (scenario(&settings), boot_scenario(&settings));
        let n = kernel.markers.len();
        assert_eq!(alpha.markers.len(), n + 4);
        assert_eq!(alpha.markers[..n - 1], kernel.markers[..n - 1]);
        assert_eq!(alpha.markers.last(), kernel.markers.last());
        assert!(alpha.markers[n - 1].starts_with(STAYS));
        assert_eq!(alpha.markers[n + 2], alpha_page::RECORDED);
        let looks = alpha
            .picture
            .expect("the alpha's screen is not the console's");
        assert_eq!(looks.during.last().map(|(line, _)| *line), Some(STAYS));
        // Each of the lines is one the boot must say, and they come in this order.
        let mut markers = alpha.markers.iter();
        for (line, _) in looks.during {
            assert!(markers.any(|m| m.starts_with(line)), "{line}");
        }
    }

    /// The screen with what `write` writes, drawn by the kernel's own code at QEMU's size.
    fn page(write: impl FnOnce(&mut Page) -> std::fmt::Result) -> Vec<u32> {
        let (width, height) = SIZE;
        let display = intuence_boot_info::Framebuffer {
            base: 0x1000,
            size: u64::from(width) * 4 * u64::from(height),
            virtual_base: 0,
            width,
            height,
            stride: width * 4,
            red_mask: 0x00FF_0000,
            green_mask: 0x0000_FF00,
            blue_mask: 0x0000_00FF,
        };
        struct Pixels(Vec<u32>);
        impl framekernel::fbconsole::PixelSink for Pixels {
            fn write32(&mut self, offset: usize, value: u32) {
                self.0[offset / 4] = value;
            }
        }
        let mut pixels = Pixels(vec![0; (width * height) as usize]);
        let screen = framekernel::fbconsole::Screen::new(&display).unwrap();
        let screen = screen.for_page(80, 25).unwrap();
        assert!(screen.blank(&mut pixels, 256, &mut || true));
        let mut page = Page::new();
        write(&mut page).unwrap();
        for (row, cells) in (0..).zip(page.cells()) {
            for (column, &byte) in (0..).zip(cells) {
                assert!(screen.put(&mut pixels, (column, row), byte, 256, &mut || true));
            }
        }
        pixels.0
    }

    fn image(pixels: &[u32]) -> screen::Image {
        dump(SIZE.0, SIZE.1, |x, y| pixels[(y * SIZE.0 + x) as usize])
    }

    /// A boot that has come to its check number `ended`, the speculation controls having failed.
    fn until(ended: usize) -> Tally {
        let mut tally = Tally::new();
        for &proof in &Proof::ALL[..ended] {
            tally.record(proof, proof != Proof::SpeculationControls);
        }
        tally
    }

    #[test]
    fn the_first_page_is_read_back_with_the_checks_it_had() {
        let whole = until(Proof::ALL.len());
        let software = known(Accel::Tcg, whole);
        for ended in [0, 1, 20, 60, Proof::ALL.len()] {
            let image = image(&page(|p| {
                alpha_page::write_first(p, until(ended), software)
            }));
            assert_eq!(check_first(&image, whole, software), Ok(ended));
            assert_eq!(shows_first::<20>(&image).is_ok(), ended >= 20, "{ended}");
        }
    }

    /// A note that is missing, or beside another row, is another machine's page: each machine there is has its own.
    #[test]
    fn the_first_page_has_the_notes_of_its_machine() {
        let whole = until(Proof::ALL.len());
        let mut all = Tally::new();
        for &proof in Proof::ALL {
            all.record(proof, true);
        }
        let machines = [
            known(Accel::Tcg, whole),
            known(Accel::Kvm, whole),
            known(Accel::Kvm, all),
            Known::NOTHING,
        ];
        for (at, shown) in machines.into_iter().enumerate() {
            let image = image(&page(|p| alpha_page::write_first(p, until(40), shown)));
            for (other, known) in machines.into_iter().enumerate() {
                let judged = check_first(&image, whole, known);
                assert_eq!(judged.is_ok(), at == other, "{at}, {other}: {judged:?}");
            }
            // While the boot goes on, any machine's will do.
            assert_eq!(shows_first::<40>(&image), Ok(()));
        }
    }

    fn machine_of(settings: &Settings) -> Vec<Argument> {
        super::machine(settings).unwrap()
    }

    #[test]
    fn under_a_nameless_hypervisor_the_last_page_asks_for_a_report() {
        let kvm = Settings {
            accel: Accel::Kvm,
            ..Settings::default()
        };
        for (machine, cpu) in [
            (Settings::default(), "max,tcg-cpuid=off"),
            (kvm, "host,kvm=off"),
        ] {
            let package = machine.of_the_package();
            assert!(!is_unnamed(&package));
            assert_eq!(unnamed(&package).cpu, cpu);
            assert!(is_unnamed(&unnamed(&package)));
            // QEMU is given that processor, and with it the rest of the package's own machine.
            let (plain, nameless) = (machine_of(&package), machine_of(&unnamed(&package)));
            let differ: Vec<_> = plain
                .iter()
                .zip(&nameless)
                .filter(|(a, b)| a != b)
                .collect();
            assert_eq!(differ, [(&package.cpu.as_str().into(), &cpu.into())]);
            assert_eq!(plain.len(), nameless.len());
            let another = Settings {
                cpu: "qemu64,tcg-cpuid=off".into(),
                ..package
            };
            assert!(super::machine(&another).is_err());
        }
        let whole = until(Proof::ALL.len());
        let on = |known| rows(|p| alpha_page::write_last(p, whole, WORKED, known)).unwrap();
        let (unknown, software) = (on(Known::NOTHING), on(known(Accel::Tcg, whole)));
        assert_eq!(asks_for_a_report(&unknown), Ok(()));
        let problem = asks_for_a_report(&software).unwrap_err();
        assert!(problem.contains("expected here"), "{problem}");
        // Neither word is enough: a page that asks for nothing, and one that also calls the failure expected.
        assert!(asks_for_a_report(&unknown[4..]).is_err());
        let both = [unknown, vec!["  (expected here)".into()]].concat();
        assert!(asks_for_a_report(&both).is_err());
    }

    #[test]
    fn the_record_must_have_the_last_pages_result() {
        let serial = |failed: &str, results: &[&str]| {
            let verdict = format!(
                "intuence-kernel: boot verdict: degraded: some of {} proofs passed; failed: {failed}\n",
                Proof::ALL.len()
            );
            results.iter().fold(verdict, |log, result| {
                log + alpha_page::RECORDED + result + "\n"
            })
        };
        let (total, both) = (Proof::ALL.len(), "remapped I/O APIC, speculation controls");
        let one = format!(
            "{} of {total} checks passed. 1 FAILED, as expected here.",
            total - 1
        );
        let two = format!(
            "{} of {total} checks passed. 2 FAILED, as expected here.",
            total - 2
        );
        let report = format!(
            "{} of {total} checks passed. 1 FAILED. Please report it.",
            total - 1
        );
        assert_eq!(
            result(&serial("speculation controls", &[]), Accel::Tcg, WORKED),
            Ok(one.clone())
        );
        assert_eq!(
            result(&serial(both, &[]), Accel::Kvm, WORKED),
            Ok(two.clone())
        );
        // With the software processor the filter's check does not fail.
        assert_ne!(result(&serial(both, &[]), Accel::Tcg, WORKED), Ok(two));
        let page = [String::new(), format!("  RESULT: {one}"), "  Disk".into()];
        let log = |results: &[&str]| serial("speculation controls", results);
        assert_eq!(same_result(&log(&[&one]), &page), Ok(()));
        assert!(same_result(&log(&[&report]), &page).is_err());
        assert!(same_result(&log(&[]), &page).is_err());
        assert!(same_result(&log(&[&one, &one]), &page).is_err());
        let with_parts = log(&[&one]) + alpha_page::RECORDED_PARTS + "disk\n";
        assert!(same_result(&with_parts, &page).is_err());
        assert!(same_result(&log(&[&one]), &page[..1]).is_err());
    }

    #[test]
    fn a_first_page_that_is_not_the_boots_fails() {
        let whole = until(Proof::ALL.len());
        let software = known(Accel::Tcg, whole);
        let judged = |pixels: &[u32]| check_first(&image(pixels), whole, software);
        let good = page(|p| alpha_page::write_first(p, until(40), software));
        assert_eq!(judged(&good), Ok(40));
        // One pixel of a letter, one beside the page's letters, and the console's bar.
        for at in [40 * 1280 + 60, 799 * 1280 + 1279] {
            let mut pixels = good.clone();
            pixels[at] ^= 1;
            assert!(judged(&pixels).is_err(), "{at}");
        }
        // A check that passed and is shown as failed, and the other way round.
        let of = |failed: &[Proof]| {
            let mut tally = Tally::new();
            for &proof in &Proof::ALL[..40] {
                tally.record(proof, !failed.contains(&proof));
            }
            page(|p| alpha_page::write_first(p, tally, software))
        };
        for failed in [&[Proof::Heap, Proof::SpeculationControls][..], &[]] {
            let problem = judged(&of(failed)).unwrap_err();
            assert!(problem.contains(", and the verdict that it "), "{problem}");
        }
        // A mark left out: of a check whose row goes on, the row is short; of one that failed, the marks after
        // it say the wrong thing.
        for missing in [Proof::FrameAllocator, Proof::SpeculationControls] {
            let mut tally = Tally::new();
            for &proof in Proof::ALL[..40].iter().filter(|&&p| p != missing) {
                tally.record(proof, proof != Proof::SpeculationControls);
            }
            let short = page(|p| alpha_page::write_first(p, tally, software));
            assert!(judged(&short).is_err(), "{missing:?}");
        }
        // A page that is drawn as far as a row's name, or the first of its marks: the row "Programs", of which
        // two checks and more had ended.
        let ground = good[good.len() - 1];
        let shown = rows(|p| alpha_page::write_first(p, until(40), software)).unwrap();
        let row = shown
            .iter()
            .position(|row| row.starts_with("  4 "))
            .unwrap();
        assert!(shown[row].ends_with(".."), "{}", shown[row]);
        for cells in [4, 22, 24] {
            let mut pixels = good.clone();
            for (at, pixel) in pixels.iter_mut().enumerate().skip(row * 32 * 1280) {
                if at % 1280 >= cells * 16 {
                    *pixel = ground;
                }
            }
            assert!(shows_first::<40>(&image(&pixels)).is_err(), "{cells}");
        }
        // The last page, a page without its first limit, and the console's own text.
        let last = page(|p| alpha_page::write_last(p, whole, WORKED, software));
        assert!(judged(&last).is_err());
        assert!(judged(&vec![0x000B_111A; good.len()]).is_err());
    }

    #[test]
    fn the_last_page_must_say_what_the_verdict_says() {
        let verdict = |failed: &str| {
            format!(
                "intuence-kernel: boot verdict: degraded: some of {} proofs passed; failed: {failed}\n",
                Proof::ALL.len()
            )
        };
        let shown_on =
            |tally, found, known| image(&page(|p| alpha_page::write_last(p, tally, found, known)));
        let software = known(Accel::Tcg, until(Proof::ALL.len()));
        let shown = |tally, found| shown_on(tally, found, software);
        let whole = until(Proof::ALL.len());
        let image = shown(whole, WORKED);
        assert_eq!(shows_last(&image, &verdict("speculation controls")), Ok(()));
        // Another verdict, one that names no check, and none at all.
        assert!(shows_last(&image, &verdict("speculation controls, NVMe (no storage)")).is_err());
        assert!(shows_last(&image, &verdict("gremlins")).is_err());
        assert!(shows_last(&image, "").is_err());
        // Another page for the same verdict: the row is named. Without its disk nothing is expected.
        let no_disk = Found {
            disk: Disk::None,
            ..WORKED
        };
        let problem = shows_last(&shown(whole, no_disk), &verdict("speculation controls"));
        let problem = problem.unwrap_err();
        let total = Proof::ALL.len();
        for (page, result) in [
            ("on the screen: ", "1 FAILED. Please report it."),
            ("expected:      ", "1 FAILED, as expected here."),
        ] {
            let passed = total - 1;
            let row = format!("{page}Some(\"  RESULT: {passed} of {total} checks passed. {result}");
            assert!(problem.contains(&row), "{problem}");
        }
        // Another machine's page, and one that does not know the machine: each names the failure in its own words.
        let kvm = known(Accel::Kvm, whole);
        let (on_kvm, unknown) = (
            shown_on(whole, WORKED, kvm),
            shown_on(whole, WORKED, Known::NOTHING),
        );
        assert_eq!(check_last(&image, whole, software), Ok(()));
        assert_eq!(check_last(&on_kvm, whole, kvm), Ok(()));
        for (page, machine) in [
            (&image, kvm),
            (&on_kvm, software),
            (&unknown, software),
            (&unknown, kvm),
        ] {
            assert!(check_last(page, whole, machine).is_err());
        }
        let verdict = verdict("speculation controls");
        for page in [&image, &on_kvm, &unknown] {
            assert_eq!(shows_last(page, &verdict), Ok(()));
        }
    }

    #[test]
    fn the_refused_boot_ends_at_the_loaders_refusal() {
        for (_, named) in REFUSED_PROCESSORS {
            let refused = refused(&Settings::default(), named);
            assert!(refused.picture.is_none());
            assert_eq!(
                refused.markers,
                [
                    LOADER_REFUSES.to_string(),
                    format!(" {named}"),
                    "; the kernel is not started".to_string()
                ]
            );
            for failure in [
                "intuence-boot: panic:",
                "intuence-boot: read ",
                "intuence-boot: exiting boot services",
                "intuence-kernel: ",
            ] {
                assert!(refused.failures.contains(&failure), "{failure}");
            }
        }
        let refusal =
            format!("{LOADER_REFUSES} AVX2; the kernel is not started\nBdsDxe: failed to start\n");
        assert_eq!(refused_before_the_kernel(&refusal), Ok(()));
        assert!(refused_before_the_kernel("BdsDxe: failed to start\n").is_err());
        for after in [
            "intuence-boot: read \\EFI\\INTUENCE\\KERNEL.VNBF (1 bytes)\n",
            "intuence-kernel: anything\n",
        ] {
            assert!(refused_before_the_kernel(&format!("{refusal}{after}")).is_err());
        }
    }
}
