//! The command line: what to run, on which files, and where the results go.

use std::path::{Path, PathBuf};

use crate::{Error, Result, error};

/// What `alpha-qa --help` prints.
pub const USAGE: &str = "\
alpha-qa: QA's driver for the alpha's package of Intuence Operating System (TASKS item 302).

  alpha-qa run --package <file.zip> --out <folder> [options] <group>...
      Starts the package as a tester does and writes each test's result to <folder>/results.txt.
      <folder> must lie outside every Git worktree. The package is built beforehand, with
      `cargo xtask package`; this tool builds nothing.
      Groups: file, start, window, machine, long, timer, fullscreen, faults, compare.
      Options:
        --screens <ALPHA_SCREENS.md>  the screens' page to hold the pages against
                                      (by default docs/design/ALPHA_SCREENS.md, from
                                      the folder the tool runs in)
        --letters <letters.txt>       the font's glyphs (by default the ones built in)
        --qemu <path>                 the real qemu-system-x86_64 (by default the first in PATH)
        --plant <name>                faults: the plant the package was built with
        --other <file.zip>            compare: the same package built elsewhere (A4)
  alpha-qa read [--letters <letters.txt>] <picture.ppm>...
      Prints the letters on each picture of the screen, and names each cell it cannot read.
  alpha-qa plant --source <clean checkout> --into <new folder> <plant>...
      Copies the checkout's last commit with `git archive` and applies the plants to the copy.
  alpha-qa plant --check <checkout>
      Says whether each plant's anchor is found exactly once in the checkout, and changes nothing.
  alpha-qa list
      Names the groups, the tests each runs, the tests left to a person, and the plants.

It runs on macOS and Linux.";

/// A group of tests, run together on one package.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    /// A1, A3, A5: the file and its folder.
    File,
    /// B1, B4, C1 to C3, D1 to D5, E8, E9, F3, G1, G2, H1 to H3: a start without a window.
    Start,
    /// B1 in a window, D7's first size, F1's end from outside, F2.
    Window,
    /// B2, B3, B5, B6, B7, D9, E1 to E5: starts on another machine, or with a file changed.
    Machine,
    /// D6: page 2 left for ten minutes.
    Long,
    /// The timer (TASKS item 267): QEMU held back again and again, from three moments.
    Timer,
    /// The start that fills a Mac's screen (item 473), with QEMU's window replaced by none:
    /// this tool never fills the screen.
    FullScreen,
    /// E6, E7, E11: a package built with a plant.
    Faults,
    /// A4: the package built twice.
    Compare,
}

impl Group {
    /// Every group, with its name.
    pub const ALL: [(Group, &'static str); 9] = [
        (Group::File, "file"),
        (Group::Start, "start"),
        (Group::Window, "window"),
        (Group::Machine, "machine"),
        (Group::Long, "long"),
        (Group::Timer, "timer"),
        (Group::FullScreen, "fullscreen"),
        (Group::Faults, "faults"),
        (Group::Compare, "compare"),
    ];

    /// The group's name.
    #[must_use]
    pub fn name(self) -> &'static str {
        Self::ALL
            .iter()
            .find(|(g, _)| *g == self)
            .map_or("?", |(_, n)| n)
    }
}

/// `alpha-qa run`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    /// The package's ZIP file.
    pub package: PathBuf,
    /// Where the results go.
    pub out: PathBuf,
    /// The screens' page, if not the one in the folder the tool runs in.
    pub screens: Option<PathBuf>,
    /// The letters, if not the built-in ones.
    pub letters: Option<PathBuf>,
    /// The real QEMU, if not the first in `PATH`.
    pub qemu: Option<PathBuf>,
    /// The plant the package was built with.
    pub plant: Option<String>,
    /// The same package built elsewhere.
    pub other: Option<PathBuf>,
    /// The groups, in the order given.
    pub groups: Vec<Group>,
}

/// What the command line asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Options {
    /// Run groups of tests.
    Run(Run),
    /// Read pictures of the screen.
    Read {
        /// The letters, if not the built-in ones.
        letters: Option<PathBuf>,
        /// The pictures.
        pictures: Vec<PathBuf>,
    },
    /// Copy a checkout and plant faults in the copy.
    Plant {
        /// The clean checkout.
        source: PathBuf,
        /// The new folder.
        into: PathBuf,
        /// The plants' names.
        names: Vec<String>,
    },
    /// Check every plant's anchor in a checkout.
    CheckPlants {
        /// The checkout.
        source: PathBuf,
    },
    /// Name the groups, the tests and the plants.
    List,
    /// Print the usage.
    Help,
}

impl Options {
    /// Reads the arguments after the program's name. Every path that must exist is checked, and
    /// a folder for results must not lie inside a Git worktree (C7).
    pub fn parse(args: &[String]) -> Result<Self> {
        let Some((command, rest)) = args.split_first() else {
            return error("no command given. alpha-qa --help says which there are.");
        };
        let mut flags: Vec<(&str, &str)> = Vec::new();
        let mut words: Vec<&str> = Vec::new();
        let mut i = 0;
        while i < rest.len() {
            let arg = rest[i].as_str();
            if let Some(flag) = arg.strip_prefix("--") {
                let value = rest
                    .get(i + 1)
                    .ok_or_else(|| Error(format!("--{flag} needs a value")))?;
                if flags.iter().any(|(f, _)| *f == flag) {
                    return error(format!("--{flag} is given twice"));
                }
                flags.push((flag, value));
                i += 2;
            } else {
                words.push(arg);
                i += 1;
            }
        }
        let take = |name: &str| flags.iter().find(|(f, _)| *f == name).map(|(_, v)| *v);
        let allow = |known: &[&str]| -> Result<()> {
            match flags.iter().find(|(f, _)| !known.contains(f)) {
                Some((f, _)) => error(format!("--{f} is not an option of {command}")),
                None => Ok(()),
            }
        };
        match command.as_str() {
            "--help" | "-h" | "help" => Ok(Self::Help),
            "list" => {
                allow(&[])?;
                Ok(Self::List)
            }
            "read" => {
                allow(&["letters"])?;
                if words.is_empty() {
                    return error("read: no picture given");
                }
                Ok(Self::Read {
                    letters: take("letters").map(existing).transpose()?,
                    pictures: words.into_iter().map(existing).collect::<Result<_>>()?,
                })
            }
            "plant" => {
                if let Some(source) = take("check") {
                    allow(&["check"])?;
                    if !words.is_empty() {
                        return error("plant --check takes no plant names");
                    }
                    return Ok(Self::CheckPlants {
                        source: existing(source)?,
                    });
                }
                allow(&["source", "into"])?;
                let source = existing(
                    take("source").ok_or_else(|| Error("plant: --source is missing".into()))?,
                )?;
                let into = PathBuf::from(
                    take("into").ok_or_else(|| Error("plant: --into is missing".into()))?,
                );
                if into.exists() {
                    return error(format!(
                        "plant: {} is there already; give a new folder",
                        into.display()
                    ));
                }
                outside_worktrees(&into)?;
                if words.is_empty() {
                    return error("plant: no plant named");
                }
                Ok(Self::Plant {
                    source,
                    into,
                    names: words.into_iter().map(str::to_owned).collect(),
                })
            }
            "run" => {
                allow(&[
                    "package", "out", "screens", "letters", "qemu", "plant", "other",
                ])?;
                let package = existing(
                    take("package").ok_or_else(|| Error("run: --package is missing".into()))?,
                )?;
                let out = PathBuf::from(
                    take("out").ok_or_else(|| Error("run: --out is missing".into()))?,
                );
                outside_worktrees(&out)?;
                let mut groups = Vec::new();
                for word in words {
                    let group = Group::ALL
                        .iter()
                        .find(|(_, n)| *n == word)
                        .map(|(g, _)| *g)
                        .ok_or_else(|| Error(format!("run: no group {word:?}")))?;
                    groups.push(group);
                }
                if groups.is_empty() {
                    return error("run: no group named");
                }
                if groups.contains(&Group::Faults) && take("plant").is_none() {
                    return error(
                        "run: faults needs --plant, the plant the package was built with",
                    );
                }
                if groups.contains(&Group::Compare) && take("other").is_none() {
                    return error("run: compare needs --other, the same package built elsewhere");
                }
                Ok(Self::Run(Run {
                    package,
                    out,
                    screens: take("screens").map(existing).transpose()?,
                    letters: take("letters").map(existing).transpose()?,
                    qemu: take("qemu").map(existing).transpose()?,
                    plant: take("plant").map(str::to_owned),
                    other: take("other").map(existing).transpose()?,
                    groups,
                }))
            }
            other => error(format!(
                "no command {other:?}. alpha-qa --help says which there are."
            )),
        }
    }
}

/// `path`, if something is there.
fn existing(path: &str) -> Result<PathBuf> {
    let path = PathBuf::from(path);
    if path.exists() {
        Ok(path)
    } else {
        error(format!("{} is missing", path.display()))
    }
}

/// Refuses `path` if it, or the nearest folder above it that is there, lies in a Git worktree:
/// a folder of its own or above it has a `.git` (C7).
pub fn outside_worktrees(path: &Path) -> Result<()> {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()?.join(path)
    };
    let mut at = Some(absolute.as_path());
    while let Some(folder) = at {
        if folder.join(".git").exists() {
            return error(format!(
                "{} lies inside the Git worktree {}: results and copies go outside every worktree",
                path.display(),
                folder.display()
            ));
        }
        at = folder.parent();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(words: &str) -> Vec<String> {
        words.split_whitespace().map(str::to_owned).collect()
    }

    fn scratch(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("alpha-qa-options-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn refuses_a_missing_path() {
        let folder = scratch("missing");
        let zip = folder.join("package.zip");
        let out = folder.join("out");
        let command = format!(
            "run --package {} --out {} start",
            zip.display(),
            out.display()
        );
        let refused = Options::parse(&args(&command)).unwrap_err();
        assert!(refused.0.ends_with("package.zip is missing"), "{refused}");
        std::fs::write(&zip, b"PK").unwrap();
        match Options::parse(&args(&command)).unwrap() {
            Options::Run(run) => assert_eq!(run.groups, [Group::Start]),
            other => panic!("{other:?}"),
        }
        let refused = Options::parse(&args(&format!(
            "{command} --letters {}",
            folder.join("no.txt").display()
        )));
        assert!(refused.unwrap_err().0.contains("is missing"));
        assert!(Options::parse(&args("read")).is_err());
        assert!(
            Options::parse(&args(&format!("read {}", folder.join("no.ppm").display()))).is_err()
        );
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn refuses_what_is_not_given_or_not_known() {
        let folder = scratch("unknown");
        let zip = folder.join("p.zip");
        std::fs::write(&zip, b"PK").unwrap();
        let base = format!(
            "run --package {} --out {}",
            zip.display(),
            folder.join("o").display()
        );
        assert!(
            Options::parse(&args(&base))
                .unwrap_err()
                .0
                .contains("no group named")
        );
        assert!(Options::parse(&args(&format!("{base} nothing"))).is_err());
        assert!(
            Options::parse(&args(&format!("{base} faults")))
                .unwrap_err()
                .0
                .contains("--plant")
        );
        assert!(
            Options::parse(&args(&format!("{base} compare")))
                .unwrap_err()
                .0
                .contains("--other")
        );
        assert!(Options::parse(&args(&format!("{base} start --colour red"))).is_err());
        assert!(Options::parse(&args(&format!("{base} start --out"))).is_err());
        assert!(
            Options::parse(&args("run --out x start"))
                .unwrap_err()
                .0
                .contains("--package")
        );
        assert!(Options::parse(&args("frobnicate")).is_err());
        assert!(Options::parse(&[]).is_err());
        assert_eq!(Options::parse(&args("list")).unwrap(), Options::List);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn refuses_results_inside_a_worktree() {
        let folder = scratch("worktree");
        std::fs::create_dir_all(folder.join("repo/.git")).unwrap();
        let inside = folder.join("repo/results/today");
        assert!(
            outside_worktrees(&inside)
                .unwrap_err()
                .0
                .contains("inside the Git worktree")
        );
        assert!(outside_worktrees(&folder.join("elsewhere")).is_ok());
        std::fs::remove_dir_all(folder).unwrap();
    }
}
