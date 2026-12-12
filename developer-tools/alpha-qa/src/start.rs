//! One start of the package, as a tester makes it: its own start file, with the stand-in first
//! in `PATH`, and the machine's screen read every quarter of a second through the monitor.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use crate::leftover::Note;
use crate::letters::{Letters, Screen};
use crate::monitor::Monitor;
use crate::ppm::Image;
use crate::record::Record;
use crate::screens::{self, Kind};
use crate::shim::{self, Change, Settings};
use crate::system::{self, Group, Started};
use crate::{Error, Result, error};

/// How often the screen is read.
const EVERY: Duration = Duration::from_millis(250);
/// How often it is read while a last page has not yet stood still: a headless start ends
/// within a second of the record's last line, and one reading after that line is enough.
const QUICKLY: Duration = Duration::from_millis(50);
/// How often a screen larger than the start file's own 1280 by 800 is read (D9).
const LARGE: Duration = Duration::from_secs(1);
/// How long a start that stays is watched once its record has its last line, if no last page
/// comes: the last page is up within a moment of that line.
const AFTER_LAST: Duration = Duration::from_secs(10);
/// The last of the three lines that a start filling a Mac's screen shows before it waits for
/// Enter (`docs/design/ALPHA_SCREENS.md`, "A start that fills a Mac's screen").
pub const QUESTION: &str = "Press Enter, and it fills your screen. To stop now, press Control+C.";
/// The three lines that such a start shows before it waits for Enter, the question last.
pub const BEFORE_ENTER: [&str; 3] = [
    "In full screen, a Mac hides the window's buttons.",
    "To leave, press Command+Tab to come back to this window, and then Control+C.",
    QUESTION,
];
/// The record's line once the kernel has measured its timer's rate.
const RATE: &str = "APIC timer calibrated";
/// The timer's verdict in the record: its 50 interrupts came, or it refused the timer. The
/// holder lets QEMU go at either, as report 5's driver did.
const VERDICT: [&str; 2] = ["interrupts at 100 Hz", "timer is wrong"];
/// From the start's beginning, how long QEMU may be held back at most, as in report 5.
const HOLD_AT_MOST: Duration = Duration::from_secs(60);

/// QEMU held back again and again, as a computer with too much else to do holds it: the start's
/// process group, QEMU in it, sent STOP and left stopped for `stopped`, then sent CONT and let
/// run for `running` (the timer group). QEMU's clocks all go on while it is stopped, as on a
/// busy computer; the monitor's `stop` would halt its processor's clock and not its real-time
/// clock, which no computer does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hold {
    /// How long it is stopped each time.
    pub stopped: Duration,
    /// How long it runs between.
    pub running: Duration,
    /// From when.
    pub from: HoldFrom,
}

/// The moment from which QEMU is held back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HoldFrom {
    /// QEMU's first moment: as soon as the stand-in has written its process number.
    Qemu,
    /// The kernel's first line in the record.
    FirstLine,
    /// The record's line that the kernel has measured its timer's rate.
    Rate,
}

impl HoldFrom {
    /// The moment, in words.
    #[must_use]
    pub fn words(self) -> &'static str {
        match self {
            Self::Qemu => "QEMU's first moment",
            Self::FirstLine => "the kernel's first line",
            Self::Rate => "once the kernel had measured its timer's rate",
        }
    }
}

/// What a person types in the terminal once a start that fills the screen asks for Enter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// Enter.
    Enter,
    /// A word and Enter, such as "no".
    Word(String),
    /// Nothing: the input ends.
    End,
    /// Control+C.
    Interrupt,
}

/// How a start is made.
#[derive(Debug, Clone)]
pub struct Plan {
    /// The start file's options, such as `--headless`.
    pub options: Vec<String>,
    /// The stand-in's change.
    pub change: Change,
    /// The longest the start may take before its group is ended.
    pub limit: Duration,
    /// How long the last page is watched before a start that does not end by itself is ended.
    pub stay: Duration,
    /// Ends the start once page 1 has this many marks, or at once once it is up with `Some(0)`;
    /// for F2. Then the screen is no longer read.
    pub end_on_page_one: Option<(usize, Ending)>,
    /// Whether the stand-in is first in `PATH`. Without it the start file finds QEMU itself.
    pub stand_in: bool,
    /// The `PATH` the start file is given; by default this program's own.
    pub path: Option<String>,
    /// A macOS sandbox profile the start file runs under, which restricts only its own
    /// processes (B2, B7).
    pub sandbox: Option<String>,
    /// Whether the window's size is read once page 1 is up (D7).
    pub window: bool,
    /// Ends the start, as given, once page 1 has had no new mark for this long (E11).
    pub stall: Option<(Duration, Ending)>,
    /// Whether the stand-in has the real QEMU's firmware lists beside it (B2 without them).
    pub firmware: bool,
    /// Whether QEMU's window is kept off the screen (`-display none`), whatever the start
    /// file asked for.
    pub hidden: bool,
    /// QEMU held back again and again (the timer group).
    pub hold: Option<Hold>,
    /// Whether the start file runs in a terminal of its own (a pseudo-terminal, made by the
    /// system's `script`), and what is typed once it asks for Enter. Control+C is then typed
    /// there too, as a person does, and never sent as a signal.
    pub answer: Option<Answer>,
    /// How a start that stays on its last page is ended once it has been watched for `stay`.
    pub leave: Ending,
    /// How a start that is still running at its limit is ended first, as a person would end it,
    /// before its group is ended. `None` ends the group at once.
    pub at_limit: Option<Ending>,
}

impl Plan {
    /// A start without a window, as `sh start.sh --headless` makes it.
    #[must_use]
    pub fn headless() -> Self {
        Self {
            options: vec!["--headless".to_owned()],
            change: Change::Nothing,
            limit: Duration::from_secs(240),
            stay: Duration::from_secs(2),
            end_on_page_one: None,
            stand_in: true,
            path: None,
            sandbox: None,
            window: false,
            stall: None,
            firmware: true,
            hidden: false,
            hold: None,
            answer: None,
            leave: Ending::Quit,
            at_limit: None,
        }
    }

    /// A start in QEMU's own window, as `sh start.sh` makes it.
    #[must_use]
    pub fn in_window() -> Self {
        Self {
            options: Vec::new(),
            window: true,
            ..Self::headless()
        }
    }

    /// A start in a window, as `sh start.sh` makes it, with QEMU's window kept off the
    /// screen. Unlike a headless start, which ends within a second of its last page, it
    /// stays on its last page until the tool ends it, so that page is read.
    #[must_use]
    pub fn off_screen() -> Self {
        Self {
            window: false,
            hidden: true,
            ..Self::in_window()
        }
    }
}

/// How a start is ended from outside.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    /// QEMU is asked to quit through its monitor, as closing its window does.
    Quit,
    /// The start's process group gets SIGINT, as Control+C in its terminal sends.
    Interrupt,
}

/// What one start showed.
#[derive(Debug, Default)]
pub struct Seen {
    /// The package's folder.
    pub folder: PathBuf,
    /// How the start file ended; `None` if it was stopped at its limit.
    pub status: Option<ExitStatus>,
    /// Whether it was stopped at its limit.
    pub timed_out: bool,
    /// What the start file wrote to its terminal.
    pub terminal: String,
    /// The record.
    pub record: Record,
    /// QEMU's command line, as the stand-in recorded it.
    pub command_line: Vec<String>,
    /// QEMU's process number.
    pub qemu: Option<u32>,
    /// What stood on the screen before page 1, one line each.
    pub before: Vec<String>,
    /// From the start until page 1 was first read (C1).
    pub first_page: Option<Duration>,
    /// From the start until the last page was first read (C3).
    pub last_page: Option<Duration>,
    /// The longest stretch on page 1 without a new mark (C2).
    pub stretch: Option<Duration>,
    /// The longest that one picture stood unchanged between page 1 and the last page, from its
    /// first reading to the first that differed (C2). Before the test program's picture, the
    /// screen can stand in one colour for a time while that program holds the display.
    pub picture: Option<Duration>,
    /// What the screen showed from page 1's leaving to the last page, each change of picture
    /// once, with its time from page 1's leaving and the record's last line then (C2).
    pub between: Vec<String>,
    /// The first picture of each screen that `between` names before the last page (C2).
    pub between_images: Vec<Image>,
    /// Page 1 as last read before the picture or the last page (D1, D2).
    pub first: Option<Screen>,
    /// The last page as read once it stood still (D3): the same text in two readings in a row,
    /// or one reading taken after the record had its last line. QEMU's picture can be taken
    /// while the page is being drawn, with rows half there; until it stands still, this is
    /// the latest reading.
    pub last: Option<Screen>,
    /// Whether the last page stood still in a reading, as `last` says.
    pub last_settled: bool,
    /// The picture of page 1 that [`Seen::first`] was read from.
    pub first_image: Option<Image>,
    /// The picture of the last page that [`Seen::last`] was read from.
    pub last_image: Option<Image>,
    /// The screen as last read, whatever it held.
    pub final_screen: Option<Screen>,
    /// The width and height of the screen as last read, in pixels.
    pub screen_size: Option<(usize, usize)>,
    /// Whether the last page or the record changed while it was watched (D6).
    pub changed: Option<String>,
    /// How long the last page was watched.
    pub watched: Duration,
    /// Whether QEMU was still there once the start had ended (F1, F2).
    pub qemu_left: bool,
    /// QEMU's internet sockets while page 1 was up, from `lsof`, or why they were not listed (H1).
    pub sockets: Option<std::result::Result<Vec<String>, String>>,
    /// The window's size, or why it was not read (D7).
    pub window: Option<crate::window::Size>,
    /// What went wrong in the tool while it watched, if anything did.
    pub trouble: Vec<String>,
    /// The longest time between two readings of the screen: every time above is as fine as this.
    pub slowest: Duration,
    /// How QEMU was held back, in words, if it was to be.
    pub held: Option<String>,
    /// From the start until the answer was typed, if one was.
    pub answered: Option<Duration>,
}

/// The package, unpacked once for the starts that share a folder.
#[derive(Debug, Clone)]
pub struct Unpacked {
    /// The folder that holds the package's folder.
    pub top: PathBuf,
    /// The package's own folder: the one thing unpacked.
    pub folder: PathBuf,
}

/// Unpacks `zip` into `top`, which must be new, and finds the one folder in it.
pub fn unpack(zip: &Path, top: &Path) -> Result<Unpacked> {
    if top.exists() {
        return Err(Error(format!("{} is there already", top.display())));
    }
    let things = system::unpack(zip, top)?;
    match things.as_slice() {
        [folder] if folder.is_dir() => Ok(Unpacked {
            top: top.to_path_buf(),
            folder: folder.clone(),
        }),
        _ => Err(Error(format!(
            "the package unpacked into {} things, not one folder",
            things.len()
        ))),
    }
}

/// Starts the package in `folder` as `plan` says, with the stand-in pointing at `real`, and
/// watches it until it ends or is ended. What the start file writes to its terminal goes to
/// `terminal`. The start's process group is noted in `out`, the results' folder, while it runs
/// (`leftover`).
pub fn start(
    folder: &Path,
    plan: &Plan,
    real: &Path,
    letters: &Letters,
    terminal: &Path,
    results: &Path,
) -> Result<Seen> {
    let temp = system::temporary("start")?;
    let result = watched(folder, plan, real, letters, &temp, terminal, results);
    let _ = std::fs::remove_dir_all(&temp);
    result
}

/// The state of one watch, between two readings of the screen.
#[derive(Debug, Default)]
struct Watch {
    marks_at: Option<(usize, Instant)>,
    page_one_left: Option<Instant>,
    /// The screen since page 1 left, as last read: its picture, whether it is a picture
    /// with hardly a letter, and since when it has stood unchanged.
    standing: Option<(Image, bool, Instant)>,
    last_text: Option<String>,
    record_size: Option<u64>,
}

fn watched(
    folder: &Path,
    plan: &Plan,
    real: &Path,
    letters: &Letters,
    temp: &Path,
    terminal: &Path,
    results: &Path,
) -> Result<Seen> {
    let settings = Settings {
        real: real.to_path_buf(),
        socket: temp.join("m.sock"),
        command_line: temp.join("command-line.txt"),
        pid: temp.join("qemu.pid"),
        change: plan.change.clone(),
        hidden: plan.hidden,
    };
    let bin = shim::install(temp, &settings, plan.firmware)?;
    let base = plan
        .path
        .clone()
        .unwrap_or_else(|| std::env::var("PATH").unwrap_or_default());
    let path = if plan.stand_in {
        format!("{}:{base}", bin.display())
    } else {
        base
    };
    if plan.hold.is_some() && plan.answer.is_some() {
        // `script` puts QEMU in a session of its own, where no signal of this tool goes.
        return error("a start held back has no terminal of its own");
    }
    let mut command = match (&plan.sandbox, &plan.answer) {
        (Some(_), Some(_)) => return error("a start in a terminal of its own has no sandbox"),
        (Some(profile), None) => {
            let mut c = Command::new("/usr/bin/sandbox-exec");
            c.arg("-p").arg(profile).arg("/bin/sh");
            c
        }
        // macOS's `script`: a terminal of its own, whose typescript goes nowhere.
        (None, Some(_)) if cfg!(target_os = "macos") => {
            let mut c = Command::new("/usr/bin/script");
            c.args(["-q", "/dev/null", "/bin/sh"]);
            c
        }
        (None, Some(_)) => return error("a start in a terminal of its own runs on macOS only"),
        (None, None) => Command::new("/bin/sh"),
    };
    let out = File::create(terminal)?;
    let err = out.try_clone()?;
    command
        .arg("start.sh")
        .args(&plan.options)
        .current_dir(folder)
        .env("PATH", path)
        .stdin(if plan.answer.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(out)
        .stderr(err);
    let mut seen = Seen {
        folder: folder.to_path_buf(),
        ..Seen::default()
    };
    // The start before left its record in the same folder, and start.sh moves it aside only once
    // it runs: a record older than this moment is not this start's.
    let wall = SystemTime::now();
    let mut started = Started::spawn(&mut command)?;
    let since = started.since;
    // Noted at once, so that a run cut short from here on leaves a note for the next run, which
    // ends the start if it is still running. A start that cannot be noted does not run.
    let mut note = match Note::write(results, started.group, folder) {
        Ok(note) => note,
        Err(e) => {
            let _ = started.end();
            return Err(Error(format!(
                "the start's process group could not be noted in {}: {e}",
                results.display()
            )));
        }
    };
    let done = Arc::new(AtomicBool::new(false));
    let holder = plan.hold.map(|hold| {
        let (group, folder, pid, done) = (
            started.handle(),
            folder.to_path_buf(),
            settings.pid.clone(),
            Arc::clone(&done),
        );
        let when = When { since, wall };
        thread::spawn(move || holder(group, &folder, &pid, hold, when, &done))
    });
    let mut pending = plan.answer.clone();
    let mut monitor: Option<Monitor> = None;
    let mut watch = Watch::default();
    let mut ending: Option<Ending> = None;
    let mut last_reading: Option<Instant> = None;
    let mut finished_at: Option<Instant> = None;
    loop {
        if started.ended()?.is_some() {
            break;
        }
        let now = Instant::now();
        if now - since > plan.limit {
            seen.timed_out = true;
            ending = plan.at_limit;
            break;
        }
        // The answer, once the start file has asked for Enter in its terminal.
        if let Some(answer) = pending.take() {
            if std::fs::read_to_string(terminal).is_ok_and(|t| t.contains(QUESTION)) {
                match answer {
                    Answer::Enter => started.input(b"\n")?,
                    Answer::Word(word) => started.input(format!("{word}\n").as_bytes())?,
                    Answer::End => started.close_input(),
                    Answer::Interrupt => started.input(&[3])?,
                }
                seen.answered = Some(now - since);
            } else {
                pending = Some(answer);
            }
        }
        // Only once QEMU runs: until then the record in the folder may be the start before's,
        // which the start file moves aside just before it starts QEMU.
        if seen.last_page.is_none() && seen.qemu.is_some() {
            match finished_at {
                None if record_has(folder, wall, crate::record::LAST) => finished_at = Some(now),
                Some(at) if now - at > AFTER_LAST => {
                    seen.trouble.push(format!(
                        "the record had its last line, and no last page came within {} s: the start was ended",
                        AFTER_LAST.as_secs()
                    ));
                    ending = Some(Ending::Quit);
                    break;
                }
                _ => {}
            }
        }
        if seen.qemu.is_none() {
            seen.qemu = std::fs::read_to_string(&settings.pid)
                .ok()
                .and_then(|t| t.trim().parse().ok());
            if let Some(pid) = seen.qemu
                && let Err(e) = note.qemu(pid)
            {
                seen.trouble
                    .push(format!("QEMU could not be added to the start's note: {e}"));
            }
        }
        if monitor.is_none() && settings.socket.exists() {
            monitor = Monitor::connect(&settings.socket).ok();
        }
        let Some(m) = monitor.as_mut() else {
            std::thread::sleep(EVERY);
            continue;
        };
        // Before the picture: a record that ends first means a screen that is drawn.
        let after_record = !seen.last_settled
            && seen.qemu.is_some()
            && record_has(folder, wall, crate::record::LAST);
        let image = match m.screen(&temp.join("screen.ppm")) {
            Ok(image) => image,
            Err(e) => {
                monitor = None;
                // QEMU that has just ended takes its monitor with it: that is no trouble.
                if seen.qemu.is_some_and(system::alive) {
                    seen.trouble
                        .push(format!("the screen could not be read: {e}"));
                }
                std::thread::sleep(EVERY);
                continue;
            }
        };
        if let Some(before) = last_reading.replace(now) {
            seen.slowest = seen.slowest.max(now - before);
        }
        let reading = Reading {
            image,
            now,
            at: now - since,
            after_record,
        };
        if let Some(how) = look(&mut seen, &mut watch, plan, folder, letters, reading) {
            ending = Some(how);
            break;
        }
        let every = reading_every(
            seen.screen_size,
            seen.last_page.is_some() && !seen.last_settled,
        );
        std::thread::sleep(every.saturating_sub(now.elapsed()));
    }
    // QEMU is no longer held back from here, however the start ends: the holder sends its last
    // CONT before the start is ended, so QEMU can answer its monitor.
    done.store(true, Ordering::Relaxed);
    if let Some(holder) = holder {
        seen.held = Some(
            holder
                .join()
                .unwrap_or_else(|_| "the holder of QEMU ended in a panic".to_owned()),
        );
    }
    // Ending from outside, as asked, or else at the limit.
    if started.ended()?.is_none() {
        match ending {
            Some(Ending::Quit) => {
                if let Some(m) = monitor.as_mut() {
                    let _ = m.ask("quit", Duration::from_secs(2));
                }
            }
            // In a terminal of its own, Control+C is typed there, as a person does.
            Some(Ending::Interrupt) if plan.answer.is_some() => {
                let _ = started.input(&[3]);
            }
            Some(Ending::Interrupt) => {
                let _ = started.signal("INT");
            }
            None => {}
        }
        seen.status = started.wait(Duration::from_secs(20))?;
        if seen.status.is_none() {
            seen.trouble
                .push("the start did not end when asked: its group was ended".to_owned());
            seen.status = started.end()?;
        }
    } else {
        seen.status = started.ended()?;
    }
    started.close_input();
    // A moment for QEMU to be gone, then whether it is.
    std::thread::sleep(Duration::from_millis(500));
    seen.qemu_left = seen.qemu.is_some_and(system::alive);
    if seen.qemu_left {
        // Its group is this tool's: end what is left of it, so nothing runs on. A start in a
        // terminal of its own has QEMU in that terminal's group, which `script` made: QEMU is
        // then asked to quit through its own monitor, and no signal goes to that group.
        if let Ok(mut m) = Monitor::connect(&settings.socket) {
            let _ = m.ask("quit", Duration::from_secs(2));
        }
        let _ = started.end();
    }
    match note.done() {
        Ok(true) => {}
        Ok(false) => seen.trouble.push(format!(
            "its process group {} was still there once the start was done: it stays noted, and the next run with these results ends it",
            started.group
        )),
        Err(e) => seen.trouble.push(format!("its note could not be removed: {e}")),
    }
    seen.terminal = std::fs::read_to_string(terminal)
        .unwrap_or_default()
        .replace("\r\n", "\n");
    seen.record =
        Record::parse(&std::fs::read(folder.join("intuence-log.txt")).unwrap_or_default());
    seen.command_line = std::fs::read_to_string(&settings.command_line)
        .map(|t| t.lines().map(str::to_owned).collect())
        .unwrap_or_default();
    Ok(seen)
}

/// How long to wait between two readings of a screen of `size`: quickly while a last page settles,
/// and once a second on a screen larger than the start file's 1280 by 800, which shows no page,
/// only the kernel's lines. Each reading of such a screen is a picture of 6 MB, and four a second
/// kept the Mac busy enough for the kernel to leave a timing check not measured (report 6,
/// TASKS item 258).
fn reading_every(size: Option<(usize, usize)>, settling: bool) -> Duration {
    if settling {
        QUICKLY
    } else if size.is_some_and(|(width, height)| width > 1280 || height > 800) {
        LARGE
    } else {
        EVERY
    }
}

/// One picture of the screen, and when it was taken.
#[derive(Debug)]
struct Reading {
    image: Image,
    now: Instant,
    at: Duration,
    /// Whether the record had its last line before the picture was taken. The kernel writes
    /// that line only after it has drawn the last page, and draws nothing after it
    /// (`framekernel/src/kernel.rs`, after `alpha::finished`), so such a picture is the
    /// screen as it stays.
    after_record: bool,
}

/// Reads one picture of the screen into `seen`. Gives how to end the start, if `plan` says that
/// it must end now.
fn look(
    seen: &mut Seen,
    watch: &mut Watch,
    plan: &Plan,
    folder: &Path,
    letters: &Letters,
    reading: Reading,
) -> Option<Ending> {
    let Reading {
        image,
        now,
        at,
        after_record,
    } = reading;
    let screen = letters.read(&image);
    seen.screen_size = Some((image.width, image.height));
    seen.final_screen = Some(screen.clone());
    let longer = |seen: &mut Seen, stretch: Duration| {
        if seen.stretch.is_none_or(|s| stretch > s) {
            seen.stretch = Some(stretch);
        }
    };
    match screens::kind(&screen.rows) {
        Kind::First => {
            seen.first_page.get_or_insert(at);
            let marks = count_marks(&screen);
            let mut stalled = None;
            match watch.marks_at {
                Some((count, when)) if count == marks => {
                    longer(seen, now - when);
                    if let Some((after, how)) = plan.stall
                        && now - when >= after
                    {
                        stalled = Some(how);
                    }
                }
                _ => watch.marks_at = Some((marks, now)),
            }
            if seen.sockets.is_none()
                && let Some(pid) = seen.qemu
            {
                seen.sockets = Some(crate::host_checks::sockets(pid));
            }
            if plan.window
                && seen.window.is_none()
                && let Some(pid) = seen.qemu
            {
                seen.window = Some(crate::window::size(pid));
            }
            seen.first = Some(screen);
            seen.first_image = Some(image);
            if stalled.is_some() {
                return stalled;
            }
            if let Some((at_marks, how)) = plan.end_on_page_one
                && marks >= at_marks
            {
                return Some(how);
            }
        }
        Kind::Last => {
            let first_time = seen.last_page.is_none();
            if first_time && let Some(left) = watch.page_one_left {
                seen.between.push(format!(
                    "the last page from {:.1} s",
                    (now - left).as_secs_f64()
                ));
            }
            seen.last_page.get_or_insert(at);
            stood(seen, watch, now);
            let text = screen.text();
            let size = std::fs::metadata(folder.join("intuence-log.txt"))
                .map(|m| m.len())
                .ok();
            let on_it = at - seen.last_page.unwrap_or(at);
            if !seen.last_settled {
                let same = !first_time && watch.last_text.as_ref() == Some(&text);
                if !same {
                    seen.last = Some(screen);
                    seen.last_image = Some(image);
                    watch.last_text = Some(text);
                }
                watch.record_size = size;
                // The same twice in a row, or read after the record ended: the page has been
                // drawn, and from here it is watched for a change.
                seen.last_settled = same || after_record;
            } else if seen.changed.is_none() {
                if watch.last_text.as_ref() != Some(&text) {
                    seen.changed = Some(format!(
                        "the last page changed after {:.1} s on it",
                        on_it.as_secs_f64()
                    ));
                } else if size != watch.record_size {
                    seen.changed = Some(format!(
                        "the record grew after {:.1} s on the last page",
                        on_it.as_secs_f64()
                    ));
                }
            }
            seen.watched = on_it;
            if seen.watched >= plan.stay {
                if !seen.last_settled && seen.changed.is_none() {
                    seen.changed = Some(format!(
                        "the last page never read the same twice in a row in {:.1} s",
                        on_it.as_secs_f64()
                    ));
                }
                return Some(plan.leave);
            }
        }
        Kind::Other => {
            if seen.first_page.is_none() {
                if seen.before.len() < 6 {
                    let what = describe(&screen);
                    if seen.before.last() != Some(&what) {
                        seen.before.push(what);
                    }
                }
            } else if seen.last_page.is_none() {
                if watch.page_one_left.is_none() {
                    watch.page_one_left = Some(now);
                    // The stretch on page 1 ends where page 1 leaves.
                    if let Some((_, when)) = watch.marks_at {
                        longer(seen, now - when);
                    }
                }
                // A picture stands from its first reading to the first that differs, so a
                // display check's frame just before it is not counted with it.
                if watch
                    .standing
                    .as_ref()
                    .is_none_or(|(shown, _, _)| *shown != image)
                {
                    stood(seen, watch, now);
                    if seen.between.len() < 8 {
                        let from = now - watch.page_one_left.unwrap_or(now);
                        seen.between.push(format!(
                            "{} from {:.1} s, the record's last line then {:?}",
                            describe(&screen),
                            from.as_secs_f64(),
                            last_line(folder)
                        ));
                        seen.between_images.push(image.clone());
                    }
                    watch.standing = Some((image, is_picture(&screen), now));
                }
            }
        }
    }
    None
}

/// Ends the stretch that the screen has stood unchanged since page 1 left. A picture's
/// stretch counts toward the longest that a picture stood (C2).
fn stood(seen: &mut Seen, watch: &mut Watch, now: Instant) {
    if let Some((_, true, from)) = watch.standing.take() {
        let stretch = now - from;
        if seen.picture.is_none_or(|p| stretch > p) {
            seen.picture = Some(stretch);
        }
    }
}

/// Whether `screen` is a picture: something on it, and hardly a letter that reads.
fn is_picture(screen: &Screen) -> bool {
    screen.rows.iter().any(|r| !r.trim().is_empty()) && screen.letters() < 8
}

/// The record's last line so far, without the kernel's prefix, cut to 60 characters.
fn last_line(folder: &Path) -> String {
    let text = std::fs::read_to_string(folder.join("intuence-log.txt")).unwrap_or_default();
    let line = text
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("");
    let line = line.trim().trim_start_matches("intuence-kernel: ");
    line.chars().take(60).collect()
}

/// When a start began: by the clock that measures, and by the clock that dates files.
#[derive(Debug, Clone, Copy)]
struct When {
    since: Instant,
    wall: SystemTime,
}

/// Holds QEMU back as `hold` says, by STOP and CONT to the start's own process group, from its
/// moment until the record has the timer's verdict, 60 s have passed since the start began, the
/// start ends (`done`), or the group is gone: report 5's driver let QEMU go at the verdict or at
/// 60 s, and holding it to the last line was the eighth fault of the tool. Sends CONT at the end
/// whatever happened, and says in words how it held it, with the share of the time it was
/// stopped as measured.
///
/// Each wait is counted from the moment its own signal was sent, as report 5's driver did, so
/// the cycle runs a little longer than asked by the system's own delays and drifts against the
/// kernel's clock. A cycle kept exactly to the clock lined up with the kernel's 50 ms measuring
/// window, 2.5 cycles long: every window began while QEMU ran and ended while it stood, and the
/// kernel never had a clean one, which no busy computer does to it (the seventh fault of the tool).
fn holder(
    group: Group,
    folder: &Path,
    pid: &Path,
    hold: Hold,
    when: When,
    done: &AtomicBool,
) -> String {
    let wait = Duration::from_millis(5);
    loop {
        if done.load(Ordering::Relaxed) {
            return format!("never held back: {} did not come", hold.from.words());
        }
        let reached = match hold.from {
            HoldFrom::Qemu => pid.exists(),
            HoldFrom::FirstLine => record_has(folder, when.wall, crate::record::KERNEL),
            HoldFrom::Rate => record_has(folder, when.wall, RATE),
        };
        if reached {
            break;
        }
        thread::sleep(wait);
    }
    let began = when.since.elapsed();
    let first = Instant::now();
    let cycle = hold.stopped + hold.running;
    let until_then = |at: Instant| thread::sleep(at.saturating_duration_since(Instant::now()));
    let mut times = 0u32;
    let mut stopped = Duration::ZERO;
    let until = loop {
        if done.load(Ordering::Relaxed) {
            break "the start ended".to_owned();
        }
        if when.since.elapsed() >= HOLD_AT_MOST {
            break format!("{} s from the start", HOLD_AT_MOST.as_secs());
        }
        let stop_sent = Instant::now();
        if let Err(e) = group.signal("STOP") {
            break format!("its group could no longer be stopped ({e})");
        }
        until_then(stop_sent + hold.stopped);
        let cont_sent = Instant::now();
        let cont = group.signal("CONT");
        // Each signal takes about as long to arrive, so from sending to sending is the time stopped.
        stopped += cont_sent - stop_sent;
        times += 1;
        if let Err(e) = cont {
            break format!("its group could no longer be let go ({e})");
        }
        until_then(cont_sent + hold.running);
        if times.is_multiple_of(20)
            && let Some(verdict) = VERDICT
                .iter()
                .find(|words| record_has(folder, when.wall, words))
        {
            break format!("the timer's verdict (\"{verdict}\")");
        }
    };
    let _ = group.signal("CONT");
    let all = first.elapsed();
    format!(
        "held back {times} times, {} ms of every {}, from {:.1} s ({}), until {until}; stopped {:.0}% of those {:.1} s, in cycles of {:.1} ms on average, where {:.0}% was asked",
        hold.stopped.as_millis(),
        cycle.as_millis(),
        began.as_secs_f64(),
        hold.from.words(),
        100.0 * stopped.as_secs_f64() / all.as_secs_f64().max(f64::EPSILON),
        all.as_secs_f64(),
        1000.0 * all.as_secs_f64() / f64::from(times.max(1)),
        100.0 * hold.stopped.as_secs_f64() / cycle.as_secs_f64()
    )
}

/// Whether the record in `folder` holds `words`, counting only a record written since `wall`:
/// the start before's record stays in the folder until start.sh moves it aside (the sixth fault
/// of the tool was to hold back from that record's lines).
fn record_has(folder: &Path, wall: SystemTime, words: &str) -> bool {
    let record = folder.join("intuence-log.txt");
    let this_starts = std::fs::metadata(&record)
        .and_then(|m| m.modified())
        .is_ok_and(|modified| modified >= wall);
    this_starts
        && std::fs::read(&record)
            .is_ok_and(|bytes| bytes.windows(words.len()).any(|w| w == words.as_bytes()))
}

/// The marks on page 1's progress rows.
fn count_marks(screen: &Screen) -> usize {
    screen
        .rows
        .iter()
        .filter(|row| {
            row.starts_with("  ") && row.chars().nth(2).is_some_and(|c| ('1'..='6').contains(&c))
        })
        .map(|row| {
            // The longest name, "5 Disk and network", ends at column 20; the marks begin after
            // the spaces that follow it.
            row.chars()
                .skip(20)
                .skip_while(|c| *c == ' ')
                .take_while(|c| matches!(c, '.' | 'X' | '?'))
                .count()
        })
        .sum()
}

/// What a screen that is no page shows, in a few words.
fn describe(screen: &Screen) -> String {
    let rows: Vec<&String> = screen
        .rows
        .iter()
        .filter(|r| !r.trim().is_empty())
        .collect();
    match rows.first() {
        None => "an empty screen".to_owned(),
        Some(_) if is_picture(screen) => "a picture with no text the letters read".to_owned(),
        Some(first) => {
            let words: String = first.trim().chars().take(48).collect();
            format!("{} rows of text, the first beginning {words:?}", rows.len())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_screen_larger_than_the_pages_is_read_less_often() {
        // Report 6 (TASKS item 258): four readings a second of a 1920 by 1080 screen, 6 MB each,
        // kept the Mac busy enough for the kernel to leave a timing check not measured.
        assert_eq!(
            reading_every(Some((1920, 1080)), false),
            Duration::from_secs(1)
        );
        assert_eq!(reading_every(Some((1280, 800)), false), EVERY);
        assert_eq!(reading_every(None, false), EVERY);
        assert_eq!(reading_every(Some((1280, 800)), true), QUICKLY);
    }

    #[test]
    fn the_lines_before_enter_are_the_screens_pages() {
        // Read when the test runs: nothing compiles a document in (TASKS item 229).
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let document = std::fs::read_to_string(root.join(screens::DOCUMENT)).unwrap();
        for line in BEFORE_ENTER {
            assert!(document.contains(&format!("`{line}`")), "{line}");
        }
    }

    #[test]
    fn marks_are_counted_on_the_progress_rows_alone() {
        let rows = [
            "  Intuence Operating System 0.1.0-dev, build 0",
            "  1 Memory             .....",
            "  3 Processors         ....X..?.......   One X is expected in this row.",
            "  5 Disk and network",
            "  To leave at any time, close this window.",
        ];
        let screen = Screen {
            scale: 1,
            rows: rows.iter().map(|r| (*r).to_owned()).collect(),
            unknown: Vec::new(),
        };
        assert_eq!(count_marks(&screen), 20);
    }

    #[test]
    fn the_start_befores_record_is_never_this_starts() {
        let folder =
            std::env::temp_dir().join(format!("alpha-qa-start-{}-record", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let record = folder.join("intuence-log.txt");
        std::fs::write(&record, format!("{RATE} 62500 kHz\n")).unwrap();
        let wall = SystemTime::now();
        // The start before's record: written before this start began.
        File::options()
            .write(true)
            .open(&record)
            .unwrap()
            .set_modified(wall - Duration::from_secs(60))
            .unwrap();
        assert!(!record_has(&folder, wall, RATE));
        // This start's: written since.
        std::fs::write(&record, format!("{RATE} 62500 kHz\n")).unwrap();
        assert!(record_has(&folder, wall, RATE));
        assert!(!record_has(&folder, wall, crate::record::LAST));
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
