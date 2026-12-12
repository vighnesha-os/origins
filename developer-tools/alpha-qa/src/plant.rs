//! Faults planted in a copy of the source, for the tests that need a file built for them (E6,
//! E7, E11, and the cases of the last page that only another machine would show).
//!
//! A plant is a few edits, each found by an anchor: a piece of the kernel's source that must
//! stand exactly once in its file, or the plant refuses by its name (C5). An edit keeps its
//! anchor and adds its lines after it, so that plants go together. They are applied only to a
//! copy made with `git archive` from a checkout with nothing uncommitted, in a new folder outside
//! every Git worktree, and never to a worktree. The copy is built there by whoever runs the tests,
//! with `cargo xtask package`; this tool builds nothing.
//!
//! `cargo xtask package` builds only a checkout whose tracked files are those of its commit, and
//! names that commit as the package's source. So the copy is made a repository of its own, inside
//! the copy, with one commit of everything in it. That commit is made under a made-up name and
//! address, at a fixed time, with the person's own Git settings and hooks shut out, so that
//! nothing of the person can enter it and the same copy has the same commit each time. It is
//! never the project's repository: it has no remote and is never pushed, and a package built from
//! it names the copy's commit, not the project's, and is never published.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::{Error, Result, error};

/// One edit of a plant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Edit {
    /// The file, from the checkout's top.
    pub file: &'static str,
    /// What must stand exactly once in it.
    pub anchor: &'static str,
    /// What takes the anchor's place: the anchor itself first, unless the plant changes it.
    pub with: &'static str,
}

/// A plant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plant {
    /// Its name on the command line.
    pub name: &'static str,
    /// The test it is for.
    pub test: &'static str,
    /// What it makes happen.
    pub what: &'static str,
    /// Its edits.
    pub edits: &'static [Edit],
}

const TALLY: &str = "framekernel/src/bootproof.rs";
const RECORD: &str = "    pub fn record(&mut self, proof: Proof, passed: bool) {\n";
const ALPHA: &str = "framekernel/src/alpha.rs";
/// At the top of `alpha::begin` since TASKS item 264, which sets it on every screen.
const HOST: &str = "    let _ = HOST.set(Host::of(cpu::cpuid));\n";
const RECORDED: &str = "    let _ = alpha_page::write_recorded(com1, tally, found, known);\n";

/// Every plant.
pub const PLANTS: &[Plant] = &[
    Plant {
        name: "fail-one",
        test: "E6",
        what: "the rasterizer's check fails, which does not stop the start",
        edits: &[Edit {
            file: TALLY,
            anchor: RECORD,
            with: concat!(
                "    pub fn record(&mut self, proof: Proof, passed: bool) {\n",
                "        let passed = passed && !matches!(proof, Proof::Raster); // QA plant fail-one\n"
            ),
        }],
    },
    Plant {
        name: "fail-seven",
        test: "E6",
        what: "seven checks fail, both examples' among them, none of which stops the start",
        edits: &[Edit {
            file: TALLY,
            anchor: RECORD,
            with: concat!(
                "    pub fn record(&mut self, proof: Proof, passed: bool) {\n",
                "        let passed = passed // QA plant fail-seven\n",
                "            && !matches!(\n",
                "                proof,\n",
                "                Proof::IsolationExample | Proof::MessagesExample | Proof::Raster | Proof::Vfs\n",
                "                    | Proof::Tcp | Proof::Sysfs | Proof::TimerQueue\n",
                "            );\n"
            ),
        }],
    },
    Plant {
        name: "fail-isolation",
        test: "E6",
        what: "the isolation example's check fails",
        edits: &[Edit {
            file: TALLY,
            anchor: RECORD,
            with: concat!(
                "    pub fn record(&mut self, proof: Proof, passed: bool) {\n",
                "        let passed = passed && !matches!(proof, Proof::IsolationExample); // QA plant fail-isolation\n"
            ),
        }],
    },
    Plant {
        name: "fail-messages",
        test: "E6",
        what: "the messages example's check fails",
        edits: &[Edit {
            file: TALLY,
            anchor: RECORD,
            with: concat!(
                "    pub fn record(&mut self, proof: Proof, passed: bool) {\n",
                "        let passed = passed && !matches!(proof, Proof::MessagesExample); // QA plant fail-messages\n"
            ),
        }],
    },
    Plant {
        name: "panic-starting",
        test: "E7",
        what: "the kernel panics while it starts, when the scheduler's fairness check ends",
        edits: &[Edit {
            file: TALLY,
            anchor: RECORD,
            with: concat!(
                "    pub fn record(&mut self, proof: Proof, passed: bool) {\n",
                "        assert!(!matches!(proof, Proof::Fairness), \"QA plant panic-starting\");\n"
            ),
        }],
    },
    Plant {
        name: "panic-page-two",
        test: "E7",
        what: "the kernel panics once page 2 is up and its result is in the record",
        edits: &[Edit {
            file: ALPHA,
            anchor: RECORDED,
            with: concat!(
                "    let _ = alpha_page::write_recorded(com1, tally, found, known);\n",
                "    panic!(\"QA plant panic-page-two\");\n"
            ),
        }],
    },
    Plant {
        name: "never-ending",
        test: "E11",
        what: "the rasterizer's check never ends",
        edits: &[Edit {
            file: TALLY,
            anchor: RECORD,
            with: concat!(
                "    pub fn record(&mut self, proof: Proof, passed: bool) {\n",
                "        if matches!(proof, Proof::Raster) {\n",
                "            // QA plant never-ending. The condition is hidden from the compiler, or it\n",
                "            // drops all that follows the check, and the package tool refuses the image.\n",
                "            while core::hint::black_box(true) {\n",
                "                core::hint::black_box(proof);\n",
                "            }\n",
                "        }\n"
            ),
        }],
    },
    Plant {
        name: "kvm",
        test: "D3",
        what: "the pages are told that KVM runs the machine, so the last page has case (b)'s words",
        edits: &[Edit {
            file: ALPHA,
            anchor: HOST,
            with: "    let _ = HOST.set(Host::Kvm); // QA plant kvm\n",
        }],
    },
    Plant {
        name: "remapped-fails",
        test: "D3",
        what: "the remapped I/O APIC's check fails",
        edits: &[Edit {
            file: TALLY,
            anchor: RECORD,
            with: concat!(
                "    pub fn record(&mut self, proof: Proof, passed: bool) {\n",
                "        let passed = passed && !matches!(proof, Proof::IoApicRemapped); // QA plant remapped-fails\n"
            ),
        }],
    },
];

/// The plant named `name`.
pub fn find(name: &str) -> Result<&'static Plant> {
    PLANTS
        .iter()
        .find(|p| p.name == name)
        .ok_or_else(|| Error(format!("no plant {name:?}. alpha-qa list names them.")))
}

/// `text` with `edit` applied: its anchor must stand there exactly once.
pub fn apply(plant: &Plant, edit: &Edit, text: &str) -> Result<String> {
    match text.matches(edit.anchor).count() {
        1 => Ok(text.replacen(edit.anchor, edit.with, 1)),
        n => error(format!(
            "plant {}: its anchor in {} is found {n} times, not once: it refuses",
            plant.name, edit.file
        )),
    }
}

/// Applies each plant of `names` to the files under `root`, one edit after another, so that two
/// plants that edit at one anchor go together. The edits are made in memory first; nothing is
/// written unless every anchor is found once.
pub fn apply_all(root: &Path, names: &[String]) -> Result<Vec<PathBuf>> {
    let plants: Vec<&Plant> = names.iter().map(|n| find(n)).collect::<Result<_>>()?;
    let mut files: Vec<(PathBuf, String)> = Vec::new();
    for plant in &plants {
        for edit in plant.edits {
            let path = root.join(edit.file);
            let at = match files.iter().position(|(p, _)| *p == path) {
                Some(at) => at,
                None => {
                    let text = std::fs::read_to_string(&path).map_err(|e| {
                        Error(format!("plant {}: {}: {e}", plant.name, path.display()))
                    })?;
                    files.push((path, text));
                    files.len() - 1
                }
            };
            files[at].1 = apply(plant, edit, &files[at].1)?;
        }
    }
    for (path, text) in &files {
        std::fs::write(path, text)?;
    }
    Ok(files.into_iter().map(|(p, _)| p).collect())
}

/// For each plant, whether its anchors are found exactly once in the checkout at `root`: a line
/// a plant, and an error if any is not.
pub fn check(root: &Path) -> Result<Vec<String>> {
    let mut lines = Vec::new();
    let mut refused = 0;
    for plant in PLANTS {
        let mut verdict = format!("{}: anchors found once", plant.name);
        for edit in plant.edits {
            let text = std::fs::read_to_string(root.join(edit.file))?;
            if let Err(e) = apply(plant, edit, &text) {
                verdict = e.0;
                refused += 1;
                break;
            }
        }
        lines.push(verdict);
    }
    if refused == 0 {
        Ok(lines)
    } else {
        Err(Error(lines.join("\n")))
    }
}

/// The made-up name of the copy's one commit, as author and as committer: never the person's.
pub const COPY_NAME: &str = "alpha-qa";
/// The made-up address of that commit, in a domain that cannot exist (RFC 2606).
pub const COPY_EMAIL: &str = "alpha-qa@example.invalid";
/// The fixed time of that commit, so that the same copy has the same commit each time.
pub const COPY_DATE: &str = "2000-01-01T00:00:00+0000";

/// What `plant` made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Copied {
    /// The files the plants changed.
    pub files: Vec<PathBuf>,
    /// The copy's own commit, which a package built from it names as its source.
    pub commit: String,
}

/// The `GIT_` variables that would point git at another repository, work tree, index or object
/// store, or carry settings in. Every git command the tool runs has each of them taken away, as
/// well as any other `GIT_` variable the tool was given, so that a tool started from a hook or
/// inside a worktree cannot write into that repository.
const CLEARED: [&str; 11] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_COMMON_DIR",
    "GIT_NAMESPACE",
    "GIT_CEILING_DIRECTORIES",
    "GIT_CONFIG",
    "GIT_CONFIG_PARAMETERS",
    "GIT_CONFIG_COUNT",
];

/// What every git command the tool runs is given after that: no global or system settings, no
/// optional lock (so `status` in the checkout read never writes its index), and the made-up name,
/// address and time.
fn isolated_environment() -> [(&'static str, &'static str); 9] {
    [
        ("GIT_CONFIG_GLOBAL", "/dev/null"),
        ("GIT_CONFIG_NOSYSTEM", "1"),
        ("GIT_OPTIONAL_LOCKS", "0"),
        ("GIT_AUTHOR_NAME", COPY_NAME),
        ("GIT_AUTHOR_EMAIL", COPY_EMAIL),
        ("GIT_COMMITTER_NAME", COPY_NAME),
        ("GIT_COMMITTER_EMAIL", COPY_EMAIL),
        ("GIT_AUTHOR_DATE", COPY_DATE),
        ("GIT_COMMITTER_DATE", COPY_DATE),
    ]
}

/// `git -C folder`, with every `GIT_` variable taken away and the isolated ones set.
fn isolated_git(folder: &Path) -> Command {
    let mut command = Command::new("git");
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("GIT_") {
            command.env_remove(name);
        }
    }
    for name in CLEARED {
        command.env_remove(name);
    }
    command.envs(isolated_environment()).arg("-C").arg(folder);
    command
}

/// The settings `git` gets on its command line in the copy. `empty` is a folder of the tool's own
/// with nothing in it, so that no hook of anyone's can run. No signing, and no credential helper.
fn copy_settings(empty: &Path) -> Vec<String> {
    [
        format!("user.name={COPY_NAME}"),
        format!("user.email={COPY_EMAIL}"),
        "commit.gpgsign=false".to_owned(),
        "tag.gpgsign=false".to_owned(),
        "credential.helper=".to_owned(),
        format!("core.hooksPath={}", empty.display()),
    ]
    .into_iter()
    .flat_map(|setting| ["-c".to_owned(), setting])
    .collect()
}

/// `git` in the copy, shut off from the person's own Git settings, variables and hooks.
fn copy_git(copy: &Path, empty: &Path, args: &[&str]) -> Command {
    let mut command = isolated_git(copy);
    command.args(copy_settings(empty)).args(args);
    command
}

/// That the repository `git init` made is the copy's own: its top is the copy and its `.git` the
/// copy's. Anything else, and nothing is committed.
fn own_repository(copy: &Path, top: &str, git_dir: &str) -> Result<()> {
    let canonical = |path: &Path| {
        path.canonicalize()
            .map_err(|e| Error(format!("{}: {e}", path.display())))
    };
    let copy = canonical(copy)?;
    let top = canonical(Path::new(top.trim()))?;
    let git_dir = canonical(Path::new(git_dir.trim()))?;
    if top == copy && git_dir == copy.join(".git") {
        Ok(())
    } else {
        error(format!(
            "the copy {} is not its own repository: git's top is {} and its folder {}, so nothing is committed",
            copy.display(),
            top.display(),
            git_dir.display()
        ))
    }
}

/// The three steps that make the copy a repository of its own with one commit: no template's
/// files (and so no sample hooks), everything in the copy added, and the commit made without
/// running any hook.
fn copy_steps(empty: &str, message: &str) -> [Vec<String>; 3] {
    let owned = |args: &[&str]| args.iter().map(|&a| a.to_owned()).collect::<Vec<_>>();
    [
        owned(&[
            "init",
            "-q",
            &format!("--template={empty}"),
            "--initial-branch=plant",
        ]),
        owned(&["add", "-A"]),
        owned(&["commit", "-q", "--no-verify", "-m", message]),
    ]
}

/// Makes the copy a repository of its own with one commit, and gives that commit.
fn commit_copy(into: &Path, message: &str) -> Result<String> {
    let empty = crate::system::temporary("plant-git")?;
    let done = (|| {
        let empty_text = empty
            .to_str()
            .ok_or_else(|| Error("the temporary folder's name is not UTF-8".into()))?;
        let said = |args: &[&str]| -> Result<String> {
            let output = copy_git(into, &empty, args).output()?;
            if output.status.success() {
                Ok(String::from_utf8_lossy(&output.stdout).into_owned())
            } else {
                error(format!(
                    "git {} in the copy {}: {}",
                    args.first().copied().unwrap_or(""),
                    into.display(),
                    String::from_utf8_lossy(&output.stderr).trim()
                ))
            }
        };
        let [init, add, commit] = copy_steps(empty_text, message);
        let run = |step: &[String]| -> Result<String> {
            let args: Vec<&str> = step.iter().map(String::as_str).collect();
            said(&args)
        };
        run(&init)?;
        own_repository(
            into,
            &said(&["rev-parse", "--show-toplevel"])?,
            &said(&["rev-parse", "--absolute-git-dir"])?,
        )?;
        run(&add)?;
        run(&commit)?;
        // What `cargo xtask package` asks of a checkout: no tracked file that differs.
        let changed = said(&["status", "--porcelain", "--untracked-files=no"])?;
        if !changed.trim().is_empty() {
            return error(format!(
                "the copy's own commit leaves files that differ: {}",
                changed.trim()
            ));
        }
        Ok(said(&["rev-parse", "HEAD"])?.trim().to_owned())
    })();
    let _ = std::fs::remove_dir_all(&empty);
    done
}

/// Makes the copy: refuses a checkout with anything uncommitted, and a folder that is there
/// already or lies inside a Git worktree; copies the checkout's last commit there with `git
/// archive`, through a file in the system's temporary folder; applies the plants; and makes the
/// copy a repository of its own with one commit, under the made-up name.
pub fn copy(source: &Path, into: &Path, names: &[String]) -> Result<Copied> {
    for name in names {
        find(name)?;
    }
    crate::options::outside_worktrees(into)?;
    if into.exists() {
        return error(format!("{} is there already", into.display()));
    }
    let status = git(
        source,
        &["status", "--porcelain", "--untracked-files=normal"],
    )?;
    if !status.trim().is_empty() {
        return error(format!(
            "{} has changes that are not committed: a plant is made only from a clean checkout",
            source.display()
        ));
    }
    let commit = git(source, &["rev-parse", "HEAD"])?;
    let tar = std::env::temp_dir().join(format!("alpha-qa-plant-{}.tar", std::process::id()));
    let tar_text = tar
        .to_str()
        .ok_or_else(|| Error("the temporary folder's name is not UTF-8".into()))?;
    git(source, &["archive", "--format=tar", "-o", tar_text, "HEAD"])?;
    std::fs::create_dir_all(into)?;
    let unpacked = Command::new("tar")
        .arg("-xf")
        .arg(&tar)
        .arg("-C")
        .arg(into)
        .status();
    let _ = std::fs::remove_file(&tar);
    if !unpacked?.success() {
        return error(format!(
            "tar could not unpack the copy into {}",
            into.display()
        ));
    }
    let files = apply_all(into, names)?;
    let note = format!(
        "A copy of commit {} made by alpha-qa, with the plants {} (TASKS item 302). It is a \
         repository of its own, whose one commit a package built here names as its source. Never \
         push it, and never publish what is built from it.\n",
        commit.trim(),
        names.join(", ")
    );
    std::fs::write(into.join("QA-PLANTS.txt"), note)?;
    let message = format!(
        "QA plants {} on a copy of {} (alpha-qa, TASKS item 302): not the project's, never published",
        names.join(", "),
        commit.trim()
    );
    let commit = commit_copy(into, &message)?;
    Ok(Copied { files, commit })
}

/// What `git` says in `folder`, or an error with what it said otherwise. It runs shut off as in
/// the copy, and the checkout it is used on is only read: no optional lock, so not even `status`
/// writes its index.
fn git(folder: &Path, args: &[&str]) -> Result<String> {
    let output = isolated_git(folder).args(args).output()?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        error(format!(
            "git {} in {}: {}",
            args.join(" "),
            folder.display(),
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("alpha-qa-plant-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn names_are_one_each_and_edits_keep_or_replace_their_anchor() {
        for (i, plant) in PLANTS.iter().enumerate() {
            assert!(
                PLANTS[..i].iter().all(|p| p.name != plant.name),
                "{}",
                plant.name
            );
            for edit in plant.edits {
                assert!(
                    edit.with.starts_with(edit.anchor) || plant.name == "kvm",
                    "{}",
                    plant.name
                );
            }
        }
        assert!(find("fail-one").is_ok());
        assert!(find("everything").is_err());
    }

    #[test]
    fn the_endless_loop_hides_its_condition_from_the_compiler() {
        // Report 6 (TASKS item 258): `loop { black_box(proof) }` is endless to the compiler too,
        // which then drops all that follows the rasterizer's check, and `cargo xtask package`
        // refused the image. With its condition hidden, the code after the loop is kept.
        let with = find("never-ending").unwrap().edits[0].with;
        assert!(
            with.contains("while core::hint::black_box(true) {"),
            "{with}"
        );
        assert!(!with.contains("loop {"), "{with}");
    }

    #[test]
    fn an_anchor_must_stand_once() {
        let plant = find("fail-one").unwrap();
        let edit = &plant.edits[0];
        let once = format!("impl Tally {{\n{RECORD}        let bit = 1;\n");
        let planted = apply(plant, edit, &once).unwrap();
        assert!(planted.contains("QA plant fail-one"));
        assert_eq!(planted.matches(RECORD).count(), 1);
        let refused = apply(plant, edit, "impl Tally {}\n").unwrap_err();
        assert!(refused.0.starts_with("plant fail-one:") && refused.0.contains("0 times"));
        let twice = format!("{once}{once}");
        assert!(
            apply(plant, edit, &twice)
                .unwrap_err()
                .0
                .contains("2 times")
        );
    }

    #[test]
    fn plants_at_one_anchor_go_together_and_nothing_is_written_on_a_refusal() {
        let folder = scratch("together");
        std::fs::create_dir_all(folder.join("framekernel/src")).unwrap();
        let tally = folder.join(TALLY);
        std::fs::write(&tally, format!("impl Tally {{\n{RECORD}    }}\n}}\n")).unwrap();
        std::fs::write(folder.join(ALPHA), "fn begin() {}\n").unwrap();
        let names = ["fail-one".to_owned(), "remapped-fails".to_owned()];
        apply_all(&folder, &names).unwrap();
        let text = std::fs::read_to_string(&tally).unwrap();
        assert!(text.contains("QA plant fail-one") && text.contains("QA plant remapped-fails"));
        let before = std::fs::read_to_string(&tally).unwrap();
        let refused = apply_all(&folder, &["fail-one".to_owned(), "kvm".to_owned()]).unwrap_err();
        assert!(refused.0.starts_with("plant kvm:"), "{refused}");
        assert_eq!(std::fs::read_to_string(&tally).unwrap(), before);
        std::fs::remove_dir_all(folder).unwrap();
    }

    fn run(folder: &Path, args: &[&str]) {
        let status = Command::new("git")
            .arg("-C")
            .arg(folder)
            .args(args)
            .output()
            .unwrap();
        assert!(
            status.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&status.stderr)
        );
    }

    #[test]
    fn copies_a_clean_checkout_and_refuses_a_dirty_one_or_a_worktree() {
        let folder = scratch("copy");
        let source = folder.join("source");
        std::fs::create_dir_all(source.join("framekernel/src")).unwrap();
        std::fs::write(
            source.join(TALLY),
            format!("impl Tally {{\n{RECORD}    }}\n}}\n"),
        )
        .unwrap();
        std::fs::write(source.join(ALPHA), format!("fn begin() {{\n{HOST}}}\n")).unwrap();
        run(&source, &["init", "-q"]);
        run(&source, &["add", "."]);
        run(
            &source,
            &[
                "-c",
                "user.name=QA",
                "-c",
                "user.email=qa@invalid",
                "-c",
                "commit.gpgsign=false",
                "-c",
                "core.hooksPath=/dev/null",
                "commit",
                "-q",
                "-m",
                "fixture",
            ],
        );
        let into = folder.join("copy");
        let copied = copy(
            &source,
            &into,
            &["never-ending".to_owned(), "kvm".to_owned()],
        )
        .unwrap();
        assert!(
            std::fs::read_to_string(into.join(TALLY))
                .unwrap()
                .contains("QA plant never-ending")
        );
        assert!(
            std::fs::read_to_string(into.join(ALPHA))
                .unwrap()
                .contains("Host::Kvm")
        );
        assert!(into.join("QA-PLANTS.txt").exists());
        // A repository of its own, with one clean commit under the made-up name, at the fixed
        // time, and the same commit for the same copy made again.
        assert!(into.join(".git").is_dir());
        let said = |folder: &Path, args: &[&str]| {
            let out = Command::new("git")
                .arg("-C")
                .arg(folder)
                .args(args)
                .output()
                .unwrap();
            assert!(out.status.success(), "{args:?}");
            String::from_utf8_lossy(&out.stdout).trim().to_owned()
        };
        assert_eq!(said(&into, &["rev-parse", "HEAD"]), copied.commit);
        assert_eq!(said(&into, &["rev-list", "--count", "HEAD"]), "1");
        assert_eq!(
            said(&into, &["status", "--porcelain", "--untracked-files=all"]),
            ""
        );
        assert_eq!(
            said(
                &into,
                &["log", "-1", "--format=%an <%ae>|%cn <%ce>|%at|%ct"]
            ),
            // 946684800 s after 1970 is 2000-01-01 00:00 UTC.
            "alpha-qa <alpha-qa@example.invalid>|alpha-qa <alpha-qa@example.invalid>|946684800|946684800"
        );
        assert_eq!(said(&into, &["remote"]), "");
        assert!(
            said(&into, &["log", "-1", "--format=%s"]).contains("never published"),
            "the commit's message"
        );
        assert!(
            copied.files.iter().any(|f| f.ends_with(TALLY)),
            "{:?}",
            copied.files
        );
        let again = folder.join("copy-again");
        let copied_again = copy(
            &source,
            &again,
            &["never-ending".to_owned(), "kvm".to_owned()],
        )
        .unwrap();
        assert_eq!(copied_again.commit, copied.commit);
        // The source is its own repository still, and the copy is none of its worktrees.
        assert_ne!(said(&source, &["rev-parse", "HEAD"]), copied.commit);
        // The source is untouched.
        assert!(
            !std::fs::read_to_string(source.join(TALLY))
                .unwrap()
                .contains("QA plant")
        );
        // Not into a folder that is there, nor into a worktree, nor from a dirty checkout.
        assert!(copy(&source, &into, &["kvm".to_owned()]).is_err());
        let inside = source.join("planted");
        assert!(
            copy(&source, &inside, &["kvm".to_owned()])
                .unwrap_err()
                .0
                .contains("Git worktree")
        );
        assert!(!inside.exists());
        std::fs::remove_dir_all(&again).unwrap();
        std::fs::write(source.join("framekernel/src/new.rs"), "// not committed\n").unwrap();
        let refused = copy(&source, &folder.join("copy2"), &["kvm".to_owned()]).unwrap_err();
        assert!(refused.0.contains("not committed"), "{refused}");
        assert!(!folder.join("copy2").exists());
        std::fs::remove_dir_all(folder).unwrap();
    }

    /// Every setting that keeps the person out of the copy's commit. Taking any one away fails
    /// this test.
    #[test]
    fn the_copy_s_git_is_shut_off_from_the_person_s_settings() {
        let empty = Path::new("/an/empty/folder");
        let command = copy_git(Path::new("/the/copy"), empty, &["commit"]);
        let envs: Vec<(String, Option<String>)> = command
            .get_envs()
            .map(|(k, v)| {
                (
                    k.to_string_lossy().into_owned(),
                    v.map(|v| v.to_string_lossy().into_owned()),
                )
            })
            .collect();
        isolated(&envs);
        // The checkout that is copied is read the same way.
        let read: Vec<(String, Option<String>)> = isolated_git(Path::new("/the/checkout"))
            .get_envs()
            .map(|(k, v)| {
                (
                    k.to_string_lossy().into_owned(),
                    v.map(|v| v.to_string_lossy().into_owned()),
                )
            })
            .collect();
        isolated(&read);
        let args: Vec<String> = command
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(args[..2], ["-C", "/the/copy"]);
        for setting in [
            "user.name=alpha-qa",
            "user.email=alpha-qa@example.invalid",
            "commit.gpgsign=false",
            "tag.gpgsign=false",
            "credential.helper=",
            "core.hooksPath=/an/empty/folder",
        ] {
            assert!(
                args.windows(2).any(|w| w[0] == "-c" && w[1] == setting),
                "{setting}: {args:?}"
            );
        }
        assert_eq!(args.last().map(String::as_str), Some("commit"));
        let [init, add, commit] = copy_steps("/an/empty/folder", "the message");
        assert_eq!(
            init,
            [
                "init",
                "-q",
                "--template=/an/empty/folder",
                "--initial-branch=plant"
            ]
        );
        assert_eq!(add, ["add", "-A"]);
        assert_eq!(commit, ["commit", "-q", "--no-verify", "-m", "the message"]);
    }

    /// The environment of a git command the tool runs: each variable that could point it at
    /// another repository taken away, and the isolated ones set.
    fn isolated(envs: &[(String, Option<String>)]) {
        let set = |name: &str| envs.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone());
        for name in [
            "GIT_DIR",
            "GIT_WORK_TREE",
            "GIT_INDEX_FILE",
            "GIT_OBJECT_DIRECTORY",
            "GIT_ALTERNATE_OBJECT_DIRECTORIES",
            "GIT_COMMON_DIR",
            "GIT_CONFIG_PARAMETERS",
        ] {
            assert_eq!(set(name), Some(None), "{name} is not taken away");
        }
        for (name, value) in [
            ("GIT_CONFIG_GLOBAL", "/dev/null"),
            ("GIT_CONFIG_NOSYSTEM", "1"),
            ("GIT_OPTIONAL_LOCKS", "0"),
            ("GIT_AUTHOR_NAME", "alpha-qa"),
            ("GIT_AUTHOR_EMAIL", "alpha-qa@example.invalid"),
            ("GIT_COMMITTER_NAME", "alpha-qa"),
            ("GIT_COMMITTER_EMAIL", "alpha-qa@example.invalid"),
            ("GIT_AUTHOR_DATE", "2000-01-01T00:00:00+0000"),
            ("GIT_COMMITTER_DATE", "2000-01-01T00:00:00+0000"),
        ] {
            assert_eq!(set(name), Some(Some(value.to_owned())), "{name}");
        }
        // Any other GIT_ variable the tool was given is taken away, never passed on.
        for (name, value) in envs {
            assert!(
                value.is_none() || isolated_environment().iter().any(|(n, _)| n == name),
                "{name} is passed on"
            );
        }
    }

    /// Nothing is committed unless the repository is the copy's own (the Founder session's
    /// condition 2): a folder inside another repository is refused until it has its own.
    #[test]
    fn a_copy_inside_another_repository_is_refused_until_it_has_its_own() {
        let folder = scratch("own");
        let outer = folder.join("outer");
        let inner = outer.join("inner");
        std::fs::create_dir_all(&inner).unwrap();
        let said = |at: &Path, args: &[&str]| {
            let out = isolated_git(at).args(args).output().unwrap();
            assert!(out.status.success(), "{args:?}");
            String::from_utf8_lossy(&out.stdout).into_owned()
        };
        said(&outer, &["init", "-q"]);
        let top = |at: &Path| {
            (
                said(at, &["rev-parse", "--show-toplevel"]),
                said(at, &["rev-parse", "--absolute-git-dir"]),
            )
        };
        let (t, d) = top(&inner);
        let refused = own_repository(&inner, &t, &d).unwrap_err();
        assert!(refused.0.contains("not its own repository"), "{refused}");
        said(&inner, &["init", "-q"]);
        let (t, d) = top(&inner);
        own_repository(&inner, &t, &d).unwrap();
        std::fs::remove_dir_all(folder).unwrap();
    }
}
