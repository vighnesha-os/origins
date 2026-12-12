//! `start.sh` run as a person runs it, with a small program in QEMU's place (TASKS item 253, P3).
//!
//! The package here is whole but tiny, and the program in QEMU's place writes down what it was
//! given. So every way a start can end before a machine runs is tried in a moment, in every shell
//! of this host that a person's `sh` may be. `cargo xtask package-test` starts the real one.

#![cfg(unix)]

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

use alpha_package::contents::{self, Parts};
use alpha_package::launcher::{FAULT_WIDTH, PROCESSOR_NEEDS, Stops, TESTED, Texts};
use alpha_package::manifest::{self, Identity};
use alpha_package::zip::Entry;

const LAST_LINE: &str = "kernel: the end";
const RESULT: &str = "kernel: RESULT: ";
const PASSED: &str = "all 84 checks passed.";
const EXPECTED: &str = "as expected here.";
const PARTS: &str = "kernel: did not work: ";
const VERDICT: &str = "kernel: verdict: ";
const LATE: &str = "came late (";
const UNMEASURED: &str = "kernel: not measured: ";
/// The end of the system's line that refuses its timer, as the package has it.
const TIMER_WRONG: &str = ": APIC timer is wrong";
/// Two lines in which the system refused its timer, each from a real record: QA's start, held back from QEMU's first
/// moment (`QA_REPORT_ALPHA_4.md`), and GitHub's macOS runner (job 144864700068, 2026-12-04). Each is 147 bytes, under
/// the 160 at which the system's console splits a line (TASKS item 269).
const REFUSED: [&str; 2] = [
    "intuence-kernel: 50 ticks in 785928 us, not 50 in 500000 (median gap 18820 us, longest 21928 us, period 1502945 ppm, run 1 of 4): APIC timer is wrong",
    "intuence-kernel: 50 ticks in 980434 us, not 50 in 500000 (median gap 17043 us, longest 50668 us, period 1000798 ppm, run 3 of 4): APIC timer is wrong",
];
/// What the terminal says of a start that the system's refused timer ended, in place of [`UNFINISHED`] (TASKS item 269).
const REFUSED_ROWS: &str = "\
It ended before The System had finished. Its record, intuence-log.txt, says \"APIC timer is wrong\".
That can happen when your computer is slow or has too much else to do.
Close other programs and try again: each start is a new one.
If it happens again, please keep intuence-log.txt and report it. START-HERE.txt says how.
";
/// How the system's line begins that says, last, that it had too little memory for its checks (TASKS item 264).
const TOO_LITTLE: &str = "intuence-kernel: too little memory: ";
/// The lines after which the system or its loader never goes on, in the kernel's and the loader's own words (TASKS
/// item 338).
const STOPS: Stops = Stops {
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
/// The rows under the checks not measured: one with what a shell or `cmd.exe` would read otherwise.
const UNMEASURED_ROWS: [&str; 2] = [
    "It could not be measured.",
    "It's 100% not passed: $(no) & <none>.",
];

/// What the program in QEMU's place does when it is told to start a machine.
const FINISHES: &str = "printf 'a: first\\r\\nkernel: verdict: degraded: 8 of 9 proofs passed; failed: speculation controls\\r\\nkernel: RESULT: 8 of 9 checks passed. 1 FAILED, as expected here.\\r\\nkernel: the end\\r\\n' >intuence-log.txt; exec sleep 60";
/// What a start says of that record.
const ITS_RESULT: &str =
    "\n  8 of 9 checks passed. 1 FAILED, as expected here.\n  FAILED: speculation controls\n";

/// An unpacked package in a folder of its own, removed with this, and a QEMU beside it.
struct Tester {
    root: PathBuf,
    shell: &'static str,
}

impl Drop for Tester {
    fn drop(&mut self) {
        let _ = Command::new("chmod")
            .arg("-R")
            .arg("u+w")
            .arg(&self.root)
            .status();
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// How a start ended: its status, and all it said.
#[derive(Debug)]
struct Ended {
    status: Option<i32>,
    said: String,
}

impl Ended {
    fn new(output: &Output) -> Self {
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
        Self {
            status: output.status.code(),
            said: text(&output.stdout) + &text(&output.stderr),
        }
    }

    /// Fails unless it refused to start, with each of `words`.
    fn refused(&self, words: &[&str]) {
        assert_eq!(self.status, Some(1), "{}", self.said);
        assert!(
            self.said.ends_with("The System was not started.\n"),
            "{}",
            self.said
        );
        self.said_all(words);
    }

    fn said_all(&self, words: &[&str]) {
        for word in words {
            assert!(
                self.said.contains(word),
                "{word:?} is missing: {}",
                self.said
            );
        }
    }
}

impl Tester {
    /// A tester whose package's folder has a space, a comma and a letter outside ASCII.
    fn new(name: &str, shell: &'static str) -> Tester {
        let shell_name = shell.replace('/', "-");
        let root = std::env::temp_dir().join(format!(
            "alpha-package-{name}{shell_name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        let tester = Tester { root, shell };
        fs::create_dir_all(tester.folder()).expect("a folder to test in");
        for file in contents::files(&parts()) {
            write(
                &tester.folder().join(&file.name),
                &file.bytes,
                if file.executable { 0o755 } else { 0o644 },
            );
        }
        tester.has_qemu(FINISHES, "none\ncocoa");
        tester.has_firmware(
            "60-plain.json",
            "code, 1.fd",
            &list("code, 1.fd", "split", ""),
        );
        tester
    }

    fn folder(&self) -> PathBuf {
        self.root.join("Päckchen, neu")
    }

    /// Where QEMU is.
    fn qemu(&self) -> PathBuf {
        self.root.join("prefix/bin/qemu-system-x86_64")
    }

    fn lists(&self) -> PathBuf {
        self.root.join("prefix/share/qemu/firmware")
    }

    /// A QEMU that writes each word it is given on a line of `given`, and then does `starts`.
    fn has_qemu(&self, starts: &str, displays: &str) {
        self.has_qemu_of("9.0.4 (Debian 1:9.0.4)", starts, displays);
    }

    /// The same, of QEMU's `version`, as `--version` says it.
    fn has_qemu_of(&self, version: &str, starts: &str, displays: &str) {
        let script = format!(
            "#!/bin/sh\ncase $1:${{2:-}} in\n--version:*) echo 'QEMU emulator version {version}'; exit ;;\n-display:help) echo 'Available display backend types:'; echo '{displays}'; exit ;;\nesac\nfor word in \"$@\"; do printf '%s\\n' \"$word\"; done >'{}'\n{starts}\n",
            self.root.join("given").display()
        );
        write(&self.qemu(), script.as_bytes(), 0o755);
    }

    /// Where the program in QEMU's place writes its number.
    fn pid(&self) -> PathBuf {
        self.root.join("pid")
    }

    /// Starts it, and waits for it to end by itself, which must be within `within`. The program in QEMU's place must
    /// have ended with it, and its file of who runs from the folder too (TASKS item 338).
    fn ends_by_itself(&self, options: &[&str], within: Duration) -> Ended {
        let said = self.root.join("said");
        let file = fs::File::create(&said).expect("a file");
        let mut start = self
            .command(options)
            .stdout(file.try_clone().expect("a file"))
            .stderr(file)
            .spawn()
            .expect("a shell");
        let began = Instant::now();
        let status = loop {
            if let Some(status) = start.try_wait().expect("its end") {
                break status;
            }
            if began.elapsed() > within {
                let _ = start.kill();
                let _ = start.wait();
                let left = self.machine_runs();
                panic!(
                    "{}: it had not ended by itself after {} s, and the machine {}: {}",
                    self.shell,
                    within.as_secs(),
                    if left {
                        "was still running"
                    } else {
                        "had ended"
                    },
                    fs::read_to_string(&said).unwrap_or_default()
                );
            }
            std::thread::sleep(Duration::from_millis(100));
        };
        let said = fs::read_to_string(&said).expect("its words");
        assert!(
            !self.machine_runs(),
            "{}: the machine was left running: {said}",
            self.shell
        );
        assert!(!self.folder().join("run/process").exists(), "{said}");
        Ended {
            status: status.code(),
            said,
        }
    }

    /// Whether the program in QEMU's place still runs. One that does is ended here.
    fn machine_runs(&self) -> bool {
        let machine = fs::read_to_string(self.pid()).unwrap_or_default();
        let runs = !machine.trim().is_empty() && signal("-0", machine.trim());
        if runs {
            signal("-KILL", machine.trim());
        }
        runs
    }

    /// A firmware list called `name`, `text` with `@ROOT@` for the folder of its files.
    fn has_firmware(&self, name: &str, code: &str, text: &str) {
        let files = self.root.join("firmware");
        write(&files.join(code), b"code", 0o444);
        write(&files.join("variables.fd"), b"variables", 0o444);
        let text = text.replace("@ROOT@", files.to_str().expect("UTF-8"));
        write(&self.lists().join(name), text.as_bytes(), 0o644);
    }

    /// Changes `from` to `to` in the script, and its line in the manifest with it.
    fn script_says(&self, from: &str, to: &str) {
        let path = self.folder().join("start.sh");
        let before = fs::read(&path).expect("the script");
        let text = String::from_utf8(before.clone()).expect("UTF-8");
        assert!(text.contains(from), "{from}");
        let after = text.replace(from, to);
        fs::write(&path, &after).expect("the script");
        let manifest = self.folder().join(manifest::NAME);
        let lines = fs::read_to_string(&manifest).expect("the manifest");
        let sums = [before.as_slice(), after.as_bytes()].map(manifest::sha256);
        assert!(lines.contains(&sums[0]));
        fs::write(manifest, lines.replace(&sums[0], &sums[1])).expect("the manifest");
    }

    /// The same, where the script has `from` in exactly one place (TASKS item 338): a change that is nowhere, or in two
    /// places, fails here, and never starts a machine as it was.
    fn script_says_once(&self, from: &str, to: &str) {
        let text = fs::read_to_string(self.folder().join("start.sh")).expect("the script");
        assert_eq!(text.matches(from).count(), 1, "{from}");
        self.script_says(from, to);
    }

    /// Whatever this host is: a PC with Linux, whose KVM and processor are two files here, which
    /// this makes the script read. Neither is there yet.
    fn is_a_linux_pc(&self) -> LinuxPc {
        let pc = LinuxPc {
            kvm: self.root.join("kvm"),
            processor: self.root.join("cpuinfo"),
        };
        let uname = self.qemu().with_file_name("uname");
        write(&uname, b"#!/bin/sh\necho 'Linux x86_64'\n", 0o755);
        self.script_says("/dev/kvm", pc.kvm.to_str().expect("UTF-8"));
        self.script_says("/proc/cpuinfo", pc.processor.to_str().expect("UTF-8"));
        pc
    }

    /// The command that starts the package, in an environment that has nothing of this host's but
    /// the system's own programs.
    fn command(&self, options: &[&str]) -> Command {
        let mut command = Command::new(self.shell);
        command
            .arg(self.folder().join("start.sh"))
            .args(options)
            .current_dir("/")
            .env_clear()
            .env("HOME", self.root.join("home"))
            .env(
                "PATH",
                format!(
                    "{}:/usr/bin:/bin:/usr/sbin:/sbin",
                    self.qemu().parent().expect("a folder").display()
                ),
            )
            .stdin(Stdio::null());
        command
    }

    fn starts(&self, options: &[&str]) -> Ended {
        Ended::new(&self.command(options).output().expect("a shell"))
    }

    /// The words QEMU was given, or none if it was not started.
    fn given(&self) -> Vec<String> {
        fs::read_to_string(self.root.join("given"))
            .map(|text| text.lines().map(str::to_string).collect())
            .unwrap_or_default()
    }

    fn file(&self, name: &str) -> Vec<u8> {
        fs::read(self.folder().join(name)).unwrap_or_default()
    }

    /// Everything in the package's folder, by its name there, as an earlier start left it: its records, and what its
    /// machine wrote. Nothing of it is what a start would put there.
    fn an_earlier_start(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        for name in [
            "intuence-log.txt",
            "intuence-log-before.txt",
            "run/test-disk.img",
            "run/firmware-variables.fd",
            "run/qemu-said.txt",
        ] {
            let bytes = format!("an earlier start's {name}");
            write(&self.folder().join(name), bytes.as_bytes(), 0o644);
        }
        self.everything()
    }

    fn everything(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        let mut found = BTreeMap::new();
        let mut folders = vec![self.folder()];
        while let Some(folder) = folders.pop() {
            for entry in fs::read_dir(&folder).expect("a folder") {
                let path = entry.expect("an entry").path();
                if path.is_dir() {
                    folders.push(path);
                } else {
                    found.insert(path.clone(), fs::read(&path).expect("a file"));
                }
            }
        }
        found
    }
}

/// A start in a terminal of its own, as a person has one: what is typed there reaches the start as input or as a
/// signal, and what it says is what the person sees. `script` makes the terminal, which macOS and Linux have.
struct Terminal<'a> {
    tester: &'a Tester,
    script: Child,
    said: PathBuf,
}

impl<'a> Terminal<'a> {
    fn runs(tester: &'a Tester, start: &Command) -> Self {
        let mut script = Command::new("/usr/bin/script");
        script.env_clear();
        for (name, value) in start.get_envs() {
            script.env(name, value.expect("a value"));
        }
        let words = std::iter::once(start.get_program()).chain(start.get_args());
        if cfg!(target_os = "macos") {
            script.args(["-q", "/dev/null"]).args(words);
        } else {
            let quoted = words.map(|word| format!("'{}'", word.to_str().expect("UTF-8")));
            // No shell between `script` and the start, which would get Ctrl+C too.
            let line = format!("exec {}", quoted.collect::<Vec<_>>().join(" "));
            script.args(["-q", "-e", "-c", &line, "/dev/null"]);
        }
        let said = tester.root.join("terminal");
        let script = script
            .current_dir("/")
            .stdin(Stdio::piped())
            .stdout(fs::File::create(&said).expect("a file"))
            .spawn()
            .expect("a terminal");
        Self {
            tester,
            script,
            said,
        }
    }

    /// One that waits for Enter, with everything said that comes before it.
    fn waits(tester: &'a Tester, options: &[&str]) -> Self {
        let terminal = Self::runs(tester, &tester.command(options));
        wait_for("the question", || {
            terminal.said().ends_with("press Control+C.\n")
        });
        terminal
    }

    fn said(&self) -> String {
        let said = fs::read(&self.said).unwrap_or_default();
        String::from_utf8_lossy(&said).replace('\r', "")
    }

    fn types(&mut self, keys: &str) {
        let input = self.script.stdin.as_mut().expect("its input");
        input.write_all(keys.as_bytes()).expect("its input");
    }

    /// Sends `name` to the start itself, and not to what it started.
    fn gets(&self, name: &str) {
        let start = self.tester.file("run/process");
        let start = String::from_utf8(start).expect("its number");
        assert!(signal(&format!("-{name}"), start.trim()));
    }

    /// How it ended, which must be soon.
    fn ends(mut self) -> Ended {
        for _ in 0..300 {
            if let Some(status) = self.script.try_wait().expect("its end") {
                return Ended {
                    status: status.code(),
                    said: self.said(),
                };
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let _ = self.script.kill();
        panic!("it did not end within 30 s: {}", self.said());
    }
}

/// The two files of [`Tester::is_a_linux_pc`].
struct LinuxPc {
    kvm: PathBuf,
    processor: PathBuf,
}

impl LinuxPc {
    /// Its processor has `flags`, by Linux's names.
    fn has(&self, flags: &str) {
        let text = format!("processor\t: 0\nflags\t\t: vme {flags} ht\n");
        write(&self.processor, text.as_bytes(), 0o644);
    }

    /// Everybody may use KVM, and the processor has what the system needs.
    fn lends_its_processor(&self) {
        self.has(&PROCESSOR_NEEDS.map(|(_, linux)| linux).join(" "));
        write(&self.kvm, b"", 0o600);
    }
}

fn write(path: &Path, bytes: &[u8], mode: u32) {
    fs::create_dir_all(path.parent().expect("a folder")).expect("a folder");
    let _ = fs::remove_file(path);
    fs::write(path, bytes).expect("a file");
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("its mode");
}

fn parts() -> Parts {
    let file = |name: &str, bytes: &[u8]| Entry {
        name: name.into(),
        bytes: bytes.into(),
        executable: false,
    };
    Parts {
        identity: Identity {
            release: "The System 1.2.3, build 0".into(),
            commit: "0123456789abcdef".into(),
            compiler: "rustc 9".into(),
        },
        texts: Texts {
            name: "The System".into(),
            version: "1.2.3, build 0".into(),
            limits: vec!["Never use it for $(real) data.".into()],
            result: RESULT.into(),
            passed: PASSED.into(),
            expected: EXPECTED.into(),
            parts: PARTS.into(),
            verdict: VERDICT.into(),
            last_line: LAST_LINE.into(),
            late: LATE.into(),
            timer_wrong: TIMER_WRONG.into(),
            too_little: TOO_LITTLE.into(),
            unmeasured: UNMEASURED.into(),
            unmeasured_text: UNMEASURED_ROWS.map(String::from).to_vec(),
            stops: STOPS,
        },
        boot: vec![file("EFI/BOOT/BOOTX64.EFI", b"loader")],
        test_disk: b"disk".into(),
        network: vec![file("initramfs.tar", b"tar")],
        licences: vec![file("LICENSE-MIT", b"mit")],
    }
}

/// A firmware list in the form QEMU's are, for `code` in `@ROOT@`.
fn list(code: &str, mode: &str, features: &str) -> String {
    format!(
        r#"{{
    "description": "UEFI firmware for x86_64",
    "interface-types": [ "uefi" ],
    "mapping": {{
        "device": "flash",
        "mode": "{mode}",
        "executable": {{
            "filename": "@ROOT@/{code}",
            "format": "raw"
        }},
        "nvram-template": {{
            "format" : "raw",
            "filename" : "@ROOT@/variables.fd"
        }}
    }},
    "targets": [ {{ "architecture": "x86_64", "machines": [ "pc-i440fx-*", "pc-q35-*" ] }} ],
    "features": [ "acpi-s3", {features} "verbose-dynamic" ]
}}
"#
    )
}

/// Every shell of this host that can be a person's `sh`.
fn shells() -> Vec<&'static str> {
    ["/bin/sh", "/bin/dash", "/bin/bash"]
        .into_iter()
        .filter(|shell| Path::new(shell).exists())
        .collect()
}

fn in_each_shell(name: &str, test: impl Fn(&Tester)) {
    for shell in shells() {
        test(&Tester::new(name, shell));
    }
}

/// Where in `words` an option's value is.
fn value<'a>(words: &'a [String], option: &str, starts: &str) -> &'a str {
    words
        .windows(2)
        .find(|pair| pair[0] == option && pair[1].starts_with(starts))
        .map_or("", |pair| &pair[1])
}

#[test]
fn a_start_without_a_window_ends_by_itself_and_says_how() {
    in_each_shell("headless", |tester| {
        let ended = tester.starts(&["--headless", "--software"]);
        assert_eq!(ended.status, Some(0), "{}", ended.said);
        ended.said_all(&[
            "The System 1.2.3, build 0, a development snapshot\n",
            "  * Never use it for $(real) data.\n",
            &format!("QEMU: 9.0.4. The System was tested with {TESTED}.\n"),
            "software processor, which is much slower",
            &format!("{ITS_RESULT}The full record is in "),
        ]);
        let given = tester.given();
        assert_eq!(value(&given, "-name", ""), "The System");
        assert_eq!(value(&given, "-display", ""), "none");
        assert_eq!(value(&given, "-serial", ""), "file:intuence-log.txt");
        assert_eq!(value(&given, "-cpu", ""), "max");
        // The firmware's own file is only read, and a comma in its path is QEMU's way of writing it.
        let code = value(&given, "-drive", "if=pflash,format=raw,readonly=on,file=");
        assert!(code.ends_with("/firmware/code,, 1.fd"), "{code}");
        // What the machine writes is a copy, which it can write to whatever the first one's mode is.
        assert_eq!(tester.file("run/firmware-variables.fd"), b"variables");
        assert_eq!(tester.file("run/test-disk.img"), b"disk");
        for name in ["firmware-variables.fd", "test-disk.img"] {
            let copy = fs::metadata(tester.folder().join("run").join(name)).expect("the copy");
            assert_ne!(copy.permissions().mode() & 0o200, 0, "{name}");
        }
        assert!(!tester.folder().join("run/process").exists());
        // The next start keeps this record.
        let first = tester.file("intuence-log.txt");
        assert_eq!(tester.starts(&["--headless"]).status, Some(0));
        assert_eq!(tester.file("intuence-log-before.txt"), first);
    });
}

#[test]
fn a_start_with_a_window_takes_the_one_qemu_has() {
    let mac = "To see it fill your screen, close that window and start it again, with --full-screen after start.sh.\nPlease do not click its green button: it does not make the page larger, and it hides the window's buttons.\n";
    let gtk =
        "To make it larger or smaller: press Ctrl, Alt and the plus or the minus key together.";
    let back = [
        "Your mouse pointer can leave the window, whatever its title says. If not, press Control, Option and G together.",
        "Your mouse pointer can leave the window, whatever its title says. If not, press Ctrl, Alt and G together.",
    ];
    for (displays, window, size, keys) in [
        (
            "none\ncurses\ncocoa\ndbus",
            "cocoa,show-cursor=on",
            mac,
            back[0],
        ),
        ("none\ngtk\nsdl\negl-headless", "gtk", gtk, back[1]),
        ("sdl\nnone", "sdl,show-cursor=on", "", back[1]),
    ] {
        let tester = Tester::new("window", "/bin/sh");
        tester.has_qemu(&FINISHES.replace("; exec sleep 60", ""), displays);
        let ended = tester.starts(&[]);
        assert_eq!(ended.status, Some(0), "{}", ended.said);
        ended.said_all(&[
            "To leave, close that window.",
            "checked itself and finished",
        ]);
        assert_eq!(value(&tester.given(), "-display", ""), window);
        for (words, told) in [(mac, size), (gtk, size), (back[0], keys), (back[1], keys)] {
            assert_eq!(ended.said.contains(words), words == told, "{}", ended.said);
        }
    }
    let tester = Tester::new("no-window", "/bin/sh");
    tester.has_qemu(FINISHES, "none\ngtk-of-another-kind\ncurses");
    let words = ["no window of its own", "sh start.sh --headless"];
    tester.starts(&[]).refused(&words);
    assert_eq!(tester.given(), [""; 0]);
}

/// What QEMU is given for the machine in every start, a word on a line, behind the processor's own words and before
/// the window's.
const MACHINE: &str = "\
-nodefaults
-no-user-config
-no-reboot
-name
The System
-m
512M
-smp
2
-object
memory-backend-ram,id=onuma0,size=256M
-object
memory-backend-ram,id=onuma1,size=256M
-numa
node,nodeid=0,memdev=onuma0
-numa
node,nodeid=1,memdev=onuma1
-numa
dist,src=0,dst=1,val=21
-drive
if=pflash,format=raw,readonly=on,file=@ROOT@/firmware/code,, 1.fd
-drive
if=pflash,format=raw,file=run/firmware-variables.fd
-device
intel-iommu,intremap=on,eim=on
-drive
if=none,id=nvme0,format=raw,file=run/test-disk.img
-device
nvme,serial=TESTDISK0001,drive=nvme0
-netdev
user,id=net0,restrict=on,tftp=net
-device
virtio-net-pci,netdev=net0,mac=52:54:00:aa:bb:cc,disable-legacy=on,iommu_platform=on
-drive
if=none,id=boot,format=raw,readonly=on,file=fat:boot
-device
virtio-blk-pci,drive=boot,disable-legacy=on,bootindex=0
-vga
std
-device
virtio-tablet-pci,disable-legacy=on
";
const SOFTWARE: &str = "-machine\nq35,i8042=off\n-cpu\nmax\n";
const KVM: &str = "-machine\nq35,i8042=off,accel=kvm,kernel-irqchip=split\n-cpu\nhost\n";

/// Every start, with every word that QEMU gets. `--full-screen` adds two settings to a Mac's window and changes no
/// other start.
#[test]
fn each_start_gives_qemu_these_words_and_no_other() {
    const FILLED: &str = "cocoa,show-cursor=on,zoom-to-fit=on,full-screen=on";
    for (options, pc, displays, processor, window) in [
        (&[][..], false, "cocoa", SOFTWARE, "cocoa,show-cursor=on"),
        (
            &["--software"],
            false,
            "cocoa",
            SOFTWARE,
            "cocoa,show-cursor=on",
        ),
        (&["--headless"], false, "cocoa", SOFTWARE, "none"),
        (
            &["--headless", "--software"],
            false,
            "cocoa",
            SOFTWARE,
            "none",
        ),
        (&["--full-screen"], false, "cocoa", SOFTWARE, FILLED),
        (
            &["--full-screen", "--software"],
            false,
            "cocoa",
            SOFTWARE,
            FILLED,
        ),
        (
            &["--software", "--full-screen"],
            false,
            "cocoa",
            SOFTWARE,
            FILLED,
        ),
        (&[], true, "gtk", KVM, "gtk"),
        (&["--software"], true, "gtk", SOFTWARE, "gtk"),
        (&["--headless"], true, "gtk", KVM, "none"),
        (&[], true, "sdl", KVM, "sdl,show-cursor=on"),
    ] {
        let tester = Tester::new("words", "/bin/sh");
        tester.has_qemu(&FINISHES.replace("; exec sleep 60", ""), displays);
        if pc {
            tester.is_a_linux_pc().lends_its_processor();
        }
        let ended = if options.contains(&"--full-screen") {
            let mut terminal = Terminal::waits(&tester, options);
            terminal.types("\n");
            terminal.ends()
        } else {
            tester.starts(options)
        };
        assert_eq!(ended.status, Some(0), "{options:?}: {}", ended.said);
        let machine = MACHINE.replace("@ROOT@", tester.root.to_str().expect("UTF-8"));
        let expected = format!(
            "{processor}{machine}-display\n{window}\n-monitor\nnone\n-serial\nfile:intuence-log.txt\n"
        );
        let given = fs::read_to_string(tester.root.join("given")).expect("its words");
        assert_eq!(given, expected, "{options:?} with {displays}");
    }
}

/// What a start that fills the screen says before it does, as the last thing in the terminal while it waits.
const LEAVE: &str = "
In full screen, a Mac hides the window's buttons.
To leave, press Command+Tab to come back to this window, and then Control+C.
Press Enter, and it fills your screen. To stop now, press Control+C.
";
const NOT_STARTED: &str = "\nStopped. The System was not started.\n";
/// What the terminal says under its first line when a start had not finished, its window closed or its full screen
/// stopped: who left a stuck one is asked to keep its record.
const UNFINISHED: &str = "\
Did it end by itself, had no new dot come for 2 minutes, or had its page given way to small
technical lines? Then please keep intuence-log.txt, which says how far it came, and try
again: each start is a new one.
";

/// The screen hides Terminal's window, so a person has to have read how to leave. The lines come first, then the wait
/// for Enter, and only then what is the machine's: until then nothing of an earlier start has changed.
#[test]
fn a_full_screen_waits_for_enter_before_anything_is_touched() {
    in_each_shell("full-screen", |tester| {
        let mut before = tester.an_earlier_start();
        tester.has_qemu(&FINISHES.replace("; exec sleep 60", ""), "none\ncocoa");
        let mut terminal = Terminal::waits(tester, &["--full-screen"]);
        assert!(terminal.said().ends_with(LEAVE), "{}", terminal.said());
        std::thread::sleep(Duration::from_secs(1));
        assert_eq!(tester.given(), [""; 0], "QEMU was started without Enter");
        // The start's own number is there for as long as the start is.
        let mut now = tester.everything();
        assert!(now.remove(&tester.folder().join("run/process")).is_some());
        assert_eq!(now, before);

        terminal.types("\n");
        let ended = terminal.ends();
        assert_eq!(ended.status, Some(0), "{}", ended.said);
        assert_ne!(tester.given(), [""; 0]);
        assert!(
            ended
                .said
                .contains(&format!("{ITS_RESULT}The full record is in ")),
            "{}",
            ended.said
        );
        // The record of the earlier start is kept, as in any start.
        assert_eq!(
            before.remove(&tester.folder().join("intuence-log.txt")),
            Some(tester.file("intuence-log-before.txt"))
        );
        // Nothing that is about a window with a title and a frame, and nothing twice.
        for words in [
            "its own window",
            "close that window",
            "pointer",
            "green button",
        ] {
            assert!(!ended.said.contains(words), "{words}: {}", ended.said);
        }
        assert_eq!(ended.said.matches("Control+C").count(), 2, "{}", ended.said);
    });
}

/// Control+C and Control+Backslash, a word and Enter, the end of the input, with or without a word before it, a window
/// that closes and a program that ends it. Each leaves everything as it was.
#[test]
fn a_full_screen_that_is_stopped_before_enter_leaves_everything_as_it_was() {
    in_each_shell("stopped-before", |tester| {
        let before = tester.an_earlier_start();
        for how in [
            "\x03",
            "\x1c",
            "no\n",
            "yes\n\n",
            "\x04",
            "yes\x04\x04",
            "HUP",
            "TERM",
        ] {
            let mut terminal = Terminal::waits(tester, &["--full-screen"]);
            match how {
                "HUP" | "TERM" => terminal.gets(how),
                keys => terminal.types(keys),
            }
            let ended = terminal.ends();
            assert_eq!(ended.status, Some(130), "{how:?}: {}", ended.said);
            assert!(ended.said.ends_with(NOT_STARTED), "{how:?}: {}", ended.said);
            assert_eq!(tester.given(), [""; 0], "{how:?}: QEMU was started");
            assert_eq!(tester.everything(), before, "{how:?}");
        }
    });
}

/// Nobody can press Enter where the input is no terminal, whatever is in it. And where the output is none, nobody sees
/// how to leave.
#[test]
fn a_full_screen_without_a_terminal_is_refused() {
    const REFUSED: &str =
        "\nPlease start this in Terminal: --full-screen waits until you press Enter there.\n";
    in_each_shell("no-terminal", |tester| {
        let before = tester.an_earlier_start();
        let enter = tester.root.join("enter");
        write(&enter, b"\n\n", 0o644);
        for input in [
            Stdio::null(),
            fs::File::open(&enter).expect("a file").into(),
        ] {
            let output = tester.command(&["--full-screen"]).stdin(input).output();
            let ended = Ended::new(&output.expect("a shell"));
            ended.refused(&[REFUSED]);
            assert!(!ended.said.contains("Press Enter,"), "{}", ended.said);
            assert_eq!(tester.given(), [""; 0], "QEMU was started");
            assert_eq!(tester.everything(), before);
        }
        let seen = tester.root.join("seen");
        let start = tester.command(&["--full-screen"]);
        let mut unseen = Command::new("/bin/sh");
        unseen
            .args(["-c", "exec \"$@\" >\"$0\""])
            .arg(&seen)
            .arg(start.get_program())
            .args(start.get_args());
        for (name, value) in start.get_envs() {
            unseen.env(name, value.expect("a value"));
        }
        let mut terminal = Terminal::runs(tester, &unseen);
        terminal.types("\n");
        let status = terminal.ends().status;
        let said = fs::read_to_string(&seen).expect("what it said");
        Ended { status, said }.refused(&[REFUSED]);
        assert_eq!(tester.given(), [""; 0], "QEMU was started");
        assert_eq!(tester.everything(), before);
    });
}

/// Once the screen is filled, Control+C in the terminal does what closing the window does: the machine ends, and its
/// result is told of if it had finished, and what to do with its record if it had not. A window that closes and a
/// program that ends the start do the same. So does Control+Backslash, which a shell keeps from what runs behind it.
#[test]
fn a_full_screen_that_is_stopped_ends_the_machine_and_tells_of_its_result() {
    let pid = |tester: &Tester| tester.root.join("pid");
    let record = "printf 'a: first\\r\\nkernel: verdict: degraded: 8 of 9 proofs passed; failed: speculation controls\\r\\nkernel: RESULT: 8 of 9 checks passed. 1 FAILED, as expected here.\\r\\n' >intuence-log.txt";
    let end = "printf 'kernel: the end\\r\\n' >>intuence-log.txt";
    in_each_shell("stopped-after", |tester| {
        let number = format!("echo $$ >'{}'", pid(tester).display());
        // It has finished; it writes the last of its record only when it is asked to end, and takes a while; it is at
        // its first checks.
        let finished = format!("{record}; {end}; {number}; exec sleep 60");
        let slow = format!(
            "{record}; ends() {{ sleep 1; {end}; exit 0; }}; trap ends TERM; {number}; while :; do sleep 0.1; done"
        );
        let early = format!("{record}; {number}; exec sleep 60");
        let stopped = format!("\nStopped.\n{UNFINISHED}");
        for (machine, result) in [(&finished, true), (&slow, true), (&early, false)] {
            for how in ["\x03", "\x03\x03", "\x1c", "HUP", "TERM"] {
                tester.has_qemu(machine, "cocoa");
                let _ = fs::remove_file(pid(tester));
                let mut terminal = Terminal::waits(tester, &["--full-screen"]);
                terminal.types("\n");
                wait_for("the machine's start", || {
                    fs::read_to_string(pid(tester)).is_ok_and(|pid| pid.ends_with('\n'))
                });
                match how {
                    "HUP" | "TERM" => terminal.gets(how),
                    keys => terminal.types(keys),
                }
                let ended = terminal.ends();
                let machine = fs::read_to_string(pid(tester)).expect("its number");
                let runs = signal("-0", machine.trim());
                if runs {
                    signal("-KILL", machine.trim());
                }
                assert!(
                    !runs,
                    "{how:?}: the machine is still running: {}",
                    ended.said
                );
                assert!(!tester.folder().join("run/process").exists());
                let told = format!(
                    "{ITS_RESULT}The full record is in intuence-log.txt, in this folder.\n"
                );
                if result {
                    assert_eq!(ended.status, Some(0), "{how:?}: {}", ended.said);
                    assert!(ended.said.ends_with(&told), "{how:?}: {}", ended.said);
                } else {
                    assert_eq!(ended.status, Some(130), "{how:?}: {}", ended.said);
                    assert!(ended.said.ends_with(&stopped), "{how:?}: {}", ended.said);
                    assert!(
                        !ended.said.contains("checked itself"),
                        "{how:?}: {}",
                        ended.said
                    );
                }
            }
        }
    });
}

/// Who presses Control+C once more, or Control+Backslash, while the result is read from the record, still gets it. They
/// come from a `tail` of the test's own, which the start file uses there.
#[test]
fn a_second_control_c_does_not_take_the_result_away() {
    in_each_shell("twice-stopped", |tester| {
        let pid = tester.root.join("pid");
        let sent = tester.root.join("sent");
        let (pid_path, sent_path) = (pid.display(), sent.display());
        write(
            &tester.qemu().with_file_name("tail"),
            format!("#!/bin/sh\n[ ! -f '{pid_path}' ] || {{ for how in INT QUIT; do kill -$how \"$(cat run/process)\"; done; echo sent >>'{sent_path}'; }}\nexec /usr/bin/tail \"$@\"\n").as_bytes(),
            0o755,
        );
        tester.has_qemu(&format!("echo $$ >'{pid_path}'; {FINISHES}"), "none\ncocoa");
        let mut terminal = Terminal::waits(tester, &["--full-screen"]);
        terminal.types("\n");
        wait_for("the record's end", || {
            String::from_utf8_lossy(&tester.file("intuence-log.txt")).contains(LAST_LINE)
        });
        terminal.types("\x03");
        let ended = terminal.ends();
        assert!(sent.exists(), "no second one was sent");
        assert_eq!(ended.status, Some(0), "{}", ended.said);
        let told = format!("{ITS_RESULT}The full record is in intuence-log.txt, in this folder.\n");
        assert!(ended.said.ends_with(&told), "{}", ended.said);
    });
}

/// A machine that ends by itself is told of as in any start with a window.
#[test]
fn a_full_screen_whose_machine_ends_by_itself_is_told_of() {
    in_each_shell("ends-itself", |tester| {
        for (machine, status, words) in [
            (
                "echo 'no such thing' >&2; exit 1",
                1,
                "\nQEMU stopped with an error. It said:\nno such thing\n",
            ),
            (
                "echo early >intuence-log.txt",
                0,
                &format!("\nIt ended before The System had finished.\n{UNFINISHED}"),
            ),
            (
                &format!(
                    "printf 'a: first\\r\\n{}\\r\\n' >intuence-log.txt",
                    REFUSED[0]
                ),
                0,
                &format!("\n{REFUSED_ROWS}"),
            ),
        ] {
            tester.has_qemu(machine, "cocoa");
            let mut terminal = Terminal::waits(tester, &["--full-screen"]);
            terminal.types("\n");
            let ended = terminal.ends();
            assert_eq!(ended.status, Some(status), "{}", ended.said);
            ended.said_all(&[words]);
            assert!(!ended.said.contains("Stopped"), "{}", ended.said);
        }
    });
}

/// Where no screen can be filled, one sentence says so and nothing is started: without a window, in a window that is not
/// the Mac's, and in either order. It is the window that counts and not the system: a Mac can have a QEMU with another.
#[test]
fn a_screen_that_cannot_be_filled_is_refused_before_anything_is_started() {
    let both =
        "\nPlease leave one out: --full-screen fills the screen, and --headless has no window.\n";
    let other = "\nPlease start this without --full-screen, which has been tried only in QEMU's own window on a Mac.\n";
    let none = "\nThis QEMU has no window of its own. ";
    in_each_shell("not-filled", |tester| {
        let before = tester.an_earlier_start();
        for (options, displays, words) in [
            (&["--full-screen", "--headless"][..], "cocoa", both),
            (&["--headless", "--full-screen"], "cocoa", both),
            (&["--headless", "--software", "--full-screen"], "gtk", both),
            (&["--full-screen"], "gtk", other),
            (&["--full-screen"], "sdl", other),
            (&["--full-screen", "--software"], "none\ngtk\nsdl", other),
            (&["--full-screen"], "none", none),
        ] {
            tester.has_qemu(FINISHES, displays);
            let ended = tester.starts(options);
            ended.refused(&[words]);
            assert!(!ended.said.contains("Usage:"), "{}", ended.said);
            assert!(!ended.said.contains("Press Enter"), "{}", ended.said);
            // The options are looked at first: no other check has said anything.
            assert_eq!(
                words == both,
                ended.said.starts_with(both),
                "{}",
                ended.said
            );
            assert_eq!(tester.given(), [""; 0], "{options:?}: QEMU was started");
            assert_eq!(tester.everything(), before, "{options:?}");
        }
        // And before the package itself: a damaged one is not spoken of.
        write(&tester.folder().join("LICENSE-MIT"), b"other", 0o644);
        let ended = tester.starts(&["--headless", "--full-screen"]);
        assert!(ended.said.starts_with(both), "{}", ended.said);
        assert!(!ended.said.contains("damaged"), "{}", ended.said);
    });
}

#[test]
fn a_damaged_package_is_not_started() {
    in_each_shell("damaged", |tester| {
        let names: Vec<String> = contents::files(&parts())
            .into_iter()
            .map(|file| file.name)
            .collect();
        for name in &names {
            let path = tester.folder().join(name);
            let good = fs::read(&path).expect("the file");
            let mut bad = good.clone();
            // The script's last byte ends a comment of nothing, and the manifest's a name.
            match name.as_str() {
                "start.sh" => bad.extend_from_slice(b"# one more line\n"),
                "MANIFEST.txt" => {
                    let last = bad.len() - 2;
                    bad[last] ^= 1;
                }
                _ => bad[0] ^= 1,
            }
            fs::write(&path, &bad).expect("the file");
            let ended = tester.starts(&["--headless"]);
            ended.refused(&["missing or damaged"]);
            if name != "MANIFEST.txt" {
                ended.said_all(&[&format!("{name}: FAILED")]);
            }
            fs::write(&path, good).expect("the file");
        }
        fs::remove_file(tester.folder().join("LICENSE-MIT")).expect("the file");
        tester.starts(&["--headless"]).refused(&["LICENSE-MIT"]);
        fs::remove_file(tester.folder().join("MANIFEST.txt")).expect("the file");
        let words = ["Unpack the whole ZIP file first"];
        tester.starts(&["--headless"]).refused(&words);
        assert_eq!(tester.given(), [""; 0]);
    });
}

#[test]
fn what_is_missing_is_named() {
    in_each_shell("missing", |tester| {
        tester
            .starts(&["--fast"])
            .refused(&["Usage: ", "\"--fast\""]);
        tester.starts(&["--headless", "x"]).refused(&["\"x\""]);

        // This host may have a QEMU and a firmware of its own: the script is told of neither.
        let folders = "/opt/homebrew/bin /usr/local/bin /opt/local/bin";
        tester.script_says(folders, "/nowhere/bin");
        tester.script_says(" /usr/share/qemu/firmware", " /nowhere/usr");
        tester.script_says("/etc/qemu/firmware", "/nowhere/etc");
        let mut command = tester.command(&["--headless"]);
        let without = command
            .env("PATH", "/usr/bin:/bin")
            .output()
            .expect("a shell");
        if !Path::new("/usr/bin/qemu-system-x86_64").exists() {
            Ended::new(&without).refused(&["It needs QEMU", "/nowhere/bin"]);
        }
        fs::remove_dir_all(tester.lists()).expect("the lists");
        let words = ["not its UEFI firmware", "/nowhere/usr", "/nowhere/etc"];
        tester.starts(&["--headless"]).refused(&words);
        assert_eq!(tester.given(), [""; 0]);
    });
}

/// QEMU 8.2.2, which Ubuntu 24.04 has, can start the system through KVM alone.
#[test]
fn an_older_qemu_is_not_started_with_its_software_processor() {
    in_each_shell("older", |tester| {
        let qemu = fs::read_to_string(tester.qemu()).expect("the stand-in for QEMU");
        write(
            &tester.qemu(),
            qemu.replace("9.0.4", "8.2.2").as_bytes(),
            0o755,
        );
        let always = ["Your QEMU is 8.2.2.", "no x2APIC", "QEMU 9.0."];
        let refused = |options: &[&str], words: &[&str]| {
            let ended = tester.starts(options);
            ended.refused(&always);
            ended.said_all(words);
            assert_eq!(tester.given(), [""; 0]);
        };
        let pc = tester.is_a_linux_pc();
        let flags = PROCESSOR_NEEDS.map(|(_, linux)| linux).join(" ");

        pc.has(&flags);
        refused(&["--headless"], &["\nPlease get a newer QEMU.\n"]);
        write(&pc.kvm, b"", 0o000);
        refused(&["--headless"], &["through KVM", "an administrator"]);
        write(&pc.kvm, b"", 0o600);
        let without = ["start this without --software"];
        refused(&["--headless", "--software"], &without);
        pc.has(&flags.replace(" avx2 ", " "));
        let lacks = ["needs: avx2.", "\nPlease get a newer QEMU.\n"];
        refused(&["--headless"], &lacks);

        pc.lends_its_processor();
        let ended = tester.starts(&["--headless"]);
        assert_eq!(ended.status, Some(0), "{}", ended.said);
        ended.said_all(&["own, through KVM.", "checked itself and finished"]);
        let given = tester.given();
        let machine = value(&given, "-machine", "");
        assert!(machine.contains(",accel=kvm,"), "{machine}");
    });
}

/// With a window or without one, the result is the last page's own sentence, which says whether a failure is
/// expected, and under it stand the names of the checks that failed. The start file itself judges nothing: where
/// the record has no such sentence, it says what the checks came to, and no more.
#[test]
fn the_result_is_the_last_pages_own_sentence() {
    in_each_shell("results", |tester| {
        tester.is_a_linux_pc().lends_its_processor();
        for (verdict, result, says) in [
            (
                "84 of 84 proofs passed",
                "all 84 checks passed.",
                "all 84 checks passed.",
            ),
            (
                "84 of 84 proofs passed",
                "all 84 checks passed, but the picture FAILED. Please report it.",
                "all 84 checks passed, but the picture FAILED. Please report it.",
            ),
            (
                "degraded: 82 of 84 proofs passed; failed: remapped I/O APIC, speculation controls",
                "82 of 84 checks passed. 2 FAILED, as expected here.",
                "82 of 84 checks passed. 2 FAILED, as expected here.\n  FAILED: remapped I/O APIC, speculation controls",
            ),
            (
                "degraded: 82 of 83 proofs passed; 1 did not run; failed: NVMe (no storage)",
                "82 of 84 checks passed. 1 FAILED, 1 did not run. Please report it.",
                "82 of 84 checks passed. 1 FAILED, 1 did not run. Please report it.\n  FAILED: NVMe (no storage)",
            ),
            (
                "degraded: 80 of 80 proofs passed; 4 did not run",
                "80 of 84 checks passed. 4 did not run. Please report it.",
                "80 of 84 checks passed. 4 did not run. Please report it.",
            ),
            (
                "degraded: 83 of 84 proofs passed; failed: speculation controls",
                "",
                "degraded: 83 of 84 checks passed; failed: speculation controls",
            ),
            ("84 of 84 proofs passed", "", "84 of 84 checks passed"),
        ] {
            let record = if result.is_empty() {
                format!("{VERDICT}{verdict}")
            } else {
                format!("{VERDICT}{verdict}\\r\\n{RESULT}{result}")
            };
            let finishes =
                format!("printf 'a: first\\r\\n{record}\\r\\n{LAST_LINE}\\r\\n' >intuence-log.txt");
            tester.has_qemu(&finishes, "gtk");
            for options in [&[][..], &["--software"], &["--headless"]] {
                let ended = tester.starts(options);
                assert_eq!(ended.status, Some(0), "{}", ended.said);
                ended.said_all(&[&format!(
                    " finished. Its result:\n  {says}\nThe full record is in "
                )]);
            }
        }
    });
}

/// What a start says of a timer that came late.
const SAYS: &str =
    "  Your computer was probably busy or slow, so some checks took longer. That is no fault.\n";

/// The parts that did not work have a line under the checks that failed, and a late timer is called no fault only under
/// the two results that say that nothing is wrong: never under one that asks for a report, never under one that is cut
/// or mixed with another line, and never where the record has none.
#[test]
fn a_late_timer_is_no_excuse_for_what_is_to_be_reported() {
    in_each_shell("parts", |tester| {
        let one = "degraded: 83 of 84 proofs passed; failed: speculation controls";
        let expected = "83 of 84 checks passed. 1 FAILED, as expected here.";
        let report = "83 of 84 checks passed. 1 FAILED. Please report it.";
        let failed = "  FAILED: speculation controls\n";
        for (verdict, result, parts, says) in [
            (one, expected, "", format!("  {expected}\n{failed}{SAYS}")),
            (one, report, "", format!("  {report}\n{failed}")),
            (
                one,
                report,
                "disk, picture",
                format!("  {report}\n{failed}  Did not work, or was not tested: disk, picture\n"),
            ),
            (
                "84 of 84 proofs passed",
                "all 84 checks passed.",
                "",
                format!("  all 84 checks passed.\n{SAYS}"),
            ),
            (
                "84 of 84 proofs passed",
                "all 84 checks passed, but a part was not tested. Please report it.",
                "network",
                "  all 84 checks passed, but a part was not tested. Please report it.\n  Did not work, or was not tested: network\n".into(),
            ),
            (
                one,
                "",
                "",
                "  degraded: 83 of 84 checks passed; failed: speculation controls\n".into(),
            ),
            ("84 of 84 proofs passed", "", "", "  84 of 84 checks passed\n".into()),
            (
                one,
                "83 of 84 checks passed. 1 FAILED, as exp",
                "",
                format!("  83 of 84 checks passed. 1 FAILED, as exp\n{failed}"),
            ),
            (
                one,
                "83 of 84 checks passed.",
                "",
                format!("  83 of 84 checks passed.\n{failed}"),
            ),
            (
                one,
                "83 of 84 checks passed. 1 FAILED, as expected here. Processor 1 started",
                "",
                format!("  83 of 84 checks passed. 1 FAILED, as expected here. Processor 1 started\n{failed}"),
            ),
            (
                "84 of 84 proofs passed",
                "all 84 checks passed. all 84 checks passed.",
                "",
                "  all 84 checks passed. all 84 checks passed.\n".into(),
            ),
        ] {
            let mut record = format!("kernel: 50 came late (1 s)\\r\\n{VERDICT}{verdict}\\r\\n");
            for (begins, rest) in [(RESULT, result), (PARTS, parts)] {
                if !rest.is_empty() {
                    record += &format!("{begins}{rest}\\r\\n");
                }
            }
            let finishes = format!("printf '{record}{LAST_LINE}\\r\\n' >intuence-log.txt");
            tester.has_qemu(&finishes, "gtk");
            for options in [&[][..], &["--headless"]] {
                let ended = tester.starts(options);
                assert_eq!(ended.status, Some(0), "{}", ended.said);
                ended.said_all(&[&format!(
                    " finished. Its result:\n{says}The full record is in "
                )]);
            }
        }
    });
}

/// The checks that could not be measured are named after the parts that did not work, with the rows under them as they
/// are, and a late timer is not called a busy or slow computer under them: their result asks for a report (TASKS item
/// 278).
#[test]
fn the_checks_not_measured_are_named_under_the_result() {
    in_each_shell("unmeasured", |tester| {
        let verdict = "degraded: 82 of 84 proofs passed; not measured: wait timing; failed: speculation controls";
        let result = "82 of 84 checks passed. 1 FAILED, 1 not measured. Please report it.";
        let rows: String = UNMEASURED_ROWS
            .iter()
            .map(|row| format!("    {row}\n"))
            .collect();
        for (parts, said_parts) in [
            ("", String::new()),
            ("disk", "  Did not work, or was not tested: disk\n".into()),
        ] {
            let mut record = format!(
                "kernel: 50 came late (1 s)\\r\\n{VERDICT}{verdict}\\r\\n{RESULT}{result}\\r\\n"
            );
            if !parts.is_empty() {
                record += &format!("{PARTS}{parts}\\r\\n");
            }
            record += &format!("{UNMEASURED}wait timing\\r\\n");
            let finishes = format!("printf '{record}{LAST_LINE}\\r\\n' >intuence-log.txt");
            tester.has_qemu(&finishes, "gtk");
            let ended = tester.starts(&["--headless"]);
            assert_eq!(ended.status, Some(0), "{}", ended.said);
            ended.said_all(&[&format!(
                " finished. Its result:\n  {result}\n  FAILED: speculation controls\n{said_parts}  NOT MEASURED: wait timing\n{rows}The full record is in "
            )]);
        }
    });
}

/// A start that finished as expected, whose record has the kernel's words for a late timer, ends with one line
/// about it, after the result. No other start does.
#[test]
fn a_busy_or_slow_computer_is_told_of() {
    in_each_shell("late", |tester| {
        let at_once = FINISHES.replace("; exec sleep 60", "");
        for (runs, line, says) in [
            (at_once.as_str(), "kernel: 50 came late (1 s)", true),
            (&at_once, "kernel: 50 came", false),
            ("", "kernel: 50 came late (1 s)", false),
        ] {
            let runs = format!("{runs}\necho '{line}' >>intuence-log.txt");
            tester.has_qemu(&runs, "gtk");
            let ended = tester.starts(&[]);
            assert_eq!(ended.status, Some(0), "{}", ended.said);
            let after = format!("{ITS_RESULT}{SAYS}The full record is in ");
            assert_eq!(ended.said.contains(&after), says, "{}", ended.said);
            assert_eq!(ended.said.contains("probably"), says, "{}", ended.said);
        }
    });
}

/// A start that the system's refused timer ended says so, and that a slow computer can be the reason, in place
/// of the rows for any start that ended early; in a window, without one and in a full screen that was stopped. A record
/// without the words, or with them cut, has those rows as before (TASKS item 269).
#[test]
fn a_refused_timer_is_told_of_in_place_of_the_rows_for_a_start_that_ended_early() {
    let record = |line: &str| format!("printf 'a: first\\r\\n{line}\\r\\n' >intuence-log.txt");
    let cut = REFUSED[0].trim_end_matches(" wrong");
    let other = "intuence-kernel: APIC timer: run 1: 64 reads";
    in_each_shell("refused", |tester| {
        for (line, refused) in [
            (REFUSED[0], true),
            (REFUSED[1], true),
            (cut, false),
            (other, false),
        ] {
            for options in [&[][..], &["--headless"]] {
                tester.has_qemu(&record(line), "gtk");
                let ended = tester.starts(options);
                let status = if options.is_empty() { 0 } else { 1 };
                assert_eq!(ended.status, Some(status), "{}", ended.said);
                let rows = if refused {
                    format!("\n{REFUSED_ROWS}")
                } else {
                    format!("\nIt ended before The System had finished.\n{UNFINISHED}")
                };
                assert!(ended.said.ends_with(&rows), "{line}: {}", ended.said);
                assert_eq!(
                    ended.said.contains("Did it end"),
                    !refused,
                    "{}",
                    ended.said
                );
                assert_eq!(
                    ended.said.contains("slow or has too much else to do"),
                    refused,
                    "{}",
                    ended.said
                );
                assert!(!ended.said.contains("probably"), "{}", ended.said);
            }
        }
        // Stopped in a full screen, after the system had refused its timer.
        let pid = tester.root.join("pid");
        let _ = fs::remove_file(&pid);
        let number = format!("echo $$ >'{}'", pid.display());
        tester.has_qemu(
            &format!("{}; {number}; exec sleep 60", record(REFUSED[1])),
            "cocoa",
        );
        let mut terminal = Terminal::waits(tester, &["--full-screen"]);
        terminal.types("\n");
        wait_for("the machine's start", || {
            fs::read_to_string(&pid).is_ok_and(|pid| pid.ends_with('\n'))
        });
        terminal.types("\x03");
        let ended = terminal.ends();
        assert_eq!(ended.status, Some(130), "{}", ended.said);
        assert!(
            ended.said.ends_with(&format!("\nStopped.\n{REFUSED_ROWS}")),
            "{}",
            ended.said
        );
    });
}

#[test]
fn an_administrator_is_refused() {
    in_each_shell("root", |tester| {
        let id = tester.root.join("prefix/bin/id");
        write(&id, b"#!/bin/sh\necho 0\n", 0o755);
        tester.starts(&["--headless"]).refused(&["without sudo"]);
        assert!(!tester.folder().join("run").exists());
        assert_eq!(tester.given(), [""; 0]);
    });
}

/// As on a Mac whose owner did not let Terminal read the folder: the files are there.
#[test]
fn files_that_cannot_be_read_are_not_called_damaged() {
    in_each_shell("unread", |tester| {
        let manifest = tester.folder().join(manifest::NAME);
        let mode = fs::Permissions::from_mode(0o000);
        fs::set_permissions(manifest, mode).expect("its mode");
        let ended = tester.starts(&["--headless"]);
        ended.refused(&["cannot be read", "to your home folder"]);
        assert!(!ended.said.contains("damaged"), "{}", ended.said);
    });
}

#[test]
fn a_folder_that_cannot_be_written_is_refused() {
    in_each_shell("read-only", |tester| {
        let mode = |mode| fs::Permissions::from_mode(mode);
        fs::set_permissions(tester.folder(), mode(0o555)).expect("its mode");
        // An administrator writes there whatever its mode is.
        if fs::write(tester.folder().join("x"), b"").is_err() {
            tester
                .starts(&["--headless"])
                .refused(&["cannot be written to"]);
            assert_eq!(tester.given(), [""; 0]);
        }
    });
}

#[test]
fn the_firmware_is_the_one_that_qemus_lists_put_first() {
    // Each of these comes before the good one by its name, and is not for this machine.
    let good = list("1.fd", "split", "");
    let unfit = [
        ("10-keys.json", list("2.fd", "split", "\"enrolled-keys\",")),
        ("11-smm.json", list("2.fd", "split", "\"requires-smm\",")),
        ("12-one-file.json", list("2.fd", "combined", "")),
        ("13-memory.json", good.replace("\"flash\"", "\"memory\"")),
        (
            "14-arm.json",
            good.replace("x86_64", "aarch64").replace("/1.fd", "/2.fd"),
        ),
        (
            "15-pc.json",
            good.replace("pc-q35-*", "pc-i440fx-*")
                .replace("/1.fd", "/2.fd"),
        ),
        (
            "16-bios.json",
            good.replace("\"uefi\"", "\"bios\"")
                .replace("/1.fd", "/2.fd"),
        ),
        (
            "17-qcow2.json",
            good.replace("raw", "qcow2").replace("/1.fd", "/2.fd"),
        ),
        ("18-gone.json", good.replace("/1.fd", "/gone.fd")),
        ("19-escaped.json", good.replace("/1.fd", "/\\u0032.fd")),
        ("20-empty.json", String::new()),
        ("21-no-list.json", "words".into()),
        ("60-plain.json", good.clone()),
        ("70-later.json", list("2.fd", "split", "")),
    ];
    in_each_shell("firmware", |tester| {
        tester.has_firmware("60-plain.json", "2.fd", "");
        for (name, text) in &unfit {
            tester.has_firmware(name, "1.fd", text);
        }
        let used = || {
            let ended = tester.starts(&["--headless"]);
            assert_eq!(ended.status, Some(0), "{}", ended.said);
            let given = tester.given();
            let code = value(&given, "-drive", "if=pflash,format=raw,readonly=on,file=");
            code.rsplit('/').next().unwrap_or_default().to_string()
        };
        assert_eq!(used(), "1.fd");
        // The person's own lists go before QEMU's of the same name, and an empty one hides it.
        let own = tester.root.join("home/.config/qemu/firmware");
        write(&own.join("60-plain.json"), b"", 0o644);
        assert_eq!(used(), "2.fd");
        let files = tester.root.join("firmware");
        let text = good.replace("@ROOT@", files.to_str().expect("UTF-8"));
        write(&own.join("05-mine.json"), text.as_bytes(), 0o644);
        assert_eq!(used(), "1.fd");
    });
}

#[test]
fn a_qemu_that_fails_is_told_of_with_the_versions_tested() {
    in_each_shell("fails", |tester| {
        let tested = format!("tested with QEMU {TESTED}. Yours is 9.0.4.");
        for options in [&["--headless"][..], &[]] {
            tester.has_qemu("echo 'qemu: no such property' >&2; exit 1", "gtk");
            let ended = tester.starts(options);
            assert_eq!(ended.status, Some(1), "{}", ended.said);
            ended.said_all(&[
                "QEMU stopped with an error",
                "qemu: no such property",
                &tested,
            ]);
            tester.has_qemu("echo \"qemu: Unknown protocol 'fat'\" >&2; exit 1", "gtk");
            let ended = tester.starts(options);
            assert_eq!(ended.status, Some(1), "{}", ended.said);
            ended.said_all(&[
                "cannot show a folder as a disk",
                "Unknown protocol",
                &tested,
            ]);
        }
    });
}

#[test]
fn a_start_that_ended_early_is_not_called_finished() {
    in_each_shell("early", |tester| {
        tester.has_qemu("echo 'kernel: result: none' >intuence-log.txt", "gtk");
        for (options, status) in [(&["--headless"][..], 1), (&[], 0)] {
            let ended = tester.starts(options);
            assert_eq!(ended.status, Some(status), "{}", ended.said);
            ended.said_all(&[
                "It ended before The System had finished",
                "Did it end by itself, had no new dot come for 2 minutes, or ",
                "small\ntechnical lines?",
                "try\nagain: each start is a new one",
            ]);
            assert!(!ended.said.contains("checked itself"), "{}", ended.said);
        }
    });
}

/// Waits until `done`, and fails after a generous time.
fn wait_for(what: &str, done: impl Fn() -> bool) {
    for _ in 0..300 {
        if done() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    panic!("{what} did not happen within 30 s");
}

/// Whether `signal` could be sent to the process `pid`.
fn signal(signal: &str, pid: &str) -> bool {
    let sent = Command::new("kill").args([signal, pid]).output();
    sent.expect("kill").status.success()
}

#[test]
fn a_second_start_is_refused_and_a_stopped_one_leaves_nothing_running() {
    in_each_shell("twice", |tester| {
        let pid = tester.root.join("pid");
        let runs = format!("echo $$ >'{}'; exec sleep 60", pid.display());
        tester.has_qemu(&runs, "none");
        let running = tester
            .command(&["--headless"])
            .stdout(Stdio::piped())
            .spawn();
        let running = running.expect("a shell");
        wait_for("the machine's start", || {
            fs::read_to_string(&pid).is_ok_and(|pid| pid.ends_with('\n'))
        });
        let started = running.id().to_string();
        let words = ["already running from this folder", started.as_str()];
        tester.starts(&["--headless"]).refused(&words);

        let machine = fs::read_to_string(&pid).expect("its number");
        assert!(signal("-0", machine.trim()));
        assert!(signal("-TERM", &started));
        let ended = Ended::new(&running.wait_with_output().expect("its end"));
        assert_eq!(ended.status, Some(130), "{}", ended.said);
        ended.said_all(&["Stopped."]);
        assert!(
            !signal("-0", machine.trim()),
            "the machine is still running"
        );

        // A number that an earlier start left behind, of no process, stops nobody.
        write(
            &tester.folder().join("run/process"),
            machine.as_bytes(),
            0o644,
        );
        tester.has_qemu(FINISHES, "none");
        assert_eq!(tester.starts(&["--headless"]).status, Some(0));
    });
}

/// The start file is asked to end in the moment after the machine's start, which a second's sleep
/// makes long here, before it can end the machine.
#[test]
fn a_signal_right_after_the_machine_s_start_leaves_nothing_running() {
    in_each_shell("at-once", |tester| {
        let pid = tester.root.join("pid");
        tester.has_qemu(
            &format!(
                "echo $$ >'{}'; kill -TERM $PPID; exec sleep 60",
                pid.display()
            ),
            "none\ncocoa",
        );
        tester.script_says("    machine=$!\n", "    machine=$!\n    sleep 1\n");
        for filled in [false, true] {
            let ended = if filled {
                let mut terminal = Terminal::waits(tester, &["--full-screen"]);
                terminal.types("\n");
                terminal.ends()
            } else {
                tester.starts(&["--headless"])
            };
            let machine = fs::read_to_string(&pid).expect("its number");
            let runs = signal("-0", machine.trim());
            if runs {
                signal("-KILL", machine.trim());
            }
            assert!(!runs, "{}: {}", tester.shell, ended.said);
            assert_eq!(ended.status, Some(130), "{}", ended.said);
            ended.said_all(&["\nStopped.\n"]);
        }
    });
}

#[test]
fn the_file_starts_from_any_folder() {
    let tester = Tester::new("dragged", "/bin/sh");
    let mut command = Command::new("/bin/sh");
    let as_before = tester.command(&[]);
    command.env_clear().current_dir("/");
    command
        .arg(tester.folder().join("start.sh"))
        .arg("--headless");
    for (name, value) in as_before.get_envs() {
        command.env(name, value.expect("a value"));
    }
    let ended = Ended::new(&command.output().expect("the file can be started"));
    assert_eq!(ended.status, Some(0), "{}", ended.said);
    ended.said_all(&["checked itself and finished"]);
}

/// A start that ended with too little memory for the system's checks says so with the record's figures, in place of the
/// rows for any start that ended early, in a window and without one. The line written as the checks begin, which a start
/// that still passes has too, changes nothing alone. Where the start file was changed to give the machine less memory,
/// and the manifest with it, the rows say how much it was started with (TASKS item 264).
#[test]
fn too_little_memory_is_told_of_in_place_of_the_rows_for_a_start_that_ended_early() {
    let record = |lines: &[&str]| {
        let lines: String = lines.iter().map(|line| format!("{line}\\r\\n")).collect();
        format!("printf '{lines}' >intuence-log.txt")
    };
    let early = "intuence-kernel: memory: too little for the checks: 79 MiB free as they begin, and they need 104 MiB";
    let refused = "intuence-kernel: boot refused: memory objects failed; the kernel stops rather than run without it (ADR-0013)";
    let last = format!("{TOO_LITTLE}79 MiB free as the checks began, and they need 104 MiB");
    let stopped = ["a: first", early, refused, last.as_str()];
    let rows = "It ended before The System had finished. Its record, intuence-log.txt,\n\
        says it had too little memory: 79 MiB free as its checks began, where they need 104 MiB.\n";
    in_each_shell("too-little", |tester| {
        for options in [&[][..], &["--headless"]] {
            let status = if options.is_empty() { 0 } else { 1 };
            tester.has_qemu(&record(&stopped), "gtk");
            let ended = tester.starts(options);
            assert_eq!(ended.status, Some(status), "{}", ended.said);
            assert!(ended.said.ends_with(&format!("\n{rows}")), "{}", ended.said);
            assert!(!ended.said.contains("Did it end"), "{}", ended.said);
            tester.has_qemu(&record(&["a: first", early]), "gtk");
            let ended = tester.starts(options);
            let unfinished = format!("\nIt ended before The System had finished.\n{UNFINISHED}");
            assert!(ended.said.ends_with(&unfinished), "{}", ended.said);
        }
        let script = tester.folder().join("start.sh");
        let manifest = tester.folder().join("MANIFEST.txt");
        let good = fs::read(&script).expect("the script");
        let listed = fs::read_to_string(&manifest).expect("the manifest");
        let text = String::from_utf8(good.clone()).unwrap();
        // The memory's line, in exactly one place (TASKS item 338).
        assert_eq!(
            text.matches("    -m 512M \\\n").count(),
            1,
            "the script's memory"
        );
        let less = text.replace("    -m 512M \\\n", "    -m 96M \\\n");
        let relisted = listed.replace(&manifest::sha256(&good), &manifest::sha256(less.as_bytes()));
        assert_ne!(relisted, listed, "the script's line in the manifest");
        write(&script, less.as_bytes(), 0o755);
        fs::write(&manifest, &relisted).expect("the manifest");
        tester.has_qemu(&record(&stopped), "gtk");
        let ended = tester.starts(&["--headless"]);
        let given = "It was started with 96 MiB. The start file gives it 512 MiB: start it again from the start file, unchanged.\n";
        assert!(
            ended.said.ends_with(&format!("\n{rows}{given}")),
            "{}",
            ended.said
        );
        let words = tester.given();
        assert_eq!(value(&words, "-m", ""), "96M", "{words:?}");
        write(&script, &good, 0o755);
        fs::write(&manifest, listed).expect("the manifest");
    });
}

/// What a program in QEMU's place does as a kernel that writes `lines` and then halts, as the system does where it
/// stops early: it goes on running, as QEMU does (TASKS item 338). Its number is in `pid`.
fn halts_after(lines: &[&str], pid: &Path) -> String {
    let words: String = lines.iter().map(|line| format!(" '{line}'")).collect();
    format!(
        "printf '%s\\r\\n'{words} >intuence-log.txt; echo $$ >'{}'; exec sleep 600",
        pid.display()
    )
}

/// Runs `test` in each shell, and each of them at once.
fn in_each_shell_at_once(name: &str, test: impl Fn(&Tester) + Sync) {
    std::thread::scope(|scope| {
        for shell in shells() {
            let test = &test;
            scope.spawn(move || test(&Tester::new(name, shell)));
        }
    });
}

/// The system's line that refuses a processor below its baseline, as the kernel writes it.
const BELOW: &str = "intuence-kernel: this CPU is below the x86-64-v3 baseline Intuence Operating System requires (CLAUDE.md \u{a7}14); missing: AVX2 FMA: CPU baseline failed";
/// Its rows, before the ones for the processor it was given.
const BELOW_ROWS: &str = "\
It ended before The System had finished. Its record, intuence-log.txt,
says the processor it was given lacks what The System needs: AVX2 FMA.
";
/// A memory map that the system could not use, as the kernel writes it.
const NO_REGION: &str =
    "intuence-kernel: no usable region can hold the 1234-page frame bitmap and table pool";
/// The rows of a start that ended on a line of [`Stops::unusable`], with this QEMU's `version`.
fn unusable_rows(version: &str) -> String {
    format!(
        "It ended before The System had finished: it could not use what its loader\n\
         handed it. Its record, intuence-log.txt, says:\n\
         \x20 no usable region can hold the 1234-page frame bitmap and table pool\n\
         Please keep intuence-log.txt and report it, with your QEMU's version, {version}. START-HERE.txt says how.\n"
    )
}
/// The rows that a fault of the system's own brings, around what it said.
fn fault_rows(said: &str) -> String {
    format!(
        "It ended before The System had finished: it stopped on an error in its own\n\
         code. Its record, intuence-log.txt, says:\n\
         \x20 {said}\n\
         Please keep intuence-log.txt and report it. START-HERE.txt says how.\n"
    )
}

/// TASKS item 338: a start without a window ends by itself a few seconds after a line after which neither the system
/// nor its loader goes on, though QEMU goes on running, and says why: each of the lines, with the rows it brings. The
/// loader's is followed by the firmware's own lines, one a second, as a firmware goes on.
#[test]
fn a_start_without_a_window_ends_by_itself_where_the_system_stops_and_says_why() {
    let refused = "intuence-kernel: boot refused: kernel heap, TLB shootdown failed; the kernel stops rather than run without them (ADR-0013)";
    let memory = format!("{TOO_LITTLE}79 MiB free as the checks began, and they need 104 MiB");
    let timer = "intuence-kernel: boot refused: APIC timer failed; the kernel stops rather than run without it (ADR-0013)";
    let breakpoint =
        "intuence-kernel: exception 3 (#BP breakpoint) at rip image +0x1f20, error code 0x0";
    let page_fault =
        "intuence-kernel: exception 14 (#PF page fault) at rip image +0x2000, error code 0x2";
    let cases: Vec<(&str, Vec<&str>, String)> = vec![
        (
            "below",
            vec!["a: first", BELOW],
            format!("{BELOW_ROWS}It was given QEMU's software processor, which should have all that The System\nneeds. Please keep intuence-log.txt and report it, with your QEMU's version, 9.0.4.\nSTART-HERE.txt says how.\n"),
        ),
        (
            "refused",
            vec!["a: first", refused],
            "It ended before The System had finished. Its record, intuence-log.txt,\nsays what failed that it cannot go on without: kernel heap, TLB shootdown. So it stopped.\nPlease keep intuence-log.txt and report it. START-HERE.txt says how.\n".into(),
        ),
        (
            "memory",
            vec!["a: first", "intuence-kernel: boot refused: memory objects failed; the kernel stops rather than run without it (ADR-0013)", memory.as_str()],
            "It ended before The System had finished. Its record, intuence-log.txt,\nsays it had too little memory: 79 MiB free as its checks began, where they need 104 MiB.\n".into(),
        ),
        (
            "timer",
            vec!["a: first", REFUSED[0], timer],
            REFUSED_ROWS.into(),
        ),
        (
            "panic",
            vec![
                "a: first",
                "intuence-kernel: panic: panicked at framekernel/src/x.rs:10:5:",
                "index out of bounds: the len is 3 but the index is 7",
                "intuence-kernel: backtrace: image +0x1f20, image +0x2000",
            ],
            fault_rows("panic: index out of bounds: the len is 3 but the index is 7 (at framekern..."),
        ),
        (
            "exception",
            vec![
                breakpoint,
                "intuence-kernel: breakpoint handled; resuming",
                page_fault,
                "intuence-kernel: rsp image +0x3000 rflags 0x2 cs 0x8 rax 0 rbx 0 rcx 0 rdx 0",
            ],
            fault_rows("exception 14 (#PF page fault) at rip image +0x2000, error code 0x2"),
        ),
        ("unusable", vec!["a: first", NO_REGION], unusable_rows("9.0.4")),
        (
            "loader-panic",
            vec![
                "intuence-boot: firmware",
                "intuence-boot: panic: panicked at boot/uefi/src/main.rs:1:2:",
                "boom",
            ],
            "It ended before The System had started: its loader stopped on an error in its own\ncode. Its record, intuence-log.txt, says:\n  panic: boom (at boot/uefi/src/main.rs:1:2)\nPlease keep intuence-log.txt and report it. START-HERE.txt says how.\n".into(),
        ),
    ];
    in_each_shell_at_once("stops", |tester| {
        std::thread::scope(|scope| {
            for (name, lines, rows) in &cases {
                scope.spawn(move || {
                    let tester = Tester::new(&format!("stop-{name}"), tester.shell);
                    tester.has_qemu(&halts_after(lines, &tester.pid()), "none");
                    let ended = tester
                        .ends_by_itself(&["--headless", "--software"], Duration::from_secs(20));
                    assert_eq!(ended.status, Some(1), "{name}: {}", ended.said);
                    assert!(
                        ended.said.ends_with(&format!("\n{rows}")),
                        "{name}: {}",
                        ended.said
                    );
                    assert!(!ended.said.contains("checked itself"), "{}", ended.said);
                });
            }
            // The loader refused the kernel, and the firmware goes on, writing a line a second.
            scope.spawn(move || {
                let tester = Tester::new("stop-rejected", tester.shell);
                let pid = tester.pid();
                tester.has_qemu(
                    &format!(
                        "printf 'intuence-boot: kernel rejected: bad signature\\r\\n' >intuence-log.txt; echo $$ >'{}'; while :; do printf 'BdsDxe: failed to start Boot0001\\r\\n' >>intuence-log.txt; sleep 1; done",
                        pid.display()
                    ),
                    "none",
                );
                let ended = tester.ends_by_itself(&["--headless", "--software"], Duration::from_secs(20));
                assert_eq!(ended.status, Some(1), "{}", ended.said);
                let rows = "\nIt ended before The System had started: its loader refused the kernel\nit was given. Unpack the ZIP file again.\nIf it ends so again, please report it. START-HERE.txt says how.\n";
                assert!(ended.said.ends_with(rows), "{}", ended.said);
            });
        });
    });
}

/// The Founder session's condition 4, as it ruled: a fault's row has its words and then its place, from the line
/// after it unless that line is the system's or the loader's own, on one row of ASCII cut to 76 characters with
/// "...". A long place, long words, words of two lines, and no words at all.
#[test]
fn a_fault_s_row_is_its_words_and_then_its_place_on_one_row() {
    let place = "panicked at framekernel/src/x.rs:10:5:";
    let long_place = "panicked at framekernel/src/a/very/long/path/that/goes/on/and/on/to/a/deep/file.rs:1234:56:";
    let cases: [(&str, &[&str], &str); 5] = [
        (
            "long-place",
            &[long_place, "short words"],
            "panic: short words (at framekernel/src/a/very/long/path/that/goes/on/and/...",
        ),
        (
            "long-words",
            &[
                place,
                "a very long message that keeps going and going well past the end of a row of seventy-six",
            ],
            "panic: a very long message that keeps going and going well past the end o...",
        ),
        (
            "two-lines",
            &[place, "first line of two", "second line of two"],
            "panic: first line of two (at framekernel/src/x.rs:10:5)",
        ),
        (
            "no-words",
            &[place],
            "panic: panicked at framekernel/src/x.rs:10:5",
        ),
        (
            "own-line-next",
            &[place, "intuence-kernel: backtrace: image +0x1f20"],
            "panic: panicked at framekernel/src/x.rs:10:5",
        ),
    ];
    in_each_shell_at_once("faults", |tester| {
        std::thread::scope(|scope| {
            for (name, said, row) in &cases {
                scope.spawn(move || {
                    let tester = Tester::new(&format!("fault-{name}"), tester.shell);
                    let mut lines = vec!["a: first".to_string()];
                    lines.push(format!("intuence-kernel: panic: {}", said[0]));
                    lines.extend(said[1..].iter().map(|line| (*line).to_string()));
                    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
                    tester.has_qemu(&halts_after(&lines, &tester.pid()), "none");
                    let ended = tester
                        .ends_by_itself(&["--headless", "--software"], Duration::from_secs(20));
                    assert!(
                        ended.said.ends_with(&format!("\n{}", fault_rows(row))),
                        "{name}: {}",
                        ended.said
                    );
                    assert!(row.is_ascii() && row.len() <= FAULT_WIDTH, "{row}");
                    assert_eq!(row.len() == FAULT_WIDTH, row.ends_with("..."), "{row}");
                });
            }
        });
    });
}

/// A start without a window whose record has not grown for the start file's bound is stuck, and ends by itself with
/// its rows. One whose record grows more often than that goes on to its result. The bound is made 3 seconds here.
#[test]
fn a_start_whose_record_stays_the_same_ends_by_itself() {
    in_each_shell_at_once("quiet", |tester| {
        tester.script_says_once("[ $quiet -lt 120 ]", "[ $quiet -lt 3 ]");
        tester.has_qemu(&halts_after(&["a: first"], &tester.pid()), "none");
        let ended = tester.ends_by_itself(&["--headless", "--software"], Duration::from_secs(20));
        assert_eq!(ended.status, Some(1), "{}", ended.said);
        let rows = "\nIt ended before The System had finished: nothing new came in its record,\nintuence-log.txt, for 2 minutes, so the start file ended it. Please keep intuence-log.txt,\nwhich says how far it came, and try again: each start is a new one.\nIf it happens again, please report it. START-HERE.txt says how.\n";
        assert!(ended.said.ends_with(rows), "{}", ended.said);
        // A line every 2 seconds, for 8, and then the result.
        let pid = tester.pid();
        tester.has_qemu(
            &format!(
                ": >intuence-log.txt; echo $$ >'{}'; for line in 1 2 3 4; do printf 'a: %s\\r\\n' $line >>intuence-log.txt; sleep 2; done; printf 'kernel: verdict: degraded: 8 of 9 proofs passed; failed: speculation controls\\r\\nkernel: RESULT: 8 of 9 checks passed. 1 FAILED, as expected here.\\r\\nkernel: the end\\r\\n' >>intuence-log.txt; exec sleep 600",
                pid.display()
            ),
            "none",
        );
        let ended = tester.ends_by_itself(&["--headless", "--software"], Duration::from_secs(30));
        assert_eq!(ended.status, Some(0), "{}", ended.said);
        assert!(ended.said.contains(ITS_RESULT), "{}", ended.said);
    });
}

/// The frame allocator's normal line begins as its two refusals do, and ends no start (the Founder session's
/// condition on TASKS item 338's stop lines).
#[test]
fn the_frame_allocator_s_normal_line_ends_no_start() {
    in_each_shell_at_once("frames", |tester| {
        let pid = tester.pid();
        tester.has_qemu(
            &format!(
                "printf 'a: first\\r\\nintuence-kernel: frame allocator: 61204 free frames (239 MiB), bitmap of 1 pages at 0x1000\\r\\n' >intuence-log.txt; echo $$ >'{}'; sleep 6; printf 'kernel: verdict: degraded: 8 of 9 proofs passed; failed: speculation controls\\r\\nkernel: RESULT: 8 of 9 checks passed. 1 FAILED, as expected here.\\r\\nkernel: the end\\r\\n' >>intuence-log.txt; exec sleep 600",
                pid.display()
            ),
            "none",
        );
        let ended = tester.ends_by_itself(&["--headless", "--software"], Duration::from_secs(30));
        assert_eq!(ended.status, Some(0), "{}", ended.said);
        assert!(ended.said.contains(ITS_RESULT), "{}", ended.said);
    });
}

/// QEMU's version in a row is the person's own QEMU's (the Founder session's condition 2): two QEMUs that say other
/// versions, each in its row. Where the start file gives other memory than it came with, the memory map's row says
/// so, as TASKS item 264's does.
#[test]
fn a_row_has_this_qemu_s_version_and_the_memory_the_start_file_gave() {
    in_each_shell_at_once("versions", |tester| {
        for version in ["9.0.4", "10.2.1"] {
            for (lines, rows) in [
                (
                    [BELOW],
                    format!(
                        "{BELOW_ROWS}It was given QEMU's software processor, which should have all that The System\nneeds. Please keep intuence-log.txt and report it, with your QEMU's version, {version}.\nSTART-HERE.txt says how.\n"
                    ),
                ),
                ([NO_REGION], unusable_rows(version)),
            ] {
                tester.has_qemu_of(version, &halts_after(&lines, &tester.pid()), "none");
                let ended =
                    tester.ends_by_itself(&["--headless", "--software"], Duration::from_secs(20));
                assert!(
                    ended.said.ends_with(&format!("\n{rows}")),
                    "{version}: {}",
                    ended.said
                );
            }
        }
        tester.script_says_once("    -m 512M \\\n", "    -m 96M \\\n");
        tester.has_qemu(&halts_after(&[NO_REGION], &tester.pid()), "none");
        let ended = tester.ends_by_itself(&["--headless", "--software"], Duration::from_secs(20));
        let given = "It was started with 96 MiB. The start file gives it 512 MiB: start it again from the start file, unchanged.\n";
        assert!(
            ended
                .said
                .ends_with(&format!("\n{}{given}", unusable_rows("9.0.4"))),
            "{}",
            ended.said
        );
    });
}

/// Under KVM the processor's rows say to start it again with QEMU's software processor.
#[test]
fn a_processor_below_the_baseline_under_kvm_is_told_to_try_the_software_one() {
    in_each_shell_at_once("below-kvm", |tester| {
        tester.is_a_linux_pc().lends_its_processor();
        tester.has_qemu(&halts_after(&[BELOW], &tester.pid()), "none");
        let ended = tester.ends_by_itself(&["--headless"], Duration::from_secs(20));
        assert!(
            ended
                .said
                .contains("Processor: this computer's own, through KVM."),
            "{}",
            ended.said
        );
        let rows = format!(
            "\n{BELOW_ROWS}That is your computer's own processor, through KVM. Start it again as before, with --software\nafter start.sh. If that ends so too, please keep intuence-log.txt and report it. START-HERE.txt says how.\n"
        );
        assert!(ended.said.ends_with(&rows), "{}", ended.said);
    });
}

/// In a window, the start file never ends the machine, whatever its record says (TASKS item 338, the window's
/// lifecycle as it was). Once the person closes the window, the same rows come as without one.
#[test]
fn a_start_in_a_window_is_never_ended_by_the_start_file() {
    in_each_shell_at_once("window-unended", |tester| {
        let pid = tester.pid();
        // A machine that the person closes: QEMU then ends as it does when its window is closed.
        let lines: String = ["a: first", BELOW]
            .iter()
            .map(|line| format!(" '{line}'"))
            .collect();
        tester.has_qemu(
            &format!(
                "printf '%s\\r\\n'{lines} >intuence-log.txt; echo $$ >'{}'; trap 'exit 0' TERM; while :; do sleep 1; done",
                pid.display()
            ),
            "gtk",
        );
        let said = tester.root.join("said");
        let file = fs::File::create(&said).expect("a file");
        let mut start = tester
            .command(&["--software"])
            .stdout(file.try_clone().expect("a file"))
            .stderr(file)
            .spawn()
            .expect("a shell");
        wait_for("the machine's start", || {
            fs::read_to_string(&pid).is_ok_and(|pid| pid.ends_with('\n'))
        });
        std::thread::sleep(Duration::from_secs(8));
        let machine = fs::read_to_string(&pid).expect("its number");
        assert!(
            signal("-0", machine.trim()),
            "the start file ended a window's machine"
        );
        assert!(
            start.try_wait().expect("its state").is_none(),
            "the start file ended"
        );
        assert!(signal("-TERM", machine.trim()));
        let status = start.wait().expect("its end");
        let said = fs::read_to_string(&said).expect("its words");
        assert_eq!(status.code(), Some(0), "{said}");
        let rows = "It was given QEMU's software processor, which should have all that The System\nneeds. Please keep intuence-log.txt and report it, with your QEMU's version, 9.0.4.\nSTART-HERE.txt says how.\n";
        assert!(said.ends_with(&format!("\n{BELOW_ROWS}{rows}")), "{said}");
    });
}

/// Ctrl+C in a start without a window, as in a full screen: "Stopped.", and then the reason if the record has one,
/// with 130 (TASKS item 338).
#[test]
fn ctrl_c_without_a_window_says_why_if_the_record_does() {
    let memory = format!("{TOO_LITTLE}79 MiB free as the checks began, and they need 104 MiB");
    in_each_shell_at_once("ctrl-c", |tester| {
        for (lines, rows) in [
            (
                vec!["a: first", memory.as_str()],
                "\nStopped.\nIt ended before The System had finished. Its record, intuence-log.txt,\nsays it had too little memory: 79 MiB free as its checks began, where they need 104 MiB.\n",
            ),
            (
                vec!["a: first"],
                "\nStopped.\nIt had not finished. Its record, intuence-log.txt, says how far it came.\n",
            ),
        ] {
            let _ = fs::remove_file(tester.pid());
            tester.has_qemu(&halts_after(&lines, &tester.pid()), "none");
            let running = tester
                .command(&["--headless", "--software"])
                .stdout(Stdio::piped())
                .spawn()
                .expect("a shell");
            wait_for("the machine's start", || {
                fs::read_to_string(tester.pid()).is_ok_and(|pid| pid.ends_with('\n'))
            });
            assert!(signal("-TERM", &running.id().to_string()));
            let ended = Ended::new(&running.wait_with_output().expect("its end"));
            assert_eq!(ended.status, Some(130), "{}", ended.said);
            assert!(ended.said.ends_with(rows), "{}", ended.said);
            assert!(!tester.machine_runs(), "the machine was left running");
        }
    });
}
