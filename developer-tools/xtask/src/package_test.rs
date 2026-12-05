//! `cargo xtask package-test`: the package is built, unpacked as a tester's system unpacks it, and
//! started by its own start file, with nothing else of this repository (TASKS item 253, P3).
//!
//! **What must hold of a start.** The start file says that the system finished, with the result
//! the kernel's log has. The log is the one the boot tests ask of the alpha's kernel on this
//! machine ([`crate::alpha::scenario`], which `boot-alpha` boots), and the test disk was written
//! where the boot tests allow it alone. The five results of the network are in it, so they hold
//! with the guest cut off from this computer and the internet (owner item 460, its first
//! condition). While it runs, neither the start file nor QEMU has a network port of this computer
//! open. Afterwards every file of the package is as it was, and beside them are only the folder
//! `run` and the records.
//!
//! **And of the starts that must not work:** one beside another, one that a signal ends, one with
//! a changed file, and one whose changed kernel has its number in the manifest too, which the
//! loader refuses.
//!
//! **And of one whose machine lacks parts:** it has no test disk, no IOMMU and one processor. No other
//! check fails there than with them, and the result must ask for a report and name all three all the
//! same, with nothing said beside it of a busy computer.
//!
//! **Another QEMU than the package is tested with** may show the kernel another machine. There the
//! log is held to less ([`needed`]): the kernel's own verdict, the network, the program's picture
//! and the last line.
//!
//! The start file is this repository's product and this is its test, as `boot-test` is the
//! kernel's: no tool of the build does its work through another one (ADR-0011 Amendment 4).
//!
//! **It shows no window.** A person does that, and the package's own look at the screen is
//! `boot-alpha`'s.

use std::fs::{self, File, OpenOptions};
use std::path::PathBuf;
use std::process::{ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use alpha_package::contents::{LOG, LOG_BEFORE, RUN_FOLDER};
use alpha_package::launcher::{TESTED, X2APIC_SINCE};
use alpha_package::manifest;
use framekernel::alpha_page::{self, Disk, Found, Others, RECORDED_PARTS};

use crate::package::{self, Package};
use crate::process_tree::{self, Running};
use crate::settings::Settings;
use crate::{
    Accel, BOOT_VERDICT, Completed, HALT_LINE, IOAPIC_FAILED, LATE_TIMER, RTC_BASE_MARKER, Result,
    Scenario, alpha, check_kernel_lines, disk, first_program, is_pin_limit, package_lines,
    read_file, serial, serial_line, stack_window_lines, swap_marker, system, target_dir, turns,
    verdict_failed_beyond, verdict_so_far,
};

/// Where the package is unpacked: a name with what a careless script stumbles over.
const FOLDER: &str = "Für Tester, neu";

/// What the start file says where the record has [`LATE_TIMER`] and the result is a good one ([`alpha_page::is_good`]).
const SLOW: &str =
    "  Your computer was probably busy or slow, so some checks took longer. That is no fault.\n";

/// Words that tell a person that nothing is wrong. A start whose result is no good one says none of them, on neither
/// screen (the Founder session, 2026-12-04): a person who reads one of them reports nothing.
const CALMING: [&str; 14] = [
    "busy", "expected", "fault", "fine", "harmless", "ignore", "normal", "normally", "okay",
    "problem", "usual", "usually", "worry", "wrong",
];

/// What `start.sh` says first to a full screen without a window.
const NOT_BOTH: &str =
    "\nPlease leave one out: --full-screen fills the screen, and --headless has no window.\n";
/// What `start.cmd` says first to any full screen.
const NOT_HERE: &str =
    "Please start this without --full-screen, which has been tried only on a Mac.\n";

/// How the kernel's line about the time begins.
const WALL_CLOCK: &str = "origin-kernel: wall clock: ";

/// How the lines of the network's five results begin, in their order.
const NETWORK: [&str; 5] = [
    "origin-kernel: virtio-net: 52:54:00:aa:bb:cc, ",
    "origin-kernel: virtio-net TX: ",
    "origin-kernel: virtio-net ping: ",
    "origin-kernel: virtio-net TFTP: ",
    "origin-kernel: virtio-net initramfs: ",
];

/// The parts that [`with_less`] takes away, by their names in the record.
const MISSING: &str = "disk, device protection, second processor";

/// The check that fails on every machine of QEMU's (decision item 154).
const QEMU_LACKS: &str = "speculation controls";

/// The check that fails at every start under KVM too, by two lines of its own (ADR-0013's table;
/// [`is_pin_limit`]).
const KVM_LACKS: &str = "remapped I/O APIC";

/// The looks at a start's network ports there must be at least, with QEMU running.
const LOOKS: usize = 3;

/// How long what is left of a start may have its file open after that start was ended by force.
const FREE_WITHIN: Duration = Duration::from_secs(10);

/// `cargo xtask package-test`.
pub(crate) fn run(settings: &Settings) -> Result {
    settings.refuse_machine("package-test")?;
    let package = package::build()?;
    let work = target_dir().join("package").join(FOLDER);
    if work.exists() {
        fs::remove_dir_all(&work).map_err(|e| format!("{}: {e}", work.display()))?;
    }
    fs::create_dir_all(&work).map_err(|e| format!("{}: {e}", work.display()))?;
    system::unpack(&package.path, &work)?;
    let tester = Tester {
        folder: work.join(&package.name),
        said: work.join("said.txt"),
        package: &package,
        settings,
    };
    tester.unchanged(&[])?;
    package_lines::run(&package, &work).map_err(|e| format!("package-test: {e}"))?;
    tester.run().map_err(|e| format!("package-test: {e}"))
}

/// The package as a tester has it, and what they do with it.
struct Tester<'a> {
    folder: PathBuf,
    /// Where the start file's own words go.
    said: PathBuf,
    package: &'a Package,
    settings: &'a Settings,
}

impl Tester<'_> {
    fn run(&self) -> Result {
        let first = self.finishes(&[])?;
        if self.settings.accel == Accel::Kvm && first.accel != Accel::Kvm {
            return Err("KVM was asked for, and the start file took the software processor".into());
        }
        self.unchanged(&[LOG])?;
        let mut last = first.log;
        if first.accel == Accel::Kvm {
            if first.version == TESTED {
                last = self.finishes(&["--software"])?.log;
                self.unchanged(&[LOG, LOG_BEFORE])?;
            } else if too_old(&first.version) {
                self.refuses_an_old_software_processor(&first.version)?;
            } else {
                println!(
                    "xtask: package-test: not run: QEMU {} with its software processor",
                    first.version
                );
            }
        }
        self.is_stopped(&last)?;
        self.unchanged(&[LOG, LOG_BEFORE])?;
        self.asks_for_a_report_where_parts_are_missing()?;
        self.unchanged(&[LOG, LOG_BEFORE])?;
        self.refuses_a_full_screen()?;
        self.unchanged(&[LOG, LOG_BEFORE])?;
        self.refuses_a_changed_file()?;
        println!(
            "xtask: package-test passed: the package was unpacked and started by its own start file, with QEMU {}; it finished with the kernel's result; no network port was open on this computer; its files are as they were; a second start beside the first was refused; without its test disk, its IOMMU and its second processor it asked for a report; and a changed kernel was refused twice, by the start file and by the loader",
            first.version
        );
        Ok(())
    }

    /// Starts the package, with no window.
    fn start(&self, options: &[&str]) -> Result<Start> {
        // Never an earlier start's record.
        let record = self.folder.join(LOG);
        let words = File::create(&self.said).map_err(|e| format!("the start's words: {e}"))?;
        let errors = words
            .try_clone()
            .map_err(|e| format!("the start's words: {e}"))?;
        let (mut command, shown) = system::opened(&self.folder);
        let child = command
            .arg("--headless")
            .args(options)
            .stdin(Stdio::null())
            .stdout(words)
            .stderr(errors)
            .spawn()
            .map_err(|e| format!("cannot start the package: {e}"))?;
        Ok(Start {
            pid: child.id(),
            running: Some(Running::new(child, shown)),
            over: None,
            said: self.said.clone(),
            record,
            began: Instant::now(),
            since: turns::now(),
            until: self.settings.boot_timeout(),
            qemus: Vec::new(),
        })
    }

    /// One start that must finish, judged as the file's description says.
    fn finishes(&self, options: &[&str]) -> Result<Finished> {
        println!(
            "xtask: package-test: starting the package{}{}",
            if options.is_empty() { "" } else { " with " },
            options.join(" ")
        );
        let mut start = self.start(options)?;
        let mut looks = 0;
        let ended = loop {
            if let Some(status) = start.ended()? {
                break status;
            }
            let judged = start.look().and_then(|qemu| {
                looks += usize::from(qemu);
                match self.judge(&start)? {
                    Some((_, Some(Err(e)))) => Err(e),
                    _ => start.in_time(),
                }
            });
            if let Err(e) = judged {
                return Err(start.failed(e));
            }
            thread::sleep(Duration::from_secs(1));
        };
        if let Err(e) = start.left_nothing("it ended") {
            return Err(start.failed(e));
        }
        let whole = self.whole(&start, ended).and_then(|finished| {
            if looks < LOOKS {
                return Err(format!(
                    "QEMU's network ports were looked at {looks} times, and not {LOOKS}"
                ));
            }
            Ok(finished)
        });
        match whole {
            Ok(finished) => {
                println!(
                    "xtask: package-test: it finished in {:.1} s, with QEMU {} and {}; no network port of this computer was open at any of {looks} looks; the network's results:",
                    start.began.elapsed().as_secs_f64(),
                    finished.version,
                    match finished.accel {
                        Accel::Tcg => "its software processor",
                        Accel::Kvm => "this computer's processor, through KVM",
                    }
                );
                for line in NETWORK
                    .iter()
                    .filter_map(|begins| line(&finished.log, begins))
                {
                    println!("  | {line}");
                }
                Ok(finished)
            }
            Err(e) => Err(start.failed(e)),
        }
    }

    /// What `start` has come to, once the start file has said which QEMU and processor it took.
    fn judge(&self, start: &Start) -> Result<Option<(Chosen, Option<Result>)>> {
        let Some(chosen) = chosen(&start.words()) else {
            return Ok(None);
        };
        let text = start.log();
        let scenario = scenario(&self.machine(&chosen), &chosen.version);
        let complete = text
            .get(..text.rfind('\n').map_or(0, |i| i + 1))
            .unwrap_or("");
        let markers: Vec<&str> = scenario.markers.iter().map(String::as_str).collect();
        let judged = chosen.accel.judged(complete);
        let verdict = verdict_so_far(&judged, &text, &scenario.failures, &markers);
        Ok(Some((chosen, verdict)))
    }

    fn machine(&self, chosen: &Chosen) -> Settings {
        Settings {
            accel: chosen.accel,
            ..self.settings.clone()
        }
        .of_the_package()
    }

    /// A start that has ended by itself, judged whole.
    fn whole(&self, start: &Start, status: ExitStatus) -> Result<Finished> {
        let words = start.words();
        if !status.success() {
            return Err(format!("the start file ended with {status}"));
        }
        let (chosen, verdict) = self
            .judge(start)?
            .ok_or("the start file did not say which QEMU and processor it took")?;
        let log = start.log();
        let scenario = scenario(&self.machine(&chosen), &chosen.version);
        verdict.unwrap_or_else(|| {
            let markers: Vec<&str> = scenario.markers.iter().map(String::as_str).collect();
            let missing = serial::first_missing(&log, &markers).unwrap_or("(none)");
            Err(format!("first missing marker {missing:?}"))
        })?;
        if let Some(line) = stack_window_lines(&log).first() {
            return Err(format!(
                "the log names an address of a kernel stack: {line:?}"
            ));
        }
        if let Some(line) = serial_line(&log) {
            return Err(format!(
                "a kernel line holds the disk's serial number: {line:?}"
            ));
        }
        let failed = failed_beyond(&log, chosen.accel)?;
        if !failed.is_empty() {
            return Err(format!("these checks failed: {}", failed.join(", ")));
        }
        if chosen.version == TESTED {
            let done = Completed {
                serial: log.clone(),
                screen: None,
                pictures: Vec::new(),
                com1: None,
                exited: false,
                quiet_before_exit: None,
            };
            // The lines of the program that the package leaves out, held to their empty form.
            check_kernel_lines(&done, &self.machine(&chosen))?;
            first_program::check_none_listed(&log, &log)?;
        } else {
            println!(
                "xtask: package-test: QEMU {} is not {TESTED}, so the kernel's log was held to its verdict, the network's results, the program's picture and the last line alone",
                chosen.version
            );
        }
        right_time(&log, start.since, turns::now())?;
        let after = read_file(&self.folder.join(RUN_FOLDER).join("test-disk.img"))?;
        disk::check_writes(disk::Variant::Marked, &after, true)?;
        tells(&words, &log, chosen.accel, alpha::WORKED)?;
        Ok(Finished {
            log,
            accel: chosen.accel,
            version: chosen.version,
        })
    }

    /// A start that is running: another beside it is refused and leaves it alone, the record
    /// before it is kept, and a signal ends both the start file and QEMU.
    fn is_stopped(&self, before: &str) -> Result {
        let mut start = self.start(&[])?;
        let stopped = self.stops(&mut start, before);
        stopped.map_err(|e| start.failed(e))
    }

    fn stops(&self, start: &mut Start, before: &str) -> Result {
        start.says("origin-boot: ")?;
        if serial::clean(&read_file(&self.folder.join(LOG_BEFORE))?) != before {
            return Err(format!(
                "{LOG_BEFORE} is not the record of the start before"
            ));
        }
        let (mut second, _) = system::typed(&self.folder);
        let second = second
            .arg("--headless")
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("cannot start the package again: {e}"))?;
        let said = String::from_utf8_lossy(&second.stdout);
        if second.status.code() != Some(1) || !said.contains("It is already running") {
            return Err(format!(
                "a second start was not refused: {}: {said}",
                second.status
            ));
        }
        if start.ended()?.is_some() || !start.look()? {
            return Err("the second start ended the first".into());
        }
        if !start.stop()? {
            println!(
                "xtask: package-test: a second start beside a running one was refused; not run: ending a start, since this system sends a start file no signal"
            );
            return Ok(());
        }
        if !start.words().contains("\nStopped.\n") {
            return Err("the start file did not say that it was stopped".into());
        }
        println!(
            "xtask: package-test: a second start beside a running one was refused, and a signal ended both the start file and QEMU"
        );
        Ok(())
    }

    /// With `version`, whose software processor the kernel cannot use, the start file says so and
    /// starts nothing.
    fn refuses_an_old_software_processor(&self, version: &str) -> Result {
        let (mut start, shown) = system::typed(&self.folder);
        let output = start
            .args(["--headless", "--software"])
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("cannot run {shown}: {e}"))?;
        let said = String::from_utf8_lossy(&output.stdout);
        if output.status.code() != Some(1) || !said.contains("no x2APIC") || chosen(&said).is_some()
        {
            return Err(format!(
                "QEMU {version}'s software processor was not refused: {}: {said}",
                output.status
            ));
        }
        println!(
            "xtask: package-test: QEMU {version}'s software processor was refused, and the start file said why"
        );
        Ok(())
    }

    /// The machine without three of the parts that the package's always has. The start file is for this one start what
    /// [`with_less`] makes of it, with its number in the manifest.
    fn asks_for_a_report_where_parts_are_missing(&self) -> Result {
        let path = self.folder.join(if cfg!(windows) {
            "start.cmd"
        } else {
            "start.sh"
        });
        let write =
            |bytes: &[u8]| fs::write(&path, bytes).map_err(|e| format!("{}: {e}", path.display()));
        let whole = read_file(&path)?;
        let changed = with_less(&String::from_utf8_lossy(&whole))?.into_bytes();
        write(&changed)?;
        self.renumber(&whole, &changed)?;

        let mut start = self.start(&[])?;
        let judged = start.ends().and_then(|status| {
            if !status.success() {
                return Err(format!("the start file ended with {status}"));
            }
            let (words, log) = (start.words(), start.log());
            let accel = chosen(&words)
                .ok_or("the start file did not say which processor it took")?
                .accel;
            let failed = failed_beyond(&log, accel)?;
            if !failed.is_empty() {
                return Err(format!("these checks failed: {}", failed.join(", ")));
            }
            let parts = line(&log, RECORDED_PARTS).and_then(|l| l.strip_prefix(RECORDED_PARTS));
            if parts != Some(MISSING) {
                return Err(format!("the parts that did not work are {parts:?}"));
            }
            let less = Found {
                disk: Disk::None,
                others: Others {
                    protection: false,
                    second_processor: false,
                    ..Others::ALL
                },
                ..alpha::WORKED
            };
            tells(&words, &log, accel, less)?;
            let result = alpha::recorded(&log)?;
            if !result.ends_with(alpha_page::REPORT) {
                return Err(format!("the result asks for no report: {result:?}"));
            }
            println!("xtask: package-test: without {MISSING}: {result}");
            Ok(())
        });
        judged.map_err(|e| start.failed(format!("without {MISSING}: {e}")))?;
        write(&whole)?;
        self.renumber(&changed, &whole)
    }

    /// Gives a file of the package that was `old` and is `new` its new number in the manifest.
    fn renumber(&self, old: &[u8], new: &[u8]) -> Result {
        let path = self.folder.join(manifest::NAME);
        let list = String::from_utf8(read_file(&path)?).map_err(|e| e.to_string())?;
        let number = manifest::sha256(old);
        if list.matches(&number).count() != 1 {
            return Err(format!(
                "{} does not have the file once: {number}",
                manifest::NAME
            ));
        }
        let list = list.replace(&number, &manifest::sha256(new));
        fs::write(&path, list).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// A full screen that this computer cannot have, or not together with `--headless`: refused before anything is
    /// started, with the records as they were. None of these is one that a Mac would fill its screen for.
    fn refuses_a_full_screen(&self) -> Result {
        let records = || [LOG, LOG_BEFORE].map(|name| fs::read(self.folder.join(name)).ok());
        let before = records();
        let mut tried = vec![
            vec!["--full-screen", "--headless"],
            vec!["--headless", "--full-screen"],
        ];
        if cfg!(windows) {
            tried.push(vec!["--full-screen"]);
        }
        for options in tried {
            let (mut start, shown) = system::typed(&self.folder);
            let output = start
                .args(&options)
                .stdin(Stdio::null())
                .output()
                .map_err(|e| format!("cannot run {shown}: {e}"))?;
            let said = String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n");
            if output.status.code() != Some(1)
                || !said.starts_with(if cfg!(windows) { NOT_HERE } else { NOT_BOTH })
                || said.contains("Usage:")
                || chosen(&said).is_some()
                || records() != before
            {
                return Err(format!(
                    "{options:?} was not refused as it must be: {}: {said}",
                    output.status
                ));
            }
        }
        println!(
            "xtask: package-test: a full screen was refused where there can be none, and nothing was started"
        );
        Ok(())
    }

    /// The kernel with one byte changed: refused by the start file, and, once the manifest has the
    /// changed file's number, by the loader.
    fn refuses_a_changed_file(&self) -> Result {
        const KERNEL: &str = "boot/EFI/ORIGIN/KERNEL.ONBF";
        let path = self.folder.join(KERNEL);
        let whole = read_file(&path)?;
        let mut kernel = whole.clone();
        let middle = kernel.len() / 2;
        *kernel.get_mut(middle).ok_or("the kernel is empty")? ^= 1;
        fs::write(&path, &kernel).map_err(|e| format!("{}: {e}", path.display()))?;

        let mut start = self.start(&[])?;
        let refused = start.ends().and_then(|status| {
            let words = start.words();
            if status.code() == Some(1) && words.contains(KERNEL) && chosen(&words).is_none() {
                return Ok(());
            }
            Err(format!("a changed kernel was started: {status}"))
        });
        refused.map_err(|e| start.failed(e))?;

        self.renumber(&whole, &kernel)?;
        let mut start = self.start(&[])?;
        let refused = start
            .says("origin-boot: kernel rejected")
            .and_then(|()| start.stop())
            .and_then(|_| {
                let judged = self.judge(&start)?.and_then(|(_, verdict)| verdict);
                if start.words().contains("Its result:") || !matches!(judged, Some(Err(_))) {
                    return Err("a start whose kernel the loader refused counted as one".into());
                }
                Ok(())
            });
        refused.map_err(|e| start.failed(e))?;
        println!(
            "xtask: package-test: a kernel with one byte changed was refused by the start file, and by the loader once the manifest had its number"
        );
        Ok(())
    }

    /// Whether the package's files are as they were put in, with nothing beside them but the
    /// folder `run` and `records`.
    fn unchanged(&self, records: &[&str]) -> Result {
        self.package.is_in(&self.folder, records)
    }
}

/// A start of the package that was made.
struct Start {
    pid: u32,
    /// Until it has ended. Afterwards its number is no longer its own, and nothing may act on it.
    running: Option<Running>,
    over: Option<ExitStatus>,
    said: PathBuf,
    record: PathBuf,
    began: Instant,
    /// When, in seconds since 1970.
    since: u64,
    /// How long it may take.
    until: Duration,
    /// Each QEMU that was seen beneath it: its number and its command line.
    qemus: Vec<(u32, String)>,
}

impl Start {
    /// What the start file has said.
    fn words(&self) -> String {
        fs::read(&self.said).map_or_else(
            |_| String::new(),
            |bytes| String::from_utf8_lossy(&bytes).replace("\r\n", "\n"),
        )
    }

    /// The record, once this start has begun it.
    fn log(&self) -> String {
        // The start file moves the one before away before it says which processor it took.
        if chosen(&self.words()).is_none() {
            return String::new();
        }
        fs::read(&self.record).map_or_else(|_| String::new(), |bytes| serial::clean(&bytes))
    }

    fn in_time(&self) -> Result {
        if self.began.elapsed() < self.until {
            return Ok(());
        }
        Err(format!("it had not ended after {} s", self.until.as_secs()))
    }

    /// How it ended, if it has.
    fn ended(&mut self) -> Result<Option<ExitStatus>> {
        if let Some(running) = &mut self.running {
            self.over = running
                .child()
                .try_wait()
                .map_err(|e| format!("the start file: {e}"))?;
            if self.over.is_some()
                && let Some(running) = self.running.take()
            {
                drop(running.release());
            }
        }
        Ok(self.over)
    }

    /// Waits for its end.
    fn ends(&mut self) -> Result<ExitStatus> {
        loop {
            if let Some(status) = self.ended()? {
                return Ok(status);
            }
            self.in_time()?;
            thread::sleep(Duration::from_millis(100));
        }
    }

    /// Waits for `text` in the record.
    fn says(&mut self, text: &str) -> Result {
        while !self.log().contains(text) {
            if let Some(status) = self.ended()? {
                return Err(format!(
                    "it ended with {status} before the log had {text:?}"
                ));
            }
            self.in_time()?;
            thread::sleep(Duration::from_millis(200));
        }
        Ok(())
    }

    /// Ends it and waits for that: as a person does with `kill`, and then its QEMU must have ended
    /// with it, or with all beneath it where the system has no such signal. Whether it was asked,
    /// and so ended itself.
    fn stop(&mut self) -> Result<bool> {
        self.look()?;
        if !system::end(self.pid)? {
            let running = self.running.take().ok_or("it has ended by itself")?;
            process_tree::stop(&mut running.release())?;
            return self.frees_the_folder().map(|()| false);
        }
        let status = self.ends()?;
        self.left_nothing("a signal ended it")?;
        match status.code() {
            Some(130) => Ok(true),
            _ => Err("the start file did not end as one that was stopped".into()),
        }
    }

    /// Waits until nothing has this start's file open, which the next start from the folder asks
    /// too. A program that the start file began while the tree beneath it was being listed is not
    /// ended with that tree, and the one it uses to count a second lives that long.
    fn frees_the_folder(&self) -> Result {
        let path = self.record.with_file_name(RUN_FOLDER).join("process");
        let ended = Instant::now();
        while let Err(e) = OpenOptions::new().write(true).open(&path) {
            if ended.elapsed() > FREE_WITHIN {
                return Err(format!(
                    "{} cannot be opened {} s after the start was ended: {e}",
                    path.display(),
                    FREE_WITHIN.as_secs()
                ));
            }
            thread::sleep(Duration::from_millis(100));
        }
        Ok(())
    }

    /// Fails if a QEMU that was seen beneath it still runs, now that the start file has ended. That
    /// QEMU is ended first: the fault found here must leave nothing on the computer that finds it.
    fn left_nothing(&mut self, how: &str) -> Result {
        let seen = std::mem::take(&mut self.qemus);
        let pids: Vec<u32> = seen.iter().map(|(pid, _)| *pid).collect();
        // By its command line too, since a number may be another process's by now.
        let mut left = system::commands(&pids)?;
        left.retain(|one| seen.contains(one));
        let Some((_, command)) = left.first() else {
            return Ok(());
        };
        let pids: Vec<u32> = left.iter().map(|(pid, _)| *pid).collect();
        system::signal("KILL", &pids)?;
        Err(format!(
            "{how}, and the start file left this running, which was then killed: {command}"
        ))
    }

    /// Whether QEMU is running. Fails if it or the start file has a network port of this computer
    /// open.
    fn look(&mut self) -> Result<bool> {
        let mut pids = process_tree::beneath(self.pid)?;
        let found = system::commands(&pids)?;
        let mut qemu = false;
        for one in found.into_iter().filter(|(_, command)| is_qemu(command)) {
            qemu = true;
            if !self.qemus.contains(&one) {
                self.qemus.push(one);
            }
        }
        pids.push(self.pid);
        let open = system::open_ports(&pids)?;
        if open.is_empty() {
            return Ok(qemu);
        }
        Err(format!(
            "network ports are open on this computer: {}",
            open.join("; ")
        ))
    }

    /// `error`, with all that was said printed before it. The start itself ends with this value, and
    /// its QEMU with it: one that a start file left behind is ended here.
    fn failed(&mut self, error: String) -> String {
        let error = match self.over.map(|_| self.left_nothing("it ended")) {
            Some(Err(left)) => format!("{error}; and {left}"),
            _ => error,
        };
        let qemu = self.record.with_file_name(RUN_FOLDER).join("qemu-said.txt");
        eprintln!(
            "--- the start file ---\n{}\n--- the record ---\n{}\n--- QEMU ---\n{}",
            self.words(),
            self.log(),
            fs::read_to_string(qemu).unwrap_or_default()
        );
        error
    }
}

/// The boot that a start must be, on `machine` with this version of QEMU.
fn scenario(machine: &Settings, version: &str) -> Scenario {
    let mut scenario = alpha::scenario(machine);
    // The package holds no program file, where every boot test's medium has one (`first_program`).
    first_program::left_out(&mut scenario, machine);
    // The machine has this computer's clock, which `right_time` reads.
    swap_marker(
        &mut scenario,
        &format!("{WALL_CLOCK}{RTC_BASE_MARKER}"),
        WALL_CLOCK.into(),
    );
    if version != TESTED {
        scenario.markers.retain(|marker| needed(marker));
    }
    // A tester's computer may be busy or slow (TASKS item 266). Where the boot tests run, no timer
    // may come late.
    scenario.failures.retain(|failure| *failure != LATE_TIMER);
    scenario
}

/// What the start file took, by its own words.
struct Chosen {
    version: String,
    accel: Accel,
}

/// A start that finished.
struct Finished {
    log: String,
    accel: Accel,
    version: String,
}

/// What the start file says it took, once it has said both.
fn chosen(words: &str) -> Option<Chosen> {
    let version = line(words, "QEMU: ")?.strip_prefix("QEMU: ")?;
    let accel = match line(words, "Processor: ")? {
        "Processor: this computer's own, through KVM." => Accel::Kvm,
        _ => Accel::Tcg,
    };
    Some(Chosen {
        version: version.split(". ").next()?.into(),
        accel,
    })
}

/// Fails unless the start file's `words` end with what the kernel said in `log`, whose result is the one of a machine
/// with `accel` that is `found` so.
fn tells(words: &str, log: &str, accel: Accel, found: Found) -> Result {
    let (result, expected) = (alpha::recorded(log)?, alpha::result(log, accel, found)?);
    if result != expected {
        return Err(format!(
            "the kernel's result is {result:?}, and not {expected:?}"
        ));
    }
    let told = told(log)?;
    if !words.contains(&told) {
        return Err(format!("the start file did not say {told:?}"));
    }
    if !alpha_page::is_good(result) && !calming(words).is_empty() {
        return Err(format!(
            "the result is {result:?}, and beside it stands {:?}",
            calming(words)
        ));
    }
    Ok(())
}

/// The lines of `said` that have one of the [`CALMING`] words.
fn calming(said: &str) -> Vec<&str> {
    let calms = |line: &&str| {
        line.to_lowercase()
            .split(|c: char| !c.is_alphabetic())
            .any(|word| CALMING.contains(&word))
    };
    said.lines().filter(calms).collect()
}

/// What the start file must say at the end of a start whose record is `log`: the kernel's own result, the checks that
/// failed and the parts that did not work. A late timer is no fault by itself, and so it must be told of where the
/// result is a good one, and must not be under any other.
fn told(log: &str) -> Result<String> {
    let result = alpha::recorded(log)?;
    let mut told = format!(" started, checked itself and finished. Its result:\n  {result}\n");
    let verdict = line(log, BOOT_VERDICT).ok_or("the log has no verdict")?;
    if let Some((_, names)) = verdict.split_once("; failed: ") {
        told += &format!("  FAILED: {names}\n");
    }
    if let Some(parts) = line(log, RECORDED_PARTS).and_then(|l| l.strip_prefix(RECORDED_PARTS)) {
        told += &format!("  Did not work, or was not tested: {parts}\n");
    }
    if log.contains(LATE_TIMER) && alpha_page::is_good(result) {
        told += SLOW;
    }
    Ok(told + "The full record is in ")
}

/// The start file `file` for a machine that has no test disk, no IOMMU and one processor. What it looks for to find a
/// late timer is in every record, so that it must keep silent about one here.
fn with_less(file: &str) -> Result<String> {
    let [disk, iommu, two] = ["nvme0", "-device intel-iommu,", " -smp 2 "];
    let gone = |line: &&str| line.contains(disk) || line.contains(iommu);
    let found = [disk, iommu, two, LATE_TIMER].map(|word| file.matches(word).count());
    if found != [2, 1, 1, 1] {
        return Err(format!(
            "the start file has the disk, the IOMMU, the processors and the late timer {found:?} times"
        ));
    }
    let kept = file.split_inclusive('\n').filter(|line| !gone(line));
    Ok(kept
        .collect::<String>()
        .replace(two, " -smp 1 ")
        .replace(LATE_TIMER, BOOT_VERDICT))
}

/// Whether the kernel cannot use the software processor of this QEMU.
fn too_old(version: &str) -> bool {
    let first = version.split('.').next().and_then(|n| n.parse().ok());
    first.is_some_and(|first: u32| first < X2APIC_SINCE)
}

/// The first line of `text` that begins so.
fn line<'a>(text: &'a str, begins: &str) -> Option<&'a str> {
    text.lines().find(|line| line.starts_with(begins))
}

/// The checks that failed and must not on a start with `accel`. [`KVM_LACKS`] may under KVM, if what
/// its proof found wrong are the two steps that the boot tests know of KVM, and nothing else.
fn failed_beyond(log: &str, accel: Accel) -> Result<Vec<&str>> {
    let wrong: Vec<&str> = log.lines().filter(|l| l.contains(IOAPIC_FAILED)).collect();
    let limit = matches!(wrong.as_slice(), [first, second]
        if is_pin_limit(first) && first.contains(" not present: ")
            && is_pin_limit(second) && second.contains(" checking source ID "));
    let allowed: &[&str] = if accel == Accel::Kvm && limit {
        &[QEMU_LACKS, KVM_LACKS]
    } else {
        &[QEMU_LACKS]
    };
    verdict_failed_beyond(log, allowed)
}

/// Whether a QEMU that the package is not tested with is held to `marker` too.
fn needed(marker: &str) -> bool {
    marker.starts_with("origin-boot: kernel signature verified: ")
        || NETWORK
            .iter()
            .any(|begins| marker.starts_with(begins.trim_end()))
        || marker.starts_with("origin-kernel: alpha: ")
        || marker == BOOT_VERDICT
        || marker == HALT_LINE
}

/// The kernel read the time of this computer: it is between the two, with some seconds' room for a
/// clock that was read at its edge.
fn right_time(log: &str, since: u64, until: u64) -> Result {
    const ROOM: u64 = 3;
    let said = line(log, WALL_CLOCK).ok_or("the log has no time")?;
    let time = said
        .split_once("(Unix time ")
        .and_then(|(_, rest)| rest.split('.').next()?.parse::<u64>().ok())
        .ok_or_else(|| format!("the time cannot be read: {said:?}"))?;
    if (since.saturating_sub(ROOM)..=until + ROOM).contains(&time) {
        return Ok(());
    }
    Err(format!(
        "the kernel read {} while it was between {} and {}",
        turns::utc(time),
        turns::utc(since),
        turns::utc(until)
    ))
}

fn is_qemu(command: &str) -> bool {
    command.contains("qemu-system-x86_64")
}

/// What the package's machine changes in the boot tests' markers: it has two PCI functions more. Its
/// boot partition is a virtio disk, and not a SATA disk that hangs on the chipset's own controller,
/// and it has a tablet.
pub(crate) fn machine_markers(scenario: &mut Scenario) {
    for (old, new) in [
        (
            "origin-kernel: PCIe: bus mastering: the firmware left it on for 7 of 7 functions (",
            "origin-kernel: PCIe: bus mastering: the firmware left it on for 9 of 9 functions (",
        ),
        (
            "origin-kernel: PCIe: bus mastering: 1 of 7 functions have a PCI Express capability; Transactions Pending clear on 1 of them after waiting ",
            "origin-kernel: PCIe: bus mastering: 1 of 9 functions have a PCI Express capability; Transactions Pending clear on 1 of them after waiting ",
        ),
        (
            "origin-kernel: IOMMU: unit 0 at 0xfed90000 (segment 0, 4 KiB of registers): 7 PCI scope(s), I/O APIC 0 (source ID 0xff00)",
            "origin-kernel: IOMMU: unit 0 at 0xfed90000 (segment 0, 4 KiB of registers): 9 PCI scope(s), I/O APIC 0 (source ID 0xff00)",
        ),
        (
            "origin-kernel: PCIe: bus mastering: off on all 7 functions before any driver attached: true",
            "origin-kernel: PCIe: bus mastering: off on all 9 functions before any driver attached: true",
        ),
        (
            "origin-kernel: PCIe: bus mastering: on for exactly the 2 attached function(s) (00:02.0 domain 1, 00:03.0 domain 2) and the 0 bridge(s) above them, off on the other 5; IOMMU translating true; consistent true",
            "origin-kernel: PCIe: bus mastering: on for exactly the 2 attached function(s) (00:02.0 domain 1, 00:03.0 domain 2) and the 0 bridge(s) above them, off on the other 7; IOMMU translating true; consistent true",
        ),
        (
            "bus/pci/count=7, block/nvme0/size_mib=16; read back pci count Some(7)",
            "bus/pci/count=9, block/nvme0/size_mib=16; read back pci count Some(9)",
        ),
    ] {
        swap_marker(scenario, old, new.into());
    }
}

#[cfg(test)]
mod tests {
    use framekernel::alpha_page::Picture;
    use framekernel::bootproof::{Proof, Tally};

    use super::*;

    fn package(accel: Accel) -> Scenario {
        let base = Settings {
            accel,
            ..Settings::default()
        };
        alpha::scenario(&base.of_the_package())
    }

    /// A start is held to every failure that a boot test is, but for a timer that came late, and
    /// to the lines of a program that the package does not hold.
    #[test]
    fn a_late_timer_alone_is_let_through() {
        for accel in [Accel::Tcg, Accel::Kvm] {
            let machine = Settings {
                accel,
                ..Settings::default()
            }
            .of_the_package();
            let mut boot = alpha::scenario(&machine).failures;
            for version in [TESTED, "8.2.2"] {
                let mut start = scenario(&machine, version).failures;
                assert!(!start.contains(&LATE_TIMER));
                start.retain(|f| !first_program::WITH_A_PROGRAM.contains(f));
                start.push(LATE_TIMER);
                start.sort_unstable();
                boot.sort_unstable();
                assert_eq!(start, boot);
            }
        }
    }

    #[test]
    fn every_marker_the_package_s_machine_changes_is_there() {
        for accel in [Accel::Tcg, Accel::Kvm] {
            let markers = package(accel).markers;
            let missing = |m: &&String| m.starts_with("xtask: ");
            assert_eq!(markers.iter().find(missing), None);
            let seven = |m: &&String| m.contains("7 functions") || m.contains("count=7");
            assert_eq!(markers.iter().find(seven), None);
        }
    }

    /// The package holds no program file (`first_program` says why): a start asks for the loader's
    /// line that it is absent, the kernel's empty table and the sealed images' proof with nothing to
    /// prove, and fails where the loader or the kernel says that it listed one. `boot-alpha` boots
    /// from a medium that has the program, and asks for it still.
    #[test]
    fn the_package_s_start_asks_for_no_program() {
        let asks = |markers: &[String], line: &str| markers.iter().any(|m| m.starts_with(line));
        for accel in [Accel::Tcg, Accel::Kvm] {
            let machine = Settings {
                accel,
                ..Settings::default()
            }
            .of_the_package();
            let boot = alpha::scenario(&machine).markers;
            for version in [TESTED, "8.2.2"] {
                let start = scenario(&machine, version);
                assert_eq!(
                    start.markers.iter().find(|m| m.starts_with("xtask: ")),
                    None
                );
                for line in [
                    first_program::VERIFIED,
                    first_program::COST,
                    first_program::LISTED,
                    first_program::ONE_LISTED,
                    "origin-kernel: sealed image: a map of its ",
                    "origin-kernel: code integrity: page ",
                ] {
                    assert!(!asks(&start.markers, line), "{version}: {line:?}");
                    assert!(asks(&boot, line), "{line:?}");
                }
                for line in first_program::WITH_A_PROGRAM {
                    assert!(start.failures.contains(&line), "{version}: {line:?}");
                }
            }
            let start = scenario(&machine, TESTED).markers;
            let at = |line: &str| start.iter().position(|m| m.starts_with(line)).unwrap();
            let absent = format!("{}absent", first_program::NO_PROGRAM);
            assert!(start.contains(&absent));
            assert!(at(&absent) < at(crate::HANDOVER_LINE));
            assert!(at(crate::HANDOVER_LINE) < at(first_program::NONE_LISTED));
            assert!(at(first_program::NONE_LISTED) < at(crate::BOOT_STEPS_LINE));
            assert!(start.iter().any(|m| m == first_program::NO_IMAGE));
            let sealed = |m: &&String| m.starts_with("origin-kernel: sealed image: ");
            assert_eq!(start.iter().filter(sealed).count(), 1);
        }
    }

    /// A QEMU that the package is not tested with is held to the same order of fewer lines.
    #[test]
    fn another_qemu_is_held_to_the_network_the_picture_and_the_verdict() {
        for accel in [Accel::Tcg, Accel::Kvm] {
            let mut markers = package(accel).markers;
            markers.retain(|marker| needed(marker));
            let begins: Vec<&str> = markers
                .iter()
                .map(|m| m.get(..38).unwrap_or(m.as_str()))
                .collect();
            assert_eq!(
                begins,
                [
                    "origin-boot: kernel signature verified",
                    "origin-kernel: virtio-net: 52:54:00:aa",
                    "origin-kernel: virtio-net TX: ",
                    "origin-kernel: virtio-net ping: 10.0.2",
                    "origin-kernel: virtio-net TFTP: initra",
                    "origin-kernel: virtio-net initramfs: t",
                    "origin-kernel: boot verdict: ",
                    "origin-kernel: alpha: the picture is o",
                    "origin-kernel: alpha: the picture: wor",
                    framekernel::alpha_page::RECORDED,
                    HALT_LINE.get(..38).unwrap(),
                ]
            );
        }
    }

    /// The records of run 47278680600, where the package was started under KVM for the first time.
    #[test]
    fn under_kvm_one_check_more_may_fail_and_only_by_its_two_lines() {
        const MISSING: &str = "origin-kernel: I/O APIC: IRTE 5 not present: 10 interrupts arrived in 100 ms; fault recorded: none; IRTE restored, 5 interrupts arrived on CPU 1 (APIC ID 1) again: true; consistent false: I/O APIC failed";
        const SOURCE: &str = "origin-kernel: I/O APIC: IRTE 5 checking source ID 0xff01 instead of 0xff00: 10 interrupts arrived in 100 ms; fault recorded: none; IRTE restored, 5 interrupts arrived on CPU 1 (APIC ID 1) again: true; consistent false: I/O APIC failed";
        let failed = |accel, lines: &[&str], names: &str| {
            let passed = 84 - names.split(", ").count();
            let log = format!(
                "{}\n{BOOT_VERDICT}degraded: {passed} of 84 proofs passed; failed: {names}\n",
                lines.join("\n")
            );
            failed_beyond(&log, accel).unwrap().join(", ")
        };
        let known = [MISSING, SOURCE];
        for names in [
            "remapped I/O APIC",
            "speculation controls, remapped I/O APIC",
            "speculation controls",
        ] {
            assert_eq!(failed(Accel::Kvm, &known, names), "", "{names}");
        }

        // Another check beside it, one of the same device too.
        for other in ["I/O APIC routing", "rasterizer", "NVMe (no storage)"] {
            let names = format!("{other}, remapped I/O APIC");
            let name = other.split(" (").next().unwrap();
            assert_eq!(failed(Accel::Kvm, &known, &names), name);
        }
        // The same check by other lines: one of the two gone or twice, one that is not KVM's, a
        // third beside them, or none.
        let blocked = MISSING.replace("fault recorded: none", "fault recorded: source ID 0x0010");
        let lost = SOURCE.replace("again: true", "again: false");
        let third = "origin-kernel: I/O APIC: remapped: 3 PIT interrupts arrived on CPU 1 (APIC ID 1) through IRTE 5 in 2000 ms, 0 on other CPUs; fault recorded: none; consistent false: I/O APIC failed";
        for lines in [
            &[MISSING][..],
            &[SOURCE],
            &[MISSING, MISSING],
            &[&blocked, SOURCE],
            &[MISSING, &lost],
            &[third, MISSING, SOURCE],
            &[third],
            &[],
        ] {
            let names = "speculation controls, remapped I/O APIC";
            assert_eq!(failed(Accel::Kvm, lines, names), KVM_LACKS, "{lines:?}");
        }
        // And with the software processor never.
        assert_eq!(failed(Accel::Tcg, &known, KVM_LACKS), KVM_LACKS);
        assert_eq!(failed(Accel::Tcg, &[], QEMU_LACKS), "");
    }

    #[test]
    fn what_the_start_file_took_is_read_from_its_words() {
        let words = "Arnava OS\nQEMU: 11.1.3. Arnava OS was tested with 11.1.3.\n";
        assert!(chosen(words).is_none());
        let software = format!("{words}Processor: QEMU's software processor, which is slower.\n");
        let found = chosen(&software).unwrap();
        assert_eq!(
            (found.version.as_str(), found.accel),
            ("11.1.3", Accel::Tcg)
        );
        let own = format!("{words}Processor: this computer's own, through KVM.\n");
        assert_eq!(chosen(&own).unwrap().accel, Accel::Kvm);
    }

    /// The words [`chosen`] reads are the start file's.
    #[test]
    fn the_start_file_says_what_is_read() {
        let texts = alpha_package::launcher::Texts {
            name: "N".into(),
            version: "V".into(),
            limits: Vec::new(),
            result: "r".into(),
            passed: "o".into(),
            expected: "e".into(),
            parts: "p".into(),
            verdict: "v".into(),
            last_line: "l".into(),
            late: "t".into(),
        };
        let files = alpha_package::launcher::write(&texts);
        let script = files.iter().find(|f| f.name == "start.sh").unwrap();
        let script = String::from_utf8_lossy(&script.bytes);
        for words in [
            "say \"QEMU: $version. N was tested with ",
            "say \"Processor: this computer's own, through KVM.\"",
            "say \"Processor: QEMU's software processor, ",
            "say \"\" \"N started, checked itself and finished. Its result:\" \"  ${result:-$verdict}\"",
            "\"\" \"Stopped.\"",
            "\"It is already running from this folder, ",
            SLOW.trim(),
            &format!("    stop \"{}\"\n", NOT_BOTH.trim()),
        ] {
            assert!(script.contains(words), "{words}");
        }
        let windows = files.iter().find(|f| f.name == "start.cmd").unwrap();
        let windows = String::from_utf8_lossy(&windows.bytes);
        assert!(windows.contains(&format!("\r\necho {}\r\n", NOT_HERE.trim())));
    }

    /// A late timer must be told of where the result is a good one, and must not be under any other: not where it asks
    /// for a report, and not where it is cut. The parts that did not work have their own line.
    #[test]
    fn a_late_timer_is_told_of_only_where_the_result_is_good() {
        use framekernel::alpha_page::RECORDED;
        let begins = " started, checked itself and finished. Its result:\n";
        let ends = "The full record is in ";
        let failed = "  FAILED: speculation controls\n";
        for (result, parts, says) in [
            ("1 FAILED, as expected here.", None, [failed, SLOW].concat()),
            ("1 FAILED. Please report it.", None, failed.into()),
            ("83 of 84 checks passed.", None, failed.into()),
            ("1 FAILED, as expected he", None, failed.into()),
            (
                "1 FAILED. Please report it.",
                Some("disk, picture"),
                format!("{failed}  Did not work, or was not tested: disk, picture\n"),
            ),
        ] {
            let mut log = format!(
                "{BOOT_VERDICT}degraded: 83 of 84 proofs passed; failed: speculation controls\n{RECORDED}{result}\n"
            );
            if let Some(parts) = parts {
                log += &format!("{RECORDED_PARTS}{parts}\n");
            }
            let in_time = says.replace(SLOW, "");
            assert_eq!(
                told(&log),
                Ok(format!("{begins}  {result}\n{in_time}{ends}"))
            );
            log += LATE_TIMER;
            assert_eq!(told(&log), Ok(format!("{begins}  {result}\n{says}{ends}")));
        }
        let all = "all 84 checks passed.";
        let log = format!("{BOOT_VERDICT}84 of 84 proofs passed\n{RECORDED}{all}\n{LATE_TIMER}");
        assert_eq!(told(&log), Ok(format!("{begins}  {all}\n{SLOW}{ends}")));
        assert!(told(BOOT_VERDICT).is_err() && told(&format!("{RECORDED}x")).is_err());
    }

    /// No start whose result is no good one says that nothing is wrong, on neither screen. Of everything that the start
    /// files can print, one sentence says so (the other line with such a word prints nothing: it asks for the end of a
    /// good result), and they say that one behind the result alone, where it is one of the two good ones (`a_late_timer_is_told_of_behind_the_result` in `alpha-package`). The last page says "expected" only
    /// where its result is one.
    #[test]
    fn nobody_who_is_asked_to_report_hears_that_nothing_is_wrong() {
        let texts = package::texts();
        let files = alpha_package::launcher::write(&texts);
        let (passed, expected) = (&texts.passed, &texts.expected);
        for (name, remark, asks) in [
            ("start.sh", "#", format!("'{passed}' | *'{expected}')")),
            (
                "start.cmd",
                "rem ",
                format!("if \"%result:*{expected}=%\"==\"\" goto late"),
            ),
        ] {
            let file = files.iter().find(|file| file.name == name).unwrap();
            let text = String::from_utf8_lossy(&file.bytes);
            let printed: Vec<&str> = text
                .lines()
                .filter(|line| !line.trim_start().starts_with(remark))
                .collect();
            let printed = printed.join("\n");
            let calm = calming(&printed);
            assert!(
                matches!(calm.as_slice(), [first, line]
                    if first.trim() == asks && line.contains(SLOW.trim_end())),
                "{name}: {calm:?}"
            );
        }

        let picture = |picture| Found {
            picture,
            ..alpha::WORKED
        };
        let without = |others| Found {
            others,
            ..alpha::WORKED
        };
        let parts = [
            alpha::WORKED,
            without(Others {
                protection: false,
                ..Others::ALL
            }),
            without(Others {
                second_processor: false,
                ..Others::ALL
            }),
            Found {
                disk: Disk::None,
                ..alpha::WORKED
            },
            Found {
                disk: Disk::ReadOnly,
                ..alpha::WORKED
            },
            Found {
                network_card: false,
                ..alpha::WORKED
            },
            picture(Picture::NotRun),
            picture(Picture::NotTested),
            picture(Picture::Failed),
        ];
        // No check failed, one of them, and one of them beside the one that always does.
        let mut boots = vec![vec![]];
        for &proof in Proof::ALL {
            boots.push(vec![proof]);
            boots.push(vec![proof, Proof::SpeculationControls]);
        }
        let (mut asked, mut calm) = (0, 0);
        for failed in boots {
            let mut tally = Tally::new();
            for &proof in Proof::ALL {
                tally.record(proof, !failed.contains(&proof));
            }
            for accel in [Accel::Tcg, Accel::Kvm] {
                let known = alpha::known(accel, tally);
                for found in parts {
                    let page = alpha::rows(|p| alpha_page::write_last(p, tally, found, known));
                    // The checks' own names are no words about the start.
                    let page = Proof::ALL
                        .iter()
                        .fold(page.unwrap().join("\n"), |page, proof| {
                            page.replace(proof.name(), "")
                        });
                    let result = page.lines().find_map(|l| l.strip_prefix("  RESULT: "));
                    if alpha_page::is_good(result.unwrap()) {
                        calm += 1;
                    } else {
                        asked += 1;
                        assert!(page.contains(alpha_page::REPORT), "{page}");
                        assert_eq!(calming(&page), [""; 0], "{page}");
                    }
                }
            }
        }
        // On each of the two machines: no failure, and "speculation controls" alone (twice in the list). Under KVM
        // the filter's check too, alone and beside it.
        assert_eq!(
            (asked, calm),
            (2 * parts.len() * (1 + 2 * Proof::ALL.len()) - 8, 8)
        );
    }

    /// The package test hears it too, wherever in the start file's words it stands.
    #[test]
    fn a_calming_word_beside_a_report_is_heard() {
        let no_disk = Found {
            disk: Disk::None,
            ..alpha::WORKED
        };
        let total = Proof::ALL.len();
        let mut log = format!(
            "{BOOT_VERDICT}degraded: {} of {total} proofs passed; failed: speculation controls\n",
            total - 1
        );
        let result = alpha::result(&log, Accel::Tcg, no_disk).unwrap();
        assert!(result.ends_with(alpha_page::REPORT), "{result}");
        log += &format!("{}{result}\n{RECORDED_PARTS}disk\n", alpha_page::RECORDED);
        let words = told(&log).unwrap();
        assert_eq!(tells(&words, &log, Accel::Tcg, no_disk), Ok(()));
        for (before, after) in [
            ("Is it busy?\n", ""),
            ("", "\n  That is no fault.\n"),
            ("", "\nNormal."),
        ] {
            let more = format!("{before}{words}{after}");
            assert!(tells(&more, &log, Accel::Tcg, no_disk).is_err(), "{more}");
        }
        assert_eq!(calming("Its default is usable.\nIts business"), [""; 0]);
    }

    /// The two results that the start files know as good ones are the kernel's own.
    #[test]
    fn the_start_files_know_the_good_results() {
        let total = Proof::ALL.len();
        let log = |passed, failed| {
            let verdict = format!("{BOOT_VERDICT}degraded: {passed} of {total} proofs passed");
            alpha::result(&(verdict + failed + "\n"), Accel::Tcg, alpha::WORKED).unwrap()
        };
        let texts = package::texts();
        let all = format!("{BOOT_VERDICT}{total} of {total} proofs passed\n");
        let all = alpha::result(&all, Accel::Tcg, alpha::WORKED);
        assert_eq!(all, Ok(texts.passed));
        let one = log(total - 1, "; failed: speculation controls");
        assert!(one.ends_with(&texts.expected), "{one}");
        assert!(alpha_page::is_good(&one));
        let other = log(total - 1, "; failed: rasterizer");
        assert!(!alpha_page::is_good(&other), "{other}");
    }

    /// Both start files can be made to start a machine that lacks three parts, and nothing else of them changes.
    #[test]
    fn three_parts_can_be_taken_out_of_both_start_files() {
        let texts = alpha_package::launcher::Texts {
            name: "N".into(),
            version: "V".into(),
            limits: Vec::new(),
            result: "r".into(),
            passed: "o".into(),
            expected: "e".into(),
            parts: "p".into(),
            verdict: "v".into(),
            last_line: "l".into(),
            late: LATE_TIMER.into(),
        };
        for name in ["start.sh", "start.cmd"] {
            let files = alpha_package::launcher::write(&texts);
            let file = files.iter().find(|f| f.name == name).unwrap();
            let whole = String::from_utf8(file.bytes.clone()).unwrap();
            let changed = with_less(&whole).unwrap();
            let end = if name == "start.cmd" {
                " ^\r\n"
            } else {
                " \\\n"
            };
            let gone: Vec<&str> = whole
                .split_inclusive('\n')
                .filter(|line| !changed.contains(line) && !line.contains(LATE_TIMER))
                .map(|line| line.strip_suffix(end).unwrap().trim())
                .collect();
            let begin = [
                "-smp 2",
                "-device intel-iommu,",
                "-drive if=none,id=nvme0,",
                "-device nvme,",
            ];
            assert_eq!(gone.len(), begin.len(), "{gone:?}");
            for (gone, begins) in gone.iter().zip(begin) {
                assert!(gone.starts_with(begins), "{gone}");
            }
            assert!(!changed.contains("nvme") && !changed.contains(LATE_TIMER));
            let one = format!("-smp 1{end}");
            assert_eq!(changed.matches(&one).count(), 1);
            assert_eq!(changed.matches(BOOT_VERDICT).count(), 1);
            assert_eq!(changed.lines().count() + 3, whole.lines().count());
            assert!(with_less(&changed).is_err());
        }
    }

    #[test]
    fn the_time_must_be_the_one_of_the_start() {
        let log = "origin-kernel: wall clock: 2026-12-04T00:00:05Z (Unix time 1796342405.007), from the CMOS RTC\n";
        assert_eq!(right_time(log, 1_796_342_400, 1_796_342_460), Ok(()));
        assert!(right_time(log, 1_796_342_409, 1_796_342_460).is_err());
        assert!(right_time(log, 1_796_342_300, 1_796_342_401).is_err());
        assert!(right_time("", 0, u64::MAX / 2).is_err());
    }

    /// What a pull request has the package started for, a push to `main` has too, with the whole
    /// kernel and loader. A file that is named there and has moved would no longer be looked at.
    #[test]
    fn the_package_is_started_for_the_same_files_on_main() {
        let root = crate::repo_root();
        let text = fs::read_to_string(root.join(".github/workflows/package.yml")).unwrap();
        let lists: Vec<Vec<&str>> = text
            .split("    paths:\n")
            .skip(1)
            .map(|list| {
                let lines = list.lines();
                lines.map_while(|l| l.strip_prefix("      - ")).collect()
            })
            .collect();
        let [asked, merged] = lists.as_slice() else {
            panic!("{} lists", lists.len());
        };
        let (same, more) = merged.split_at(asked.len());
        assert_eq!(same, asked.as_slice());
        assert_eq!(more, ["framekernel/**", "boot/**"]);
        for file in asked.iter().filter(|file| !file.contains('*')) {
            assert!(root.join(file).exists(), "{file}");
        }
        for (_, run) in text
            .lines()
            .filter_map(|line| line.split_once("run: bash "))
        {
            assert!(asked.contains(&run), "{run} is run and not named");
        }
    }

    #[test]
    fn a_qemu_without_x2apic_is_known_by_its_first_number() {
        for (version, old) in [("8.2.2", true), ("9.0.0", false), ("11.1.3", false)] {
            assert_eq!(too_old(version), old, "{version}");
        }
    }

    /// The start file takes a computer's own processor only if it has what the kernel needs.
    #[test]
    fn the_start_file_asks_for_what_the_kernel_refuses_to_start_without() {
        let none = framekernel::features::Features::default();
        let kernel: Vec<&str> = none.missing_baseline().collect();
        let script = alpha_package::launcher::PROCESSOR_NEEDS.map(|(kernel, _)| kernel);
        assert_eq!(kernel, script);
    }

    #[test]
    fn the_page_names_the_record_the_start_file_writes() {
        assert_eq!(framekernel::alpha_page::LOG_FILE, LOG);
    }
}
