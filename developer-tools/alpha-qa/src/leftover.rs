//! The process group of each start, noted in the results' folder while it runs, and the groups a
//! run cut short left running (TASKS item 302, T11).
//!
//! A start is put in a process group of its own (`system`), so a run of this tool that is cut
//! short, stopped, killed or ended by an error, leaves that group running. A start in a window
//! holds its last page, and QEMU with it, until something ends it: on 2026-12-12 one such start
//! had run for 14 hours while other sessions measured.
//!
//! So each start's group is noted in the results' folder as soon as it is started, with when its
//! first process began, and with QEMU's process and when it began once the stand-in names it.
//! The note is removed once the start is done and its group is gone. At its next run with the
//! same results' folder, before it does anything else, the tool ends each noted group that is
//! still running and is still the one it started, and says so.
//!
//! It never touches a process it did not start (C4). A group's number is given to no other
//! group while one process of it lives, but once the group is gone its number can be. A noted
//! group is ended only while its first process, or the noted QEMU, is still in it, each known by
//! its process number and the second it began, which `ps` gives. A group that cannot be shown to
//! be the tool's own is left alone, and the tool says so.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use crate::system;
use crate::{Error, Result, error};

/// The folder in the results' folder that holds the notes, one file for each start's group.
pub const FOLDER: &str = "noted-groups";

/// One process as `ps` lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Process {
    pid: u32,
    group: u32,
    /// When it began, to the second, in UTC, as `ps` gives it.
    began: String,
}

/// What a note holds.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Noted {
    group: u32,
    /// When the group's first process began, if `ps` could say.
    began: Option<String>,
    /// The package's folder the start ran in, for the words.
    folder: String,
    /// QEMU's process and when it began, once the stand-in has named it.
    qemu: Option<(u32, String)>,
}

impl Noted {
    fn text(&self) -> String {
        let mut text = format!("group {}\n", self.group);
        if let Some(began) = &self.began {
            text += &format!("began {began}\n");
        }
        text += &format!("folder {}\n", self.folder);
        if let Some((pid, began)) = &self.qemu {
            text += &format!("qemu {pid} {began}\n");
        }
        text
    }

    fn parse(text: &str) -> Option<Self> {
        let (mut group, mut began, mut folder, mut qemu) = (None, None, None, None);
        for line in text.lines() {
            let (key, value) = line.split_once(' ')?;
            match key {
                "group" => group = Some(value.parse().ok()?),
                "began" => began = Some(value.to_owned()),
                "folder" => folder = Some(value.to_owned()),
                "qemu" => {
                    let (pid, began) = value.split_once(' ')?;
                    qemu = Some((pid.parse().ok()?, began.to_owned()));
                }
                _ => return None,
            }
        }
        Some(Self {
            group: group?,
            began,
            folder: folder?,
            qemu,
        })
    }

    /// Whether the group in `table` is still the one this tool started: its first process, or
    /// the noted QEMU, is in it, each with the second it began.
    fn ours(&self, table: &[Process]) -> bool {
        let leader = table.iter().find(|p| p.pid == self.group);
        let leader_ours =
            leader.is_some_and(|p| p.group == self.group && Some(&p.began) == self.began.as_ref());
        let qemu_ours = self.qemu.as_ref().is_some_and(|(pid, began)| {
            table
                .iter()
                .any(|p| p.pid == *pid && p.group == self.group && p.began == *began)
        });
        leader_ours || qemu_ours
    }

    /// Whether the group's number is now another group's: its first process is there, and began
    /// at another time.
    fn number_taken(&self, table: &[Process]) -> bool {
        self.began.as_ref().is_some_and(|began| {
            table
                .iter()
                .any(|p| p.pid == self.group && p.group == self.group && p.began != *began)
        })
    }
}

/// A start's group, noted in the results' folder while the start runs.
#[derive(Debug)]
pub struct Note {
    path: PathBuf,
    noted: Noted,
}

impl Note {
    /// Notes `group`, which a start has just made, in `out`, the results' folder, with when its
    /// first process began.
    pub fn write(out: &Path, group: u32, folder: &Path) -> Result<Self> {
        let began = listing(&["-p", &group.to_string()])
            .ok()
            .and_then(|table| table.into_iter().find(|p| p.pid == group))
            .map(|p| p.began);
        Self::write_noted(
            out,
            Noted {
                group,
                began,
                folder: folder.display().to_string(),
                qemu: None,
            },
        )
    }

    fn write_noted(out: &Path, noted: Noted) -> Result<Self> {
        let notes = out.join(FOLDER);
        std::fs::create_dir_all(&notes)?;
        let note = Self {
            path: notes.join(format!("{}.txt", noted.group)),
            noted,
        };
        note.save()?;
        Ok(note)
    }

    /// Adds QEMU's process, which the stand-in has named, and when it began.
    pub fn qemu(&mut self, pid: u32) -> Result<()> {
        let began = listing(&["-p", &pid.to_string()])?
            .into_iter()
            .find(|p| p.pid == pid)
            .ok_or_else(|| Error(format!("QEMU's process {pid} is not there")))?
            .began;
        self.noted.qemu = Some((pid, began));
        self.save()
    }

    /// Removes the note once the start is done, if its group is gone within two seconds: a group
    /// just sent TERM takes a moment to go. Gives whether it is gone.
    pub fn done(&self) -> Result<bool> {
        if !gone_within(self.noted.group, Duration::from_secs(2)) {
            return Ok(false);
        }
        std::fs::remove_file(&self.path)?;
        Ok(true)
    }

    /// Writes the note whole, under another name first, so a run cut short never leaves half.
    fn save(&self) -> Result<()> {
        let new = self.path.with_extension("new");
        std::fs::write(&new, self.noted.text())?;
        std::fs::rename(&new, &self.path)?;
        Ok(())
    }
}

/// Ends each group noted in `out`, the results' folder, that is still running and still the one
/// this tool started, and gives what it did, a line for each note. A run calls it before it does
/// anything else.
pub fn end_left(out: &Path) -> Result<Vec<String>> {
    let Ok(entries) = std::fs::read_dir(out.join(FOLDER)) else {
        return Ok(Vec::new());
    };
    let mut notes = Vec::new();
    for entry in entries {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "txt") {
            notes.push(path);
        }
    }
    if notes.is_empty() {
        return Ok(Vec::new());
    }
    notes.sort();
    let table = listing(&["-A"])?;
    if table.is_empty() {
        return error("ps listed no process, so the noted groups could not be checked");
    }
    let mut said = Vec::new();
    for path in notes {
        let Some(noted) = std::fs::read_to_string(&path)
            .ok()
            .as_deref()
            .and_then(Noted::parse)
        else {
            said.push(format!(
                "the note {} could not be read: it is left as it is",
                path.display()
            ));
            continue;
        };
        let group = noted.group;
        let members = table.iter().filter(|p| p.group == group).count();
        let start = format!(
            "process group {group} of a start in {}, noted by a run of this tool that did not end it,",
            noted.folder
        );
        if members == 0 {
            std::fs::remove_file(&path)?;
            said.push(format!("{start} had ended already"));
        } else if noted.ours(&table) {
            if end_group(group) {
                std::fs::remove_file(&path)?;
                said.push(format!(
                    "{start} was still running, {members} process{}: it was ended",
                    if members == 1 { "" } else { "es" }
                ));
            } else {
                said.push(format!(
                    "{start} was still running, and could not be ended: it is still there, and stays noted"
                ));
            }
        } else if noted.number_taken(&table) {
            std::fs::remove_file(&path)?;
            said.push(format!(
                "{start} had ended: its number is another group's now, which is left alone"
            ));
        } else {
            said.push(format!(
                "{start} has {members} process{} in it, but neither its first process nor its QEMU, so it cannot be shown to be this tool's: it is left alone, and stays noted",
                if members == 1 { "" } else { "es" }
            ));
        }
    }
    Ok(said)
}

/// Ends a group this tool started: TERM, then KILL if it is still there after two seconds.
/// Gives whether it is gone. It is watched every 50 ms throughout, and its number stays its own
/// while one process of it lives, so KILL goes to the same group as TERM.
fn end_group(group: u32) -> bool {
    let _ = system::signal_group(group, "TERM");
    if gone_within(group, Duration::from_secs(2)) {
        return true;
    }
    let _ = system::signal_group(group, "KILL");
    gone_within(group, Duration::from_secs(5))
}

fn gone_within(group: u32, limit: Duration) -> bool {
    let began = Instant::now();
    loop {
        if !system::group_alive(group) {
            return true;
        }
        if began.elapsed() >= limit {
            return false;
        }
        thread::sleep(Duration::from_millis(50));
    }
}

/// The processes `ps` lists with `selection` (`-A` for all, or `-p` and a number), each with its
/// group and when it began. In UTC and the C locale, so that two readings of one process agree
/// whatever the operator's settings.
fn listing(selection: &[&str]) -> Result<Vec<Process>> {
    let said = system::run(
        Command::new("ps")
            .args(selection)
            .args(["-o", "pid=,pgid=,lstart="])
            .env("TZ", "UTC")
            .env("LC_ALL", "C"),
        Duration::from_secs(20),
    )?;
    // `ps -p` with a process that is gone ends with status 1, and says and lists nothing.
    if said.status.is_none() || (!said.ok() && !said.err.trim().is_empty()) {
        return error(format!(
            "ps could not list the processes: {}",
            said.err.trim()
        ));
    }
    Ok(said.out.lines().filter_map(parse_line).collect())
}

/// One line of `ps -o pid=,pgid=,lstart=`: two numbers, and the time it began in words.
fn parse_line(line: &str) -> Option<Process> {
    let mut words = line.split_whitespace();
    let pid = words.next()?.parse().ok()?;
    let group = words.next()?.parse().ok()?;
    let began = words.collect::<Vec<_>>().join(" ");
    (!began.is_empty()).then_some(Process { pid, group, began })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system::Started;

    /// A group the test planted: KILL goes to it however the test ends, so nothing runs on.
    struct Planted(u32);

    impl Drop for Planted {
        fn drop(&mut self) {
            if system::group_alive(self.0) {
                let _ = system::signal_group(self.0, "KILL");
            }
        }
    }

    fn results_folder(name: &str) -> PathBuf {
        system::temporary(&format!("leftover-{name}")).unwrap()
    }

    #[test]
    fn reads_what_ps_lists() {
        assert_eq!(
            parse_line("  4321   4300 Sat Dec 12 16:47:15 2026"),
            Some(Process {
                pid: 4321,
                group: 4300,
                began: "Sat Dec 12 16:47:15 2026".to_owned()
            })
        );
        assert_eq!(parse_line("4321 4300"), None);
        assert_eq!(parse_line("PID PGID STARTED"), None);
        let me = listing(&["-p", &std::process::id().to_string()]).unwrap();
        assert_eq!(me.len(), 1);
        assert_eq!(me[0].pid, std::process::id());
        // A process that is gone is listed as nothing, not as trouble.
        let mut gone = Started::spawn(Command::new("/bin/sh").args(["-c", "exit 0"])).unwrap();
        gone.wait(Duration::from_secs(10)).unwrap().unwrap();
        assert_eq!(
            listing(&["-p", &gone.group.to_string()]).unwrap(),
            Vec::new()
        );
    }

    #[test]
    fn a_note_reads_back_as_it_was_written() {
        let noted = Noted {
            group: 4300,
            began: Some("Sat Dec 12 16:47:15 2026".to_owned()),
            folder: "/t/start/intuence-alpha".to_owned(),
            qemu: Some((4321, "Sat Dec 12 16:47:16 2026".to_owned())),
        };
        assert_eq!(Noted::parse(&noted.text()), Some(noted.clone()));
        let without = Noted {
            began: None,
            qemu: None,
            ..noted
        };
        assert_eq!(Noted::parse(&without.text()), Some(without));
        assert_eq!(Noted::parse("group 4300\n"), None);
        assert_eq!(Noted::parse("group x\nfolder /t\n"), None);
    }

    #[test]
    fn a_start_left_running_is_ended_at_the_next_run() {
        let out = results_folder("left");
        // A start as the tool makes one: a start file in a group of its own, which waits for
        // the program it started, here `sleep` in QEMU's place. It is noted as a start is.
        let mut start =
            Started::spawn(Command::new("/bin/sh").args(["-c", "sleep 30; true"])).unwrap();
        let group = start.group;
        let planted = Planted(group);
        let note = Note::write(&out, group, Path::new("/t/start/intuence-alpha")).unwrap();
        assert!(note.noted.began.is_some(), "{:?}", note.noted);
        // The run is cut short here, and nothing ends the start. Its start file is reaped by
        // the system once its group is ended, as the leftover's would be.
        let reaper = thread::spawn(move || start.wait(Duration::from_secs(15)).unwrap());
        // The next run, before anything else.
        let said = end_left(&out).unwrap();
        let status = reaper.join().unwrap();
        assert!(
            status.is_some(),
            "the start left running is still running after the next run began: {said:?}"
        );
        assert!(!system::group_alive(group), "its group is still there");
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(
            said[0].contains(&format!("process group {group} ")),
            "{said:?}"
        );
        assert!(said[0].ends_with("it was ended"), "{said:?}");
        assert!(!out.join(FOLDER).join(format!("{group}.txt")).exists());
        drop(planted);
        std::fs::remove_dir_all(&out).unwrap();
    }

    #[test]
    fn a_start_whose_start_file_ended_is_ended_by_its_qemu() {
        let out = results_folder("qemu");
        // A start file that ended and left its QEMU, here `sleep`, in its group: the group's
        // first process is gone, and only the noted QEMU shows that the group is the tool's.
        let said = system::run(
            Command::new("/bin/sh").args(["-c", "sleep 30 >/dev/null 2>&1 & echo $$ $!"]),
            Duration::from_secs(10),
        )
        .unwrap();
        let numbers: Vec<u32> = said
            .out
            .split_whitespace()
            .map(|n| n.parse().unwrap())
            .collect();
        let [group, qemu] = numbers[..] else {
            panic!("{said:?}")
        };
        let planted = Planted(group);
        assert!(system::group_alive(group));
        let mut note = Note::write_noted(
            &out,
            Noted {
                group,
                began: Some("Thu Jan  1 00:00:00 1970".to_owned()),
                folder: "/t/start/intuence-alpha".to_owned(),
                qemu: None,
            },
        )
        .unwrap();
        note.qemu(qemu).unwrap();
        let said = end_left(&out).unwrap();
        assert!(
            gone_within(group, Duration::from_secs(5)),
            "the QEMU left in the group is still running after the next run began: {said:?}"
        );
        assert!(said[0].ends_with("it was ended"), "{said:?}");
        drop(planted);
        std::fs::remove_dir_all(&out).unwrap();
    }

    #[test]
    fn nothing_this_tool_did_not_start_is_touched() {
        let out = results_folder("control");
        // Not noted at all: another program's group, such as another session's QEMU.
        let mut unrelated = Started::spawn(Command::new("/bin/sleep").arg("30")).unwrap();
        let _unrelated = Planted(unrelated.group);
        // Noted, but its number is now another group's, whose first process began at another
        // time: the noted group ended, and its number was given again.
        let mut reused = Started::spawn(Command::new("/bin/sleep").arg("30")).unwrap();
        let _reused = Planted(reused.group);
        Note::write_noted(
            &out,
            Noted {
                group: reused.group,
                began: Some("Thu Jan  1 00:00:00 1970".to_owned()),
                folder: "/t/start/a".to_owned(),
                qemu: Some((reused.group, "Thu Jan  1 00:00:01 1970".to_owned())),
            },
        )
        .unwrap();
        // Noted, and gone.
        let mut ended = Started::spawn(Command::new("/bin/sh").args(["-c", "exit 0"])).unwrap();
        ended.wait(Duration::from_secs(10)).unwrap().unwrap();
        Note::write(&out, ended.group, Path::new("/t/start/b")).unwrap();
        let said = end_left(&out).unwrap();
        thread::sleep(Duration::from_millis(300));
        assert_eq!(unrelated.ended().unwrap(), None, "{said:?}");
        assert_eq!(reused.ended().unwrap(), None, "{said:?}");
        assert_eq!(said.len(), 2, "{said:?}");
        let about = |group: u32| {
            said.iter()
                .find(|s| s.contains(&format!("process group {group} ")))
                .unwrap()
        };
        assert!(about(reused.group).contains("is left alone"), "{said:?}");
        assert!(
            about(ended.group).ends_with("had ended already"),
            "{said:?}"
        );
        // Both notes are done with: neither group is the tool's any more.
        assert_eq!(std::fs::read_dir(out.join(FOLDER)).unwrap().count(), 0);
        let _ = unrelated.end();
        let _ = reused.end();
        std::fs::remove_dir_all(&out).unwrap();
    }

    #[test]
    fn a_group_that_cannot_be_shown_to_be_the_tools_is_left_alone() {
        let out = results_folder("unsure");
        // Noted without when it began, and without QEMU: nothing shows the group is the tool's.
        let mut group = Started::spawn(Command::new("/bin/sleep").arg("30")).unwrap();
        let _planted = Planted(group.group);
        Note::write_noted(
            &out,
            Noted {
                group: group.group,
                began: None,
                folder: "/t/start/c".to_owned(),
                qemu: None,
            },
        )
        .unwrap();
        let said = end_left(&out).unwrap();
        thread::sleep(Duration::from_millis(300));
        assert_eq!(group.ended().unwrap(), None, "{said:?}");
        assert!(said[0].contains("stays noted"), "{said:?}");
        assert!(
            out.join(FOLDER)
                .join(format!("{}.txt", group.group))
                .exists()
        );
        let _ = group.end();
        std::fs::remove_dir_all(&out).unwrap();
    }

    #[test]
    fn a_note_is_removed_once_its_start_is_done() {
        let out = results_folder("done");
        let mut start = Started::spawn(Command::new("/bin/sleep").arg("30")).unwrap();
        let _planted = Planted(start.group);
        let note = Note::write(&out, start.group, Path::new("/t/start/d")).unwrap();
        // Still running: the note stays, for the next run.
        assert!(!note.done().unwrap());
        assert!(note.path.exists());
        start.end().unwrap();
        assert!(note.done().unwrap());
        assert!(!note.path.exists());
        std::fs::remove_dir_all(&out).unwrap();
    }
}
