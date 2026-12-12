//! The groups of tests, each a few starts of the package, and each start's results held against
//! `docs/engineering/QA.md`'s list.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::host_checks::{self, Personal};
use crate::leftover;
use crate::letters::{Letters, Screen};
use crate::options::{Group, Options, Run, USAGE};
use crate::plant::{self, PLANTS};
use crate::ppm;
use crate::record::{self, Record};
use crate::report::{Outcome, Report};
use crate::screens::{self, Last, Screens};
use crate::shim::{self, Change};
use crate::start::{self, Answer, Ending, Hold, HoldFrom, Plan, Seen, Unpacked};
use crate::system;
use crate::{Error, PRODUCT, Result, error};

/// The letters built in: the glyphs the pages use.
const LETTERS: &str = include_str!("../tests/fixtures/letters.txt");

/// The tests no group of this tool runs, each with why: a person does them.
pub const FOR_A_PERSON: &[(&str, &str)] = &[
    (
        "A2",
        "whether the unpacked folder plainly shows the one thing to start is a person's to judge",
    ),
    (
        "C4",
        "the time from opening the tester's page to the last page is a person's",
    ),
    (
        "D7",
        "making the window larger and smaller is a person's; the tool reads its first size",
    ),
    ("D8", "clicking into the window and out again is a person's"),
    ("E10", "reporting a fault as the page says is a person's"),
    (
        "F1",
        "closing the window and answering QEMU's question is a person's; the tool ends it from outside",
    ),
    (
        "F4",
        "letting the computer sleep is never done by this tool",
    ),
    (
        "item 472",
        "the lines a person pastes into a terminal: the tool opens no port to fetch from",
    ),
];

/// Runs what `options` asks for.
pub fn run(options: &Options, out: &mut dyn Write) -> Result<u8> {
    match options {
        Options::Help => {
            writeln!(out, "{USAGE}")?;
            Ok(0)
        }
        Options::List => {
            list(out)?;
            Ok(0)
        }
        Options::Read { letters, pictures } => {
            let letters = load_letters(letters.as_deref())?;
            let mut unknown = 0;
            for picture in pictures {
                let image = ppm::parse(&std::fs::read(picture)?)?;
                let screen = letters.read(&image);
                writeln!(
                    out,
                    "== {}: {} by {}, read at {} times the font's size, {:?}",
                    picture.display(),
                    image.width,
                    image.height,
                    screen.scale,
                    screens::kind(&screen.rows)
                )?;
                out.write_all(screen.text().as_bytes())?;
                for (row, column) in &screen.unknown {
                    writeln!(
                        out,
                        "!! row {}, column {}: no letter of the table",
                        row + 1,
                        column + 1
                    )?;
                }
                unknown += screen.unknown.len();
            }
            Ok(u8::from(unknown > 0))
        }
        Options::Plant {
            source,
            into,
            names,
        } => {
            let copied = plant::copy(source, into, names)?;
            for file in &copied.files {
                writeln!(out, "planted: {}", file.display())?;
            }
            writeln!(
                out,
                "The copy is in {}, a repository of its own: one commit, {}, under the made-up name {} <{}>. A package built from it names that commit, not the project's. Never push the copy, and never publish what is built from it.",
                into.display(),
                copied.commit,
                plant::COPY_NAME,
                plant::COPY_EMAIL
            )?;
            writeln!(
                out,
                "Build it there with `cargo xtask package`, then run the faults group on its file."
            )?;
            Ok(0)
        }
        Options::CheckPlants { source } => match plant::check(source) {
            Ok(lines) => {
                for line in lines {
                    writeln!(out, "{line}")?;
                }
                Ok(0)
            }
            Err(e) => {
                writeln!(out, "{e}")?;
                Ok(1)
            }
        },
        Options::Run(run) => run_groups(run, out),
    }
}

/// `alpha-qa list`.
fn list(out: &mut dyn Write) -> Result<()> {
    writeln!(
        out,
        "Groups, and the tests of docs/engineering/QA.md each runs:"
    )?;
    for (group, name) in Group::ALL {
        let tests = match group {
            Group::File => "A1, A3, A5",
            Group::Start => {
                "B1 and B4 without a window, C1 to C3, D1 to D5, E8, E9, F3, G1, G2, H1 to H3"
            }
            Group::Window => "B1 in a window, D7's first size, F1 ended from outside, F2, G3, G4",
            Group::Machine => {
                "B2, B3 with made-up versions, B4 as user 0, B5, B6, B7, D9, E1 to E5"
            }
            Group::Long => "D6",
            Group::Timer => {
                "the timer (TASKS item 267): QEMU held back from three moments, report 5's rows"
            }
            Group::FullScreen => {
                "a start that fills a Mac's screen (item 473), with QEMU's window replaced by none"
            }
            Group::Faults => {
                "E6, E7, E11, and the last page's other cases, on a package built with a plant"
            }
            Group::Compare => "A4: two files built from one commit",
        };
        writeln!(out, "  {name:8} {tests}")?;
    }
    writeln!(out, "For a person:")?;
    for (test, why) in FOR_A_PERSON {
        writeln!(out, "  {test:8} {why}")?;
    }
    writeln!(out, "Plants:")?;
    for plant in PLANTS {
        writeln!(out, "  {:15} {:4} {}", plant.name, plant.test, plant.what)?;
    }
    Ok(())
}

fn load_letters(path: Option<&Path>) -> Result<Letters> {
    match path {
        Some(path) => Letters::parse(&std::fs::read_to_string(path)?),
        None => Letters::parse(LETTERS),
    }
}

/// Writes to the terminal and to `results.txt` at once.
struct Both<'a> {
    terminal: &'a mut dyn Write,
    file: std::fs::File,
}

impl Write for Both<'_> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.file.write_all(bytes)?;
        self.terminal.write_all(bytes)?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.file.flush()?;
        self.terminal.flush()
    }
}

/// What every group shares.
struct Context<'a> {
    run: &'a Run,
    letters: Letters,
    screens: Screens,
    real: PathBuf,
    personal: Personal,
    report: Report,
    out: Both<'a>,
    hash: String,
    /// The result of an ordinary start without a window in this run, to hold others against.
    baseline: Option<String>,
}

impl Context<'_> {
    fn add(&mut self, test: &str, outcome: Outcome, seen: impl Into<String>) -> Result<()> {
        self.report.add(&mut self.out, test, outcome, seen)
    }

    fn check(&mut self, test: &str, passed: bool, seen: impl Into<String>) -> Result<()> {
        self.report.check(&mut self.out, test, passed, seen)
    }

    fn note(&mut self, words: &str) -> Result<()> {
        writeln!(self.out, "-- {words}")?;
        Ok(())
    }

    /// A new folder in the results' folder.
    fn folder(&self, name: &str) -> Result<PathBuf> {
        for n in 1..1000 {
            let path = self.run.out.join(if n == 1 {
                name.to_owned()
            } else {
                format!("{name}-{n}")
            });
            if !path.exists() {
                return Ok(path);
            }
        }
        error("no new folder for the results")
    }

    /// The package unpacked into a new folder named `name`.
    fn unpacked(&self, name: &str) -> Result<Unpacked> {
        start::unpack(&self.run.package, &self.folder(name)?)
    }

    /// A start, with what its terminal said and its record kept beside the package's folder.
    fn start(&mut self, at: &Unpacked, plan: &Plan, label: &str) -> Result<Seen> {
        let terminal = at.top.join(format!("terminal-{label}.txt"));
        self.note(&format!("start {label}: {}", describe_plan(plan)))?;
        let seen = start::start(
            &at.folder,
            plan,
            &self.real,
            &self.letters,
            &terminal,
            &self.run.out,
        )?;
        keep_record(&at.folder, &at.top, label)?;
        for trouble in &seen.trouble {
            self.note(&format!("start {label}: {trouble}"))?;
        }
        self.note(&format!(
            "start {label} ended: {}; QEMU {}",
            match (seen.status, seen.timed_out) {
                (_, true) => "stopped at its time limit".to_owned(),
                (Some(s), _) => format!(
                    "status {}",
                    s.code().map_or("by a signal".to_owned(), |c| c.to_string())
                ),
                (None, _) => "no status".to_owned(),
            },
            if seen.qemu_left {
                "was still there"
            } else {
                "is gone"
            }
        ))?;
        Ok(seen)
    }

    /// Keeps the pictures of the two pages that D1 and D3 name, and their text.
    fn keep(&mut self, seen: &Seen, label: &str) -> Result<()> {
        let pages = [
            ("page-1", &seen.first, &seen.first_image),
            ("page-2", &seen.last, &seen.last_image),
        ];
        for (page, screen, image) in pages {
            if let (Some(screen), Some(image)) = (screen, image) {
                let stem = self.run.out.join(format!("{label}-{page}"));
                std::fs::write(stem.with_extension("ppm"), image.to_ppm())?;
                std::fs::write(stem.with_extension("txt"), screen.text())?;
            }
        }
        Ok(())
    }
}

fn describe_plan(plan: &Plan) -> String {
    let options = if plan.options.is_empty() {
        "in a window".to_owned()
    } else {
        plan.options.join(" ")
    };
    let mut words = match &plan.change {
        Change::Nothing => format!("sh start.sh {options}"),
        change => format!("sh start.sh {options}, with QEMU's {}", change.to_line()),
    };
    if let Some(hold) = plan.hold {
        words += &format!(
            ", QEMU held back {} ms of every {} from {}",
            hold.stopped.as_millis(),
            (hold.stopped + hold.running).as_millis(),
            hold.from.words()
        );
    }
    if let Some(answer) = &plan.answer {
        words += &format!(", in a terminal of its own, answering {answer:?}");
    }
    words
}

fn run_groups(run: &Run, terminal: &mut dyn Write) -> Result<u8> {
    // Before anything else: the starts that a run cut short left running, as its notes in these
    // results say (T11).
    let left = leftover::end_left(&run.out)?;
    std::fs::create_dir_all(&run.out)?;
    let results = run.out.join("results.txt");
    let file = std::fs::File::create(&results)?;
    let mut out = Both { terminal, file };
    for words in &left {
        writeln!(out, "-- {words}")?;
    }
    let screens = match &run.screens {
        Some(path) => Screens::parse(&std::fs::read_to_string(path)?)?,
        None => Screens::parse(&std::fs::read_to_string(screens::DOCUMENT).map_err(|e| {
            Error(format!(
                "{}: {e}: run the tool from the repository's root, or give --screens",
                screens::DOCUMENT
            ))
        })?)?,
    };
    let mut cx = Context {
        run,
        letters: load_letters(run.letters.as_deref())?,
        screens,
        real: system::real_qemu(run.qemu.as_deref())?,
        personal: Personal::read().outside(host_checks::public_addresses(
            &std::fs::read_to_string(host_checks::PUBLIC_ADDRESS_SOURCE).unwrap_or_default(),
        )),
        report: Report::default(),
        out,
        hash: String::new(),
        baseline: None,
    };
    let version = system::run(
        std::process::Command::new(&cx.real).arg("--version"),
        Duration::from_secs(20),
    )?;
    cx.hash = system::sha256(&run.package)?;
    let name = run
        .package
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    writeln!(
        cx.out,
        "alpha-qa (TASKS item 302): {PRODUCT}'s alpha package, tested by this tool."
    )?;
    writeln!(cx.out, "File: {name}, SHA-256 {}", cx.hash)?;
    writeln!(
        cx.out,
        "QEMU: {}",
        version.out.lines().next().unwrap_or("unknown").trim()
    )?;
    writeln!(cx.out, "Host: {}", host_line())?;
    writeln!(
        cx.out,
        "One AI session wrote this tool and ran it; no person has reviewed these results."
    )?;
    let before = host_checks::snapshot(&host_checks::places());
    for &group in &run.groups {
        writeln!(cx.out, "== group {}", group.name())?;
        match group {
            Group::File => file_group(&mut cx)?,
            Group::Start => start_group(&mut cx, &before)?,
            Group::Window => window_group(&mut cx)?,
            Group::Machine => machine_group(&mut cx)?,
            Group::Long => long_group(&mut cx)?,
            Group::Timer => timer_group(&mut cx)?,
            Group::FullScreen => full_screen_group(&mut cx)?,
            Group::Faults => faults_group(&mut cx)?,
            Group::Compare => compare_group(&mut cx)?,
        }
    }
    for (test, why) in FOR_A_PERSON {
        cx.add(test, Outcome::ForAPerson, *why)?;
    }
    let summary = cx.report.summary();
    writeln!(cx.out, "== {summary}")?;
    writeln!(cx.out, "Results: {}", results.display())?;
    Ok(cx.report.status())
}

/// The system and the processor, in words that name no person or computer.
fn host_line() -> String {
    let said = |program: &str, args: &[&str]| {
        system::run(
            std::process::Command::new(program).args(args),
            Duration::from_secs(20),
        )
        .ok()
        .filter(system::Said::ok)
        .map(|s| s.out.trim().to_owned())
        .unwrap_or_default()
    };
    if cfg!(target_os = "macos") {
        format!(
            "macOS {}, {}, {}",
            said("sw_vers", &["-productVersion"]),
            said("uname", &["-m"]),
            said("sysctl", &["-n", "machdep.cpu.brand_string"])
        )
    } else {
        format!(
            "Linux {}, {}",
            said("uname", &["-r"]),
            said("uname", &["-m"])
        )
    }
}

// The groups.

fn file_group(cx: &mut Context<'_>) -> Result<()> {
    // A1: the file's SHA-256, against the number the page's lines give.
    let lines = cx.run.package.with_extension("lines.txt");
    match std::fs::read_to_string(&lines) {
        Ok(text) => {
            let given = text
                .lines()
                .find_map(|l| l.strip_prefix("ZIP file:"))
                .and_then(|l| l.split_whitespace().nth(1))
                .unwrap_or("")
                .to_ascii_lowercase();
            let hash = cx.hash.clone();
            cx.check(
                "A1",
                given == hash,
                format!("shasum gives {hash}; the page's lines give {given}"),
            )?;
        }
        Err(_) => {
            let hash = cx.hash.clone();
            cx.add(
                "A1",
                Outcome::NotRun,
                format!("no lines file beside the package gives the published number; its SHA-256 is {hash}"),
            )?;
        }
    }
    // A3: every file's name, the text files, the notices and the checksums.
    let at = cx.unpacked("file-a3")?;
    let mut files = Vec::new();
    walk(&at.folder, &mut files)?;
    let mut problems = Vec::new();
    for needed in [
        "START-HERE.txt",
        "LICENSE-MIT",
        "LICENSE-APACHE",
        "THIRD-PARTY.txt",
        "MANIFEST.txt",
        "start.sh",
    ] {
        if !at.folder.join(needed).is_file() {
            problems.push(format!("no {needed}"));
        }
    }
    let start_here = std::fs::read_to_string(at.folder.join("START-HERE.txt")).unwrap_or_default();
    if !start_here.contains(PRODUCT) {
        problems.push("START-HERE.txt does not name the product in full".to_owned());
    }
    let mut texts = 0;
    let mut found: Vec<&'static str> = Vec::new();
    for file in &files {
        let bytes = std::fs::read(file)?;
        let head = &bytes[..bytes.len().min(8192)];
        if head.contains(&0) || std::str::from_utf8(&bytes).is_err() {
            continue;
        }
        texts += 1;
        for kind in cx.personal.found_in(&String::from_utf8_lossy(&bytes)) {
            if !found.contains(&kind) {
                found.push(kind);
            }
        }
    }
    let (checked, bad) = checksums(&at.folder)?;
    if bad > 0 || checked == 0 {
        problems.push(format!("{bad} of {checked} checksums do not match"));
    }
    if !found.is_empty() {
        problems.push(format!(
            "the person's own values in a text file: {}",
            found.join(", ")
        ));
    }
    let kinds = cx.personal.kinds().join(", ");
    cx.check(
        "A3",
        problems.is_empty(),
        if problems.is_empty() {
            format!(
                "{} files, {texts} of them text; {checked} checksums that match; the licences and notices there; none of the kinds of value looked for ({kinds}), outside the project's public address",
                files.len()
            )
        } else {
            problems.join("; ")
        },
    )?;
    // A5: a folder named with a space and Telugu letters.
    let at = start::unpack(&cx.run.package, &cx.folder("పరీక్ష, కొత్త")?)?;
    let seen = cx.start(&at, &Plan::headless(), "a5")?;
    let record_there = at.folder.join("intuence-log.txt").is_file();
    let passed = seen.record.finished() && seen.status.is_some_and(|s| s.success()) && record_there;
    cx.check(
        "A5",
        passed,
        format!(
            "from a folder named {:?}: {}",
            at.top
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            ended_words(&seen)
        ),
    )?;
    Ok(())
}

fn start_group(
    cx: &mut Context<'_>,
    before: &std::collections::BTreeMap<PathBuf, Option<std::time::SystemTime>>,
) -> Result<()> {
    let at = cx.unpacked("start")?;
    // A headless start ends within a second of its last page, so its pages are read only if a
    // reading falls in that second. The three starts timed and read are in a window, as
    // `sh start.sh` makes them, with QEMU's window kept off the screen: their last page stays
    // until the tool ends them.
    let headless = cx.start(&at, &Plan::headless(), "headless")?;
    let mut seens = Vec::new();
    for n in 1..=3 {
        let seen = cx.start(&at, &Plan::off_screen(), &format!("start-{n}"))?;
        if n == 1 {
            cx.keep(&seen, "start-1")?;
        }
        // What C2 names between page 1 and the last page, in each start.
        for (k, image) in seen.between_images.iter().enumerate() {
            let name = format!("start-{n}-between-{}.ppm", k + 1);
            std::fs::write(cx.run.out.join(name), image.to_ppm())?;
        }
        seens.push(seen);
    }
    let first = &headless;
    cx.baseline = first.record.result().map(str::to_owned);
    // B1 and B4, without a window.
    cx.check(
        "B1, without a window",
        first.first_page.is_some() && first.record.finished(),
        format!(
            "one command, sh start.sh --headless: {}",
            ended_words(first)
        ),
    )?;
    let asked = ["password", "sudo", "administrator"].iter().any(|w| {
        first.terminal.to_ascii_lowercase().contains(w) && !first.terminal.contains("without sudo")
    });
    let listening =
        matches!(&first.sockets, Some(Ok(s)) if s.iter().any(|k| k.ends_with("LISTEN")));
    cx.check(
        "B4",
        !asked && !listening && first.status.is_some_and(|s| s.success()),
        format!(
            "no question was asked on its terminal, which had no input; QEMU {}",
            if listening {
                "listened on a port"
            } else {
                "listened on no port"
            }
        ),
    )?;
    timing(cx, &seens)?;
    pages(cx, &headless, ", without a window", true)?;
    for (n, seen) in seens.iter().enumerate() {
        pages(cx, seen, &format!(", start {}", n + 1), false)?;
    }
    record_checks(cx, first)?;
    host_safety(cx, first)?;
    // G1: the same pages and results the second time; G2: the record before kept.
    let (one, two) = (&seens[0], &seens[1]);
    let same_pages = one.last.as_ref().map(Screen::text) == two.last.as_ref().map(Screen::text);
    cx.check(
        "G1",
        same_pages
            && one.record.result() == two.record.result()
            && two.record.result() == headless.record.result()
            && two.record.finished(),
        format!(
            "the second start's last page is {} the first's, and its result, the headless start's too, {:?}",
            if same_pages {
                "the same as"
            } else {
                "not the same as"
            },
            two.record.result().unwrap_or("none")
        ),
    )?;
    let before_log = at.folder.join("intuence-log-before.txt");
    let kept = std::fs::read(&before_log).map(|b| Record::parse(&b)).ok();
    cx.check(
        "G2",
        kept.as_ref().is_some_and(|r| r.finished()) && start_here_names(&at.folder, "intuence-log-before.txt"),
        match kept {
            Some(r) => format!(
                "the start before's record is kept whole as intuence-log-before.txt ({} lines), which START-HERE.txt names",
                r.lines.len()
            ),
            None => "no intuence-log-before.txt after a second start".to_owned(),
        },
    )?;
    // F3: the person's folders before and after.
    let after = host_checks::snapshot(&host_checks::places());
    let (ours, others) = host_checks::changed(before, &after, std::slice::from_ref(&cx.run.out));
    cx.check(
        "F3",
        ours.is_empty(),
        if ours.is_empty() {
            format!("nothing of ours or of QEMU's outside the results' folder; {others} other entries changed meanwhile, whose names say neither")
        } else {
            format!("outside the package's folder: {}", ours.join(", "))
        },
    )?;
    Ok(())
}

fn window_group(cx: &mut Context<'_>) -> Result<()> {
    let at = cx.unpacked("window")?;
    // B1 in a window, D7's first size, and F1's end from outside, at page 2.
    let mut plan = Plan::in_window();
    plan.stay = Duration::from_secs(3);
    let seen = cx.start(&at, &plan, "window-1")?;
    cx.keep(&seen, "window-1")?;
    let said_window = seen.terminal.contains("It is running in its own window");
    cx.check(
        "B1, in a window",
        said_window && seen.first_page.is_some() && seen.last_page.is_some(),
        format!(
            "sh start.sh: the terminal {} that it runs in its own window; page 1 after {}, the last page after {}",
            if said_window { "says" } else { "does not say" },
            secs(seen.first_page),
            secs(seen.last_page)
        ),
    )?;
    match &seen.window {
        Some(Ok(m)) => {
            let content = f64::from(m.height.saturating_sub(32).max(1));
            let ratio = f64::from(m.width) / content;
            let whole = (ratio - 1.6).abs() < 0.08 && m.width >= 640;
            cx.check(
                "D7, at its first size",
                whole,
                format!(
                    "{} by {} points on a main display of {} by {}: the page {} in the window",
                    m.width,
                    m.height,
                    m.display_width,
                    m.display_height,
                    if whole { "fits whole" } else { "may not fit" }
                ),
            )?;
        }
        Some(Err(why)) => cx.add("D7, at its first size", Outcome::NotRun, why.clone())?,
        None => cx.add(
            "D7, at its first size",
            Outcome::NotRun,
            "page 1 was never read, so no window was looked for",
        )?,
    }
    cx.check(
        "F1, ended from outside",
        seen.last_page.is_some() && !seen.qemu_left && seen.status.is_some(),
        format!(
            "asked to quit through QEMU's monitor at the last page, as closing its window does: it ended, and {}",
            if seen.qemu_left { "QEMU was still there" } else { "no QEMU of ours is left" }
        ),
    )?;
    pages(cx, &seen, ", in a window", false)?;
    // F2: ended while it starts, by its window and by Control+C.
    for (label, how, words) in [
        (
            "F2, its window closed",
            Ending::Quit,
            "asked to quit through QEMU's monitor",
        ),
        (
            "F2, Control+C",
            Ending::Interrupt,
            "SIGINT to the start's process group, as Control+C sends",
        ),
    ] {
        let mut plan = Plan::in_window();
        plan.end_on_page_one = Some((10, how));
        let seen = cx.start(
            &at,
            &plan,
            &label.replace([' ', ',', '+'], "-").to_ascii_lowercase(),
        )?;
        let readable = seen.record.kernel().count() > 0;
        cx.check(
            label,
            seen.first_page.is_some() && !seen.qemu_left && readable,
            format!(
                "{words} while page 1 was up: {}; the record has {} lines and is readable up to there",
                if seen.qemu_left { "QEMU was still there" } else { "nothing runs on" },
                seen.record.lines.len()
            ),
        )?;
    }
    // G3: a start after those that were broken off.
    let seen = cx.start(&at, &Plan::headless(), "g3")?;
    let baseline = cx
        .baseline
        .clone()
        .or_else(|| seen.record.result().map(str::to_owned));
    cx.check(
        "G3",
        seen.record.finished() && seen.record.result().map(str::to_owned) == baseline,
        format!("after two starts broken off: {}", ended_words(&seen)),
    )?;
    // G4: the folder moved, started, then deleted.
    let moved = cx.folder("moved")?;
    std::fs::rename(&at.top, &moved)?;
    let folder = moved.join(
        at.folder
            .file_name()
            .ok_or_else(|| Error("no folder name".into()))?,
    );
    let moved_at = Unpacked {
        top: moved.clone(),
        folder,
    };
    let seen = cx.start(&moved_at, &Plan::headless(), "g4")?;
    let started = seen.record.finished();
    std::fs::remove_dir_all(&moved)?;
    cx.check(
        "G4",
        started && !moved.exists() && !seen.qemu_left,
        format!(
            "from the moved folder: {}; then the folder was deleted, and nothing of it is left",
            ended_words(&seen)
        ),
    )?;
    Ok(())
}

fn machine_group(cx: &mut Context<'_>) -> Result<()> {
    let at = cx.unpacked("machine")?;
    if cx.baseline.is_none() {
        let seen = cx.start(&at, &Plan::headless(), "baseline")?;
        cx.baseline = seen.record.result().map(str::to_owned);
    }
    let baseline = cx.baseline.clone().unwrap_or_default();
    b2(cx, &at)?;
    // B3: made-up versions, older than the page allows and newer.
    for (version, goes_on) in [("8.2.2", false), ("9.0.4", true), ("10.2.1", true)] {
        let mut plan = Plan::headless();
        plan.change = Change::Version(version.to_owned());
        plan.end_on_page_one = Some((0, Ending::Quit));
        plan.limit = Duration::from_secs(90);
        let seen = cx.start(&at, &plan, &format!("b3-{version}"))?;
        let refused = seen.command_line.is_empty() && seen.terminal.contains("newer QEMU");
        let passed = if goes_on {
            seen.first_page.is_some()
        } else {
            refused && seen.terminal.contains(version)
        };
        cx.check(
            &format!("B3, a QEMU that says it is {version}"),
            passed,
            if seen.first_page.is_some() {
                "it went on to page 1".to_owned()
            } else {
                format!("it stopped: {}", last_words(&seen.terminal))
            },
        )?;
    }
    cx.add(
        "B3",
        Outcome::NotRun,
        "no real QEMU of the oldest version the page allows, nor today's newest, was run",
    )?;
    // B4 as user 0.
    let fake = system::temporary("id")?;
    crate::shim::install_root_id(&fake)?;
    let mut plan = Plan::headless();
    plan.path = Some(format!(
        "{}:{}",
        fake.display(),
        std::env::var("PATH").unwrap_or_default()
    ));
    plan.limit = Duration::from_secs(30);
    let seen = cx.start(&at, &plan, "b4-root")?;
    let _ = std::fs::remove_dir_all(&fake);
    cx.check(
        "B4, as user 0",
        seen.command_line.is_empty() && seen.terminal.contains("ordinary user"),
        format!(
            "with a made-up user number of 0: {}",
            last_words(&seen.terminal)
        ),
    )?;
    b5(cx, &at)?;
    b6(cx, &baseline)?;
    b7(cx, &at, &baseline)?;
    d9(cx, &at)?;
    e1_e2(cx, &at)?;
    e3_e5(cx, &at)?;
    Ok(())
}

fn b2(cx: &mut Context<'_>, at: &Unpacked) -> Result<()> {
    let listed = ["/opt/homebrew/bin", "/usr/local/bin", "/opt/local/bin"];
    if cfg!(target_os = "macos") {
        let prefix = cx
            .real
            .parent()
            .and_then(Path::parent)
            .map(Path::to_path_buf)
            .unwrap_or_default();
        let mut profile = format!(
            "(version 1)(allow default)(deny file-read* (subpath \"{}\"))",
            prefix.display()
        );
        for folder in listed {
            profile.push_str(&format!(
                "(deny file-read* (literal \"{folder}/qemu-system-x86_64\"))"
            ));
        }
        let mut plan = Plan::headless();
        plan.stand_in = false;
        plan.path = Some("/usr/bin:/bin:/usr/sbin:/sbin".to_owned());
        plan.sandbox = Some(profile);
        plan.limit = Duration::from_secs(30);
        let seen = cx.start(at, &plan, "b2-no-qemu")?;
        let plain = seen.terminal.contains("no qemu-system-x86_64")
            && !seen.status.is_some_and(|s| s.success());
        cx.check(
            "B2, without QEMU",
            plain,
            format!("one message: {}", last_words(&seen.terminal)),
        )?;
    } else {
        cx.add(
            "B2, without QEMU",
            Outcome::NotRun,
            "QEMU is hidden from the start only on macOS, with sandbox-exec",
        )?;
    }
    let others = ["/usr/share/qemu/firmware", "/etc/qemu/firmware"];
    let home_firmware =
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config/qemu/firmware"));
    if others.iter().any(|f| Path::new(f).exists()) || home_firmware.is_some_and(|f| f.exists()) {
        cx.add(
            "B2, without its firmware",
            Outcome::NotRun,
            "this computer has firmware lists where the start file also looks",
        )?;
    } else {
        let mut plan = Plan::headless();
        plan.firmware = false;
        plan.limit = Duration::from_secs(30);
        let seen = cx.start(at, &plan, "b2-no-firmware")?;
        let plain = seen.terminal.contains("UEFI firmware") && seen.command_line.is_empty();
        cx.check(
            "B2, without its firmware",
            plain,
            format!("one message: {}", last_words(&seen.terminal)),
        )?;
    }
    Ok(())
}

fn b5(cx: &mut Context<'_>, at: &Unpacked) -> Result<()> {
    let manifest = at.folder.join("MANIFEST.txt");
    let original = std::fs::read_to_string(&manifest)?;
    let listed: Vec<String> = original
        .lines()
        .filter_map(|l| {
            let (hash, name) = l.split_once("  ")?;
            (hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
                .then(|| name.to_owned())
        })
        .collect();
    let mut plan = Plan::headless();
    plan.limit = Duration::from_secs(60);
    let mut refused = 0;
    let mut problems = Vec::new();
    for name in listed.iter().map(String::as_str).chain(["MANIFEST.txt"]) {
        let file = at.folder.join(name);
        let bytes = std::fs::read(&file)?;
        let mut changed = bytes.clone();
        // One bit, in the middle of the file; in MANIFEST.txt, in its first checksum.
        let at_byte = if name == "MANIFEST.txt" {
            let Some(at) = manifest_flip(&original) else {
                problems.push("MANIFEST.txt: it has no checksum line to change".to_owned());
                continue;
            };
            at
        } else {
            bytes.len() / 2
        };
        if name == "MANIFEST.txt" {
            // Another hex digit, so the line still reads as a checksum.
            changed[at_byte] = if changed[at_byte] == b'0' { b'1' } else { b'0' };
        } else {
            changed[at_byte] ^= 1;
        }
        std::fs::write(&file, &changed)?;
        let seen = cx.start(at, &plan, &format!("b5-{}", name.replace('/', "-")))?;
        std::fs::write(&file, &bytes)?;
        let named = name == "MANIFEST.txt" || seen.terminal.contains(name);
        if seen.command_line.is_empty() && seen.terminal.contains("damaged") && named {
            refused += 1;
        } else {
            problems.push(format!("{name}: {}", last_words(&seen.terminal)));
        }
    }
    // The kernel taken away.
    let kernel = at.folder.join("boot/EFI/INTUENCE/KERNEL.VNBF");
    let bytes = std::fs::read(&kernel)?;
    std::fs::remove_file(&kernel)?;
    let seen = cx.start(at, &plan, "b5-no-kernel")?;
    std::fs::write(&kernel, &bytes)?;
    if !(seen.command_line.is_empty() && seen.terminal.contains("KERNEL.VNBF")) {
        problems.push(format!(
            "the kernel taken away: {}",
            last_words(&seen.terminal)
        ));
    }
    let total = listed.len() + 1;
    cx.check(
        "B5",
        problems.is_empty(),
        if problems.is_empty() {
            format!("one bit changed in each of the {total} files in turn, and the kernel taken away: each time the start stopped, named what was damaged or missing, and started nothing ({refused} of {total})")
        } else {
            problems.join("; ")
        },
    )?;
    // A changed kernel with its own number in the manifest: the loader must refuse it.
    let old_hash = system::sha256(&kernel)?;
    let mut changed = bytes.clone();
    let middle = changed.len() / 2;
    changed[middle] ^= 1;
    std::fs::write(&kernel, &changed)?;
    let new_hash = system::sha256(&kernel)?;
    std::fs::write(&manifest, original.replace(&old_hash, &new_hash))?;
    let mut plan = Plan::headless();
    plan.limit = Duration::from_secs(90);
    let seen = cx.start(at, &plan, "b5-kernel-in-manifest")?;
    std::fs::write(&kernel, &bytes)?;
    std::fs::write(&manifest, &original)?;
    let loader_said = seen
        .record
        .lines
        .iter()
        .any(|l| l.starts_with(record::LOADER));
    let kernel_ran = seen.record.kernel().next().is_some();
    cx.check(
        "B5, a changed kernel with its number in the manifest",
        loader_said && !kernel_ran && seen.first_page.is_none(),
        format!(
            "the loader {}; the last lines of the record: {}",
            if kernel_ran {
                "let the kernel run"
            } else {
                "did not let the kernel run"
            },
            last_words(&seen.record.text())
        ),
    )?;
    Ok(())
}

fn b6(cx: &mut Context<'_>, baseline: &str) -> Result<()> {
    let (one, two) = (cx.unpacked("b6-a")?, cx.unpacked("b6-b")?);
    let plan = Plan::headless();
    let out = cx.run.out.clone();
    let (real, letters) = (cx.real.clone(), &cx.letters);
    let (a, b) = std::thread::scope(|s| {
        let first = s.spawn(|| {
            start::start(
                &one.folder,
                &plan,
                &real,
                letters,
                &one.top.join("terminal-b6-a.txt"),
                &out,
            )
        });
        let second = start::start(
            &two.folder,
            &plan,
            &real,
            letters,
            &two.top.join("terminal-b6-b.txt"),
            &out,
        );
        (
            first
                .join()
                .unwrap_or_else(|_| error("the first start's thread failed")),
            second,
        )
    });
    let (a, b) = (a?, b?);
    let both = [&a, &b]
        .iter()
        .all(|s| s.record.finished() && s.record.result() == Some(baseline));
    cx.check(
        "B6, from two folders at once",
        both,
        format!("both ended: {}; {}", ended_words(&a), ended_words(&b)),
    )?;
    // A second start from one folder, while the first runs.
    let (real, letters) = (cx.real.clone(), &cx.letters);
    let process = one.folder.join("run/process");
    let _ = std::fs::remove_file(&process);
    let (a, b) = std::thread::scope(|s| {
        let first = s.spawn(|| {
            start::start(
                &one.folder,
                &plan,
                &real,
                letters,
                &one.top.join("terminal-b6-again.txt"),
                &out,
            )
        });
        let until = std::time::Instant::now() + Duration::from_secs(30);
        while !process.exists() && std::time::Instant::now() < until {
            std::thread::sleep(Duration::from_millis(100));
        }
        std::thread::sleep(Duration::from_secs(2));
        let mut second_plan = plan.clone();
        second_plan.limit = Duration::from_secs(30);
        let second = start::start(
            &one.folder,
            &second_plan,
            &real,
            letters,
            &one.top.join("terminal-b6-second.txt"),
            &out,
        );
        (
            first
                .join()
                .unwrap_or_else(|_| error("the first start's thread failed")),
            second,
        )
    });
    let (a, b) = (a?, b?);
    cx.check(
        "B6, twice from one folder",
        b.command_line.is_empty() && b.terminal.contains("already running") && a.record.finished(),
        format!(
            "the second: {}; the first: {}",
            last_words(&b.terminal),
            ended_words(&a)
        ),
    )?;
    Ok(())
}

fn b7(cx: &mut Context<'_>, at: &Unpacked, baseline: &str) -> Result<()> {
    if !cfg!(target_os = "macos") {
        return cx.add(
            "B7",
            Outcome::NotRun,
            "the start's own network is taken away only on macOS, with sandbox-exec",
        );
    }
    let mut plan = Plan::headless();
    plan.sandbox = Some(
        "(version 1)(allow default)(deny network-outbound (remote ip))(deny network-inbound (local ip))(deny network-bind (local ip))"
            .to_owned(),
    );
    let seen = cx.start(at, &plan, "b7")?;
    cx.check(
        "B7",
        seen.record.finished() && seen.record.result() == Some(baseline),
        format!(
            "with no network allowed to the start's own processes (the computer's settings untouched): {}, after {}",
            ended_words(&seen),
            secs(seen.last_page)
        ),
    )
}

fn d9(cx: &mut Context<'_>, at: &Unpacked) -> Result<()> {
    // Up to the start file's own 1280 by 800, the pages at the largest whole size that fits.
    // Smaller than 640 by 400, and larger than 1280 by 800, today's screen of lines: a published
    // limit (the screens' page and `QA.md`'s D9, as the Founder session decided on 2026-12-11).
    for (w, h) in [(640, 360), (640, 480), (800, 600), (1920, 1080)] {
        let larger = w > 1280 || h > 800;
        let small = w < 640 || h < 400 || larger;
        // A screen with no pages: its start ends by itself once the record is finished.
        let mut plan = if small {
            Plan::headless()
        } else {
            Plan::off_screen()
        };
        plan.change = Change::Screen(w, h);
        let seen = cx.start(at, &plan, &format!("d9-{w}x{h}"))?;
        let test = format!("D9, {w} by {h}");
        let size = seen.screen_size;
        if size.is_some_and(|(sw, sh)| (sw, sh) != (w as usize, h as usize)) {
            let (sw, sh) = size.unwrap_or_default();
            cx.add(
                &test,
                Outcome::NotRun,
                format!("the firmware gave a screen of {sw} by {sh}, not the one asked for"),
            )?;
            continue;
        }
        if small {
            let lines = seen
                .final_screen
                .as_ref()
                .map_or(0, |s| s.rows.iter().filter(|r| !r.is_empty()).count());
            let (outcome, words) =
                d9_small(lines, seen.first_page.is_some(), seen.record.lines.len());
            cx.add(&test, outcome, words)?;
            if larger {
                // TASKS item 264: there the kernel's lines are the screen, and the record's
                // failure rows under the result say why it is what it is. Read in the record.
                let reason = seen.record.reason();
                cx.check(
                    &format!("{test}, the result's reason"),
                    reason.is_ok(),
                    format!(
                        "in the record: {}",
                        match reason {
                            Ok(words) | Err(words) => words,
                        }
                    ),
                )?;
            }
        } else {
            let pages = seen.first.is_some() && seen.last.is_some();
            let scale = seen.last.as_ref().map_or(0, |s| s.scale);
            let fits = (w / 640).min(h / 400) as usize;
            let first_ok = seen
                .first
                .as_ref()
                .is_some_and(|s| cx.screens.check_first(&s.rows).is_ok());
            let last_ok = seen
                .last
                .as_ref()
                .is_some_and(|s| cx.screens.check_last(&s.rows).is_ok());
            cx.check(
                &test,
                pages && scale == fits && first_ok && last_ok,
                if pages {
                    format!("both pages from the top left at {scale} times the font's size (the largest that fits is {fits}); page 1 {}, the last page {}", ok_words(first_ok), ok_words(last_ok))
                } else {
                    format!("no pages: {}", describe_end(&seen))
                },
            )?;
        }
    }
    Ok(())
}

fn e1_e2(cx: &mut Context<'_>, at: &Unpacked) -> Result<()> {
    // E1: no disk, then a blank disk without our mark.
    let mut plan = Plan::off_screen();
    plan.change = Change::Without("nvme,".to_owned());
    let seen = cx.start(at, &plan, "e1-no-disk")?;
    status_row(
        cx,
        "E1, no disk",
        &seen,
        "Disk",
        "Not tested. No disk of a kind it knows was found.",
        "disk",
    )?;
    let disk = cx.folder("e1-blank-disk.img")?;
    let size = std::fs::metadata(at.folder.join("test-disk.img"))?.len();
    std::fs::File::create(&disk)?.set_len(size)?;
    let mut plan = Plan::off_screen();
    plan.change = Change::Disk(disk.clone());
    let seen = cx.start(at, &plan, "e1-blank-disk")?;
    status_row(
        cx,
        "E1, a blank disk",
        &seen,
        "Disk",
        "Read only. It is not a prepared test disk, so nothing was written.",
        "disk",
    )?;
    let blank = std::fs::read(&disk)?.iter().all(|&b| b == 0);
    cx.check(
        "E1, the blank disk afterwards",
        blank,
        if blank {
            "still blank, byte for byte"
        } else {
            "a byte was written to it"
        },
    )?;
    std::fs::remove_file(&disk)?;
    // E2: no network card.
    let mut plan = Plan::off_screen();
    plan.change = Change::Without("virtio-net-pci".to_owned());
    let seen = cx.start(at, &plan, "e2-no-card")?;
    status_row(
        cx,
        "E2",
        &seen,
        "Network",
        "Not tested. No network card of a kind it knows was found.",
        "network",
    )?;
    let failed = seen.record.verdict().map(|v| v.failed).unwrap_or_default();
    cx.check(
        "E2, no check failed for it",
        failed.iter().all(|f| f.starts_with("speculation controls")),
        format!(
            "failed: {}",
            if failed.is_empty() {
                "none".to_owned()
            } else {
                failed.join(", ")
            }
        ),
    )?;
    Ok(())
}

fn e3_e5(cx: &mut Context<'_>, at: &Unpacked) -> Result<()> {
    for (test, cpu) in [("E3", "Westmere"), ("E3, an older processor", "qemu64")] {
        let mut plan = Plan::headless();
        plan.change = Change::Cpu(cpu.to_owned());
        plan.limit = Duration::from_secs(60);
        // A start the kernel refuses never ends by itself: Control+C ends it, as a tester would.
        plan.at_limit = Some(Ending::Interrupt);
        let seen = cx.start(at, &plan, &format!("e3-{cpu}"))?;
        let banners = seen
            .record
            .lines
            .iter()
            .filter(|l| l.contains("UEFI loader (build"))
            .count();
        let says = seen
            .record
            .lines
            .iter()
            .any(|l| l.starts_with(record::LOADER) && l.contains("missing"));
        cx.check(
            test,
            banners == 1 && says && seen.record.kernel().next().is_none(),
            format!(
                "with -cpu {cpu}: {}{}",
                describe_end(&seen),
                if seen.timed_out {
                    format!(
                        "; ended by Control+C's signal, the terminal then said {:?}",
                        last_words(&seen.terminal)
                    )
                } else {
                    String::new()
                }
            ),
        )?;
    }
    let mut plan = Plan::headless();
    plan.change = Change::Cpu("max,smap=off".to_owned());
    plan.limit = Duration::from_secs(90);
    let seen = cx.start(at, &plan, "e4")?;
    let on_screen = seen
        .final_screen
        .as_ref()
        .is_some_and(|s| s.text().contains("SMAP"));
    let calm = seen
        .final_screen
        .as_ref()
        .is_some_and(|s| screens::kind(&s.rows) == screens::Kind::First);
    cx.check(
        "E4",
        on_screen && !calm && seen.record.kernel().any(|l| l.contains("SMAP")),
        format!("without SMAP: {}", describe_end(&seen)),
    )?;
    let says = |text: &str| {
        let text = text.to_ascii_lowercase();
        ["too little memory", "not enough memory", "more memory"]
            .iter()
            .any(|w| text.contains(w))
    };
    let names = |named: bool| {
        if named {
            "names it"
        } else {
            "does not name it"
        }
    };
    for mib in [64, 96] {
        for (way, plan) in e5_plans(mib) {
            let short = if plan.options.is_empty() {
                "window"
            } else {
                "headless"
            };
            let seen = cx.start(at, &plan, &format!("e5-{mib}-{short}"))?;
            let record = says(&seen.record.text());
            let screen = seen.final_screen.as_ref().is_some_and(|s| says(&s.text()));
            let terminal = says(&seen.terminal);
            cx.check(
                &format!("E5, {mib} MiB, {way}"),
                record && terminal,
                format!(
                    "with {mib} MiB: the record {}, the screen at the end {}, and the terminal {}{}; its last words {:?}",
                    names(record),
                    names(screen),
                    names(terminal),
                    if seen.timed_out {
                        ", once the start was ended at its limit as a person ends it"
                    } else {
                        ""
                    },
                    last_words(&seen.terminal)
                ),
            )?;
        }
    }
    Ok(())
}

fn long_group(cx: &mut Context<'_>) -> Result<()> {
    let at = cx.unpacked("long")?;
    let mut plan = Plan::off_screen();
    plan.stay = Duration::from_secs(600);
    plan.limit = Duration::from_secs(900);
    let seen = cx.start(&at, &plan, "d6")?;
    cx.check(
        "D6",
        seen.watched >= Duration::from_secs(600) && seen.changed.is_none() && !seen.timed_out,
        format!(
            "the last page watched for {:.0} s, QEMU with no window on this screen: {}",
            seen.watched.as_secs_f64(),
            seen.changed
                .clone()
                .unwrap_or_else(|| "it did not change, and the record did not grow".to_owned())
        ),
    )
}

fn faults_group(cx: &mut Context<'_>) -> Result<()> {
    let names: Vec<String> = cx
        .run
        .plant
        .as_deref()
        .unwrap_or("")
        .split(',')
        .map(str::to_owned)
        .collect();
    for name in &names {
        plant::find(name)?;
    }
    let at = cx.unpacked("faults")?;
    let label = names.join("+");
    let has = |n: &str| names.iter().any(|m| m == n);
    if has("never-ending") {
        let mut plan = Plan::headless();
        plan.stall = Some((Duration::from_secs(60), Ending::Interrupt));
        plan.limit = Duration::from_secs(300);
        let seen = cx.start(&at, &plan, &label)?;
        let leave = seen.first.as_ref().is_some_and(|s| {
            s.text()
                .contains("To leave at any time, close this window.")
        });
        cx.check(
            "E11",
            seen.first.is_some() && leave && !seen.qemu_left && seen.last_page.is_none(),
            format!(
                "the dots stopped for 60 s; page 1 still says how to leave; Control+C ended it, and {}",
                if seen.qemu_left { "QEMU was still there" } else { "nothing runs on" }
            ),
        )?;
        // TASKS item 264's begin line: the rasterizer's check begins alone, so its line names it
        // alone, and a check that never ends is the last the record names.
        let begun = seen.record.last_begun();
        cx.check(
            "E11, the record",
            begun.as_deref() == Some(&["rasterizer"][..]),
            match begun {
                Some(names) => format!(
                    "the record's last begin line, of {}, names {:?}",
                    seen.record.begin_lines(),
                    names.join(crate::record::BEGINS_BETWEEN)
                ),
                None => "the record has no begin line".to_owned(),
            },
        )?;
        return Ok(());
    }
    let mut plan = Plan::off_screen();
    plan.limit = Duration::from_secs(180);
    let seen = cx.start(&at, &plan, &label)?;
    cx.keep(&seen, &format!("faults-{label}"))?;
    if has("panic-starting") || has("panic-page-two") {
        let panic = seen.record.panic().len();
        let shown = seen
            .final_screen
            .as_ref()
            .is_some_and(|s| s.text().contains("panic"));
        let page = seen.final_screen.as_ref().map(|s| screens::kind(&s.rows));
        let when_ok = if has("panic-page-two") {
            panicked_on_page_two(seen.last_page.is_some(), &seen.record)
        } else {
            seen.last_page.is_none()
        };
        cx.check(
            &format!("E7, {label}"),
            panic > 0 && shown && page == Some(screens::Kind::Other) && when_ok,
            format!(
                "the record has {panic} lines from the panic's first; the screen at the end: {}",
                describe_end(&seen)
            ),
        )?;
        return Ok(());
    }
    pages(cx, &seen, &format!(", {label}"), false)?;
    let Some(last) = seen
        .last
        .as_ref()
        .and_then(|s| cx.screens.check_last(&s.rows).ok())
    else {
        return cx.add(
            &format!("E6, {label}"),
            Outcome::Failed,
            "no last page that reads",
        );
    };
    let failed = seen.record.verdict().map(|v| v.failed).unwrap_or_default();
    let row = |name: &str| {
        last.rows
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, t)| t.clone())
            .unwrap_or_default()
    };
    let (test, passed, words) = if has("fail-seven") {
        let sixth = last
            .failures
            .get(5)
            .map(|f| f.0.clone())
            .unwrap_or_default();
        (
            "E6, seven failures",
            last.failures.len() == 6
                && sixth.starts_with("And ")
                && row("Isolation").starts_with("FAILED.")
                && row("Messages").starts_with("FAILED."),
            format!(
                "{} failure rows, the sixth {sixth:?}; Isolation {:?}; Messages {:?}",
                last.failures.len(),
                row("Isolation"),
                row("Messages")
            ),
        )
    } else if has("fail-isolation") || has("fail-messages") {
        let name = if has("fail-isolation") {
            "Isolation"
        } else {
            "Messages"
        };
        (
            "E6, an example's check",
            row(name).starts_with("FAILED."),
            format!("{name}: {:?}", row(name)),
        )
    } else if has("fail-one") {
        let xs = seen
            .first
            .as_ref()
            .and_then(|s| cx.screens.check_first(&s.rows).ok())
            .map_or(0, |m| m.xs);
        (
            "E6, one failure",
            last.failures
                .iter()
                .any(|f| f.0.starts_with("FAILED: rasterizer"))
                && xs >= 1,
            format!(
                "{} X on page 1; the failure rows: {:?}",
                xs,
                last.failures
                    .iter()
                    .map(|f| f.0.as_str())
                    .collect::<Vec<_>>()
            ),
        )
    } else {
        (
            "D3, another case",
            true,
            format!(
                "the result {:?}; failed in the record: {}",
                last.result,
                failed.join(", ")
            ),
        )
    };
    cx.check(&format!("{test}, {label}"), passed, words)
}

fn compare_group(cx: &mut Context<'_>) -> Result<()> {
    let other = cx
        .run
        .other
        .clone()
        .ok_or_else(|| Error("compare needs --other".into()))?;
    let theirs = system::sha256(&other)?;
    let ours = cx.hash.clone();
    cx.check(
        "A4, the two files given",
        theirs == ours,
        format!("{ours} and {theirs}: which systems built them is the operator's to say"),
    )
}

// What several groups hold a start against.

/// C1 to C3 over every start of the group: the slowest counts, and all are given.
fn timing(cx: &mut Context<'_>, seens: &[Seen]) -> Result<()> {
    let all = |f: fn(&Seen) -> Option<Duration>| -> Vec<Duration> {
        seens.iter().filter_map(f).collect()
    };
    let range = |v: &[Duration]| match (v.iter().min(), v.iter().max()) {
        (Some(a), Some(b)) => format!("{:.1} to {:.1} s", a.as_secs_f64(), b.as_secs_f64()),
        _ => "not seen".to_owned(),
    };
    let first = all(|s| s.first_page);
    let before = seens[0].before.join("; then ");
    let slowest = seens.iter().map(|s| s.slowest).max().unwrap_or_default();
    cx.check(
        "C1",
        first.len() == seens.len(),
        format!(
            "page 1 after {} in {} starts, the screen read at least every {:.2} s; before it: {before}",
            range(&first),
            seens.len(),
            slowest.as_secs_f64()
        ),
    )?;
    let stretch = all(|s| s.stretch);
    let picture = all(|s| s.picture);
    let between: Vec<String> = seens
        .iter()
        .enumerate()
        .map(|(i, s)| format!("start {}: {}", i + 1, s.between.join(", ")))
        .collect();
    let picture_ok = picture.len() == seens.len()
        && picture
            .iter()
            .all(|p| (6.0..=12.0).contains(&p.as_secs_f64()));
    cx.check(
        "C2",
        stretch.len() == seens.len() && picture_ok,
        format!(
            "at most {} without a new mark; the picture stood {} unchanged, from its first reading to the first that differed; after page 1 left, {}",
            range(&stretch),
            range(&picture),
            between.join("; ")
        ),
    )?;
    let last = all(|s| s.last_page);
    cx.check(
        "C3",
        last.len() == seens.len() && last.iter().all(|d| d.as_secs() <= 120),
        format!("the last page after {}; the limit is 120 s", range(&last)),
    )
}

/// D2 for one start: page 1, just before the picture, has its six rows, and a last page came
/// after it. `raced` is the case in which D3 to D5 are not run: a headless start that ended by
/// itself, its record finished, with no reading standing still on its last page. There, a last
/// page that no reading caught says nothing of page 1, and D2 is not run either (report 7,
/// TASKS item 258).
fn d2(rows_there: bool, last_page_seen: bool, raced: bool) -> (Outcome, &'static str) {
    if !rows_there {
        (
            Outcome::Failed,
            "page 1 just before the picture lacks a row",
        )
    } else if last_page_seen {
        (
            Outcome::Passed,
            "page 1 stayed until the picture, with its six rows; the marks came one by one (C2)",
        )
    } else if raced {
        (
            Outcome::NotRun,
            "page 1 had its six rows; the start ended by itself within a second of its last page, and no reading fell on that page (D3 to D5)",
        )
    } else {
        (
            Outcome::Failed,
            "page 1 had its six rows, and no last page came after it",
        )
    }
}

/// D1 to D5 for one start. `ends_by_itself` says it is a headless start, whose last page
/// stands less than a second before the start file ends QEMU.
fn pages(cx: &mut Context<'_>, seen: &Seen, label: &str, ends_by_itself: bool) -> Result<()> {
    let first = seen.first.as_ref().map(|s| cx.screens.check_first(&s.rows));
    let last = seen.last.as_ref().map(|s| cx.screens.check_last(&s.rows));
    match &first {
        Some(Ok(marks)) => cx.add(
            &format!("D1{label}"),
            Outcome::Passed,
            format!(
                "page 1, letter by letter: the same words; {} dots, {} X, {} ?",
                marks.dots, marks.xs, marks.queries
            ),
        )?,
        Some(Err(p)) => cx.add(&format!("D1{label}"), Outcome::Failed, p.join("; "))?,
        None => cx.add(
            &format!("D1{label}"),
            Outcome::Failed,
            "page 1 was never read",
        )?,
    }
    let rows_there = seen.first.as_ref().is_some_and(|s| {
        [
            "1 Memory",
            "2 Clocks",
            "3 Processors",
            "4 Programs",
            "5 Disk and network",
            "6 Other parts",
        ]
        .iter()
        .all(|r| s.rows.iter().any(|row| row.trim_start().starts_with(r)))
    });
    let raced = !seen.last_settled && ends_by_itself && seen.record.finished();
    let (outcome, why) = d2(rows_there, seen.last_page.is_some(), raced);
    cx.add(&format!("D2{label}"), outcome, why)?;
    if raced {
        let why = format!(
            "the start ended by itself within a second of its last page, and no reading (at least every {:.2} s) stood still on it: none after the record's last line, and no two in a row the same{}",
            seen.slowest.as_secs_f64(),
            if seen.last.is_some() {
                "; one fell on it"
            } else {
                ""
            }
        );
        for test in ["D3", "D4", "D5"] {
            cx.add(&format!("{test}{label}"), Outcome::NotRun, why.clone())?;
        }
        return Ok(());
    }
    match &last {
        Some(Ok(page)) => cx.add(
            &format!("D3{label}"),
            Outcome::Passed,
            format!(
                "the last page, letter by letter: the same words; RESULT: {}",
                page.result
            ),
        )?,
        Some(Err(p)) => cx.add(&format!("D3{label}"), Outcome::Failed, p.join("; "))?,
        None => cx.add(
            &format!("D3{label}"),
            Outcome::Failed,
            "the last page was never read",
        )?,
    }
    if let (Some(Ok(marks)), Some(Ok(page))) = (&first, &last) {
        let problems = against_record(&seen.record, page);
        cx.check(
            &format!("D4{label}"),
            problems.is_empty(),
            if problems.is_empty() {
                format!(
                    "each statement of the last page has its line in the record, RESULT {:?} among them",
                    page.result
                )
            } else {
                problems.join("; ")
            },
        )?;
        let rows = seen.first.as_ref().map_or(&[][..], |s| &s.rows[..]);
        let (outcome, words) = page_one_marks(&seen.record, rows, marks);
        cx.add(&format!("D4, page 1's marks{label}"), outcome, words)?;
        let isolation = seen.record.count(record::ISOLATION);
        let messages = seen.record.count(record::MESSAGES);
        let works = |prefix: &str| {
            seen.record
                .last_after(prefix)
                .is_some_and(|w| w.starts_with("works"))
        };
        let row = |name: &str| {
            page.rows
                .iter()
                .find(|(n, _)| n == name)
                .map(|(_, t)| t.as_str())
                .unwrap_or("")
        };
        cx.check(
            &format!("D5{label}"),
            isolation == 1 && messages == 1 && works(record::ISOLATION) && works(record::MESSAGES)
                && row("Isolation") == "Worked. One example program could not change another's memory."
                && row("Messages") == "Worked. Two example programs talked, and every answer was right.",
            format!("in the record {isolation} isolation result and {messages} messages result; on the last page Isolation {:?}, Messages {:?}", row("Isolation"), row("Messages")),
        )?;
    } else {
        for test in ["D4", "D4, page 1's marks"] {
            cx.add(
                &format!("{test}{label}"),
                Outcome::NotRun,
                "a page did not read, so it was not held against the record",
            )?;
        }
        cx.add(
            &format!("D5{label}"),
            Outcome::NotRun,
            "a page did not read",
        )?;
    }
    Ok(())
}

/// The order in which the last page lists the failed checks: the verdict's, which is the boot's,
/// with "speculation controls" last, as the screens' page has it ("Each failure").
fn page_order(failed: &[String]) -> Vec<&str> {
    let (last, rest): (Vec<&str>, Vec<&str>) = failed
        .iter()
        .map(String::as_str)
        .partition(|name| name.split(" (").next() == Some("speculation controls"));
    rest.into_iter().chain(last).collect()
}

/// D4: the last page against the record.
fn against_record(record: &Record, page: &Last) -> Vec<String> {
    let mut problems = Vec::new();
    let Some(verdict) = record.verdict() else {
        return vec!["the record has no verdict that reads".to_owned()];
    };
    if record.result() != Some(page.result.as_str()) {
        problems.push(format!("the record's result is {:?}", record.result()));
    }
    let shown: Vec<&str> = page
        .failures
        .iter()
        .filter_map(|(head, _)| head.strip_prefix("FAILED: "))
        .map(|name| name.strip_suffix(" (expected here)").unwrap_or(name))
        .collect();
    let named: Vec<&str> = page_order(&verdict.failed)
        .into_iter()
        .take(shown.len())
        .collect();
    if shown != named {
        problems.push(format!(
            "the FAILED rows are {shown:?}, the record's failed checks in the page's order {:?} (its verdict: {:?})",
            page_order(&verdict.failed),
            verdict.failed
        ));
    }
    let failed = verdict.failed_names();
    let row = |name: &str| {
        page.rows
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, t)| t.as_str())
    };
    for (name, check) in [
        ("Programs", "a Rust program in ring 3"),
        ("Isolation", "the isolation example"),
        ("Messages", "the messages example"),
        ("Disk", "NVMe"),
        ("Network", "network card"),
    ] {
        let worked = row(name).is_some_and(|t| t.starts_with("Worked."));
        let passed = !failed.contains(&check) && !verdict.not_checked.iter().any(|c| c == check);
        if worked && !passed {
            problems.push(format!(
                "{name} says Worked, but the record has {check:?} as failed or not checked"
            ));
        }
    }
    let picture = row("Picture");
    if picture.is_some_and(|t| t.starts_with("Worked.")) != (record.picture() == Some("worked")) {
        problems.push(format!(
            "Picture says {picture:?}, the record {:?}",
            record.picture()
        ));
    }
    problems
}

/// D4's other half: page 1's marks against the record. Page 1 gives the number of checks; its
/// dots are those that passed, its Xs those that failed, its ? those not measured or not checked,
/// and with those that did not run they make that number. Page 1 is read last a moment before
/// the picture takes the screen, so its last marks can come between two readings: then what was
/// read is held against the record as far as it goes, and the clause that they add up is "not
/// run", never passed.
fn page_one_marks(record: &Record, rows: &[String], marks: &screens::Marks) -> (Outcome, String) {
    let Some(verdict) = record.verdict() else {
        return (
            Outcome::Failed,
            "the record has no verdict that reads".to_owned(),
        );
    };
    let given = rows.iter().find_map(|row| {
        row.trim_start()
            .strip_prefix("Running ")?
            .split(' ')
            .next()?
            .parse::<u32>()
            .ok()
    });
    let queries = verdict.not_measured.len() + verdict.not_checked.len();
    let read = format!(
        "page 1 read last with {} dots, {} X and {} ?; the record has {} passed, {} failed, {queries} not measured or checked, {} that did not run, of {}; page 1 gives {}",
        marks.dots,
        marks.xs,
        marks.queries,
        verdict.passed,
        verdict.failed.len(),
        verdict.did_not_run,
        verdict.total(),
        given.map_or("no number".to_owned(), |n| n.to_string())
    );
    if given != Some(verdict.total()) {
        return (Outcome::Failed, read);
    }
    let exact = (marks.dots, marks.xs, marks.queries)
        == (verdict.passed as usize, verdict.failed.len(), queries);
    let within = marks.dots <= verdict.passed as usize
        && marks.xs <= verdict.failed.len()
        && marks.queries <= queries;
    if exact {
        (Outcome::Passed, read)
    } else if within {
        let missing = verdict.ran as usize - marks.total();
        (
            Outcome::NotRun,
            format!(
                "{read}: its other {missing} marks were not seen, since the next reading no longer had page 1"
            ),
        )
    } else {
        (Outcome::Failed, read)
    }
}

/// E8 and E9 for one start's record.
fn record_checks(cx: &mut Context<'_>, seen: &Seen) -> Result<()> {
    let raw = std::fs::read(seen.folder.join("intuence-log.txt")).unwrap_or_default();
    let plain = std::str::from_utf8(&raw).is_ok() && !raw.contains(&0);
    let identity = seen.record.identity().map(str::to_owned);
    cx.check(
        "E8",
        plain && seen.record.finished() && identity.is_some() && start_here_names(&seen.folder, "intuence-log.txt"),
        format!(
            "intuence-log.txt in the unpacked folder: {} lines of plain text to its last line, with {:?}; START-HERE.txt names it",
            seen.record.lines.len(),
            identity.unwrap_or_default()
        ),
    )?;
    let found = cx.personal.found_in(&seen.record.text());
    let kinds = cx.personal.kinds().join(", ");
    cx.check(
        "E9",
        found.is_empty(),
        if found.is_empty() {
            format!("none of the kinds of value looked for ({kinds})")
        } else {
            format!("the record holds: {}", found.join(", "))
        },
    )
}

/// H1 to H3 for one start.
fn host_safety(cx: &mut Context<'_>, seen: &Seen) -> Result<()> {
    match &seen.sockets {
        Some(Ok(sockets)) => cx.check(
            "H1",
            sockets.is_empty(),
            if sockets.is_empty() {
                "QEMU had no internet socket while page 1 was up".to_owned()
            } else {
                format!("QEMU's sockets: {}", sockets.join(", "))
            },
        )?,
        Some(Err(why)) => cx.add("H1", Outcome::NotRun, why.clone())?,
        None => cx.add(
            "H1",
            Outcome::NotRun,
            "QEMU's process was never seen with page 1 up",
        )?,
    }
    let prefix = cx
        .real
        .parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .unwrap_or_default();
    let mut outside = Vec::new();
    for arg in &seen.command_line {
        for part in arg.split(',') {
            let path = part
                .strip_prefix("file=")
                .or_else(|| part.strip_prefix("file:"))
                .or_else(|| part.strip_prefix("tftp="))
                .or_else(|| part.strip_prefix("fat:"));
            if let Some(path) = path {
                let p = Path::new(path.trim_start_matches("fat:"));
                let inside = p.is_relative() && !path.contains("..")
                    || p.starts_with(&prefix)
                    || p.starts_with(&seen.folder);
                if !inside {
                    outside.push(path.to_owned());
                }
            }
        }
        if arg.starts_with("/dev/") || arg.contains("host=") {
            outside.push(arg.clone());
        }
    }
    cx.check(
        "H2",
        !seen.command_line.is_empty() && outside.is_empty(),
        if outside.is_empty() {
            format!(
                "{} arguments; every file is the package's own, in its folder, or QEMU's firmware",
                seen.command_line.len()
            )
        } else {
            format!(
                "outside the package's folder and QEMU's: {}",
                outside.join(", ")
            )
        },
    )?;
    let netdevs: Vec<&String> = seen
        .command_line
        .iter()
        .zip(seen.command_line.iter().skip(1))
        .filter(|(flag, _)| *flag == "-netdev")
        .map(|(_, v)| v)
        .collect();
    let only_own = netdevs
        .iter()
        .all(|v| v.starts_with("user,") && v.contains("restrict=on"));
    let no_sockets = matches!(&seen.sockets, Some(Ok(s)) if s.is_empty());
    cx.check(
        "H3",
        only_own && no_sockets,
        format!(
            "{} network back end(s), each QEMU's own user network with restrict=on: {}; QEMU {}",
            netdevs.len(),
            only_own,
            if no_sockets {
                "had no internet socket, so it sent nothing"
            } else {
                "had an internet socket, or none was listed"
            }
        ),
    )
}

/// One status row of the last page against what it must say, and the record and the terminal
/// naming `word` (E1, E2).
fn status_row(
    cx: &mut Context<'_>,
    test: &str,
    seen: &Seen,
    name: &str,
    words: &str,
    word: &str,
) -> Result<()> {
    let last = seen
        .last
        .as_ref()
        .and_then(|s| cx.screens.check_last(&s.rows).ok());
    let row = last.as_ref().and_then(|l| {
        l.rows
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, t)| t.clone())
    });
    let report = last
        .as_ref()
        .is_some_and(|l| l.result.contains("Please report it."));
    let named = seen.terminal.contains(word) && seen.record.kernel().any(|l| l.contains(word));
    cx.check(
        test,
        row.as_deref() == Some(words) && report && named,
        format!(
            "{name}: {:?}; the result {:?}; the record and the terminal {} {word:?}",
            row.unwrap_or_default(),
            last.map(|l| l.result).unwrap_or_default(),
            if named { "name" } else { "do not both name" }
        ),
    )
}

// Small helpers.

fn walk(folder: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            walk(&path, files)?;
        } else {
            files.push(path);
        }
    }
    Ok(())
}

/// Checks MANIFEST.txt's checksums with the system's own tool: how many, and how many did not
/// match.
fn checksums(folder: &Path) -> Result<(usize, usize)> {
    let mut command = if cfg!(target_os = "macos") {
        let mut c = std::process::Command::new("shasum");
        c.args(["-a", "256", "-c", "MANIFEST.txt"]);
        c
    } else {
        let mut c = std::process::Command::new("sha256sum");
        c.args(["-c", "MANIFEST.txt"]);
        c
    };
    let said = system::run(command.current_dir(folder), Duration::from_secs(120))?;
    let lines: Vec<&str> = said.out.lines().collect();
    let good = lines.iter().filter(|l| l.ends_with(": OK")).count();
    Ok((lines.len(), lines.len() - good))
}

/// The timer (TASKS item 267): QEMU held back again and again, as a computer with too much
/// else to do holds it, from three moments: report 5's rows. The two rows of 55 ms in every
/// 60 are far slower than anything the texts promise, so they are written as notes and not
/// counted, as report 5 did.
fn timer_group(cx: &mut Context<'_>) -> Result<()> {
    let at = cx.unpacked("timer")?;
    let rows = [
        (15, 5, HoldFrom::Rate, 3, true),
        (15, 5, HoldFrom::Qemu, 5, true),
        (55, 5, HoldFrom::Rate, 1, false),
        (55, 5, HoldFrom::FirstLine, 1, false),
    ];
    for (stopped, running, from, starts, counted) in rows {
        for n in 1..=starts {
            // The last of several starts has no test disk, as in report 5.
            let without_disk = starts > 1 && n == starts;
            let mut plan = Plan::off_screen();
            plan.limit = Duration::from_secs(360);
            plan.stall = Some((Duration::from_secs(120), Ending::Quit));
            plan.hold = Some(Hold {
                stopped: Duration::from_millis(stopped),
                running: Duration::from_millis(running),
                from,
            });
            if without_disk {
                plan.change = Change::Without("nvme,".to_owned());
            }
            let moment = match from {
                HoldFrom::Qemu => "qemu",
                HoldFrom::FirstLine => "first-line",
                HoldFrom::Rate => "rate",
            };
            let seen = cx.start(&at, &plan, &format!("timer-{stopped}-{moment}-{n}"))?;
            let test = format!(
                "timer, {stopped} ms held of every {}, from {}, start {n} of {starts}{}",
                stopped + running,
                from.words(),
                if without_disk {
                    ", without the test disk"
                } else {
                    ""
                }
            );
            let reads = seen
                .last
                .as_ref()
                .is_some_and(|s| cx.screens.check_last(&s.rows).is_ok());
            // As unheld, only the speculation controls may fail on QEMU's software processor
            // (as E2 holds): the last page alone does not tell "1 FAILED" from "2 FAILED" where
            // the result asks for a report.
            let failed = seen.record.verdict().map(|v| v.failed).unwrap_or_default();
            let only_expected = failed.iter().all(|f| f.starts_with("speculation controls"));
            let words = format!(
                "{}; failed: {}",
                timer_words(&seen, reads),
                if failed.is_empty() {
                    "none".to_owned()
                } else {
                    failed.join(", ")
                }
            );
            let held = seen
                .held
                .as_deref()
                .is_some_and(|h| h.starts_with("held back"));
            if !counted {
                cx.note(&format!(
                    "{test}: not counted, far slower than anything the texts promise: {words}"
                ))?;
            } else if !held {
                cx.add(&test, Outcome::NotRun, words)?;
            } else {
                cx.check(
                    &test,
                    seen.record.finished() && reads && only_expected && !seen.qemu_left,
                    words,
                )?;
            }
        }
    }
    Ok(())
}

/// What a held-back start showed: how it was held, the rate the kernel measured, its first
/// calibration line, the last page and the result.
fn timer_words(seen: &Seen, reads: bool) -> String {
    let kernel: Vec<&str> = seen.record.kernel().collect();
    let rate = kernel
        .iter()
        .find_map(|l| l.strip_prefix("APIC timer calibrated against the PIT: "))
        .and_then(|r| r.split_whitespace().next())
        .map_or("no rate in the record".to_owned(), |k| {
            format!("the rate measured {k} kHz")
        });
    let calibration = kernel
        .iter()
        .find(|l| l.starts_with("calibration:"))
        .map_or(String::new(), |l| {
            format!("; {:?}", l.chars().take(110).collect::<String>())
        });
    let runs = kernel
        .iter()
        .filter(|l| l.starts_with("APIC timer: run "))
        .count();
    format!(
        "{}; {rate}{calibration}; {runs} runs of the timer's check; the last page after {}{}; {}{}",
        seen.held.as_deref().unwrap_or("not held back"),
        secs(seen.last_page),
        if seen.last.is_some() {
            format!(", which {}", ok_words(reads))
        } else {
            String::new()
        },
        ended_words(seen),
        if seen.terminal.contains("busy or slow") {
            "; the terminal says the computer was probably busy or slow"
        } else {
            ""
        }
    )
}

/// The tests of the full-screen group.
const FULL_SCREEN_TESTS: [&str; 9] = [
    "full screen, with --headless",
    "full screen, without a terminal",
    "full screen, \"no\" before Enter",
    "full screen, the input ended before Enter",
    "full screen, Control+C before Enter",
    "full screen, Enter, then Control+C on page 1",
    "full screen, Enter, to the last page, then Control+C",
    "full screen, in another window than the Mac's",
    "full screen, as a person sees it",
];

/// A start that fills a Mac's screen (item 473; `ALPHA_SCREENS.md`, "A start that fills a
/// Mac's screen"). This tool never fills the screen: the stand-in gives QEMU `-display none`
/// whenever the start file asks for `full-screen=on`, so what is tested is the start file's
/// words, its question, its refusals and how it ends, and that it asks QEMU for the full
/// screen. The start runs in a terminal of its own, made by the system's `script`, where the
/// answers and Control+C are typed.
fn full_screen_group(cx: &mut Context<'_>) -> Result<()> {
    if !cfg!(target_os = "macos") {
        for test in FULL_SCREEN_TESTS {
            cx.add(
                test,
                Outcome::NotRun,
                "a start that fills the screen is a Mac's alone, and this is not a Mac",
            )?;
        }
        return Ok(());
    }
    let at = cx.unpacked("fullscreen")?;
    let label = |test: &str| {
        test.replace([' ', ',', '+', '"', '-'], "")
            .to_ascii_lowercase()
            .chars()
            .take(40)
            .collect::<String>()
    };
    let not_started = format!("{PRODUCT} was not started.");
    let qemu_words = |seen: &Seen| {
        if seen.qemu.is_none() {
            "QEMU never started"
        } else {
            "QEMU started"
        }
    };
    // Where no screen can be filled: one sentence each, then that it was not started.
    for (test, options, sentence) in [
        (
            FULL_SCREEN_TESTS[0],
            &["--full-screen", "--headless"][..],
            "Please leave one out: --full-screen fills the screen, and --headless has no window.",
        ),
        (
            FULL_SCREEN_TESTS[1],
            &["--full-screen"][..],
            "Please start this in Terminal: --full-screen waits until you press Enter there.",
        ),
    ] {
        let mut plan = Plan::off_screen();
        plan.options = options.iter().map(|o| (*o).to_owned()).collect();
        let seen = cx.start(&at, &plan, &label(test))?;
        let said = seen.terminal.contains(sentence) && seen.terminal.contains(&not_started);
        cx.check(
            test,
            said && seen.qemu.is_none(),
            format!(
                "the terminal {} {sentence:?} and \"{not_started}\"; {}",
                if said { "says" } else { "does not say" },
                qemu_words(&seen)
            ),
        )?;
    }
    // Before Enter, in its terminal: a "no", the end of the input, and Control+C.
    let stopped_line = format!("Stopped. {not_started}");
    for (test, answer) in [
        (FULL_SCREEN_TESTS[2], Answer::Word("no".to_owned())),
        (FULL_SCREEN_TESTS[3], Answer::End),
        (FULL_SCREEN_TESTS[4], Answer::Interrupt),
    ] {
        let mut plan = Plan::off_screen();
        plan.options = vec!["--full-screen".to_owned()];
        plan.answer = Some(answer);
        let seen = cx.start(&at, &plan, &label(test))?;
        let lines = start::BEFORE_ENTER
            .iter()
            .all(|l| seen.terminal.contains(l));
        let stopped = seen.terminal.contains(&stopped_line);
        cx.check(
            test,
            seen.answered.is_some() && lines && stopped && seen.qemu.is_none(),
            format!(
                "{}; the three lines before it {}; then {}; {}",
                if seen.answered.is_some() {
                    "it asked for Enter, and was answered"
                } else {
                    "it never asked for Enter"
                },
                if lines {
                    "were there"
                } else {
                    "were not all there"
                },
                if stopped {
                    format!("\"{stopped_line}\"")
                } else {
                    format!(
                        "not \"{stopped_line}\" but {:?}",
                        last_words(&seen.terminal)
                    )
                },
                qemu_words(&seen)
            ),
        )?;
    }
    // Enter, then Control+C while page 1 is up, and then on the last page.
    for (test, on_page_one) in [(FULL_SCREEN_TESTS[5], true), (FULL_SCREEN_TESTS[6], false)] {
        let mut plan = Plan::off_screen();
        plan.options = vec!["--full-screen".to_owned()];
        plan.answer = Some(Answer::Enter);
        plan.leave = Ending::Interrupt;
        plan.stay = Duration::from_secs(3);
        if on_page_one {
            plan.end_on_page_one = Some((5, Ending::Interrupt));
        }
        let name = label(test);
        let seen = cx.start(&at, &plan, &name)?;
        cx.keep(&seen, &name)?;
        let asked = shim::full_screen(&seen.command_line)
            && seen
                .command_line
                .iter()
                .any(|a| a.split(',').any(|p| p == "zoom-to-fit=on"));
        let first_ok = seen
            .first
            .as_ref()
            .is_some_and(|s| cx.screens.check_first(&s.rows).is_ok());
        let asked_words = if asked {
            "QEMU was asked for full-screen=on and zoom-to-fit=on, and the stand-in gave it no window"
        } else {
            "QEMU was not asked for full-screen=on and zoom-to-fit=on"
        };
        let left = if seen.qemu_left {
            "QEMU was still there"
        } else {
            "nothing runs on"
        };
        if on_page_one {
            let stopped = seen.terminal.lines().any(|l| l.trim() == "Stopped.")
                && seen.terminal.contains("Did it end by itself")
                && !seen.terminal.contains(&not_started);
            cx.check(
                test,
                asked && first_ok && stopped && !seen.qemu_left,
                format!(
                    "{asked_words}; page 1 {}; Control+C typed in its terminal: {}; {left}",
                    if seen.first.is_some() { ok_words(first_ok) } else { "never came" },
                    if stopped {
                        "\"Stopped.\" and the three lines on what to keep, and not that it was not started"
                            .to_owned()
                    } else {
                        format!("{:?}", last_words(&seen.terminal))
                    }
                ),
            )?;
        } else {
            let last_ok = seen
                .last
                .as_ref()
                .is_some_and(|s| cx.screens.check_last(&s.rows).is_ok());
            let result = seen
                .record
                .result()
                .is_some_and(|r| seen.terminal.contains(r));
            cx.check(
                test,
                asked && first_ok && last_ok && result && !seen.qemu_left,
                format!(
                    "{asked_words}; page 1 {}; the last page after {}, {}; Control+C typed in its terminal: the terminal {} the result; {left}",
                    if seen.first.is_some() { ok_words(first_ok) } else { "never came" },
                    secs(seen.last_page),
                    if seen.last.is_some() { ok_words(last_ok) } else { "never came" },
                    if result { "then gave" } else { "did not give" }
                ),
            )?;
        }
    }
    cx.add(
        FULL_SCREEN_TESTS[7],
        Outcome::NotRun,
        "on this Mac QEMU has its own window, which the start file takes; CI's package jobs on Linux and Windows refuse --full-screen (report 5)",
    )?;
    cx.add(
        FULL_SCREEN_TESTS[8],
        Outcome::ForAPerson,
        "this tool never fills the screen. Whether the page fills a Mac's screen, and Command+Tab and then Control+C, are a person's to see",
    )?;
    Ok(())
}

fn start_here_names(folder: &Path, name: &str) -> bool {
    std::fs::read_to_string(folder.join("START-HERE.txt")).is_ok_and(|t| t.contains(name))
}

fn secs(d: Option<Duration>) -> String {
    d.map_or("never".to_owned(), |d| format!("{:.1} s", d.as_secs_f64()))
}

fn ok_words(ok: bool) -> &'static str {
    if ok {
        "reads as the screens' page has it"
    } else {
        "differs from the screens' page"
    }
}

/// How a start ended, in words.
fn ended_words(seen: &Seen) -> String {
    match seen.record.result() {
        Some(result) => format!("RESULT: {result}"),
        None if seen.timed_out => "it was stopped at its time limit, with no result".to_owned(),
        None => format!("no result; {}", last_words(&seen.terminal)),
    }
}

/// The last two lines a text has that are not empty.
fn last_words(text: &str) -> String {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    lines[lines.len().saturating_sub(2)..].join(" / ")
}

/// What the screen held at the end, in a few words.
fn describe_end(seen: &Seen) -> String {
    match &seen.final_screen {
        None => format!(
            "the screen was never read; {}",
            last_words(&seen.record.text())
        ),
        Some(screen) => {
            let rows: Vec<&str> = screen
                .rows
                .iter()
                .map(|r| r.trim())
                .filter(|r| !r.is_empty())
                .collect();
            let tail = rows[rows.len().saturating_sub(2)..].join(" / ");
            format!(
                "{:?}, {} rows of text, ending {tail:?}{}",
                screens::kind(&screen.rows),
                rows.len(),
                if seen.timed_out {
                    "; stopped at its time limit"
                } else {
                    ""
                }
            )
        }
    }
}

/// Where B5 changes one byte of `MANIFEST.txt`: the first digit of its first checksum line, so
/// the line still reads as a checksum and the start file must name the file it is for. The lines
/// before it are comments, which the start file does not read: a letter changed there changes
/// nothing that it checks (report 6, TASKS item 258).
fn manifest_flip(text: &str) -> Option<usize> {
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let body = line.trim_end_matches(['\n', '\r']);
        if body.split_once("  ").is_some_and(|(hash, name)| {
            hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()) && !name.is_empty()
        }) {
            return Some(at);
        }
        at += line.len();
    }
    None
}

/// D9 on a screen with no pages: `lines` rows of text on the screen at the end, whether page 1
/// came, and how many lines the record has. A screen that stays black while the record stays
/// empty is QEMU's firmware giving nothing at that size, so the package was never reached: not
/// run, and no failure of the package (report 6, TASKS item 258: 640 by 360).
fn d9_small(lines: usize, page: bool, record_lines: usize) -> (Outcome, String) {
    if lines == 0 && !page && record_lines == 0 {
        return (
            Outcome::NotRun,
            "QEMU's firmware left the screen black and wrote no line, so the package was never reached at this size".to_owned(),
        );
    }
    (
        if !page && lines > 0 {
            Outcome::Passed
        } else {
            Outcome::Failed
        },
        format!("no page; {lines} rows of the log's lines on the screen at the end"),
    )
}

/// Keeps the record that a start in `folder` left, beside its terminal's words in `top`, as
/// `record-<label>.txt`. Starts share a folder, and each moves the record before it aside, so
/// without this only the last two of a group are left (report 6, TASKS item 258). `top` lies in
/// the results' folder (C7). A start that wrote no record keeps nothing.
fn keep_record(folder: &Path, top: &Path, label: &str) -> Result<Option<PathBuf>> {
    let record = folder.join("intuence-log.txt");
    if !record.is_file() {
        return Ok(None);
    }
    let kept = top.join(format!("record-{label}.txt"));
    std::fs::copy(&record, &kept)?;
    Ok(Some(kept))
}

/// E5's starts with `mib` MiB, each with how it is made. The kernel stops and the start never ends
/// by itself, so each is ended at its limit as a person ends it, and its terminal then shows what
/// a tester reads: with `--headless` by Control+C's signal, and in a window, kept off the screen,
/// by closing it through QEMU's monitor.
fn e5_plans(mib: u32) -> Vec<(&'static str, Plan)> {
    let ways = [
        ("with --headless", Plan::headless(), Ending::Interrupt),
        ("in a window", Plan::off_screen(), Ending::Quit),
    ];
    ways.into_iter()
        .map(|(way, mut plan, ending)| {
            plan.change = Change::Memory(mib);
            plan.limit = Duration::from_secs(120);
            plan.at_limit = Some(ending);
            (way, plan)
        })
        .collect()
}

/// E7 with a panic once the last page is up: whether the page was up when the kernel panicked.
/// A reading of the screen shows it, or else the record: the kernel draws the last page and then
/// writes its result (`framekernel/src/alpha.rs`, `finished`), so a result before the panic's first
/// line means the page had been drawn. The panic can follow at once, before any reading.
fn panicked_on_page_two(last_page_seen: bool, record: &Record) -> bool {
    last_page_seen || record.result_before_panic()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn d9_is_not_run_where_the_firmware_gives_nothing() {
        // Report 6 (TASKS item 258): at 640 by 360, QEMU's firmware left the screen black and
        // wrote no line in 150 s, so the package was never reached; the tool counted a failure.
        assert_eq!(d9_small(0, false, 0).0, Outcome::NotRun);
        assert_eq!(d9_small(8, false, 520).0, Outcome::Passed);
        assert_eq!(d9_small(0, false, 520).0, Outcome::Failed);
        assert_eq!(d9_small(25, true, 520).0, Outcome::Failed);
    }

    #[test]
    fn d2_is_not_run_where_the_last_page_fell_between_readings() {
        // Report 7 (TASKS item 258): the headless start ended within a second of its last page,
        // and no reading fell on that page. D3 to D5 were not run, and D2 said FAILED.
        assert_eq!(d2(true, false, true).0, Outcome::NotRun);
        assert_eq!(d2(true, false, false).0, Outcome::Failed);
        assert_eq!(d2(true, true, true).0, Outcome::Passed);
        assert_eq!(d2(true, true, false).0, Outcome::Passed);
        assert_eq!(d2(false, false, true).0, Outcome::Failed);
        assert_eq!(d2(false, true, false).0, Outcome::Failed);
    }

    #[test]
    fn d4_reads_the_failures_in_the_pages_order() {
        // TASKS item 302's run of the fail-one plant: the verdict is in boot order, and the
        // last page has "speculation controls" last (the screens' page, "Each failure").
        let result =
            "85 of 87 checks passed. 2 FAILED (1 of them expected here). Please report it.";
        let record = Record::parse(
            format!(
                "intuence-kernel: boot verdict: degraded: 85 of 87 proofs passed; failed: speculation controls, rasterizer\n\
                 intuence-kernel: alpha: RESULT: {result}\n"
            )
            .as_bytes(),
        );
        let page = |heads: &[&str]| Last {
            result: result.to_owned(),
            rows: Vec::new(),
            failures: heads
                .iter()
                .map(|h| ((*h).to_owned(), Vec::new()))
                .collect(),
            closing: Vec::new(),
        };
        let as_the_page_has_it = page(&[
            "FAILED: rasterizer",
            "FAILED: speculation controls (expected here)",
        ]);
        assert_eq!(
            against_record(&record, &as_the_page_has_it),
            Vec::<String>::new()
        );
        // Controls: the boot's order on the page breaks the page's rule, and a row for a check
        // that did not fail is wrong in any order.
        let in_boot_order = page(&[
            "FAILED: speculation controls (expected here)",
            "FAILED: rasterizer",
        ]);
        assert_eq!(against_record(&record, &in_boot_order).len(), 1);
        let another = page(&[
            "FAILED: NVMe",
            "FAILED: speculation controls (expected here)",
        ]);
        assert_eq!(against_record(&record, &another).len(), 1);
    }

    #[test]
    fn each_starts_record_is_kept() {
        // Report 6 (TASKS item 258): starts share a folder, and each moves the record before it
        // aside, so only the last two of a group were left to read.
        let top =
            std::env::temp_dir().join(format!("alpha-qa-groups-{}-record", std::process::id()));
        let _ = std::fs::remove_dir_all(&top);
        let folder = top.join("package");
        std::fs::create_dir_all(&folder).unwrap();
        assert_eq!(keep_record(&folder, &top, "e5-64-headless").unwrap(), None);
        std::fs::write(
            folder.join("intuence-log.txt"),
            "intuence-kernel: one line\n",
        )
        .unwrap();
        let kept = keep_record(&folder, &top, "e5-64-headless")
            .unwrap()
            .unwrap();
        assert_eq!(kept, top.join("record-e5-64-headless.txt"));
        assert_eq!(
            std::fs::read_to_string(&kept).unwrap(),
            "intuence-kernel: one line\n"
        );
        std::fs::remove_dir_all(&top).unwrap();
    }

    #[test]
    fn e5_ends_each_start_as_a_person_does() {
        // Report 6 (TASKS item 258): a start that never ended was ended at its limit by SIGTERM,
        // so the terminal never showed what Control+C or closing the window gives a tester.
        let plans = e5_plans(64);
        let ways: Vec<(&str, Option<Ending>, bool)> = plans
            .iter()
            .map(|(way, plan)| (*way, plan.at_limit, plan.options.is_empty()))
            .collect();
        assert_eq!(
            ways,
            [
                ("with --headless", Some(Ending::Interrupt), false),
                ("in a window", Some(Ending::Quit), true)
            ]
        );
        assert!(
            plans
                .iter()
                .all(|(_, plan)| matches!(plan.change, Change::Memory(64)))
        );
    }

    #[test]
    fn a_panic_after_the_last_page_is_known_from_the_record() {
        // Report 6 (TASKS item 258): the panic came at once after the page was drawn, so no
        // reading fell on the page, and the tool counted E7 as failed.
        let record = Record::parse(
            b"intuence-kernel: alpha: RESULT: 86 of 87 checks passed. 1 FAILED, as expected here.\n\
              intuence-kernel: panic: panicked at framekernel/src/alpha.rs:231:5:\n\
              QA plant panic-page-two\n",
        );
        assert!(panicked_on_page_two(false, &record));
        let while_starting =
            Record::parse(b"intuence-kernel: panic: panicked at framekernel/src/x.rs:1:1:\n");
        assert!(!panicked_on_page_two(false, &while_starting));
        assert!(panicked_on_page_two(true, &Record::default()));
    }

    /// A manifest as `cargo xtask package` writes it: comment lines, then a checksum a line.
    const MANIFEST: &str = concat!(
        "# Intuence Operating System 0.1.0-dev, build 0, a development snapshot that is not for publication\n",
        "# Source: commit 85eac19d9eedb08fe6c834b274a599897cdd84e4\n",
        "# Below, the SHA-256 of every other file. A checksum shows a damaged file, not a forged one.\n",
        "a3da613e0b9124f04d3b8bc1355a807f922533ef5e3bdcedd2e8ebe55476c33d  START-HERE.txt\n",
        "759f11aa50722703c3b90d194bfdb6a95af91bb0ecaade81c561add8f153f022  start.cmd\n",
    );

    #[test]
    fn b5_changes_a_digit_of_the_manifests_first_checksum() {
        // Report 6 (TASKS item 258): the first hexadecimal letter of the file was a letter of the
        // product's name in a comment, which the start file rightly does not read.
        let at = manifest_flip(MANIFEST).unwrap();
        let line = MANIFEST[..at].rsplit('\n').next().unwrap();
        assert!(
            line.is_empty(),
            "the change is inside a line, after {line:?}"
        );
        assert!(MANIFEST[at..].starts_with("a3da613e"));
        assert_eq!(manifest_flip("# comments only\n"), None);
    }
}
