//! `cargo xtask package`: the package a tester downloads (TASKS item 253), built from the commit
//! that is checked out.
//!
//! The library `alpha_package` says what is in it. This file builds the loader and the alpha's
//! kernel, signs the kernel, reads the files and writes the ZIP below `target/package`. It uploads
//! nothing and gives the file to nobody: publishing is the owner's word alone.
//! `cargo xtask package-test` starts the package as a tester would (`package_test`).
//!
//! **The same bytes from every host.** The loader and the kernel are (`reproducible`). The kernel's
//! signature normally is not, because ML-DSA signs with fresh randomness. Here it signs with fixed
//! bytes in their place ([`FixedHedge`]). That weakens nothing: the key is the test key, whose
//! private half anyone can derive (`TEST_KEY_TRUSTED`).

use std::fs;
use std::path::{Path, PathBuf};

use alpha_package::contents::{self, Parts, RUN_FOLDER};
use alpha_package::download::{self, Published};
use alpha_package::launcher::{Stops, Texts};
use alpha_package::manifest::{self, Identity};
use alpha_package::notices::{NOTICES, Notice};
use alpha_package::zip::Entry;

use crate::settings::Settings;
use crate::{
    BOOT_VERDICT, EXCEPTION_NAMED, HALT_LINE, LATE_TIMER, LOADER_PREFIX, Loader, Result,
    STOP_BASELINE, STOP_EXCEPTION, STOP_LOADER_PANIC, STOP_PANIC, STOP_REFUSED, STOP_REJECTED,
    STOP_UNUSABLE, TEST_KEY_TRUSTED, TIMER_WRONG, alpha, disk, documents, lay_out_boot_partition,
    read_file, repo_root, sign_kernel, system, target_dir, test_keys, toolchain, write_atomically,
};

/// The name of the system in the package's file name and manifest.
const PRODUCT: &str = intuence_version::PUBLIC_NAME;

/// `cargo xtask package`: [`build`].
pub(crate) fn run() -> Result {
    build().map(|_| ())
}

/// A package that was built.
pub(crate) struct Package {
    /// The ZIP file.
    pub(crate) path: PathBuf,
    /// Its SHA-256.
    zip: String,
    /// The folder in it.
    pub(crate) name: String,
    /// Its files, named from that folder.
    pub(crate) files: Vec<Entry>,
}

impl Package {
    /// The package as it would be published at `address`.
    pub(crate) fn published(&self, address: String) -> Result<Published> {
        let list = self.files.iter().find(|file| file.name == manifest::NAME);
        Ok(Published {
            address,
            name: self.name.clone(),
            zip: self.zip.clone(),
            manifest: manifest::sha256(&list.ok_or("package: it has no list")?.bytes),
        })
    }

    /// Whether `folder` holds this package's files, as they were put in and nothing else, but for what is in
    /// the folder [`RUN_FOLDER`] and for `records`.
    pub(crate) fn is_in(&self, folder: &Path, records: &[&str]) -> Result {
        let mut found = files_below(folder)?;
        found.retain(|file| {
            !file.name.starts_with(&format!("{RUN_FOLDER}/"))
                && !records.contains(&file.name.as_str())
        });
        let mut names: Vec<&str> = self.files.iter().map(|file| file.name.as_str()).collect();
        names.sort_unstable();
        let shown: Vec<&str> = found.iter().map(|file| file.name.as_str()).collect();
        if shown != names {
            return Err(format!(
                "package-test: the folder has {shown:?}, and the package {names:?}"
            ));
        }
        for file in &self.files {
            let path = folder.join(&file.name);
            if read_file(&path)? != file.bytes {
                return Err(format!("package-test: {} has changed", file.name));
            }
            if system::executable(&path)?.is_some_and(|may| may != file.executable) {
                return Err(format!(
                    "package-test: {} {} be executable",
                    file.name,
                    if file.executable { "must" } else { "must not" }
                ));
            }
        }
        Ok(())
    }
}

/// What the package's start files say of this build.
pub(crate) fn texts() -> Texts {
    Texts {
        name: PRODUCT.into(),
        version: format!(
            "{}, build {}",
            intuence_version::VERSION,
            intuence_version::BUILD
        ),
        // The ones the first page has, so that the two cannot differ.
        limits: framekernel::alpha_page::limits()
            .map(String::from)
            .collect(),
        result: framekernel::alpha_page::RECORDED.into(),
        passed: format!(
            "all {} checks passed.",
            framekernel::bootproof::Proof::ALL.len()
        ),
        expected: framekernel::alpha_page::EXPECTED.into(),
        parts: framekernel::alpha_page::RECORDED_PARTS.into(),
        verdict: BOOT_VERDICT.into(),
        last_line: HALT_LINE.into(),
        late: LATE_TIMER.into(),
        timer_wrong: TIMER_WRONG.into(),
        too_little: framekernel::bootproof::TOO_LITTLE_MEMORY.into(),
        unmeasured: framekernel::alpha_page::RECORDED_UNMEASURED.into(),
        unmeasured_text: framekernel::alpha_page::UNMEASURED_TEXT
            .lines()
            .map(String::from)
            .collect(),
        stops: STOPS,
    }
}

/// The lines after which the alpha's kernel or its loader never goes on, as every boot fails on them (TASKS item 338).
pub(crate) const STOPS: Stops = Stops {
    refused: STOP_REFUSED,
    baseline: STOP_BASELINE,
    panic: STOP_PANIC,
    exception: STOP_EXCEPTION,
    exception_named: EXCEPTION_NAMED,
    unusable: &STOP_UNUSABLE,
    rejected: STOP_REJECTED,
    loader_panic: STOP_LOADER_PANIC,
    kernel_prefix: framekernel::report::PREFIX,
    loader_prefix: LOADER_PREFIX,
};

/// Builds the package of the commit that is checked out, and prints its SHA-256 last.
pub(crate) fn build() -> Result<Package> {
    let root = repo_root();
    let commit = commit(&root)?;
    let toolchain = toolchain::toolchain()?;
    for notice in NOTICES {
        check_notice(notice, &toolchain.sysroot)?;
    }
    let parts = Parts {
        identity: Identity {
            release: format!(
                "{PRODUCT} {}, build {}, a development snapshot that is not for publication",
                intuence_version::VERSION,
                intuence_version::BUILD
            ),
            commit: commit.clone(),
            compiler: format!("rustc {}, commit {}", toolchain.krn.rustc, toolchain.commit),
        },
        texts: texts(),
        boot: boot_partition()?,
        test_disk: disk::image_with(disk::Variant::Marked),
        // The one file the kernel asks for, and not the folder: nothing uncommitted comes along.
        network: vec![file(
            "initramfs.tar",
            &root
                .join("framekernel")
                .join("assets")
                .join("initramfs.tar"),
        )?],
        licences: ["LICENSE-MIT", "LICENSE-APACHE"]
            .iter()
            .map(|name| file(name, &root.join(name)))
            .collect::<Result<_>>()?,
    };
    let name = contents::name(PRODUCT, intuence_version::VERSION, &commit);
    let zip = contents::write(&parts, &name).map_err(|e| e.to_string())?;
    let path = target_dir().join("package").join(format!("{name}.zip"));
    write_atomically(&path, &zip)?;
    let package = Package {
        path,
        zip: manifest::sha256(&zip),
        name,
        files: contents::files(&parts),
    };
    // For the page that publishes it, which is the owner's word alone: it has no address yet.
    let published = package.published(download::NO_ADDRESS.into())?;
    let lines = package.path.with_extension("lines.txt");
    write_atomically(&lines, published.text().as_bytes())?;
    println!(
        "xtask: package: the lines for its page: {}",
        lines.display()
    );
    println!(
        "xtask: package: {}'s SHA-256 {}",
        manifest::NAME,
        published.manifest
    );
    println!(
        "xtask: package: {} ({} bytes)",
        package.path.display(),
        zip.len()
    );
    println!("xtask: package: SHA-256 {}", package.zip);
    Ok(package)
}

/// The commit that is checked out. A package names the source it came from, so a tree whose
/// tracked files differ from that commit makes none, and neither does a copy that is no checkout.
fn commit(root: &Path) -> Result<String> {
    let said = |args: &[&str]| {
        documents::git(root, args)
            .and_then(|out| String::from_utf8(out).ok())
            .map(|text| text.trim().to_string())
            .ok_or_else(|| format!("package: `git {}` failed", args.join(" ")))
    };
    let changed = said(&["status", "--porcelain", "--untracked-files=no"])?;
    if !changed.is_empty() {
        return Err(format!(
            "package: these files differ from the commit that the package would name:\n{changed}"
        ));
    }
    said(&["rev-parse", "HEAD"])
}

/// That the notice in the package is the one the installed toolchain has.
fn check_notice(notice: &Notice, sysroot: &Path) -> Result {
    let theirs = sysroot.join(notice.source);
    if read_file(&theirs)? == notice.text.as_bytes() {
        return Ok(());
    }
    Err(format!(
        "package: the notice for {} is not the toolchain's {}: read what changed, then copy it",
        notice.subject,
        theirs.display()
    ))
}

/// The boot partition's files: the loader that starts signed kernels alone, and the kernel that
/// shows its pages to a person (`alpha`).
fn boot_partition() -> Result<Vec<Entry>> {
    // The check that the loader trusts the test key, as every boot test makes it.
    test_keys()?;
    let key = vnbf_pack::HostKey::from_test_seed(TEST_KEY_TRUSTED, Box::new(FixedHedge));
    let kernel = sign_kernel(&alpha::build_unsigned()?, &key, "KERNEL.package.VNBF")?;
    let esp = target_dir().join("package").join("boot");
    // The machine's shape does not matter here: only the boot tests' planted tables do.
    lay_out_boot_partition(&esp, &kernel, Loader::Verifying, &Settings::default())?;
    files_below(&esp)
}

/// Fixed bytes where ML-DSA signs with random ones (FIPS 204's `rnd`). For the test key alone.
struct FixedHedge;

impl vnbf_pack::Random for FixedHedge {
    fn fill(&mut self, out: &mut [u8]) -> std::result::Result<(), vnbf_pack::RandomError> {
        out.fill(0xA5);
        Ok(())
    }
}

fn file(name: &str, path: &Path) -> Result<Entry> {
    Ok(Entry {
        name: name.into(),
        bytes: read_file(path)?,
        executable: false,
    })
}

/// Every file below `folder`, by its name from there, in the names' order. Anything that is
/// neither a file nor a folder is refused: a link would put another file's bytes in the package.
pub(crate) fn files_below(folder: &Path) -> Result<Vec<Entry>> {
    let mut files = Vec::new();
    let mut folders = vec![(String::new(), PathBuf::from(folder))];
    while let Some((before, folder)) = folders.pop() {
        let unreadable = |e: std::io::Error| format!("{}: {e}", folder.display());
        for item in fs::read_dir(&folder).map_err(unreadable)? {
            let item = item.map_err(unreadable)?;
            let path = item.path();
            let kind = item.file_type().map_err(unreadable)?;
            let name = item
                .file_name()
                .into_string()
                .map_err(|_| format!("package: a name that is not text: {}", path.display()))?;
            if kind.is_dir() {
                folders.push((format!("{before}{name}/"), path));
            } else if kind.is_file() {
                files.push(file(&format!("{before}{name}"), &path)?);
            } else {
                return Err(format!(
                    "package: not a file or a folder: {}",
                    path.display()
                ));
            }
        }
    }
    files.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The kernel's image may hold these crates beside first-party ones (`image`), so these are
    /// the ones whose notices the package must have.
    #[test]
    fn the_notices_are_for_the_crates_the_image_may_hold() {
        assert_eq!(
            alpha_package::notices::COVERED,
            crate::image::PREBUILT_CRATES
        );
    }

    /// A folder of its own for one test, removed with it.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Folder {
            let path = std::env::temp_dir().join(format!("{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("a folder to test in");
            Folder(path)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn the_files_below_a_folder_are_in_the_order_of_their_names() {
        let folder = Folder::new("xtask-package-order");
        for name in ["b", "a/z", "a/b/c", "a-b"] {
            let path = folder.0.join(name);
            fs::create_dir_all(path.parent().expect("a parent")).expect("a folder");
            fs::write(path, name).expect("a file");
        }
        let files = files_below(&folder.0).expect("readable");
        let names: Vec<&str> = files.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["a-b", "a/b/c", "a/z", "b"]);
        assert!(
            files
                .iter()
                .all(|f| f.bytes == f.name.as_bytes() && !f.executable)
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_link_below_the_folder_is_refused() {
        let folder = Folder::new("xtask-package-link");
        std::os::unix::fs::symlink("/etc/hosts", folder.0.join("hosts")).expect("a link");
        let error = files_below(&folder.0).expect_err("a link names a file outside");
        assert!(
            error.starts_with("package: not a file or a folder: "),
            "{error}"
        );
    }

    #[test]
    fn a_notice_that_is_not_the_toolchain_s_is_refused() {
        let sysroot = &toolchain::toolchain()
            .expect("the pinned toolchain")
            .sysroot;
        for notice in NOTICES {
            assert_eq!(check_notice(notice, sysroot), Ok(()));
            let other = Notice {
                text: "another text",
                ..*notice
            };
            assert!(check_notice(&other, sysroot).is_err());
        }
    }

    /// The text of the repository's file `path`.
    fn source(path: &str) -> String {
        fs::read_to_string(crate::repo_root().join(path)).expect(path)
    }

    /// `pieces` as one line is written: `{PREFIX}` is the kernel's prefix, and every other placeholder is left out.
    fn written(pieces: &[&str]) -> String {
        let mut line = String::new();
        for piece in pieces {
            let mut rest = piece.replace("{PREFIX}", framekernel::report::PREFIX);
            while let Some(open) = rest.find('{') {
                let close = rest[open..].find('}').expect("a closed placeholder") + open;
                rest.replace_range(open..=close, "");
            }
            line.push_str(&rest);
        }
        line
    }

    /// TASKS item 338: each line that the start files look for is in the line that the kernel or its loader writes.
    /// Each piece of that line is in the file that writes it, as it is written there, so a change of words in the
    /// kernel or the loader fails here, and not at a tester's start. The frame allocator's two lines are held by
    /// [`every_refusal_of_the_frame_allocator_is_a_stop_line`].
    #[test]
    fn the_stop_lines_are_the_ones_written() {
        let written_in: [(&str, &str, &[&str]); 11] = [
            (
                STOP_REFUSED,
                "framekernel/src/bootproof.rs",
                &["{PREFIX}boot refused: "],
            ),
            (
                STOP_BASELINE,
                "framekernel/src/kernel.rs",
                &["\": CPU baseline failed\""],
            ),
            (
                STOP_PANIC,
                "framekernel/src/report.rs",
                &["\"intuence-kernel: panic: \""],
            ),
            (
                STOP_EXCEPTION,
                "framekernel/src/console.rs",
                &["\"intuence-kernel: rsp {} rflags"],
            ),
            (
                EXCEPTION_NAMED,
                "framekernel/src/console.rs",
                &["\"intuence-kernel: exception {} ({}) at rip"],
            ),
            (
                STOP_UNUSABLE[0],
                "framekernel/frame/src/early.rs",
                &["\"intuence-kernel: the memory map needs more page tables than can be counted\""],
            ),
            (
                STOP_UNUSABLE[1],
                "framekernel/frame/src/early.rs",
                &["\"intuence-kernel: no usable region can hold the {pages}-page"],
            ),
            (
                STOP_UNUSABLE[4],
                "framekernel/src/report.rs",
                &["\"intuence-kernel: invalid boot info: \""],
            ),
            (
                STOP_REJECTED,
                "boot/uefi/src/main.rs",
                &[
                    "\"intuence-boot: {args}\"",
                    "format_args!(\"kernel rejected: {e}\")",
                ],
            ),
            (
                STOP_LOADER_PANIC,
                "boot/uefi/src/main.rs",
                &["intuence-boot: panic: {info}\""],
            ),
            (
                LOADER_PREFIX,
                "boot/uefi/src/main.rs",
                &["\"intuence-boot: {args}\""],
            ),
        ];
        for (stop, path, pieces) in written_in {
            let text = source(path);
            for piece in pieces {
                assert!(text.contains(piece), "{path} does not have {piece}");
            }
            let trimmed: Vec<&str> = pieces
                .iter()
                .map(|piece| {
                    piece
                        .trim_start_matches("format_args!(")
                        .trim_end_matches(')')
                        .trim_matches('"')
                })
                .collect();
            let line = written(&trimmed);
            assert!(
                line.contains(stop),
                "{path} writes {line:?}, which does not have {stop:?}"
            );
        }
        // The kernel's own constants, where it has them.
        assert!(framekernel::report::PANIC.starts_with(STOP_PANIC));
        assert!(framekernel::report::INVALID_BOOT_INFO.starts_with(STOP_UNUSABLE[4]));
        assert!(source("framekernel/src/report.rs").contains("\"{PANIC}{info}\""));
        assert!(source("framekernel/src/report.rs").contains("\"{INVALID_BOOT_INFO}{err:?}\""));
    }

    /// TASKS item 338, the Founder session's condition: the frame allocator's two refusals are the stop lines, and its
    /// constructor returns no other. A new error of the allocator does not build here until it is placed below, and
    /// one that the constructor returns fails here until it has a stop line.
    #[test]
    fn every_refusal_of_the_frame_allocator_is_a_stop_line() {
        use crate::{FRAMES_BITMAP_TOO_SMALL, FRAMES_TOO_MANY_RESERVED};
        use framekernel::frames::FrameError;
        let stop = |error: FrameError| match error {
            FrameError::TooManyReserved => Some(FRAMES_TOO_MANY_RESERVED),
            FrameError::BitmapTooSmall { .. } => Some(FRAMES_BITMAP_TOO_SMALL),
            FrameError::Misaligned(_)
            | FrameError::OutOfRange(_)
            | FrameError::DoubleFree(_)
            | FrameError::EmptyRun
            | FrameError::NotAllocatable(_) => None,
        };
        let early = source("framekernel/frame/src/early.rs");
        let prefix = "\"intuence-kernel: frame allocator: {e:?}\"";
        assert_eq!(early.matches(prefix).count(), 1, "early.rs: {prefix}");
        for error in [
            FrameError::TooManyReserved,
            FrameError::BitmapTooSmall {
                needed: 2,
                provided: 1,
            },
        ] {
            let line = format!("intuence-kernel: frame allocator: {error:?}");
            let stop = stop(error).expect("a stop line");
            assert!(line.starts_with(stop), "{line}");
            assert!(STOP_UNUSABLE.contains(&stop));
        }
        // The constructor's own errors, by their names in its body.
        let frames = source("framekernel/frame/src/frames.rs");
        let body = frames
            .split("    pub fn new(")
            .nth(1)
            .and_then(|rest| rest.split("\n    pub fn ").next())
            .expect("FrameAllocator::new");
        let mut named: Vec<&str> = body
            .split("FrameError::")
            .skip(1)
            .map(|rest| {
                rest.split(|c: char| !c.is_ascii_alphanumeric())
                    .next()
                    .unwrap_or("")
            })
            .collect();
        named.sort_unstable();
        named.dedup();
        assert_eq!(named, ["BitmapTooSmall", "TooManyReserved"]);
        // Its normal line begins as the refusals do, and is neither.
        let normal = "intuence-kernel: frame allocator: 61204 free frames (239 MiB), bitmap of 1 pages at 0x1000";
        assert!(!STOPS.all().iter().any(|line| normal.contains(line)));
    }

    /// TASKS item 338, the Founder session's piece on QA's seventh report: START-HERE.txt as testers read it, filled
    /// by the package's own texts with the real name, version and limits, has no line wider than 80 characters. The
    /// check counts characters, not bytes, and refuses a line of 81. The name and the version have the title's line
    /// to themselves, and the rule is as long as the heading's longest line.
    #[test]
    fn start_here_as_the_package_fills_it_is_at_most_80_wide() {
        fn too_wide(text: &str) -> Vec<&str> {
            text.lines()
                .filter(|line| line.chars().count() > 80)
                .collect()
        }
        let files = alpha_package::launcher::write(&texts());
        let start_here = files
            .iter()
            .find(|file| file.name == "START-HERE.txt")
            .expect("START-HERE.txt");
        let text = String::from_utf8(start_here.bytes.clone()).expect("UTF-8");
        assert_eq!(too_wide(&text), Vec::<&str>::new());
        for limit in framekernel::alpha_page::limits() {
            let first = limit
                .split_whitespace()
                .take(3)
                .collect::<Vec<_>>()
                .join(" ");
            assert!(text.contains(&first), "the limit {limit:?} is not in it");
        }
        let mut lines = text.lines();
        let title = lines.next().expect("a title");
        assert_eq!(
            title,
            format!(
                "{PRODUCT} {}, build {}",
                intuence_version::VERSION,
                intuence_version::BUILD
            )
        );
        let snapshot = lines.next().expect("a second line");
        assert_eq!(snapshot, "A development snapshot, not for publication");
        let width = title.chars().count().max(snapshot.chars().count());
        assert_eq!(lines.next(), Some("=".repeat(width).as_str()));
        // The control: 80 characters pass and 81 do not, and a character of two bytes counts once.
        assert!(too_wide(&"a".repeat(80)).is_empty());
        let wide = format!("x\n{}\ny", "a".repeat(81));
        assert_eq!(too_wide(&wide), ["a".repeat(81)]);
        assert!(too_wide(&"\u{e9}".repeat(80)).is_empty());
    }

    /// TASKS item 338: every boot fails on each stop line, so no start that passes has one, and each is a word that
    /// both start files take inside quotation marks.
    #[test]
    fn every_boot_fails_on_each_stop_line() {
        let failures = crate::boot_failures();
        for line in STOPS.all() {
            assert!(failures.contains(&line), "{line}");
            assert!(
                !line.contains(['\'', '"', '%', '!', '^']) && line.is_ascii(),
                "{line}"
            );
        }
        for line in [
            STOPS.exception_named,
            STOPS.kernel_prefix,
            STOPS.loader_prefix,
        ] {
            assert!(
                !line.contains(['\'', '"', '%', '!', '^']) && line.is_ascii(),
                "{line}"
            );
        }
    }
}
