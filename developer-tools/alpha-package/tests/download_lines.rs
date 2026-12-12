//! The lines of `download`, run as a person pastes them, against a server on this computer (owner
//! item 472). The package is whole but tiny. `cargo xtask package-test` runs them for the real one.

#![cfg(unix)]

use std::fs;
use std::io::{Read as _, Write as _};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use alpha_package::contents::{self, Parts};
use alpha_package::download::{
    FOLDER, FOLDER_RIGHT, FOLDER_WRONG, NOT_UNPACKED, Published, RIGHT, System, WRONG,
};
use alpha_package::launcher::Texts;
use alpha_package::manifest::{self, Identity};
use alpha_package::zip::Entry;

/// The folder in the ZIP file.
const NAME: &str = "the-system-1.2.3-0123456789ab";

/// What a server here answers with.
#[derive(Clone)]
enum Answer {
    File(Vec<u8>),
    /// The file's length, and less than that of it.
    Half(Vec<u8>),
    NotThere,
}

/// The address of a server that answers each request with `answer`, for as long as the tests run.
fn served(answer: Answer) -> String {
    let server = TcpListener::bind("127.0.0.1:0").expect("a port of this computer");
    let address = format!(
        "http://{}/file.zip",
        server.local_addr().expect("its address")
    );
    std::thread::spawn(move || {
        for client in server.incoming() {
            let Ok(mut client) = client else { return };
            let mut request = Vec::new();
            let mut byte = [0];
            while !request.ends_with(b"\r\n\r\n") && client.read_exact(&mut byte).is_ok() {
                request.extend(byte);
            }
            let (status, length, body) = match &answer {
                Answer::File(file) => ("200 OK", file.len(), &file[..]),
                Answer::Half(file) => ("200 OK", file.len(), &file[..file.len() / 2]),
                Answer::NotThere => ("404 Not Found", 4, &b"none"[..]),
            };
            let head = format!(
                "HTTP/1.1 {status}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n"
            );
            let _ = client.write_all(head.as_bytes());
            let _ = client.write_all(body);
        }
    });
    address
}

/// A person with an empty home folder, removed with this.
struct Person {
    home: PathBuf,
    shell: &'static str,
    system: System,
}

impl Drop for Person {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.home);
    }
}

impl Person {
    /// Pastes `lines`, with the folder `at` open, and gives back what was said.
    fn pastes(&self, at: &Path, lines: &str) -> String {
        let output = Command::new(self.shell)
            .arg("-c")
            .arg(lines)
            .current_dir(at)
            .env_clear()
            .env("HOME", &self.home)
            .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
            .output()
            .expect("a shell");
        // What the programs say beside it comes first, so that the last word is the lines' own.
        String::from_utf8_lossy(&[output.stderr, output.stdout].concat()).into_owned()
    }

    /// Fetches what `published` says, and gives back what was said.
    fn fetches(&self, published: &Published) -> String {
        self.pastes(&self.home, &published.fetch(self.system))
    }

    fn unpacked(&self) -> PathBuf {
        self.home.join(FOLDER).join(NAME)
    }

    /// Nothing was unpacked, and the person is told not to start it.
    fn refused(&self, what: &str, said: &str) {
        assert!(said.trim_end().ends_with(WRONG), "{what}: {said}");
        assert!(
            !said.contains(RIGHT) && !said.contains(NOT_UNPACKED),
            "{what}: {said}"
        );
        assert!(!self.unpacked().exists(), "{what}");
    }
}

/// Each shell of this host that a person may have, with each system whose programs it has.
fn each(name: &str, test: impl Fn(&Person)) {
    static PEOPLE: AtomicUsize = AtomicUsize::new(0);
    let has = |program: &str| {
        ["/usr/bin", "/bin", "/usr/sbin", "/sbin"]
            .iter()
            .any(|folder| Path::new(folder).join(program).exists())
    };
    let mut tried = 0;
    for (system, program) in [(System::Mac, "shasum"), (System::Linux, "sha256sum")] {
        for shell in ["/bin/sh", "/bin/dash", "/bin/bash", "/bin/zsh"] {
            if !has(program) || !Path::new(shell).exists() {
                continue;
            }
            let number = PEOPLE.fetch_add(1, Ordering::Relaxed);
            let home = std::env::temp_dir().join(format!(
                "alpha-download-{name}-{}-{number}, neu",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&home);
            fs::create_dir_all(&home).expect("a home folder");
            test(&Person {
                home,
                shell,
                system,
            });
            tried += 1;
        }
    }
    assert!(tried > 0, "this host has neither shasum nor sha256sum");
}

fn files() -> Vec<Entry> {
    let file = |name: &str, bytes: &[u8]| Entry {
        name: name.into(),
        bytes: bytes.into(),
        executable: false,
    };
    contents::files(&Parts {
        identity: Identity {
            release: "The System 1.2.3, build 0".into(),
            commit: "0123456789abcdef".into(),
            compiler: "rustc 9".into(),
        },
        texts: Texts {
            name: "The System".into(),
            version: "1.2.3, build 0".into(),
            limits: vec!["Never use it.".into()],
            result: "result: ".into(),
            passed: "All passed.".into(),
            expected: "as expected.".into(),
            parts: "The parts: ".into(),
            verdict: "verdict: ".into(),
            last_line: "the end".into(),
            late: "came late".into(),
            timer_wrong: ": the timer is wrong".into(),
            too_little: "too little memory: ".into(),
            unmeasured: "not measured: ".into(),
            unmeasured_text: vec!["It was not measured.".into()],
            stops: alpha_package::launcher::Stops {
                refused: "kernel: refused",
                baseline: ": baseline failed",
                panic: "kernel: panic:",
                exception: "kernel: rsp ",
                exception_named: "kernel: exception ",
                unusable: &["kernel: no memory"],
                rejected: "boot: rejected",
                loader_panic: "boot: panic:",
                kernel_prefix: "kernel: ",
                loader_prefix: "boot: ",
            },
        },
        boot: vec![file("EFI/BOOT/BOOTX64.EFI", b"loader")],
        test_disk: b"disk".into(),
        network: vec![file("initramfs.tar", b"tar")],
        licences: vec![file("LICENSE-MIT", b"mit")],
    })
}

/// The ZIP file of `files`.
fn zip(files: &[Entry]) -> Vec<u8> {
    let below: Vec<Entry> = files
        .iter()
        .map(|file| Entry {
            name: format!("{NAME}/{}", file.name),
            ..file.clone()
        })
        .collect();
    alpha_package::zip::write(&below).expect("a ZIP file")
}

/// `files` as they are published, with the file itself from `answer`.
fn published(files: &[Entry], answer: Answer) -> Published {
    let list = files.iter().find(|file| file.name == manifest::NAME);
    Published {
        address: served(answer),
        name: NAME.into(),
        zip: manifest::sha256(&zip(files)),
        manifest: manifest::sha256(&list.expect("the list").bytes),
    }
}

/// Puts `files` in `folder`.
fn unpack(files: &[Entry], folder: &Path) {
    for file in files {
        let path = folder.join(&file.name);
        fs::create_dir_all(path.parent().expect("a folder")).expect("a folder");
        fs::write(path, &file.bytes).expect("a file");
    }
}

/// `bytes` with one bit of the byte at `at` changed.
fn changed(bytes: &[u8], at: usize) -> Vec<u8> {
    let mut bytes = bytes.to_vec();
    bytes[at] ^= 1;
    bytes
}

#[test]
fn the_published_file_is_unpacked_and_started() {
    let files = files();
    let published = published(&files, Answer::File(zip(&files)));
    each("right", |person| {
        // Twice: a person who begins again ends as before.
        for _ in 0..2 {
            let said = person.fetches(&published);
            assert!(said.trim_end().ends_with(RIGHT), "{said}");
            for file in &files {
                let there = fs::read(person.unpacked().join(&file.name)).expect(&file.name);
                assert_eq!(there, file.bytes, "{}", file.name);
            }
        }
        // All of it is in the one folder that the lines name.
        let home: Vec<_> = fs::read_dir(&person.home).unwrap().flatten().collect();
        assert_eq!(home.len(), 1);
        // The second line starts the file there, as it lies there.
        fs::write(
            person.unpacked().join("start.sh"),
            "echo \"started in $PWD\"\n",
        )
        .unwrap();
        let said = person.pastes(&person.home, &published.start(person.system));
        let there = format!("/{FOLDER}/{NAME}\n");
        assert!(
            said.starts_with("started in ") && said.ends_with(&there),
            "{said}"
        );
    });
}

#[test]
fn any_other_file_is_not_unpacked() {
    let files = files();
    let right = zip(&files);
    let last = right.len() - 1;
    let others = [
        ("the first byte", Answer::File(changed(&right, 0))),
        (
            "a byte in the middle",
            Answer::File(changed(&right, last / 2)),
        ),
        ("the last byte", Answer::File(changed(&right, last))),
        ("one byte less", Answer::File(right[..last].into())),
        ("another file", Answer::File(b"hello".into())),
        ("no byte", Answer::File(Vec::new())),
        ("half of it", Answer::Half(right.clone())),
        ("none", Answer::NotThere),
    ];
    for (what, answer) in others {
        let published = published(&files, answer);
        each("other", |person| {
            person.refused(what, &person.fetches(&published));
            // What an earlier try left is judged by the same number.
            fs::create_dir_all(person.home.join(FOLDER)).unwrap();
            fs::write(person.home.join(FOLDER).join("intuence.zip"), b"old").unwrap();
            person.refused(what, &person.fetches(&published));
        });
    }
    // The right file, and a number that differs in one figure.
    let mut wrong = published(&files, Answer::File(right));
    let figure = if wrong.zip.ends_with('0') { "1" } else { "0" };
    wrong.zip.replace_range(63.., figure);
    each("number", |person| {
        person.refused("the number", &person.fetches(&wrong));
    });
}

#[test]
fn a_computer_that_cannot_do_it_says_so() {
    let files = files();
    let published = published(&files, Answer::File(zip(&files)));
    each("without", |person| {
        // No program to fetch it with, as on some Linuxes.
        let lines = published.fetch(person.system);
        let without = lines.replace("curl ", "no-such-program ");
        person.refused("no curl", &person.pastes(&person.home, &without));
        // None to unpack it: the number was right, and nobody is told to start it.
        let without = lines.replace("unzip ", "no-such-program ");
        let said = person.pastes(&person.home, &without);
        assert!(said.contains(NOT_UNPACKED), "{said}");
        assert!(!said.contains(RIGHT) && !said.contains(WRONG), "{said}");
        // No place for the folder.
        let place = person.home.join(FOLDER);
        fs::remove_dir_all(&place).unwrap();
        fs::write(&place, b"a file of that name").unwrap();
        person.refused("no folder", &person.fetches(&published));
    });
}

#[test]
fn a_folder_is_compared_with_the_list_and_the_list_with_its_number() {
    let files = files();
    let published = published(&files, Answer::NotThere);
    let checks = |person: &Person, files: &[Entry]| {
        let folder = person.home.join("Päckchen, neu");
        let _ = fs::remove_dir_all(&folder);
        unpack(files, &folder);
        let line = published.check_folder(person.system).expect("its line");
        person.pastes(&folder, &line)
    };
    each("folder", |person| {
        let said = checks(person, &files);
        assert!(said.trim_end().ends_with(FOLDER_RIGHT), "{said}");
        assert!(!said.contains(FOLDER_WRONG), "{said}");
        // The list's first lines, which are no checksums, trouble nobody. Apple's own `sha256sum`
        // warns of them, and nobody is told to use that one.
        if person.system == System::Mac || cfg!(target_os = "linux") {
            assert!(!said.contains("WARNING"), "{said}");
        }
        for file in &files {
            assert!(said.contains(&format!("{}: OK", file.name)), "{said}");
        }
        // A file added to the folder is on no list, and the line does not look at it. What it
        // says is the same, and that says that nothing else was checked (TASKS item 269).
        let mut more = files.clone();
        more.push(Entry {
            name: "READ-THIS-FIRST.txt".into(),
            bytes: b"Something that is not the package's.\n".to_vec(),
            executable: false,
        });
        let said = checks(person, &more);
        assert!(said.trim_end().ends_with(FOLDER_RIGHT), "{said}");
        assert!(!said.contains("READ-THIS-FIRST"), "{said}");
        let wrong = |what: &str, files: &[Entry]| {
            let said = checks(person, files);
            assert!(said.contains(FOLDER_WRONG), "{what}: {said}");
            assert!(!said.contains(FOLDER_RIGHT), "{what}: {said}");
        };
        for at in 0..files.len() {
            let name = &files[at].name;
            let mut others = files.clone();
            others[at].bytes = changed(&others[at].bytes, others[at].bytes.len() / 2);
            wrong(name, &others);
            let mut fewer = files.clone();
            fewer.remove(at);
            wrong(name, &fewer);
        }
        // Another package, whole in itself: only the published number shows it.
        let mut other = files.clone();
        let start = other.iter().position(|file| file.name == "start.sh");
        let start = start.expect("start.sh");
        let before = manifest::sha256(&other[start].bytes);
        other[start].bytes = b"echo something else\n".to_vec();
        let after = manifest::sha256(&other[start].bytes);
        let list = String::from_utf8(other[0].bytes.clone()).expect("the list");
        assert!(list.contains(&before));
        other[0].bytes = list.replace(&before, &after).into_bytes();
        wrong("another package", &other);
    });
}
