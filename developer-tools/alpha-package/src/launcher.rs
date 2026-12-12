//! The files a person starts the package with, and the one they read first: `start.sh`,
//! `start.cmd` and `START-HERE.txt` (TASKS item 253). macOS gets no file for a double-click: it
//! refuses one that it does not know the maker of, and offers to delete it (owner item 472).
//!
//! The scripts are templates beside this file, filled in from [`machine`], from [`Texts`] and from
//! the lists here, so that the machine they make and the one the boot tests know are one.

use crate::contents::{
    BOOT_FOLDER, FIRMWARE_VARIABLES, LOG, LOG_BEFORE, NETWORK_FOLDER, RUN_FOLDER, TEST_DISK,
};
use crate::emulator::{Argument, Place, path_value};
use crate::machine::{self, Processor};
use crate::zip::Entry;

/// The QEMU versions the package is tested with, as the texts say them.
pub const TESTED: &str = "11.1.3";

/// Where else than in the person's `PATH` QEMU is looked for: Homebrew's two folders, and
/// MacPorts'. A window opened by a double-click may know none of them.
const QEMU_FOLDERS: &str = "/opt/homebrew/bin /usr/local/bin /opt/local/bin";

/// The first QEMU whose software processor has x2APIC, which the kernel needs: its first number.
/// (QEMU's commit `774204cf9874`, which is in 9.0.0 and not in 8.2; the research ledger of
/// 2026-12-03 on the package's formats.)
pub const X2APIC_SINCE: u32 = 9;

/// How many seconds a start without a window goes on after a line after which neither the system nor its loader goes
/// on, so that what they write right after it is in the record too (TASKS item 338).
pub const SETTLE_SECONDS: u32 = 3;

/// How long a start's record may stay the same before the start is stuck, in whole minutes: START-HERE.txt's "no new
/// dot has come for 2 minutes", which a start without a window ends by itself (TASKS item 338). The start files and
/// START-HERE.txt take it from here.
pub const QUIET_MINUTES: u32 = 2;

/// How many characters of what the record says of a stop the start files print, on one row: a fault's words, then
/// its place, cut with "..." (TASKS item 338, the Founder session's condition 4).
pub const FAULT_WIDTH: usize = 76;

/// The same on Windows: the folder of the installer that QEMU's download page leads to, which puts
/// nothing in the `PATH`.
const WINDOWS_QEMU_FOLDER: &str = r"%ProgramFiles%\qemu";

/// The UEFI firmware that comes with QEMU itself: its code for x86-64 without Secure Boot, and the
/// variables to copy. On Windows, where nobody else gives a QEMU its firmware, it is looked for by
/// these names.
const QEMUS_FIRMWARE: [&str; 2] = ["edk2-x86_64-code.fd", "edk2-i386-vars.fd"];

/// What the kernel refuses to start without (`framekernel::features`, x86-64-v3), by the kernel's
/// name for it and the name Linux has for it in `/proc/cpuinfo`.
pub const PROCESSOR_NEEDS: [(&str, &str); 21] = [
    ("long mode", "lm"),
    ("FPU", "fpu"),
    ("CMOV", "cmov"),
    ("SSE", "sse"),
    ("SSE2", "sse2"),
    ("SSE3", "pni"),
    ("SSSE3", "ssse3"),
    ("SSE4.1", "sse4_1"),
    ("SSE4.2", "sse4_2"),
    ("POPCNT", "popcnt"),
    ("CMPXCHG16B", "cx16"),
    ("LAHF/SAHF", "lahf_lm"),
    ("AVX", "avx"),
    ("AVX2", "avx2"),
    ("FMA", "fma"),
    ("F16C", "f16c"),
    ("BMI1", "bmi1"),
    ("BMI2", "bmi2"),
    ("LZCNT", "abm"),
    ("MOVBE", "movbe"),
    ("XSAVE", "xsave"),
];

/// The lines of the record after which neither the system nor its loader goes on (TASKS item 338). A start without a
/// window ends a few seconds after one of them, and the start files say why, with rows for each. Each is part of a
/// line, as `grep -F` and `findstr /l` find it, and none has a quotation mark or a per cent sign.
#[derive(Clone, Copy, Debug)]
pub struct Stops {
    /// A check failed that the system cannot go on without (ADR-0013). The names of the checks follow it, after ": ",
    /// and " failed; " follows them.
    pub refused: &'static str,
    /// How the line ends in which the processor lacks what the system needs, which it names after "missing:".
    pub baseline: &'static str,
    /// A fault in the system's own code: Rust's place follows it, and its words are on the next line.
    pub panic: &'static str,
    /// The last line of the system's report of an exception, which has only registers.
    pub exception: &'static str,
    /// How the line of that report begins that names the exception.
    pub exception_named: &'static str,
    /// The memory map, or the start-up information, that the loader handed the system, which it could not use.
    pub unusable: &'static [&'static str],
    /// The loader refused the kernel.
    pub rejected: &'static str,
    /// A fault in the loader's own code, written as the system's is.
    pub loader_panic: &'static str,
    /// How the system's own lines begin.
    pub kernel_prefix: &'static str,
    /// How the loader's own lines begin.
    pub loader_prefix: &'static str,
}

impl Stops {
    /// Every line, in the order the start files look for them.
    #[must_use]
    pub fn all(&self) -> Vec<&'static str> {
        let mut all = vec![self.refused, self.baseline, self.panic, self.exception];
        all.extend_from_slice(self.unusable);
        all.extend([self.rejected, self.loader_panic]);
        all
    }
}

/// What the system calls itself, says of itself and prints, for the scripts and the text.
#[derive(Clone, Debug)]
pub struct Texts {
    /// The system's name.
    pub name: String,
    /// Its version and build, as its first page has them.
    pub version: String,
    /// What it must not be trusted with, a sentence or two each.
    pub limits: Vec<String>,
    /// How the line of the record begins that has the last page's result, in one sentence.
    pub result: String,
    /// That sentence, whole, where every check passed and nothing is to be reported.
    pub passed: String,
    /// How it ends where checks failed and each of them was expected to.
    pub expected: String,
    /// How the line of the record begins that names the parts that did not work, if there are any.
    pub parts: String,
    /// How the line of the record begins that says what its checks came to, and names those that failed.
    pub verdict: String,
    /// The last line of the record of a start that finished.
    pub last_line: String,
    /// What the record says of a timer whose interrupts came late, which a slow or busy computer does.
    pub late: String,
    /// How the record's line ends in which the system refused its timer, with the colon before it. A busy or slow
    /// computer can make it do that, and the terminal says so in place of the rows for any start that ended early
    /// (TASKS item 269).
    pub timer_wrong: String,
    /// How the record's line begins that says the system had too little memory for its checks, which it writes last
    /// where it stopped or a check failed for it (TASKS item 264). The start files say so, with its figures, in place of
    /// the rows for any start that ended early.
    pub too_little: String,
    /// How the line of the record begins that names the checks that could not be measured, if there are any.
    pub unmeasured: String,
    /// What is said under them, a row each.
    pub unmeasured_text: Vec<String>,
    /// The lines after which neither the system nor its loader goes on (TASKS item 338).
    pub stops: Stops,
}

/// The package's files for the person: what to read, and what to start.
#[must_use]
pub fn write(texts: &Texts) -> Vec<Entry> {
    let file = |name: &str, executable, text: &str| Entry {
        name: name.into(),
        bytes: fill(text, texts).into_bytes(),
        executable,
    };
    // `cmd.exe` loses its place in a file whose lines end as elsewhere.
    let for_windows = fill(include_str!("start.cmd"), texts).replace('\n', "\r\n");
    vec![
        file("START-HERE.txt", false, include_str!("START-HERE.txt")),
        Entry {
            name: "start.cmd".into(),
            bytes: for_windows.into_bytes(),
            executable: false,
        },
        file("start.sh", true, include_str!("start.sh")),
    ]
}

/// `template` with each of its `@NAMES@` filled in.
fn fill(template: &str, texts: &Texts) -> String {
    let flags = PROCESSOR_NEEDS.map(|(_, linux)| linux).join(" ");
    let limits: String = texts.limits.iter().map(|limit| item(limit)).collect();
    let processor = |which| shell(&machine::processor(which), "        ");
    // The rows under the checks that could not be measured, behind the margin of a row under a check's name.
    let unmeasured_rows: String = texts
        .unmeasured_text
        .iter()
        .map(|row| format!("    {row}\n"))
        .collect();
    let unmeasured_say = unmeasured_rows
        .lines()
        .map(quoted)
        .collect::<Vec<_>>()
        .join(" ");
    let values = [
        ("@NAME@", texts.name.clone()),
        ("@VERSION@", texts.version.clone()),
        ("@LIMITS@", limits.trim_end().into()),
        ("@TESTED@", TESTED.into()),
        ("@X2APIC_SINCE@", X2APIC_SINCE.to_string()),
        ("@FOLDERS@", QEMU_FOLDERS.into()),
        ("@FLAGS@", flags),
        ("@LOG@", LOG.into()),
        ("@LOG_BEFORE@", LOG_BEFORE.into()),
        ("@RESULT@", texts.result.clone()),
        ("@PASSED@", texts.passed.clone()),
        ("@EXPECTED@", texts.expected.clone()),
        ("@PARTS@", texts.parts.clone()),
        ("@VERDICT@", texts.verdict.clone()),
        ("@LAST_LINE@", texts.last_line.clone()),
        ("@LATE@", texts.late.clone()),
        ("@TIMER_WRONG@", texts.timer_wrong.clone()),
        (
            "@TIMER_WORDS@",
            texts.timer_wrong.trim_start_matches(": ").into(),
        ),
        ("@TOO_LITTLE@", texts.too_little.clone()),
        ("@TOO_LITTLE_LENGTH@", texts.too_little.len().to_string()),
        ("@GIVEN_MIB@", machine::MEMORY_MIB.to_string()),
        ("@UNMEASURED@", texts.unmeasured.clone()),
        ("@UNMEASURED_SAY@", unmeasured_say),
        ("@CMD_UNMEASURED@", batch_echo(&unmeasured_rows)),
        ("@UNMEASURED_LENGTH@", texts.unmeasured.len().to_string()),
        ("@STOP_LINES@", grep_words(&texts.stops.all())),
        ("@CMD_STOP_LINES@", findstr_words(&texts.stops.all())),
        ("@UNUSABLE@", words(texts.stops.unusable)),
        ("@CMD_UNUSABLE@", findstr_words(texts.stops.unusable)),
        ("@REFUSED@", texts.stops.refused.into()),
        ("@BASELINE@", texts.stops.baseline.into()),
        ("@PANIC@", texts.stops.panic.into()),
        ("@EXCEPTION@", texts.stops.exception.into()),
        ("@EXCEPTION_NAMED@", texts.stops.exception_named.into()),
        ("@REJECTED@", texts.stops.rejected.into()),
        ("@LOADER_PANIC@", texts.stops.loader_panic.into()),
        ("@KERNEL_PREFIX@", texts.stops.kernel_prefix.into()),
        (
            "@KERNEL_PREFIX_LENGTH@",
            texts.stops.kernel_prefix.len().to_string(),
        ),
        ("@LOADER_PREFIX@", texts.stops.loader_prefix.into()),
        (
            "@LOADER_PREFIX_LENGTH@",
            texts.stops.loader_prefix.len().to_string(),
        ),
        ("@SETTLE@", SETTLE_SECONDS.to_string()),
        ("@QUIET@", (QUIET_MINUTES * 60).to_string()),
        ("@QUIET_WORDS@", quiet_words()),
        ("@FAULT_WIDTH@", FAULT_WIDTH.to_string()),
        ("@FAULT_CUT@", (FAULT_WIDTH - 3).to_string()),
        ("@KVM@", processor(Processor::Kvm)),
        ("@SOFTWARE@", processor(Processor::Software)),
        (
            "@MACHINE@",
            shell(&machine::rest(&texts.name), "    ") + " \\",
        ),
        ("@CMD_FOLDER@", WINDOWS_QEMU_FOLDER.into()),
        ("@CMD_LIMITS@", batch_echo(&limits)),
        (
            "@CMD_MACHINE@",
            batch(
                &[
                    machine::processor(Processor::Software),
                    machine::rest(&texts.name),
                ]
                .concat(),
            ),
        ),
        ("@CODE@", QEMUS_FIRMWARE[0].into()),
        ("@VARIABLES@", QEMUS_FIRMWARE[1].into()),
        ("@OWN_VARIABLES@", FIRMWARE_VARIABLES.into()),
        ("@TEST_DISK@", TEST_DISK.into()),
        ("@RESULT_LENGTH@", texts.result.len().to_string()),
        ("@PARTS_LENGTH@", texts.parts.len().to_string()),
        ("@VERDICT_LENGTH@", texts.verdict.len().to_string()),
    ];
    let filled = values
        .iter()
        .fold(template.into(), |text: String, (name, value)| {
            text.replace(name, value)
        });
    // The rule under the heading is as long as the heading's longest line, in characters, so that it follows the name
    // and the version, whatever their length.
    match filled.split_once("@RULE@") {
        Some((heading, rest)) => {
            let width = heading.lines().map(|line| line.chars().count()).max();
            format!("{heading}{}{rest}", "=".repeat(width.unwrap_or(0)))
        }
        None => filled,
    }
}

/// [`QUIET_MINUTES`] in words.
fn quiet_words() -> String {
    match QUIET_MINUTES {
        1 => "1 minute".into(),
        minutes => format!("{minutes} minutes"),
    }
}

/// `lines` as words of a POSIX shell, a space between each.
fn words(lines: &[&str]) -> String {
    lines
        .iter()
        .map(|line| quoted(line))
        .collect::<Vec<_>>()
        .join(" ")
}

/// `lines` as the patterns of one `grep -F`.
fn grep_words(lines: &[&str]) -> String {
    lines
        .iter()
        .map(|line| format!("-e {}", quoted(line)))
        .collect::<Vec<_>>()
        .join(" ")
}

/// `lines` as the strings of one `findstr /l`, which finds a line that has any of them.
fn findstr_words(lines: &[&str]) -> String {
    lines
        .iter()
        .map(|line| format!("/c:\"{line}\""))
        .collect::<Vec<_>>()
        .join(" ")
}

/// One point of a list, at most 78 columns wide.
fn item(text: &str) -> String {
    let mut lines = String::from("  *");
    let mut column = 3;
    for word in text.split(' ') {
        if column + 1 + word.len() > 78 {
            lines.push_str("\n   ");
            column = 3;
        }
        lines.push(' ');
        lines.push_str(word);
        column += 1 + word.len();
    }
    lines.push('\n');
    lines
}

/// `arguments` as a POSIX shell's words, an option and its value on a line, each line after
/// `indent` and with a backslash between them.
fn shell(arguments: &[Argument], indent: &str) -> String {
    options(arguments, indent, word).join(" \\\n")
}

/// `arguments` as the value of one `set` of `cmd.exe`'s, which goes on after a caret.
fn batch(arguments: &[Argument]) -> String {
    options(arguments, " ", batch_word).join(" ^\n")
}

/// `arguments` as `written`, an option and its value on a line, each line after `indent`.
fn options(
    arguments: &[Argument],
    indent: &str,
    written: impl Fn(&Argument) -> String,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for argument in arguments {
        let word = written(argument);
        match lines.last_mut() {
            // A value belongs to the option before it.
            Some(line) if !word.starts_with('-') => {
                line.push(' ');
                line.push_str(&word);
            }
            _ => lines.push(format!("{indent}{word}")),
        }
    }
    lines
}

/// One argument as a POSIX shell's word. The firmware's code is in the script's variable `code`,
/// and every other file has its place below the package's folder.
fn word(argument: &Argument) -> String {
    match argument {
        Argument::Text(text) => quoted(text),
        Argument::Path {
            before,
            place: Place::FirmwareCode,
        } => format!("{}\"$code\"", quoted(before)),
        Argument::Path { before, place } => quoted(&path_value(before, &below(*place))),
    }
}

/// Where a file of the machine's is, from the package's folder.
fn below(place: Place) -> String {
    match place {
        Place::BootPartition => BOOT_FOLDER.into(),
        Place::NetworkFiles => NETWORK_FOLDER.into(),
        Place::TestDisk => format!("{RUN_FOLDER}/{TEST_DISK}"),
        Place::FirmwareVariables => format!("{RUN_FOLDER}/{FIRMWARE_VARIABLES}"),
        // `word` puts the firmware's code in, and the package's machine has no such table.
        Place::FirmwareCode | Place::ProcessorTable => String::new(),
    }
}

/// `text` as one word of a POSIX shell.
fn quoted(text: &str) -> String {
    if plain(text) {
        return text.into();
    }
    format!("'{}'", text.replace('\'', "'\\''"))
}

/// Whether a shell and `cmd.exe` both take `text` for a word that means itself.
fn plain(text: &str) -> bool {
    let plain = |c: char| c.is_ascii_alphanumeric() || "-_.,:=/".contains(c);
    !text.is_empty() && text.chars().all(plain)
}

/// One argument as `cmd.exe` hands it on and a Windows program reads it. The firmware's code is in
/// the script's variable `code`. A host test keeps what quotation marks do not hold out of the
/// machine's own words.
fn batch_word(argument: &Argument) -> String {
    let text = match argument {
        Argument::Text(text) => text.clone(),
        Argument::Path {
            before,
            place: Place::FirmwareCode,
        } => format!("{before}%code%"),
        Argument::Path { before, place } => path_value(before, &below(*place)),
    };
    if plain(&text) {
        return text;
    }
    format!("\"{text}\"")
}

/// `text` as lines of `echo`: a character that `cmd.exe` would act on has a caret before it.
fn batch_echo(text: &str) -> String {
    let lines: Vec<String> = text
        .trim_end()
        .lines()
        .map(|line| {
            let mut echo = String::from("echo(");
            for c in line.chars() {
                if "^&|<>\"".contains(c) {
                    echo.push('^');
                }
                echo.push(c);
                if c == '%' {
                    echo.push(c);
                }
            }
            echo
        })
        .collect();
    lines.join("\n")
}

/// The lines that the tests give the start files: the kernel's and its loader's own words (TASKS item 338).
#[cfg(test)]
pub(crate) const EXAMPLE_STOPS: Stops = Stops {
    refused: "intuence-kernel: boot refused",
    baseline: ": CPU baseline failed",
    panic: "intuence-kernel: panic:",
    exception: "intuence-kernel: rsp ",
    exception_named: "intuence-kernel: exception ",
    unusable: &[
        "intuence-kernel: the memory map needs more page tables than can be counted",
        "intuence-kernel: no usable region can hold",
        "intuence-kernel: frame allocator: TooManyReserved",
        "intuence-kernel: frame allocator: BitmapTooSmall",
        "intuence-kernel: invalid boot info",
    ],
    rejected: "intuence-boot: kernel rejected",
    loader_panic: "intuence-boot: panic:",
    kernel_prefix: "intuence-kernel: ",
    loader_prefix: "intuence-boot: ",
};

#[cfg(test)]
mod tests {
    use super::*;

    fn texts() -> Texts {
        Texts {
            name: "The System".into(),
            version: "1.2.3, build 0".into(),
            limits: vec!["Never use it.".into(), "Do not.".into()],
            result: "The result: ".into(),
            passed: "All passed.".into(),
            expected: "as expected.".into(),
            parts: "The parts: ".into(),
            verdict: "kernel: result: ".into(),
            last_line: "kernel: the end".into(),
            late: "came late".into(),
            timer_wrong: ": the timer is wrong".into(),
            too_little: "kernel: too little memory: ".into(),
            unmeasured: "kernel: not measured: ".into(),
            unmeasured_text: vec!["It was not measured.".into(), "Try it's 100% again.".into()],
            stops: EXAMPLE_STOPS,
        }
    }

    fn text(name: &str) -> String {
        let files = write(&texts());
        let file = files.iter().find(|file| file.name == name).expect(name);
        String::from_utf8(file.bytes.clone()).unwrap()
    }

    #[test]
    fn nothing_is_left_to_fill_in() {
        for file in write(&texts()) {
            let text = String::from_utf8(file.bytes).unwrap();
            let left = text.split('@').find(|part| {
                !part.is_empty() && part.chars().all(|c| c.is_ascii_uppercase() || c == '_')
            });
            assert_eq!(left, None, "{}", file.name);
            assert!(text.is_ascii() && text.ends_with('\n'), "{}", file.name);
            assert_eq!(file.executable, file.name == "start.sh", "{}", file.name);
        }
    }

    #[test]
    fn the_text_to_read_first_is_narrow_and_has_each_limit() {
        let text = text("START-HERE.txt");
        let wide = text.lines().find(|line| line.chars().count() > 80);
        assert_eq!(wide, None);
        // The heading: the name and the version on a line of their own, and a rule as long as the longer of its two
        // lines (TASKS item 338).
        let heading = format!(
            "The System 1.2.3, build 0\nA development snapshot, not for publication\n{}\n\n",
            "=".repeat(43)
        );
        assert!(text.starts_with(&heading), "{text}");
        assert!(text.contains("\n  * Never use it.\n  * Do not.\n\n"));
    }

    #[test]
    fn the_qemu_named_for_windows_is_the_one_that_ci_installs() {
        let script = include_str!("../../../.github/ci/install-qemu-windows.sh");
        let name = script.lines().find_map(|line| line.strip_prefix("name="));
        let named = format!("{}, in the folder 2026. ", name.unwrap());
        assert!(text("START-HERE.txt").contains(&named), "{named}");
        assert!(script.contains("/w64/2026/$name"));
    }

    #[test]
    fn a_long_limit_is_wrapped_under_itself() {
        let long = "word ".repeat(20);
        let item = item(long.trim_end());
        assert_eq!(
            item,
            format!(
                "  * {}\n    {}\n",
                "word ".repeat(15).trim_end(),
                "word ".repeat(5).trim_end()
            )
        );
    }

    /// The whole of what the script gives QEMU but the window and the record, so that a change of
    /// the machine is read here once more as a tester's computer will have it.
    #[test]
    fn the_script_gives_qemu_this_machine() {
        let script = text("start.sh");
        let expected = r#"
if [ $processor = kvm ]; then
    set -- \
        -machine q35,i8042=off,accel=kvm,kernel-irqchip=split \
        -cpu host
else
    set -- \
        -machine q35,i8042=off \
        -cpu max
fi
set -- "$@" \
    -nodefaults \
    -no-user-config \
    -no-reboot \
    -name 'The System' \
    -m 512M \
    -smp 2 \
    -object memory-backend-ram,id=onuma0,size=256M \
    -object memory-backend-ram,id=onuma1,size=256M \
    -numa node,nodeid=0,memdev=onuma0 \
    -numa node,nodeid=1,memdev=onuma1 \
    -numa dist,src=0,dst=1,val=21 \
    -drive if=pflash,format=raw,readonly=on,file="$code" \
    -drive if=pflash,format=raw,file=run/firmware-variables.fd \
    -device intel-iommu,intremap=on,eim=on \
    -drive if=none,id=nvme0,format=raw,file=run/test-disk.img \
    -device nvme,serial=TESTDISK0001,drive=nvme0 \
    -netdev user,id=net0,restrict=on,tftp=net \
    -device virtio-net-pci,netdev=net0,mac=52:54:00:aa:bb:cc,disable-legacy=on,iommu_platform=on \
    -drive if=none,id=boot,format=raw,readonly=on,file=fat:boot \
    -device virtio-blk-pci,drive=boot,disable-legacy=on,bootindex=0 \
    -vga std \
    -device virtio-tablet-pci,disable-legacy=on \
    -display $display$pointer$size \
    -monitor none \
    -serial file:intuence-log.txt
"#;
        assert!(script.contains(expected), "{script}");
    }

    /// The same machine as above on QEMU's software processor, for `cmd.exe`.
    #[test]
    fn the_windows_file_gives_qemu_the_same_machine() {
        let script = text("start.cmd").replace("\r\n", "\n");
        let expected = r#"
set machine=^
 -machine q35,i8042=off ^
 -cpu max ^
 -nodefaults ^
 -no-user-config ^
 -no-reboot ^
 -name "The System" ^
 -m 512M ^
 -smp 2 ^
 -object memory-backend-ram,id=onuma0,size=256M ^
 -object memory-backend-ram,id=onuma1,size=256M ^
 -numa node,nodeid=0,memdev=onuma0 ^
 -numa node,nodeid=1,memdev=onuma1 ^
 -numa dist,src=0,dst=1,val=21 ^
 -drive "if=pflash,format=raw,readonly=on,file=%code%" ^
 -drive if=pflash,format=raw,file=run/firmware-variables.fd ^
 -device intel-iommu,intremap=on,eim=on ^
 -drive if=none,id=nvme0,format=raw,file=run/test-disk.img ^
 -device nvme,serial=TESTDISK0001,drive=nvme0 ^
 -netdev user,id=net0,restrict=on,tftp=net ^
 -device virtio-net-pci,netdev=net0,mac=52:54:00:aa:bb:cc,disable-legacy=on,iommu_platform=on ^
 -drive if=none,id=boot,format=raw,readonly=on,file=fat:boot ^
 -device virtio-blk-pci,drive=boot,disable-legacy=on,bootindex=0 ^
 -vga std ^
 -device virtio-tablet-pci,disable-legacy=on

"#;
        assert!(script.contains(expected), "{script}");
        // Quotation marks do not keep these from `cmd.exe`, and it must find none but the script's.
        for argument in machine::rest(&texts().name) {
            let word = batch_word(&argument).replace("%code%", "");
            assert!(!word.contains(['%', '^', '!']), "{word}");
            assert!(word.matches('"').count().is_multiple_of(2), "{word}");
        }
    }

    /// No host of these tests has `cmd.exe`, so this reads what CI's Windows job runs.
    #[test]
    fn the_windows_file_is_whole() {
        let script = text("start.cmd");
        assert_eq!(script.matches('\n').count(), script.matches("\r\n").count());
        let lines: Vec<&str> = script.lines().map(str::trim).collect();
        let labels: Vec<&str> = lines
            .iter()
            .filter_map(|line| line.strip_prefix(':'))
            .collect();
        let mut used = Vec::new();
        for line in lines.iter().filter(|line| !line.starts_with("rem ")) {
            for before in ["goto ", "call :"] {
                for (at, _) in line.match_indices(before) {
                    let name = line[at + before.len()..].split([' ', ')']).next();
                    used.push(name.expect("a label"));
                }
            }
            // The system's programs, by their own place: the folder of the script is searched first.
            for name in ["certutil", "findstr", "attrib", "ping", "fltmc"] {
                for (at, _) in line.match_indices(&format!("{name}.exe")) {
                    assert!(line[..at].ends_with(r"%system%\"), "{line}");
                }
                assert!(!line.contains(&format!("{name} ")), "{line}");
            }
            // `cmd.exe` reads a command of `for` twice and counts its quotation marks each time. Both
            // counts agree only if the outer two have a caret.
            if let Some((_, command)) = line.split_once(" in ('") {
                let command = command.split_once("') do ").expect("its end").0;
                assert!(
                    command.starts_with("^\"\"%") && command.ends_with("^\""),
                    "{line}"
                );
            }
            // An expansion ends on its line, and so does a quotation.
            assert!(line.matches('"').count().is_multiple_of(2), "{line}");
        }
        for label in &labels {
            assert!(used.contains(label), "{label} is never used");
        }
        for label in used {
            assert!(labels.contains(&label), "there is no {label}");
        }
        // `cmd.exe` closes a block at the first `)`, whatever a person is told in it. `echo(` opens
        // none: it is an empty line.
        let depth = lines.iter().filter(|line| line.ends_with(" (")).count();
        assert_eq!(depth, 1, "one block, around the start");
    }

    /// `start.cmd` has no way to fill a screen, and says so in one sentence before it looks at anything: alone, and with
    /// `--headless` in either order. `cargo xtask package-test` runs it on Windows.
    #[test]
    fn the_windows_file_refuses_a_full_screen_at_its_options() {
        let script = text("start.cmd").replace("\r\n", "\n");
        let options = r#"
set "window=yes"
if "%~1"=="" goto known
if "%~1"=="--headless" if "%~2"=="" set "window=no" & goto known
if "%~1"=="--full-screen" goto no_full_screen
if "%~1"=="--headless" if "%~2"=="--full-screen" goto no_full_screen
echo Usage: start.cmd [--headless]
echo   --headless  without a window, for a computer you reach from another one
goto stopped
:no_full_screen
echo Please start this without --full-screen, which has been tried only on a Mac.
goto stopped
:known
"#;
        assert!(script.contains(options), "{script}");
        assert!(!script.contains("full-screen=on"));
    }

    /// A Mac hides the window's buttons in full screen. A control run pushed a mouse to the very top of the screen, which
    /// brought Terminal's back and not QEMU's (TASKS item 253, the seventh part). So no file of the person's may name the
    /// red one, or the top of a screen.
    #[test]
    fn no_text_sends_a_person_to_look_for_the_red_button() {
        for file in write(&texts()) {
            let text = String::from_utf8(file.bytes).unwrap().to_lowercase();
            let words: Vec<_> = text.split(|c: char| !c.is_ascii_alphanumeric()).collect();
            for word in ["red", "top"] {
                assert!(!words.contains(&word), "{}: {word}", file.name);
            }
        }
    }

    /// The end of a start, in both files: the late timer's line is behind the question whether the result is one of the
    /// two good ones.
    #[test]
    fn a_late_timer_is_told_of_behind_the_result() {
        let windows = text("start.cmd").replace("\r\n", "\n");
        let order = [
            "/c:\"The parts: \" intuence-log.txt",
            "if defined parts echo   Did not work, or was not tested: %parts:~11%\n",
            "if not defined result goto told\nif \"%result:*as expected.=%\"==\"\" goto late\nif not \"%result:~12%\"==\"All passed.\" goto told\n:late\n",
            "/l /c:\"came late\" intuence-log.txt >nul 2>nul && echo   Your computer ",
            "\n:told\necho The full record is in ",
        ];
        let mut rest = windows.as_str();
        for part in order {
            rest = rest.split_once(part).unwrap_or_else(|| panic!("{part}")).1;
        }
        let script = text("start.sh");
        assert!(script.contains(
            "    case $result in\n    'All passed.' | *'as expected.')\n        ! recorded 'came late' ||\n"
        ));
    }

    /// The checks that could not be measured, in both files: named after the parts that did not work, with the rows
    /// under them, each as it is (TASKS item 278).
    #[test]
    fn the_checks_not_measured_are_named_with_their_rows() {
        let windows = text("start.cmd").replace("\r\n", "\n");
        let order = [
            "if defined parts echo   Did not work, or was not tested: %parts:~11%\n",
            "/c:\"kernel: not measured: \" intuence-log.txt",
            "if not defined unmeasured goto measured\necho   NOT MEASURED: %unmeasured:~22%\necho(    It was not measured.\necho(    Try it's 100%% again.\n:measured\n",
            "if not defined result goto told\n",
        ];
        let mut rest = windows.as_str();
        for part in order {
            rest = rest.split_once(part).unwrap_or_else(|| panic!("{part}")).1;
        }
        let script = text("start.sh");
        let order = [
            "say \"  Did not work, or was not tested: $parts\"\n",
            "    unmeasured=$(said_after 'kernel: not measured: ')\n    [ -z \"$unmeasured\" ] || say \"  NOT MEASURED: $unmeasured\" '    It was not measured.' '    Try it'\\''s 100% again.'\n",
            "    case $result in\n",
        ];
        let mut rest = script.as_str();
        for part in order {
            rest = rest.split_once(part).unwrap_or_else(|| panic!("{part}")).1;
        }
    }

    /// A start that the system's refused timer ended, in both files: its own rows in place of those of any start that
    /// ended early, read from the record only where it ended early (TASKS item 269).
    #[test]
    fn a_refused_timer_has_rows_of_its_own_in_both_files() {
        let rows = "It ended before The System had finished. Its record, intuence-log.txt, says \"the timer is wrong\".\n\
            That can happen when your computer is slow or has too much else to do.\n\
            Close other programs and try again: each start is a new one.\n\
            If it happens again, please keep intuence-log.txt and report it. START-HERE.txt says how.";
        let windows = text("start.cmd").replace("\r\n", "\n");
        let order = [
            // After Ctrl+C, "Stopped." first (TASKS item 338), then the timer's line.
            "\n:early\n",
            "\nif defined interrupted set \"status=130\"\nif defined interrupted echo(\nif defined interrupted echo Stopped.\n\"%system%\\findstr.exe\" /l /c:\": the timer is wrong\" intuence-log.txt >nul 2>nul && goto refused_timer\n",
            // Too little memory's branch (TASKS item 264) comes next, then the other stop lines' (TASKS item 338), then
            // the start that ended early.
            "\"%system%\\findstr.exe\" /b /l /c:\"kernel: too little memory: \" intuence-log.txt >nul 2>nul && goto too_little\n",
            "\nif defined interrupted goto stopped_early\necho(\necho It ended before The System had finished.\necho Did it end by itself",
            "\n:refused_timer\nif not defined interrupted echo(\n",
        ];
        let mut rest = windows.as_str();
        for part in order {
            rest = rest.split_once(part).unwrap_or_else(|| panic!("{part}")).1;
        }
        let echoed: String = rows.lines().map(|row| format!("echo {row}\n")).collect();
        assert!(rest.starts_with(&echoed), "{rest}");
        let script = text("start.sh");
        let said = rows.replace('"', "\\\"");
        let said: Vec<&str> = said.lines().collect();
        let order = [
            "unfinished() {\n    ended=\"It ended before The System had finished.\"\n    if recorded ': the timer is wrong'; then\n",
            &format!(
                "        say \"{}\" \\\n            \"{}\" \\\n            \"{}\" \\\n            \"{}\"\n        return\n    fi\n",
                said[0].replace("It ended before The System had finished.", "$ended"),
                said[1],
                said[2],
                said[3]
            ),
        ];
        let mut rest = script.as_str();
        for part in order {
            rest = rest.split_once(part).unwrap_or_else(|| panic!("{part}")).1;
        }
    }

    /// A start that ended with too little memory for the system's checks, in both files: its own rows in place of those
    /// of any start that ended early, with the record's figures, and the memory that the file gives the machine only where
    /// that is not the package's (TASKS item 264).
    #[test]
    fn too_little_memory_has_rows_of_its_own_in_both_files() {
        let windows = text("start.cmd").replace("\r\n", "\n");
        let order = [
            "&& goto refused_timer\n\"%system%\\findstr.exe\" /b /l /c:\"kernel: too little memory: \" intuence-log.txt >nul 2>nul && goto too_little\n",
            "\nif defined interrupted goto stopped_early\necho(\necho It ended before The System had finished.\necho Did it end by itself",
            "\n:too_little\n",
            "/c:\"kernel: too little memory: \" intuence-log.txt^\"') do if not defined short set \"short=%%r\"\nset \"short=%short:~27%\"\n",
            "set \"need=%short:*they need =%\"\n",
            "if not defined interrupted echo(\necho It ended before The System had finished. Its record, intuence-log.txt,\necho says it had too little memory: %free% MiB free as its checks began, where they need %need% MiB.\ncall :given_row\nif \"%window%\"==\"yes\" set \"status=0\"\nexit /b\n",
            // The memory that the file gives the machine, where that is not the package's: a section of its own, which
            // the rows of TASKS item 338 share.
            "\n:given_row\n",
            "/c:\" -m \" \"%~f0\"^\"') do if not defined given set \"given=%%m\"\nif defined given set \"given=%given:M=%\"\nif not \"%given%\"==\"512\" echo It was started with %given% MiB. The start file gives it 512 MiB: start it again from the start file, unchanged.\nexit /b\n",
        ];
        let mut rest = windows.as_str();
        for part in order {
            rest = rest.split_once(part).unwrap_or_else(|| panic!("{part}")).1;
        }
        // The file's own line that `findstr` finds: the one that gives the machine its memory, and no other.
        let lines: Vec<&str> = windows
            .lines()
            .filter(|line| line.starts_with(" -m "))
            .collect();
        assert_eq!(lines, [" -m 512M ^"]);
        let script = text("start.sh");
        let order = [
            "    [ \"$argument\" != -m ] || next=yes\n",
            "given_row() {\n    [ \"$given\" = 512 ] ||\n        say \"It was started with $given MiB. The start file gives it 512 MiB: start it again from the start file, unchanged.\"\n}\n",
            "unfinished() {\n",
            "    if recorded 'kernel: too little memory: '; then\n",
            "s/^kernel: too little memory: \\([0-9]*\\) MiB free as the checks began, and they need \\([0-9]*\\) MiB.*$/\\1 \\2/p' intuence-log.txt | head -n 1)\n",
            "        say \"$ended Its record, intuence-log.txt,\" \\\n            \"says it had too little memory: ${short% *} MiB free as its checks began, where they need ${short#* } MiB.\"\n        given_row\n        return\n    fi\n",
        ];
        let mut rest = script.as_str();
        for part in order {
            rest = rest.split_once(part).unwrap_or_else(|| panic!("{part}")).1;
        }
    }

    #[test]
    fn a_line_means_itself_to_cmd() {
        assert_eq!(
            batch_echo("  * 5% < \"a\" & b\n    (c)\n"),
            "echo(  * 5%% ^< ^\"a^\" ^& b\necho(    (c)"
        );
    }

    #[test]
    fn a_word_means_itself_to_a_shell() {
        assert_eq!(quoted("a=b,c:d/e"), "a=b,c:d/e");
        assert_eq!(quoted("a b"), "'a b'");
        assert_eq!(quoted("a$(b)"), "'a$(b)'");
        assert_eq!(quoted("it's"), r"'it'\''s'");
        assert_eq!(quoted(""), "''");
    }

    /// TASKS item 338: both start files end a start without a window a few seconds after any of the stop lines, or
    /// after the record has stayed the same for the bound, and cut what the record says of a stop to
    /// [`FAULT_WIDTH`] characters with "...". `start.cmd` is held to its text alone: it has never been run on Windows.
    #[test]
    fn both_start_files_end_a_start_without_a_window_on_the_stop_lines() {
        let script = text("start.sh");
        let batch = text("start.cmd").replace("\r\n", "\n");
        let all = EXAMPLE_STOPS.all();
        assert_eq!(all.len(), 11);
        let grep: Vec<String> = all.iter().map(|line| format!("-e '{line}'")).collect();
        assert!(
            script.contains(&format!(
                "stopped() {{ LC_ALL=C grep -q -F {} intuence-log.txt",
                grep.join(" ")
            )),
            "{script}"
        );
        let findstr: Vec<String> = all.iter().map(|line| format!("/c:\"{line}\"")).collect();
        assert!(
            batch.contains(&format!("\"%system%\\findstr.exe\" /l {} intuence-log.txt >nul 2>nul && set /a since+=1 >nul\n", findstr.join(" "))),
            "{batch}"
        );
        for (file, words) in [
            (
                &script,
                ["[ $since -le 3 ]", "[ $quiet -lt 120 ]", "-v width=76 "],
            ),
            (
                &batch,
                [
                    "if %since% gtr 3 goto asked",
                    "if %quiet% geq 120 ",
                    "!said:~76!",
                ],
            ),
        ] {
            for word in words {
                assert!(file.contains(word), "{word}");
            }
        }
        // The cut: 73 characters and "...", which is 76.
        assert!(script.contains("substr(line, 1, width - 3) \"...\""));
        assert_eq!(batch.matches("set \"said=!said:~0,73!...\"").count(), 2);
        // Both say the bound in words where START-HERE.txt does.
        for name in ["start.sh", "start.cmd", "START-HERE.txt"] {
            assert!(text(name).contains("for 2 minutes"), "{name}");
        }
        // Only the start without a window is ended: the loop is in no other branch of start.sh.
        assert_eq!(
            script
                .matches("while [ -z \"$stopping\" ] && kill -0 $machine")
                .count(),
            1
        );
    }
}
