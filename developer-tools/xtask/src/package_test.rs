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

use std::cell::RefCell;
use std::fs::{self, File, OpenOptions};
use std::io::Write as _;
use std::path::PathBuf;
use std::process::{ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use alpha_package::contents::{LOG, LOG_BEFORE, RUN_FOLDER};
use alpha_package::launcher::{QUIET_MINUTES, TESTED, X2APIC_SINCE};
use alpha_package::machine::MEMORY_MIB;
use alpha_package::manifest;
use framekernel::alpha_page::{
    self, Disk, Found, Others, RECORDED_PARTS, RECORDED_UNMEASURED, UNMEASURED_TEXT,
};

use crate::package::{self, Package};
use crate::process_tree::{self, Running};
use crate::settings::Settings;
use crate::{
    Accel, BOOT_VERDICT, Completed, HALT_LINE, IOAPIC_FAILED, LATE_TIMER, NOT_MEASURED,
    RTC_BASE_MARKER, Result, STOP_BASELINE, STOP_REJECTED, Scenario, alpha, check_kernel_lines,
    disk, first_program, is_pin_limit, package_lines, read_file, serial, serial_line,
    slow_host_shown, stack_window_lines, swap_marker, system, target_dir, turns,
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
const WALL_CLOCK: &str = "intuence-kernel: wall clock: ";

/// How the lines of the network's five results begin, in their order.
const NETWORK: [&str; 5] = [
    "intuence-kernel: virtio-net: 52:54:00:aa:bb:cc, ",
    "intuence-kernel: virtio-net TX: ",
    "intuence-kernel: virtio-net ping: ",
    "intuence-kernel: virtio-net TFTP: ",
    "intuence-kernel: virtio-net initramfs: ",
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

/// A processor of QEMU's that lacks what the system needs: x86-64-v2, without AVX2, FMA, BMI1, BMI2 or MOVBE (QA's
/// E3; TASKS item 338).
const BELOW_THE_BASELINE: &str = "Nehalem";

/// The start file that the package's own way to start runs on this computer: `start.cmd` on Windows, `start.sh`
/// elsewhere ([`system::opened`]).
const START_FILE: &str = if cfg!(windows) {
    "start.cmd"
} else {
    "start.sh"
};

/// The changes that give the machine 64 MiB in place of its [`MEMORY_MIB`] (QA's E5), as the start file `name` writes
/// the options: its line of `-m`, in that file's own form, and the size of each of the machine's two nodes.
fn less_memory(name: &str) -> Vec<(String, String)> {
    let line = |mib: u32| {
        if name == "start.cmd" {
            format!(" -m {mib}M ^\r\n")
        } else {
            format!("    -m {mib}M \\\n")
        }
    };
    let mut less = vec![(line(MEMORY_MIB), line(64))];
    for node in ["onuma0", "onuma1"] {
        less.push((
            format!("id={node},size={}M", MEMORY_MIB / 2),
            format!("id={node},size=32M"),
        ));
    }
    less
}

/// The changes that give the machine [`BELOW_THE_BASELINE`] in place of each processor that the start file `name` can
/// give it, each line in that file's own form: QEMU's software one, and in `start.sh` also KVM's (QA's E3).
fn below_the_baseline(name: &str) -> Vec<(String, String)> {
    let line = |cpu: &str| {
        if name == "start.cmd" {
            format!(" -cpu {cpu} ^\r\n")
        } else {
            format!("        -cpu {cpu}\n")
        }
    };
    let mut changes = vec![(line("max"), line(BELOW_THE_BASELINE))];
    if name == "start.sh" {
        changes.push((line("host"), line(BELOW_THE_BASELINE)));
    }
    changes
}

/// `text` with each of `changes` made in turn, each where the text has it once. One that the text has nowhere, or more
/// than once, is refused: a change that misses must never start a machine as it was (TASKS item 338, after its first
/// run on Windows).
fn rewritten(text: &str, changes: &[(String, String)]) -> Result<String> {
    let mut text = text.to_string();
    for (from, to) in changes {
        let found = text.matches(from.as_str()).count();
        if found != 1 {
            return Err(format!(
                "it has {from:?} {found} times, where one was to be changed"
            ));
        }
        text = text.replacen(from.as_str(), to, 1);
    }
    Ok(text)
}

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
        unmeasured: RefCell::new(Vec::new()),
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
    /// The checks that could not be measured, by each start that had any (TASKS item 278).
    unmeasured: RefCell<Vec<String>>,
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
        self.ends_with_too_little_memory()?;
        self.unchanged(&[LOG, LOG_BEFORE])?;
        self.ends_on_a_processor_below_the_baseline()?;
        self.unchanged(&[LOG, LOG_BEFORE])?;
        self.refuses_a_changed_file()?;
        println!(
            "xtask: package-test passed: the package was unpacked and started by its own start file, with QEMU {}; it finished with the kernel's result; no network port was open on this computer; its files are as they were; a second start beside the first was refused; without its test disk, its IOMMU and its second processor it asked for a report; with too little memory and with a processor below the baseline it ended by itself and said why; and a changed kernel was refused twice, by the start file and by the loader, which ended the start by itself",
            first.version
        );
        // Last, and on the job's own page: a check that a start could not measure is never quietly passed
        // (TASKS item 278, the Founder session's amendment B).
        let unmeasured = self.unmeasured.borrow();
        if let Some(said) = unmeasured_line(&unmeasured) {
            step_summary(&said);
            println!("{said}");
        }
        Ok(())
    }

    /// Notes the checks that the start whose record is `log` could not measure, if it had any ([`unmeasured`]).
    fn note_unmeasured(&self, log: &str) -> Result {
        if let Some(names) = unmeasured(log)? {
            self.unmeasured.borrow_mut().push(names.into());
        }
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
        // How long the record went without growing, sampled once a second from the start file's word on its
        // processor, when the record is this start's (TASKS item 338): a start without a window is ended after
        // `QUIET_MINUTES` of that.
        let mut grew: Option<(u64, Instant)> = None;
        let mut quiet = Duration::ZERO;
        let ended = loop {
            if let Some(status) = start.ended()? {
                break status;
            }
            if chosen(&start.words()).is_some() {
                let size = fs::metadata(&start.record).map_or(0, |file| file.len());
                match grew {
                    Some((before, since)) if before == size => quiet = quiet.max(since.elapsed()),
                    _ => grew = Some((size, Instant::now())),
                }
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
                println!(
                    "xtask: package-test: the record's longest time without growing, sampled once a second: {:.0} s, where a start without a window is ended after {} minutes of it (TASKS item 338)",
                    quiet.as_secs_f64(),
                    QUIET_MINUTES
                );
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
        self.note_unmeasured(&log)?;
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
        start.says("intuence-boot: ")?;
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
            self.note_unmeasured(&log)?;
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
        const KERNEL: &str = "boot/EFI/INTUENCE/KERNEL.VNBF";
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
        // The loader hands the machine back to the firmware, which goes on: the start file ends it (TASKS item 338).
        self.ends_early(
            "a kernel with one byte changed and its number in the manifest",
            &[],
            &[STOP_REJECTED],
            &["its loader refused the kernel\nit was given. Unpack the ZIP file again.\nIf it ends so again, please report it. START-HERE.txt says how.\n"],
        )?;
        println!(
            "xtask: package-test: a kernel with one byte changed was refused by the start file, and by the loader once the manifest had its number"
        );
        Ok(())
    }

    /// A start with less memory than the system's checks need (QA's E5, at 64 MiB): it ends by itself, and says how
    /// much it was started with (TASKS items 264 and 338).
    fn ends_with_too_little_memory(&self) -> Result {
        self.with_start_file(&less_memory(START_FILE), || {
            self.ends_early(
                "a start file that gives 64 MiB",
                &[],
                // Whichever stops the system: a refused check, or the memory map.
                &package::STOPS.all(),
                &[&format!("It was started with 64 MiB. The start file gives it {MEMORY_MIB} MiB: start it again from the start file, unchanged.\n")],
            )
        })
    }

    /// A start whose processor lacks what the system needs (QA's E3): it ends by itself, and names what is missing
    /// (TASKS item 338).
    fn ends_on_a_processor_below_the_baseline(&self) -> Result {
        self.with_start_file(&below_the_baseline(START_FILE), || {
            self.ends_early(
                &format!("QEMU's processor {BELOW_THE_BASELINE}"),
                &[],
                &[STOP_BASELINE],
                &["says the processor it was given lacks what "],
            )
        })
    }

    /// Runs `then` with the start file that this computer runs ([`START_FILE`]) changed as `changes` say, each of them
    /// in the one place the file has it ([`rewritten`]), and the manifest with it. The file and the manifest are put
    /// back after, whatever `then` came to.
    fn with_start_file(
        &self,
        changes: &[(String, String)],
        then: impl FnOnce() -> Result,
    ) -> Result {
        let path = self.folder.join(START_FILE);
        let good = read_file(&path)?;
        let text = String::from_utf8(good.clone()).map_err(|e| e.to_string())?;
        let text = rewritten(&text, changes).map_err(|e| format!("{START_FILE}: {e}"))?;
        fs::write(&path, &text).map_err(|e| format!("{}: {e}", path.display()))?;
        self.renumber(&good, text.as_bytes())?;
        let done = then();
        fs::write(&path, &good).map_err(|e| format!("{}: {e}", path.display()))?;
        self.renumber(text.as_bytes(), &good)?;
        done
    }

    /// One start that must end by itself without a result, a few seconds after the record has one of `lines`, with
    /// each of `rows` among its words and nothing of it left running (TASKS item 338).
    fn ends_early(&self, what: &str, options: &[&str], lines: &[&str], rows: &[&str]) -> Result {
        println!("xtask: package-test: starting the package: {what}");
        let mut start = self.start(options)?;
        let ended = start.ends().and_then(|status| {
            let words = start.words();
            if status.code() != Some(1) {
                return Err(format!(
                    "it ended with {status}, and not as a start that stopped early"
                ));
            }
            if words.contains("Its result:") {
                return Err("a start that stopped early counted as one that finished".into());
            }
            let log = start.log();
            if !lines.iter().any(|line| log.contains(line)) {
                return Err(format!("its record has none of {lines:?}"));
            }
            if let Some(row) = rows.iter().find(|row| !words.contains(**row)) {
                return Err(format!("it did not say {row:?}"));
            }
            start.left_nothing("it ended by itself")
        });
        ended.map_err(|e| start.failed(e))?;
        println!(
            "xtask: package-test: {what}: it ended by itself in {:.1} s and said why",
            start.began.elapsed().as_secs_f64()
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
    // The CPU accounting proof's 10% clause may say that it was not measured here, and only as
    // [`accounting_clause`] allows (TASKS item 295; owner item 518): the marker holds the clause's
    // words up to its verdict, which that function reads.
    swap_marker(&mut scenario, TENTH_TRUE, TENTH.into());
    if version != TESTED {
        scenario.markers.retain(|marker| needed(marker));
    }
    // A tester's computer may be busy or slow (TASKS item 266). Where the boot tests run, no timer
    // may come late. Nor may a check go unmeasured there (TASKS item 278); here it may, where the
    // record shows a slow host by another sign as well ([`unmeasured`]).
    scenario
        .failures
        .retain(|failure| *failure != LATE_TIMER && *failure != NOT_MEASURED);
    scenario
}

/// The names of the checks that could not be measured in the record `log`, if there are any (TASKS item 278). They may
/// be only where the record shows by another sign that the host was slow ([`slow_host_shown`]), as the kernel requires.
fn unmeasured(log: &str) -> Result<Option<&str>> {
    accounting_clause(log)?;
    let Some(said) = log.lines().find(|line| line.contains(NOT_MEASURED)) else {
        return Ok(None);
    };
    if !slow_host_shown(log) {
        return Err(format!(
            "a check was {NOT_MEASURED}, and the record shows no other sign of a slow host: {said:?}"
        ));
    }
    line(log, RECORDED_UNMEASURED)
        .and_then(|l| l.strip_prefix(RECORDED_UNMEASURED))
        .map(Some)
        .ok_or_else(|| {
            format!("the record has no line that names the checks {NOT_MEASURED}: {said:?}")
        })
}

/// How the CPU accounting proof's line begins (`accounting_proof::prove`).
const ACCOUNTING: &str = "intuence-kernel: scheduler: CPU accounting: two equal threads on CPU ";
/// Its first clause, each thread's wait the other's run, where it held.
const HUNDREDTH_TRUE: &str = "each one's wait the other's run within 1% and a tick true (";
/// Its second clause, each thread's run its own measure, up to its verdict.
const TENTH: &str = " ms), each one's run its own measure within 10% ";
/// The second clause where it held: the marker of every boot of ours.
const TENTH_TRUE: &str = " ms), each one's run its own measure within 10% true (";
/// The second clause where its threads ran unseen too long, in each window it measured.
const TENTH_UNMEASURED: &str = " ms), each one's run its own measure within 10% not measured (";
/// Its third clause, the busy time of the threads' own processor, where it held.
const BUSY_TRUE: &str = "its processor's busy time in that window their runs within a tick true (";
/// Its third clause on a machine of one processor, each thread's run and wait its processor's busy time, where it
/// held: it stands for the busy time there (TASKS item 297; owner item 530).
const BUSY_ONE_TRUE: &str = "its processor's busy time in that window each one's run and wait within a tick (10000000 ns) true (";
/// Where the line says how many processors the machine has: "… since its start on {whole} of {processors}; …".
const PROCESSORS: &str = " its clock since its start on ";

/// How many processors the CPU accounting proof's line `said` says the machine has.
fn processors(said: &str) -> Option<u32> {
    let (_, after) = said.split_once(PROCESSORS)?;
    let (_, after) = after.split_once(" of ")?;
    after.split(';').next()?.parse().ok()
}

/// Whether the CPU accounting proof's line `said` says that its busy time held, in the words for its machine: on one
/// processor each thread's run and wait against it (TASKS item 297; owner item 530), on more the threads' runs. The
/// one's words on a machine of more, or the more's on a machine of one, are no such word.
fn busy_held(said: &str) -> bool {
    match processors(said) {
        Some(1) => said.contains(BUSY_ONE_TRUE),
        Some(_) => said.contains(BUSY_TRUE),
        None => false,
    }
}

/// Fails unless the CPU accounting proof's line in the record `log`, if it has one, says its second clause held, or says
/// that clause was not measured only as package-test may let it be (TASKS item 295; R295-4, owner item 518): its first
/// clause and its busy time held, in the same line ([`busy_held`]: on one processor, each thread's run and wait against
/// it, as TASKS item 297 and owner item 530 have it), and the record shows a slow host by another sign before that line
/// ([`slow_host_shown`], as for TASKS item 278). The boots of ours refuse it whatever else the line says.
fn accounting_clause(log: &str) -> Result {
    let mut before = 0;
    for line in log.split_inclusive('\n') {
        if line.contains(ACCOUNTING) {
            let said = line.trim_end();
            let earlier = log.get(..before).unwrap_or("");
            return if said.contains(TENTH_TRUE) {
                Ok(())
            } else if !said.contains(TENTH_UNMEASURED) {
                Err(format!(
                    "the CPU accounting proof's 10% clause is neither true nor {NOT_MEASURED}: {said:?}"
                ))
            } else if !said.contains(HUNDREDTH_TRUE) {
                Err(format!(
                    "the CPU accounting proof's 10% clause was {NOT_MEASURED}, and its 1% clause did not hold: {said:?}"
                ))
            } else if !busy_held(said) {
                Err(format!(
                    "the CPU accounting proof's 10% clause was {NOT_MEASURED}, and its busy time did not hold: {said:?}"
                ))
            } else if !slow_host_shown(earlier) {
                Err(format!(
                    "the CPU accounting proof's 10% clause was {NOT_MEASURED}, and the record shows no other sign of a slow host before it: {said:?}"
                ))
            } else {
                Ok(())
            };
        }
        before += line.len();
    }
    Ok(())
}

/// The line that says which checks the starts could not measure, `by_start` a start's names each: none if no start
/// had one. It has [`NOT_MEASURED`]'s words, a colon and the names, as the kernel's verdict has them.
fn unmeasured_line(by_start: &[String]) -> Option<String> {
    let mut names: Vec<&str> = by_start
        .iter()
        .flat_map(|names| names.split(", "))
        .collect();
    names.sort_unstable();
    names.dedup();
    (!names.is_empty()).then(|| {
        format!(
            "xtask: package-test: {NOT_MEASURED}: {}, in {} of its starts, where the computer was too slow to measure it (TASKS item 278)",
            names.join(", "),
            by_start.len()
        )
    })
}

/// Adds `line` to the page that GitHub shows of the job that runs this, if there is one.
fn step_summary(line: &str) {
    let Ok(path) = std::env::var("GITHUB_STEP_SUMMARY") else {
        return;
    };
    let added = OpenOptions::new()
        .append(true)
        .create(true)
        .open(&path)
        .and_then(|mut file| writeln!(file, "### package-test\n\n{line}\n"));
    if let Err(e) = added {
        println!("xtask: package-test: the job's summary, {path}: {e}");
    }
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
    let heard = heard(words, result);
    if !heard.is_empty() {
        return Err(format!(
            "the result is {result:?}, and beside it stands {heard:?}"
        ));
    }
    Ok(())
}

/// The lines of the start file's `words` that would tell a person beside `result` that nothing is wrong: those with one
/// of the [`CALMING`] words, where the result is no good one (the Founder session, 2026-12-04). Owner item 500's two
/// marks, "(expected here)" and "(N of them expected here)", are not heard on the result's own line or the line of its
/// failures where the result ends "Please report it." (TASKS items 282 and 298). A mark anywhere else, or in any other
/// form, is heard.
fn heard<'a>(words: &'a str, result: &str) -> Vec<&'a str> {
    if alpha_page::is_good(result) {
        return Vec::new();
    }
    let reports = result.ends_with(alpha_page::REPORT);
    let its_line = format!("  {result}");
    words
        .lines()
        .filter(|&line| {
            let marked = reports && (line == its_line || line.starts_with("  FAILED: "));
            if marked {
                !calming(&without_marks(line)).is_empty()
            } else {
                !calming(line).is_empty()
            }
        })
        .collect()
}

/// `line` without owner item 500's marks: each " (expected here)", and each " (N of them expected here)" whose N is a
/// count. A bracket with anything else before "of them" is no mark, and stays.
fn without_marks(line: &str) -> String {
    const SOME: &str = " of them expected here)";
    let mut line = line.replace(" (expected here)", "");
    let mut from = 0;
    while let Some(end) = line
        .get(from..)
        .and_then(|rest| rest.find(SOME))
        .map(|at| from + at)
    {
        let start = line[..end].rfind(" (");
        match start {
            Some(start)
                if end > start + 2 && line[start + 2..end].bytes().all(|b| b.is_ascii_digit()) =>
            {
                line.replace_range(start..end + SOME.len(), "");
                from = start;
            }
            _ => from = end + SOME.len(),
        }
    }
    line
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
    if let Some(names) =
        line(log, RECORDED_UNMEASURED).and_then(|l| l.strip_prefix(RECORDED_UNMEASURED))
    {
        told += &format!("  NOT MEASURED: {names}\n");
        for row in UNMEASURED_TEXT.lines() {
            told += &format!("    {row}\n");
        }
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
    marker.starts_with("intuence-boot: kernel signature verified: ")
        || NETWORK
            .iter()
            .any(|begins| marker.starts_with(begins.trim_end()))
        || marker.starts_with("intuence-kernel: alpha: ")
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
            "intuence-kernel: PCIe: bus mastering: the firmware left it on for 7 of 7 functions (",
            "intuence-kernel: PCIe: bus mastering: the firmware left it on for 9 of 9 functions (",
        ),
        (
            "intuence-kernel: PCIe: bus mastering: 1 of 7 functions have a PCI Express capability; Transactions Pending clear on 1 of them after waiting ",
            "intuence-kernel: PCIe: bus mastering: 1 of 9 functions have a PCI Express capability; Transactions Pending clear on 1 of them after waiting ",
        ),
        (
            "intuence-kernel: IOMMU: unit 0 at 0xfed90000 (segment 0, 4 KiB of registers): 7 PCI scope(s), I/O APIC 0 (source ID 0xff00)",
            "intuence-kernel: IOMMU: unit 0 at 0xfed90000 (segment 0, 4 KiB of registers): 9 PCI scope(s), I/O APIC 0 (source ID 0xff00)",
        ),
        (
            "intuence-kernel: PCIe: bus mastering: off on all 7 functions before any driver attached: true",
            "intuence-kernel: PCIe: bus mastering: off on all 9 functions before any driver attached: true",
        ),
        (
            "intuence-kernel: PCIe: bus mastering: on for exactly the 2 attached function(s) (00:02.0 domain 1, 00:03.0 domain 2) and the 0 bridge(s) above them, off on the other 5; IOMMU translating true; consistent true",
            "intuence-kernel: PCIe: bus mastering: on for exactly the 2 attached function(s) (00:02.0 domain 1, 00:03.0 domain 2) and the 0 bridge(s) above them, off on the other 7; IOMMU translating true; consistent true",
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
mod paths;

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
                // Nor are the words of a check not measured, which `unmeasured` judges (TASKS item 278).
                assert!(!start.contains(&NOT_MEASURED));
                // A network not checked stays a failure here too (TASKS item 288, owner item 496's N1).
                assert!(start.contains(&crate::NOT_CHECKED));
                start.retain(|f| !first_program::WITH_A_PROGRAM.contains(f));
                start.push(LATE_TIMER);
                start.push(NOT_MEASURED);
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
                    "intuence-kernel: sealed image: a map of its ",
                    "intuence-kernel: code integrity: page ",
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
            let sealed = |m: &&String| m.starts_with("intuence-kernel: sealed image: ");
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
                .map(|m| m.get(..40).unwrap_or(m.as_str()))
                .collect();
            assert_eq!(
                begins,
                [
                    "intuence-boot: kernel signature verified",
                    "intuence-kernel: virtio-net: 52:54:00:aa",
                    "intuence-kernel: virtio-net TX: ",
                    "intuence-kernel: virtio-net ping: 10.0.2",
                    "intuence-kernel: virtio-net TFTP: initra",
                    "intuence-kernel: virtio-net initramfs: t",
                    "intuence-kernel: boot verdict: ",
                    "intuence-kernel: alpha: the picture is o",
                    "intuence-kernel: alpha: the picture: wor",
                    framekernel::alpha_page::RECORDED,
                    HALT_LINE.get(..40).unwrap(),
                ]
            );
        }
    }

    /// The records of run 47278680600, where the package was started under KVM for the first time.
    #[test]
    fn under_kvm_one_check_more_may_fail_and_only_by_its_two_lines() {
        const MISSING: &str = "intuence-kernel: I/O APIC: IRTE 5 not present: 10 interrupts arrived in 100 ms; fault recorded: none; IRTE restored, 5 interrupts arrived on CPU 1 (APIC ID 1) again: true; consistent false: I/O APIC failed";
        const SOURCE: &str = "intuence-kernel: I/O APIC: IRTE 5 checking source ID 0xff01 instead of 0xff00: 10 interrupts arrived in 100 ms; fault recorded: none; IRTE restored, 5 interrupts arrived on CPU 1 (APIC ID 1) again: true; consistent false: I/O APIC failed";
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
        let third = "intuence-kernel: I/O APIC: remapped: 3 PIT interrupts arrived on CPU 1 (APIC ID 1) through IRTE 5 in 2000 ms, 0 on other CPUs; fault recorded: none; consistent false: I/O APIC failed";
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
        let words = "Intuence Operating System\nQEMU: 11.1.3. Intuence Operating System was tested with 11.1.3.\n";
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

    /// The start files look for the end of the kernel's own line that refuses its timer, and so does every boot that
    /// `cargo xtask` judges (TASKS item 269).
    #[test]
    fn the_refused_timer_s_words_are_the_kernel_s() {
        let timer = include_str!("../../../framekernel/frame/src/timer.rs");
        assert_eq!(
            timer
                .matches(&format!("){}\",", crate::TIMER_WRONG))
                .count(),
            1
        );
        assert!(crate::boot_failures().contains(&crate::TIMER_WRONG));
        assert_eq!(crate::package::texts().timer_wrong, crate::TIMER_WRONG);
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
            timer_wrong: "x".into(),
            too_little: "m".into(),
            unmeasured: "u".into(),
            unmeasured_text: vec!["w".into()],
            stops: crate::package::STOPS,
        };
        let files = alpha_package::launcher::write(&texts);
        let script = files.iter().find(|f| f.name == "start.sh").unwrap();
        let script = String::from_utf8_lossy(&script.bytes);
        for words in [
            "say \"QEMU: $version. N was tested with ",
            "say \"Processor: this computer's own, through KVM.\"",
            "say \"Processor: QEMU's software processor, ",
            "say \"\" \"N started, checked itself and finished. Its result:\" \"  ${result:-$verdict}\"",
            // Ctrl+C: "Stopped." first, through the rows of a start that had not finished (TASKS item 338).
            "unfinished \"Stopped.\"",
            "if [ \"$1\" = \"It ended before N had finished.\" ]; then say \"\"; else say \"\" \"$1\"; fi",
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

    /// TASKS item 338, after the pull request's first run on Windows: each change that package-test makes to a start
    /// file is in both start files, as the package fills them, in one place each, so that a start on Windows gets the
    /// 64 MiB and the processor below the baseline as a start elsewhere does. The control: a change that is nowhere, or
    /// twice, is refused.
    #[test]
    fn each_change_to_a_start_file_is_in_one_place_of_either() {
        let files = alpha_package::launcher::write(&crate::package::texts());
        for name in ["start.sh", "start.cmd"] {
            let file = files.iter().find(|file| file.name == name).expect(name);
            let text = String::from_utf8(file.bytes.clone()).expect("UTF-8");
            for changes in [less_memory(name), below_the_baseline(name)] {
                let changed = rewritten(&text, &changes).unwrap_or_else(|e| panic!("{name}: {e}"));
                for (from, to) in &changes {
                    assert!(
                        !changed.contains(from.as_str()) && changed.contains(to.as_str()),
                        "{name}: {from:?}"
                    );
                }
            }
            // The memory's row reads the start file's own line that begins with -m, which then says 64.
            let memory = rewritten(&text, &less_memory(name)).expect("the memory");
            let lines = memory
                .lines()
                .filter(|line| line.trim_start().starts_with("-m 64M "));
            assert_eq!(lines.count(), 1, "{name}");
        }
        assert_eq!(
            rewritten("a b", &[("a".into(), "c".into())]).expect("one"),
            "c b"
        );
        assert!(rewritten("a b", &[("x".into(), "c".into())]).is_err());
        assert!(rewritten("a a", &[("a".into(), "c".into())]).is_err());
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

    /// TASKS item 278: a check not measured is named under the result with the kernel's rows, and is let through only
    /// where the record shows a slow host by another sign; the last line and the job's page name it.
    #[test]
    fn a_check_not_measured_is_told_of_and_needs_a_sign_of_a_slow_host() {
        use framekernel::alpha_page::RECORDED;
        let result = "82 of 84 checks passed. 1 FAILED, 1 not measured. Please report it.";
        let wait = "intuence-kernel: wait queues: timed waits: ticks lost 7 and 2, boot flow away 0 per mille, run 8 of 8 (after a stalled run): wait timing not measured";
        let log = format!(
            "{wait}\n{BOOT_VERDICT}degraded: 82 of 84 proofs passed; not measured: wait timing; failed: speculation controls\n{RECORDED}{result}\n{RECORDED_UNMEASURED}wait timing\n"
        );
        let rows: String = UNMEASURED_TEXT
            .lines()
            .map(|row| format!("    {row}\n"))
            .collect();
        assert_eq!(
            told(&log),
            Ok(format!(
                " started, checked itself and finished. Its result:\n  {result}\n  FAILED: speculation controls\n  NOT MEASURED: wait timing\n{rows}The full record is in "
            ))
        );
        // No word in it calls the result one that needs no report.
        assert!(calming(UNMEASURED_TEXT).is_empty());
        // Without another sign of a slow host, it is a failure; with one, the names.
        let refused = unmeasured(&log).unwrap_err();
        assert!(
            refused.contains("no other sign of a slow host"),
            "{refused}"
        );
        // The calibration's disturbed windows are no sign (the coordinating session's check): a record with them
        // alone before eight runs measured again is a failure, as the kernel's flag is not set by them either.
        let calibration = "intuence-kernel: APIC timer calibrated against the PIT: 1000 kHz (divide by 16), TSC 3000 MHz (1024 disturbed windows discarded)\nintuence-kernel: calibration: disturbed 50 ms window: start 43 us, end 120, reading 43 (limit 100); min 43, 120, 43; 632 short, 78 long in 10240 ms";
        assert!(!slow_host_shown(calibration));
        assert!(
            unmeasured(&format!("{calibration}\n{log}"))
                .is_err_and(|e| e.contains("no other sign of a slow host"))
        );
        let sign = "intuence-kernel: scheduler: window of 523 ms, run 1, 0 s of 30 spent: CPU 0's 15th switch at 612 ms, longest gap 40 ms: stalled, run again";
        for signed in [format!("{sign}\n{log}"), format!("{LATE_TIMER}\n{log}")] {
            assert_eq!(unmeasured(&signed), Ok(Some("wait timing")));
        }
        // A record that says it without the line of the names is refused too.
        let unnamed = format!("{sign}\n{wait}\n");
        assert!(unmeasured(&unnamed).is_err());
        assert_eq!(
            unmeasured(&format!("{sign}\n{RECORDED}all 84 checks passed.\n")),
            Ok(None)
        );
        // The last line, and the job's page, name them once each, and say how many starts had them.
        let said = unmeasured_line(&["wait timing".into(), "wait timing".into()]).unwrap();
        assert!(
            said.contains("not measured: wait timing, in 2 of its starts"),
            "{said}"
        );
        assert_eq!(unmeasured_line(&[]), None);
    }

    /// The CPU accounting proof's line with its first clause `hundredth`, its second `tenth` and its busy time `busy`,
    /// in the kernel's words for two processors, and how the kernel ends it: written for these tests.
    fn accounting(hundredth: &str, tenth: &str, busy: &str) -> String {
        let end = match (hundredth, tenth, busy) {
            ("true", "true", "true") => "",
            ("true", "not measured", "true") => ": CPU accounting not measured",
            _ => ": scheduler failed",
        };
        format!(
            "{ACCOUNTING}1 for 1 s: each one's wait the other's run within 1% and a tick {hundredth} (ran 505 and 497 ms, waited 497 and 505 ms), each one's run its own measure within 10% {tenth} (447 and 486 ms of 503 and 496 ms in window 2 of 2, time it ran unseen 56 and 10 ms, at most a twentieth of its run), its processor's busy time in that window their runs within a tick {busy} (999 and 999 ms), both preempted true; a thread that yielded 20 times gave the processor up 21 times; moved 4 times, counted 4; every processor's busy, idle and running stretch its clock since its start on 2 of 2; accounting at a switch 27 ns (B25's 20 ns, a trend, judging nothing); ended true{end}"
        )
    }

    /// The CPU accounting proof's line on a machine of one processor, its clauses as [`accounting`]'s, in the kernel's
    /// words for one processor (TASKS item 297): written for these tests.
    fn accounting_one(hundredth: &str, tenth: &str, busy: &str) -> String {
        let end = match (hundredth, tenth, busy) {
            ("true", "true", "true") => "",
            ("true", "not measured", "true") => ": CPU accounting not measured",
            _ => ": scheduler failed",
        };
        format!(
            "{ACCOUNTING}0 for 1 s: each one's wait the other's run within 1% and a tick {hundredth} (ran 1037 and 1168 ms, waited 1171 and 1040 ms), each one's run its own measure within 10% {tenth} (468 and 524 ms of 496 and 566 ms in window 2 of 2, time it ran unseen 27 and 41 ms, at most a twentieth of its run), its processor's busy time in that window each one's run and wait within a tick (10000000 ns) {busy} (1066 and 1066 ms of 1066 ms), both preempted true; a thread that yielded 20 times gave the processor up 21 times; moves need two processors taking part (1): not run; every processor's busy, idle and running stretch its clock since its start on 1 of 1; accounting at a switch 115 ns (B25's 20 ns, a trend, judging nothing); ended true{end}"
        )
    }

    /// A sign of a slow host that is not the accounting proof's own: a scheduler window that stalled and was run again,
    /// as `slow_host_shown` reads it. Written for these tests.
    const STALLED: &str = "intuence-kernel: scheduler: window of 517 ms, run 1, 0 s of 30 spent: CPU 1's 9th switch at 588 ms, longest gap 61 ms: stalled, run again";

    /// A start's record with `before` ahead of the accounting line `said` and `after` behind it, and the kernel's verdict
    /// and the start file's lines for one check not measured.
    fn record(before: &str, said: &str, after: &str) -> String {
        use framekernel::alpha_page::RECORDED;
        format!(
            "{before}\n{said}\n{after}\n{BOOT_VERDICT}degraded: 85 of 87 proofs passed; not measured: CPU accounting; failed: speculation controls\n{RECORDED}85 of 87 checks passed. 1 FAILED, 1 not measured. Please report it.\n{RECORDED_UNMEASURED}CPU accounting\n"
        )
    }

    /// TASKS item 295 (R295-4, owner item 518): the accounting proof's 10% clause not measured is let through where its
    /// 1% clause and its busy time held and a sign of a slow host came before it, and is told of as TASKS item 278's
    /// checks are. The start's marker holds the clause's words up to its verdict; every boot's holds "true".
    #[test]
    fn accounting_not_measured_is_let_through_with_a_sign_before_it() {
        let said = accounting("true", "not measured", "true");
        assert_eq!(accounting_clause(&record(STALLED, &said, "")), Ok(()));
        assert_eq!(
            unmeasured(&record(STALLED, &said, "")),
            Ok(Some("CPU accounting"))
        );
        let told = unmeasured_line(&["CPU accounting".into()]).unwrap();
        assert!(
            told.contains("not measured: CPU accounting, in 1 of its starts"),
            "{told}"
        );
        // A late APIC timer is a sign as well, and a line whose clause held needs none.
        let late = format!("intuence-kernel: APIC timer: run 1{LATE_TIMER}");
        assert_eq!(accounting_clause(&record(&late, &said, "")), Ok(()));
        assert_eq!(
            accounting_clause(&accounting("true", "true", "true")),
            Ok(())
        );
        assert_eq!(accounting_clause("intuence-kernel: no such line"), Ok(()));
        for accel in [Accel::Tcg, Accel::Kvm] {
            let machine = Settings {
                accel,
                ..Settings::default()
            }
            .of_the_package();
            let start = scenario(&machine, TESTED).markers;
            assert!(start.iter().any(|m| m == TENTH), "{accel:?}");
            assert!(!start.iter().any(|m| m == TENTH_TRUE), "{accel:?}");
        }
    }

    /// TASKS item 295 (R295-4): without any sign of a slow host, the clause not measured is refused.
    #[test]
    fn accounting_not_measured_without_a_sign_is_refused() {
        let said = accounting("true", "not measured", "true");
        let refused = unmeasured(&record("", &said, "")).unwrap_err();
        assert!(
            refused.contains("no other sign of a slow host before it"),
            "{refused}"
        );
    }

    /// TASKS item 295 (R295-4): a sign of a slow host after the accounting line is not one before it.
    #[test]
    fn accounting_not_measured_with_its_sign_only_after_it_is_refused() {
        let said = accounting("true", "not measured", "true");
        let log = record("", &said, STALLED);
        assert!(slow_host_shown(&log));
        let refused = accounting_clause(&log).unwrap_err();
        assert!(
            refused.contains("no other sign of a slow host before it"),
            "{refused}"
        );
    }

    /// TASKS item 295 (R295-4): where the 1% clause did not hold, the 10% clause not measured is refused, sign or none.
    #[test]
    fn accounting_not_measured_with_its_hundredth_clause_false_is_refused() {
        let said = accounting("false", "not measured", "true");
        let refused = accounting_clause(&record(STALLED, &said, "")).unwrap_err();
        assert!(refused.contains("its 1% clause did not hold"), "{refused}");
    }

    /// TASKS item 295 (R295-4): where the busy time did not hold, the 10% clause not measured is refused, sign or none.
    #[test]
    fn accounting_not_measured_with_its_busy_clause_false_is_refused() {
        let said = accounting("true", "not measured", "false");
        let refused = accounting_clause(&record(STALLED, &said, "")).unwrap_err();
        assert!(refused.contains("its busy time did not hold"), "{refused}");
    }

    /// TASKS item 295 (R295-4): a 10% clause that failed is a failure, with a sign of a slow host before it too.
    #[test]
    fn accounting_false_with_a_sign_is_refused() {
        let said = accounting("true", "false", "true");
        let refused = unmeasured(&record(STALLED, &said, "")).unwrap_err();
        assert!(
            refused.contains("10% clause is neither true nor not measured"),
            "{refused}"
        );
    }

    /// TASKS item 297 (owner item 530): on one processor, each thread's run and wait against its processor's busy time
    /// stands for the busy time, and the 10% clause not measured is let through as on more, with a sign before it.
    #[test]
    fn one_processor_s_not_measured_is_let_through_where_each_run_and_wait_held() {
        let said = accounting_one("true", "not measured", "true");
        assert_eq!(processors(&said), Some(1));
        assert!(busy_held(&said));
        assert_eq!(
            unmeasured(&record(STALLED, &said, "")),
            Ok(Some("CPU accounting"))
        );
        assert_eq!(
            accounting_clause(&accounting_one("true", "true", "true")),
            Ok(())
        );
    }

    /// TASKS item 297: on one processor, without a sign before the line, with the 1% clause false or with each run and
    /// wait off the busy time, the 10% clause not measured is refused.
    #[test]
    fn one_processor_s_not_measured_is_refused_without_its_terms() {
        let said = accounting_one("true", "not measured", "true");
        let refused = accounting_clause(&record("", &said, "")).unwrap_err();
        assert!(
            refused.contains("no other sign of a slow host before it"),
            "{refused}"
        );
        let said = accounting_one("false", "not measured", "true");
        let refused = accounting_clause(&record(STALLED, &said, "")).unwrap_err();
        assert!(refused.contains("its 1% clause did not hold"), "{refused}");
        let said = accounting_one("true", "not measured", "false");
        let refused = accounting_clause(&record(STALLED, &said, "")).unwrap_err();
        assert!(refused.contains("its busy time did not hold"), "{refused}");
    }

    /// TASKS item 297: the one processor's words stand for the busy time on a machine of one alone, and the clause it
    /// had before, "not run", stands for nothing.
    #[test]
    fn one_processor_s_words_count_on_one_processor_alone() {
        // The one processor's words in a line of two processors.
        let two = accounting("true", "not measured", "true").replace(
            "their runs within a tick true (999 and 999 ms)",
            "each one's run and wait within a tick (10000000 ns) true (999 and 999 ms of 999 ms)",
        );
        assert_eq!(processors(&two), Some(2));
        assert!(two.contains(BUSY_ONE_TRUE) && !two.contains(BUSY_TRUE));
        let refused = accounting_clause(&record(STALLED, &two, "")).unwrap_err();
        assert!(refused.contains("its busy time did not hold"), "{refused}");
        // The two processors' words in a line of one.
        let one = accounting_one("true", "not measured", "true").replace(
            "each one's run and wait within a tick (10000000 ns) true (1066 and 1066 ms of 1066 ms)",
            "their runs within a tick true (1066 and 1066 ms)",
        );
        assert!(one.contains(BUSY_TRUE) && !one.contains(BUSY_ONE_TRUE));
        let refused = accounting_clause(&record(STALLED, &one, "")).unwrap_err();
        assert!(refused.contains("its busy time did not hold"), "{refused}");
        // The words before TASKS item 297.
        let before = accounting_one("true", "not measured", "true").replace(
            "in that window each one's run and wait within a tick (10000000 ns) true (1066 and 1066 ms of 1066 ms)",
            "against their runs needs a processor apart from the boot flow's: not run",
        );
        assert!(
            before.contains(": not run, both preempted true"),
            "{before}"
        );
        let refused = accounting_clause(&record(STALLED, &before, "")).unwrap_err();
        assert!(refused.contains("its busy time did not hold"), "{refused}");
        // A line that says no number of processors.
        assert_eq!(processors("intuence-kernel: no such line"), None);
        assert!(!busy_held(&format!("{ACCOUNTING}0 {BUSY_ONE_TRUE}")));
    }

    /// TASKS item 295 (R295-4): the boots of ours still refuse the clause not measured, whatever its line says, by
    /// their marker and by the words they fail on.
    #[test]
    fn the_boots_still_refuse_accounting_not_measured() {
        let said = accounting("true", "not measured", "true");
        let log = record(STALLED, &said, "");
        for accel in [Accel::Tcg, Accel::Kvm] {
            let boot = alpha::scenario(
                &Settings {
                    accel,
                    ..Settings::default()
                }
                .of_the_package(),
            );
            assert!(boot.markers.iter().any(|m| m == TENTH_TRUE), "{accel:?}");
            assert!(boot.failures.contains(&NOT_MEASURED), "{accel:?}");
            let markers: Vec<&str> = boot.markers.iter().map(String::as_str).collect();
            let refused = crate::verdict_so_far(&log, &log, &boot.failures, &markers);
            assert!(
                refused.as_ref().is_some_and(|r| r
                    .as_ref()
                    .is_err_and(|e| e.contains("a proof could not be measured"))),
                "{accel:?}: {refused:?}"
            );
        }
        // The kernel's markers hold this file's words for the line's clauses.
        for cpus in [1, 2] {
            let markers = crate::accounting_markers(cpus).concat();
            assert!(markers.contains(ACCOUNTING) && markers.contains(TENTH_TRUE));
            assert!(markers.contains(HUNDREDTH_TRUE));
        }
        assert!(crate::accounting_markers(2).concat().contains(BUSY_TRUE));
        // On one processor, each thread's run and wait against the busy time (TASKS item 297).
        let one = crate::accounting_markers(1).concat();
        assert!(one.contains(BUSY_ONE_TRUE) && !one.contains(BUSY_TRUE));
        assert!(!one.contains("apart from the boot flow's"));
    }

    /// No start whose result is no good one says that nothing is wrong, on neither screen. Of everything that the start
    /// files can print, one sentence says so (the other line with such a word prints nothing: it asks for the end of a
    /// good result), and they say that one behind the result alone, where it is one of the two good ones (`a_late_timer_is_told_of_behind_the_result` in `alpha-package`). The last page says "expected" in prose only
    /// where its result is one, and elsewhere only as a failed check's mark where the result asks for a report (owner
    /// item 500). The refused timer's lines (TASKS item 269) are the only others, each one whole line
    /// matched exactly (owner item 499): in each file, its condition, and the row that quotes the kernel.
    #[test]
    fn nobody_who_is_asked_to_report_hears_that_nothing_is_wrong() {
        let texts = package::texts();
        let files = alpha_package::launcher::write(&texts);
        let (passed, expected) = (&texts.passed, &texts.expected);
        let (system, wrong) = (&texts.name, &texts.timer_wrong);
        let words = wrong.trim_start_matches(": ");
        for (name, remark, asks, refused) in [
            (
                "start.sh",
                "#",
                format!("'{passed}' | *'{expected}')"),
                [
                    // A condition that prints nothing.
                    format!("if recorded '{wrong}'; then"),
                    // A quote of the kernel's failure word.
                    format!("say \"$ended Its record, {LOG}, says \\\"{words}\\\".\" \\"),
                ],
            ),
            (
                "start.cmd",
                "rem ",
                format!("if \"%result:*{expected}=%\"==\"\" goto late"),
                [
                    // A condition that prints nothing.
                    format!(
                        "\"%system%\\findstr.exe\" /l /c:\"{wrong}\" {LOG} >nul 2>nul && goto refused_timer"
                    ),
                    // A quote of the kernel's failure word.
                    format!(
                        "echo It ended before {system} had finished. Its record, {LOG}, says \"{words}\"."
                    ),
                ],
            ),
        ] {
            let file = files.iter().find(|file| file.name == name).unwrap();
            let text = String::from_utf8_lossy(&file.bytes);
            let printed: Vec<&str> = text
                .lines()
                .filter(|line| !line.trim_start().starts_with(remark))
                .collect();
            // Each of them is in the file once, as it is, and no other line goes with it.
            for line in &refused {
                let found = printed
                    .iter()
                    .filter(|printed| printed.trim() == line.as_str());
                assert_eq!(found.count(), 1, "{name}: {line}");
            }
            let printed: Vec<&str> = printed
                .into_iter()
                .filter(|printed| !refused.iter().any(|line| printed.trim() == line.as_str()))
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
        // Each of them again on a network that is not QEMU's own, where the network card's check did not fail (TASKS
        // item 288).
        let mut tallies = Vec::new();
        for failed in boots {
            let mut tally = Tally::new();
            for &proof in Proof::ALL {
                tally.record(proof, !failed.contains(&proof));
            }
            tallies.push(tally);
            if tally.passed(Proof::NetworkCard) {
                tally.record_unchecked(Proof::NetworkCard);
                tallies.push(tally);
            }
        }
        let (mut asked, mut calm) = (0, 0);
        for tally in tallies {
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
                    // A result too long for one row goes on in the next, and may break "Please report it." in two.
                    let result = result_of(&page);
                    if alpha_page::is_good(&result) {
                        calm += 1;
                    } else {
                        asked += 1;
                        // Owner item 500: "expected here" only as a failure's mark (TASKS item 282).
                        assert_eq!(calming(&unmarked(&page)), [""; 0], "{page}");
                        assert!(result.ends_with(alpha_page::REPORT), "{page}");
                    }
                }
            }
        }
        // On each of the two machines: no failure, and "speculation controls" alone (twice in the list). Under KVM
        // the filter's check too, alone and beside it. None of them on a network that is not QEMU's own: of the boots'
        // tallies, all but the two in which the network card's check failed have that one too.
        let tallies = 2 * (1 + 2 * Proof::ALL.len()) - 2;
        assert_eq!((asked, calm), (2 * parts.len() * tallies - 8, 8));
    }

    /// The rows of `page` that hold its result: the row "  RESULT: …", and those that go on behind the same margin.
    fn result_rows(rows: &[&str]) -> std::ops::RangeInclusive<usize> {
        let at = rows
            .iter()
            .position(|row| row.starts_with("  RESULT: "))
            .unwrap();
        let mut end = at;
        while rows
            .get(end + 1)
            .is_some_and(|row| row.starts_with("          "))
        {
            end += 1;
        }
        at..=end
    }

    /// The result of `page` as one line, without "RESULT:", however many rows it takes there.
    fn result_of(page: &str) -> String {
        let rows: Vec<&str> = page.lines().collect();
        let result: Vec<&str> = rows[result_rows(&rows)]
            .iter()
            .map(|row| row.trim())
            .collect();
        result.join(" ").trim_start_matches("RESULT: ").to_string()
    }

    /// `page` without the marks that owner item 500 allows (TASKS item 282): "(expected here)" and "(N of them expected
    /// here)", in the rows of a result that ends "Please report it." and on a failed check's row. A mark anywhere else,
    /// or in any other form, stays, and is heard.
    fn unmarked(page: &str) -> String {
        let rows: Vec<&str> = page.lines().collect();
        let at = result_rows(&rows);
        let reports = result_of(page).ends_with(alpha_page::REPORT);
        let rows: Vec<String> = rows
            .iter()
            .enumerate()
            .map(|(n, &row)| {
                if reports && (at.contains(&n) || row.starts_with("  FAILED: ")) {
                    without_marks(row)
                } else {
                    row.to_string()
                }
            })
            .collect();
        rows.join("\n")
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

    /// The words of a start of the whole machine under the software processor, whose speculation controls fail as
    /// expected there, with `verdict`, and its log: as `tells` reads them.
    fn whole_machine(verdict: &str, unmeasured: Option<&str>) -> (String, String, String) {
        let mut log = format!("{BOOT_VERDICT}{verdict}\n");
        let result = alpha::result(&log, Accel::Tcg, alpha::WORKED).unwrap();
        // The record as the kernel writes it, with a row for each failure (TASKS item 264).
        log += &alpha::record(&log, Accel::Tcg, alpha::WORKED).unwrap();
        let unmeasured_line = unmeasured.map(|names| format!("{RECORDED_UNMEASURED}{names}\n"));
        assert_eq!(
            unmeasured_line.is_some_and(|line| log.contains(&line)),
            unmeasured.is_some(),
            "{log}"
        );
        (told(&log).unwrap(), log, result)
    }

    /// TASKS item 264, M3: the record's failure rows are no more failures. Where a check fails beside the one that the
    /// machine expects, the record has a row for each, and the start file names both once, as the verdict does; it is
    /// told so, and nothing beside it is heard. No row of any check that fails alone, on either processor, with its text,
    /// is one of a boot's failure markers.
    #[test]
    fn the_record_s_failure_rows_are_counted_once() {
        let total = Proof::ALL.len();
        let verdict = format!(
            "degraded: {} of {total} proofs passed; failed: speculation controls, CPU accounting",
            total - 2
        );
        let (words, log, result) = whole_machine(&verdict, None);
        let rows: Vec<&str> = log
            .lines()
            .filter(|line| line.starts_with(alpha_page::RECORDED_FAILED))
            .collect();
        assert_eq!(rows.len(), 2, "{log}");
        assert!(
            rows[1].contains("speculation controls (expected here). "),
            "{log}"
        );
        assert!(
            result.contains(" 2 FAILED (1 of them expected here). "),
            "{result}"
        );
        assert_eq!(words.matches("FAILED: ").count(), 1, "{words}");
        assert!(
            words.contains("\n  FAILED: speculation controls, CPU accounting\n"),
            "{words}"
        );
        assert_eq!(tells(&words, &log, Accel::Tcg, alpha::WORKED), Ok(()));
        assert_eq!(heard(&words, &result), [""; 0]);
        let markers = crate::boot_failures();
        for &proof in Proof::ALL {
            for accel in [Accel::Tcg, Accel::Kvm] {
                let one = format!(
                    "{BOOT_VERDICT}degraded: {} of {total} proofs passed; failed: {}\n",
                    total - 1,
                    proof.name()
                );
                let record = alpha::record(&one, accel, alpha::WORKED).unwrap();
                let row = record
                    .lines()
                    .find(|line| line.starts_with(alpha_page::RECORDED_FAILED))
                    .unwrap();
                let found: Vec<&&str> = markers.iter().filter(|m| row.contains(**m)).collect();
                assert_eq!(found, [&""; 0], "{row}");
            }
        }
    }

    /// TASKS item 298: owner item 500's marks, on a result that asks for a report, are no calming words in the start
    /// file's words either. A check not measured beside a failure that the machine expects, as items 278 and 518 let
    /// one through, is told with its mark and not refused; so is a second failure beside it.
    #[test]
    fn a_marked_result_with_a_check_not_measured_is_told() {
        let total = Proof::ALL.len();
        for (verdict, unmeasured, mark) in [
            (
                format!(
                    "degraded: {} of {total} proofs passed; not measured: CPU accounting; failed: speculation controls",
                    total - 2
                ),
                Some("CPU accounting"),
                " 1 FAILED (expected here), 1 not measured. ",
            ),
            (
                format!(
                    "degraded: {} of {total} proofs passed; not measured: wait timing; failed: speculation controls",
                    total - 2
                ),
                Some("wait timing"),
                " 1 FAILED (expected here), 1 not measured. ",
            ),
            (
                format!(
                    "degraded: {} of {total} proofs passed; failed: speculation controls, CPU accounting",
                    total - 2
                ),
                None,
                " 2 FAILED (1 of them expected here). ",
            ),
        ] {
            let (words, log, result) = whole_machine(&verdict, unmeasured);
            assert!(
                result.contains(mark) && result.ends_with(alpha_page::REPORT),
                "{result}"
            );
            // The words hold "expected", and only in the mark.
            assert_eq!(calming(&words), [format!("  {result}").as_str()], "{words}");
            assert_eq!(heard(&words, &result), [""; 0], "{words}");
            assert_eq!(tells(&words, &log, Accel::Tcg, alpha::WORKED), Ok(()));
        }
    }

    /// TASKS item 298: beside a marked result that asks for a report, every other calming word is still heard, and so
    /// is a mark on any other line or in any other form.
    #[test]
    fn a_calming_word_beside_a_marked_report_is_still_heard() {
        let total = Proof::ALL.len();
        let verdict = format!(
            "degraded: {} of {total} proofs passed; not measured: CPU accounting; failed: speculation controls",
            total - 2
        );
        let (words, log, _) = whole_machine(&verdict, Some("CPU accounting"));
        assert_eq!(tells(&words, &log, Accel::Tcg, alpha::WORKED), Ok(()));
        for (before, after) in [
            ("Is it busy?\n", ""),
            ("", "\n  That is no fault.\n"),
            ("", "\nNormal."),
            ("", "\n  (expected here)\n"),
            ("As expected.\n", ""),
            ("", "\n  1 FAILED (2 expected here)\n"),
        ] {
            let more = format!("{before}{words}{after}");
            let refused = tells(&more, &log, Accel::Tcg, alpha::WORKED).unwrap_err();
            assert!(refused.contains("and beside it stands"), "{refused}");
        }
        // On the result's own line, a bracket in another form is no mark: "expected" is heard in it.
        for other in [
            " (x of them expected here)",
            " ( of them expected here)",
            " (expected  here)",
            " (expected)",
        ] {
            let result = format!(
                "85 of {total} checks passed. 1 FAILED{other}, 1 not measured. Please report it."
            );
            let words = format!("Its result:\n  {result}\n");
            assert_eq!(
                heard(&words, &result),
                [format!("  {result}").as_str()],
                "{result}"
            );
        }
    }

    /// TASKS item 298: a mark on a result that does not end "Please report it." is heard (owner item 500), wherever the
    /// result ends otherwise; and nothing is heard beside a good one.
    #[test]
    fn a_mark_on_a_result_that_asks_for_no_report_is_heard() {
        for result in [
            "85 of 87 checks passed. 1 FAILED (expected here), 1 not measured.",
            "85 of 87 checks passed. 2 FAILED (1 of them expected here).",
            "85 of 87 checks passed. 1 FAILED (expected here), 1 not measured. Please report",
        ] {
            let line = format!("  {result}");
            let words =
                format!("Its result:\n{line}\n  FAILED: speculation controls (expected here)\n");
            assert_eq!(
                heard(&words, result),
                [
                    line.as_str(),
                    "  FAILED: speculation controls (expected here)"
                ],
                "{result}"
            );
        }
        let good = "86 of 87 checks passed. 1 FAILED, as expected here.";
        assert_eq!(heard(&format!("  {good}\n"), good), [""; 0]);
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
            timer_wrong: crate::TIMER_WRONG.into(),
            too_little: framekernel::bootproof::TOO_LITTLE_MEMORY.into(),
            unmeasured: "u".into(),
            unmeasured_text: vec!["w".into()],
            stops: crate::package::STOPS,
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
        let log = "intuence-kernel: wall clock: 2026-12-04T00:00:05Z (Unix time 1796342405.007), from the CMOS RTC\n";
        assert_eq!(right_time(log, 1_796_342_400, 1_796_342_460), Ok(()));
        assert!(right_time(log, 1_796_342_409, 1_796_342_460).is_err());
        assert!(right_time(log, 1_796_342_300, 1_796_342_401).is_err());
        assert!(right_time("", 0, u64::MAX / 2).is_err());
    }

    /// A pull request has the package started for the same files as a push to `main`, the whole
    /// kernel and loader among them (TASKS item 293). A file that is named there and has moved would
    /// no longer be looked at.
    #[test]
    fn the_package_is_started_for_the_same_files_on_main() {
        let root = crate::repo_root();
        let text = fs::read_to_string(root.join(".github/workflows/package.yml")).unwrap();
        let lists = super::paths::lists(&text);
        let [asked, merged] = lists.as_slice() else {
            panic!("{} lists", lists.len());
        };
        let only = |list: &[&str], other: &[&str]| -> Vec<String> {
            list.iter()
                .filter(|path| !other.contains(path))
                .map(|path| path.to_string())
                .collect()
        };
        assert!(
            asked == merged,
            "the two lists of paths differ: only pull_request's names {:?}, only push's names {:?}, \
             and the order must be the same",
            only(asked, merged),
            only(merged, asked)
        );
        assert!(asked.contains(&"framekernel/**") && asked.contains(&"boot/**"));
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
