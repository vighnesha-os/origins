//! The stand-in for QEMU: this same program, run by the name `qemu-system-x86_64` from a folder
//! of the tool's own that each start puts first in the start file's `PATH`.
//!
//! It reads its settings from a file beside the name it was run by, and then:
//!
//! - records QEMU's whole command line and its own process number (H2);
//! - gives QEMU a monitor on a Unix socket in the tool's temporary folder in place of `-monitor
//!   none`, never a TCP port (H1);
//! - makes the one change its group asks for: a device taken away, another processor, less
//!   memory, another screen, a disk of the tool's, no window, or a made-up version;
//! - never lets QEMU fill the screen: a command line that asks for `full-screen=on` gets
//!   `-display none`, whatever its settings say, so no start of this tool fills the screen;
//! - and becomes the real QEMU, keeping its process number, so the number it recorded is QEMU's.
//!
//! The real QEMU's path is resolved by the tool before the stand-in is put in `PATH`, and the
//! stand-in refuses to become any program that is itself, by canonical path or by device and
//! inode (C1): it can never run itself.

use std::os::unix::fs::MetadataExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::{Error, Result, error};

/// The stand-in's name.
pub const NAME: &str = "qemu-system-x86_64";
/// The settings' file, beside the stand-in.
pub const SETTINGS: &str = "alpha-qa-stand-in.txt";
/// How many lines its settings have: real, socket, command-line, pid, change and hidden.
const SETTINGS_LINES: usize = 6;

/// The one change a group makes to QEMU's command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    /// None.
    Nothing,
    /// Takes away each `-device` whose value begins so, with the drive or network back end it
    /// names.
    Without(String),
    /// Gives `-cpu` this value.
    Cpu(String),
    /// Gives the machine this many MiB, shared between its memory nodes.
    Memory(u32),
    /// Gives the machine a screen of this width and height.
    Screen(u32, u32),
    /// Gives the NVMe drive this file.
    Disk(PathBuf),
    /// Answers `--version` with this version.
    Version(String),
}

impl Change {
    /// The change as its settings line has it.
    #[must_use]
    pub fn to_line(&self) -> String {
        match self {
            Self::Nothing => "nothing".to_owned(),
            Self::Without(device) => format!("without {device}"),
            Self::Cpu(cpu) => format!("cpu {cpu}"),
            Self::Memory(mib) => format!("memory {mib}"),
            Self::Screen(w, h) => format!("screen {w} {h}"),
            Self::Disk(path) => format!("disk {}", path.display()),
            Self::Version(v) => format!("version {v}"),
        }
    }

    /// The change from its settings line.
    pub fn from_line(line: &str) -> Result<Self> {
        let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
        let number = |text: &str| {
            text.parse::<u32>()
                .map_err(|_| Error(format!("stand-in: {text:?} is not a number")))
        };
        Ok(match (word, rest) {
            ("nothing", "") => Self::Nothing,
            ("without", device) if !device.is_empty() => Self::Without(device.to_owned()),
            ("cpu", cpu) if !cpu.is_empty() => Self::Cpu(cpu.to_owned()),
            ("memory", mib) => Self::Memory(number(mib)?),
            ("screen", size) => {
                let (w, h) = size
                    .split_once(' ')
                    .ok_or_else(|| Error("stand-in: a screen needs a width and a height".into()))?;
                Self::Screen(number(w)?, number(h)?)
            }
            ("disk", path) if !path.is_empty() => Self::Disk(PathBuf::from(path)),
            ("version", v) if !v.is_empty() => Self::Version(v.to_owned()),
            _ => return error(format!("stand-in: no change {line:?}")),
        })
    }
}

/// The stand-in's settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// The real QEMU, a canonical path.
    pub real: PathBuf,
    /// The monitor's socket.
    pub socket: PathBuf,
    /// Where QEMU's command line is recorded, an argument a line.
    pub command_line: PathBuf,
    /// Where QEMU's process number is recorded.
    pub pid: PathBuf,
    /// The change.
    pub change: Change,
    /// Whether QEMU shows no window, `-display none`, whatever the start file asked for: a
    /// start in a window whose window stays off the screen.
    pub hidden: bool,
}

impl Settings {
    /// The settings as their file has them: one `key=value` a line.
    #[must_use]
    pub fn to_text(&self) -> String {
        format!(
            "real={}\nsocket={}\ncommand-line={}\npid={}\nchange={}\nhidden={}\n",
            self.real.display(),
            self.socket.display(),
            self.command_line.display(),
            self.pid.display(),
            self.change.to_line(),
            if self.hidden { "yes" } else { "no" }
        )
    }

    /// The settings from their file.
    pub fn parse(text: &str) -> Result<Self> {
        let value = |key: &str| {
            text.lines()
                .find_map(|line| line.strip_prefix(key)?.strip_prefix('='))
                .ok_or_else(|| Error(format!("stand-in: no {key} in its settings")))
        };
        Ok(Self {
            real: PathBuf::from(value("real")?),
            socket: PathBuf::from(value("socket")?),
            command_line: PathBuf::from(value("command-line")?),
            pid: PathBuf::from(value("pid")?),
            change: Change::from_line(value("change")?)?,
            hidden: match value("hidden")? {
                "yes" => true,
                "no" => false,
                other => return error(format!("stand-in: hidden={other:?} is neither yes nor no")),
            },
        })
    }
}

/// Puts the stand-in in `folder`: `folder/bin/qemu-system-x86_64`, a link to this program, its
/// settings beside it, and `folder/share/qemu/firmware`, a link to the real QEMU's firmware
/// lists, where the start file looks first, unless `firmware` is false. Gives the folder to put
/// first in `PATH`.
pub fn install(folder: &Path, settings: &Settings, firmware: bool) -> Result<PathBuf> {
    let me = std::env::current_exe()?.canonicalize()?;
    refuse_itself(&settings.real, &me)?;
    let bin = folder.join("bin");
    std::fs::create_dir_all(&bin)?;
    std::os::unix::fs::symlink(&me, bin.join(NAME))?;
    let text = settings.to_text();
    // One line a setting: a path with a line break in it would make more.
    if text.lines().count() != SETTINGS_LINES {
        return error("stand-in: a path in its settings has a line break");
    }
    std::fs::write(bin.join(SETTINGS), text)?;
    let share = folder.join("share/qemu");
    std::fs::create_dir_all(&share)?;
    let real_firmware = settings
        .real
        .parent()
        .map(|p| p.join("../share/qemu/firmware"))
        .ok_or_else(|| Error("the real QEMU has no folder".into()))?;
    if firmware && real_firmware.is_dir() {
        std::os::unix::fs::symlink(real_firmware.canonicalize()?, share.join("firmware"))?;
    }
    Ok(bin)
}

/// Refuses `real` if it is `me`, by canonical path or by device and inode (C1).
pub fn refuse_itself(real: &Path, me: &Path) -> Result<()> {
    let (real_meta, me_meta) = (std::fs::metadata(real)?, std::fs::metadata(me)?);
    let same_path = real.canonicalize()? == me.canonicalize()?;
    let same_file = real_meta.dev() == me_meta.dev() && real_meta.ino() == me_meta.ino();
    if same_path || same_file {
        return error(format!(
            "stand-in: {} is this tool itself, not QEMU: it is never run",
            real.display()
        ));
    }
    Ok(())
}

/// QEMU's command line with the monitor on `socket` and `change` made. A command line without
/// `-monitor none`, or one the change does not fit, is refused: the start file has changed, and
/// a test on it would not test what it says.
pub fn rewrite(args: &[String], socket: &Path, change: &Change) -> Result<Vec<String>> {
    let mut out: Vec<String> = Vec::with_capacity(args.len() + 4);
    let mut pairs = args.iter().peekable();
    let mut monitor = false;
    while let Some(arg) = pairs.next() {
        if arg == "-monitor" && pairs.peek().is_some_and(|v| *v == "none") {
            pairs.next();
            out.push(arg.clone());
            out.push(format!("unix:{},server=on,wait=off", socket.display()));
            monitor = true;
        } else {
            out.push(arg.clone());
        }
    }
    if !monitor {
        return error("stand-in: QEMU's command line has no -monitor none to put the socket in");
    }
    let value_of = |out: &[String], flag: &str| out.iter().position(|a| a == flag).map(|at| at + 1);
    match change {
        Change::Nothing | Change::Version(_) => {}
        Change::Without(device) => {
            let mut found = false;
            let mut i = 0;
            while i + 1 < out.len() {
                if out[i] == "-device" && out[i + 1].starts_with(device.as_str()) {
                    let value = out[i + 1].clone();
                    out.drain(i..i + 2);
                    found = true;
                    for (key, flag) in [("drive=", "-drive"), ("netdev=", "-netdev")] {
                        if let Some(id) = option(&value, key) {
                            remove_with_id(&mut out, flag, &id);
                        }
                    }
                } else {
                    i += 1;
                }
            }
            if !found {
                return error(format!("stand-in: no -device {device} to take away"));
            }
        }
        Change::Cpu(cpu) => {
            let at = value_of(&out, "-cpu").ok_or_else(|| Error("stand-in: no -cpu".into()))?;
            out[at] = cpu.clone();
        }
        Change::Memory(mib) => {
            let at = value_of(&out, "-m").ok_or_else(|| Error("stand-in: no -m".into()))?;
            out[at] = format!("{mib}M");
            let nodes: Vec<usize> = (0..out.len())
                .filter(|&i| {
                    out[i] == "-object"
                        && out
                            .get(i + 1)
                            .is_some_and(|v| v.starts_with("memory-backend-ram,"))
                })
                .map(|i| i + 1)
                .collect();
            if let Some(count) = u32::try_from(nodes.len()).ok().filter(|&n| n > 0) {
                if mib % count != 0 {
                    return error(format!(
                        "stand-in: {mib} MiB does not share evenly between {count} nodes"
                    ));
                }
                for at in nodes {
                    out[at] = with_option(&out[at], "size=", &format!("{}M", mib / count));
                }
            }
        }
        Change::Screen(w, h) => {
            let at = value_of(&out, "-vga").ok_or_else(|| Error("stand-in: no -vga".into()))?;
            if out[at] != "std" {
                return error(format!("stand-in: -vga {}, not std", out[at]));
            }
            out[at] = "none".to_owned();
            out.insert(at + 1, "-device".to_owned());
            out.insert(at + 2, format!("VGA,xres={w},yres={h}"));
        }
        Change::Disk(path) => {
            let at = (0..out.len())
                .find(|&i| {
                    out[i] == "-drive"
                        && out
                            .get(i + 1)
                            .is_some_and(|v| option(v, "id=").as_deref() == Some("nvme0"))
                })
                .ok_or_else(|| Error("stand-in: no drive nvme0".into()))?
                + 1;
            out[at] = with_option(&out[at], "file=", &path.display().to_string());
        }
    }
    Ok(out)
}

/// Whether QEMU's command line asks it to fill the screen: a `-display` with `full-screen=on`.
#[must_use]
pub fn full_screen(args: &[String]) -> bool {
    args.windows(2).any(|pair| {
        pair[0] == "-display" && pair[1].split(',').any(|part| part == "full-screen=on")
    })
}

/// QEMU's command line as the stand-in gives it to the real QEMU: the monitor on its socket, the
/// change made, and no window if the settings say so or if the start file asked for a full
/// screen. A full screen never passes.
pub fn final_args(args: &[String], settings: &Settings) -> Result<Vec<String>> {
    let mut out = rewrite(args, &settings.socket, &settings.change)?;
    if settings.hidden || full_screen(&out) {
        out = hidden(out)?;
    }
    Ok(out)
}

/// QEMU's command line with no window: `-display none`, whatever it had.
pub fn hidden(mut args: Vec<String>) -> Result<Vec<String>> {
    let at = args
        .iter()
        .position(|a| a == "-display")
        .filter(|&i| i + 1 < args.len())
        .ok_or_else(|| Error("stand-in: QEMU's command line has no -display".into()))?;
    args[at + 1] = "none".to_owned();
    Ok(args)
}

/// The value of `key` (such as `id=`) among a QEMU option's comma-separated parts.
fn option(value: &str, key: &str) -> Option<String> {
    value
        .split(',')
        .find_map(|part| part.strip_prefix(key))
        .map(str::to_owned)
}

/// `value` with `key`'s part set to `new`.
fn with_option(value: &str, key: &str, new: &str) -> String {
    value
        .split(',')
        .map(|part| {
            if part.starts_with(key) {
                format!("{key}{new}")
            } else {
                part.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// Takes away each `flag` whose value has `id=<id>`.
fn remove_with_id(out: &mut Vec<String>, flag: &str, id: &str) {
    let mut i = 0;
    while i + 1 < out.len() {
        if out[i] == flag && option(&out[i + 1], "id=").as_deref() == Some(id) {
            out.drain(i..i + 2);
        } else {
            i += 1;
        }
    }
}

/// Puts a made-up `id` in `folder`: this program by that name, which says that the user's number
/// is 0 and passes every other question to the system's `id` (B4).
pub fn install_root_id(folder: &Path) -> Result<()> {
    std::fs::create_dir_all(folder)?;
    let me = std::env::current_exe()?.canonicalize()?;
    std::os::unix::fs::symlink(me, folder.join("id"))?;
    Ok(())
}

/// Runs as the made-up `id`.
#[must_use]
pub fn root_id(args: &[String]) -> u8 {
    if args == ["-u"] {
        println!("0");
        return 0;
    }
    let failed = Command::new("/usr/bin/id").args(args).exec();
    eprintln!("alpha-qa, standing in for id: {failed}");
    70
}

/// Runs as the stand-in, with `args` after its name, and becomes the real QEMU. Returns only if
/// it could not, with the status to exit with.
#[must_use]
pub fn main(name: &Path, args: &[String]) -> u8 {
    match stand_in(name, args) {
        Ok(status) => status,
        Err(e) => {
            eprintln!("alpha-qa, standing in for QEMU: {e}");
            70
        }
    }
}

fn stand_in(name: &Path, args: &[String]) -> Result<u8> {
    let folder = name
        .parent()
        .ok_or_else(|| Error("stand-in: run by a name with no folder".into()))?;
    let settings = Settings::parse(&std::fs::read_to_string(folder.join(SETTINGS))?)?;
    let me = std::env::current_exe()?.canonicalize()?;
    refuse_itself(&settings.real, &me)?;
    refuse_itself(&settings.real, &name.canonicalize()?)?;
    if let (Change::Version(version), true) =
        (&settings.change, args.iter().any(|a| a == "--version"))
    {
        println!("QEMU emulator version {version}");
        println!("Copyright (c) 2003-2026 Fabrice Bellard and the QEMU Project developers");
        return Ok(0);
    }
    let mut command = Command::new(&settings.real);
    if args.iter().any(|a| a == "-serial") {
        std::fs::write(&settings.command_line, args.join("\n") + "\n")?;
        std::fs::write(&settings.pid, format!("{}\n", std::process::id()))?;
        command.args(final_args(args, &settings)?);
    } else {
        command.args(args);
    }
    let failed = command.exec();
    error(format!(
        "stand-in: {} could not be run: {failed}",
        settings.real.display()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(text: &str) -> Vec<String> {
        text.split(' ').map(str::to_owned).collect()
    }

    const QEMU: &str = "-machine q35 -cpu max -m 512M -object memory-backend-ram,id=onuma0,size=256M \
        -object memory-backend-ram,id=onuma1,size=256M -drive if=none,id=nvme0,format=raw,file=run/test-disk.img \
        -device nvme,serial=TESTDISK0001,drive=nvme0 -netdev user,id=net0,restrict=on,tftp=net \
        -device virtio-net-pci,netdev=net0,disable-legacy=on -vga std -display cocoa,show-cursor=on \
        -monitor none -serial file:intuence-log.txt";

    #[test]
    fn puts_the_monitor_on_the_socket() {
        let out = rewrite(&line(QEMU), Path::new("/t/m.sock"), &Change::Nothing).unwrap();
        let at = out.iter().position(|a| a == "-monitor").unwrap();
        assert_eq!(out[at + 1], "unix:/t/m.sock,server=on,wait=off");
        assert_eq!(out.len(), line(QEMU).len());
        let without = line(&QEMU.replace("-monitor none ", ""));
        assert!(rewrite(&without, Path::new("/t/m.sock"), &Change::Nothing).is_err());
    }

    #[test]
    fn never_lets_a_full_screen_through() {
        let filled = QEMU.replace(
            "-display cocoa,show-cursor=on",
            "-display cocoa,show-cursor=on,zoom-to-fit=on,full-screen=on",
        );
        assert!(full_screen(&line(&filled)));
        assert!(!full_screen(&line(QEMU)));
        let settings = Settings {
            real: PathBuf::from("/q/qemu"),
            socket: PathBuf::from("/t/m.sock"),
            command_line: PathBuf::from("/t/c.txt"),
            pid: PathBuf::from("/t/p.txt"),
            change: Change::Nothing,
            hidden: false,
        };
        let out = final_args(&line(&filled), &settings).unwrap();
        let at = out.iter().position(|a| a == "-display").unwrap();
        assert_eq!(out[at + 1], "none");
        assert!(!out.join(" ").contains("full-screen"));
        // Without a full screen and not hidden, its window stays as asked.
        let out = final_args(&line(QEMU), &settings).unwrap();
        assert!(out.contains(&"cocoa,show-cursor=on".to_owned()));
    }

    #[test]
    fn makes_each_change() {
        let socket = Path::new("/t/m.sock");
        let no_disk = rewrite(&line(QEMU), socket, &Change::Without("nvme,".into()))
            .unwrap()
            .join(" ");
        assert!(!no_disk.contains("nvme,") && !no_disk.contains("id=nvme0"));
        let no_card = rewrite(
            &line(QEMU),
            socket,
            &Change::Without("virtio-net-pci".into()),
        )
        .unwrap()
        .join(" ");
        assert!(!no_card.contains("virtio-net-pci") && !no_card.contains("-netdev"));
        assert!(rewrite(&line(QEMU), socket, &Change::Without("e1000".into())).is_err());
        let cpu = rewrite(&line(QEMU), socket, &Change::Cpu("max,smap=off".into()))
            .unwrap()
            .join(" ");
        assert!(cpu.contains("-cpu max,smap=off "));
        let memory = rewrite(&line(QEMU), socket, &Change::Memory(96))
            .unwrap()
            .join(" ");
        assert!(memory.contains("-m 96M ") && memory.matches("size=48M").count() == 2);
        assert!(rewrite(&line(QEMU), socket, &Change::Memory(97)).is_err());
        let screen = rewrite(&line(QEMU), socket, &Change::Screen(640, 480))
            .unwrap()
            .join(" ");
        assert!(screen.contains("-vga none -device VGA,xres=640,yres=480 "));
        let disk = rewrite(&line(QEMU), socket, &Change::Disk("/t/blank.img".into()))
            .unwrap()
            .join(" ");
        assert!(disk.contains("id=nvme0,format=raw,file=/t/blank.img "));
        let both = hidden(rewrite(&line(QEMU), socket, &Change::Screen(800, 600)).unwrap())
            .unwrap()
            .join(" ");
        assert!(both.contains("-display none ") && both.contains("xres=800,yres=600"));
        assert!(hidden(vec!["-m".into(), "128".into()]).is_err());
    }

    #[test]
    fn settings_read_back() {
        let settings = Settings {
            real: "/opt/q/bin/qemu-system-x86_64".into(),
            socket: "/t/m.sock".into(),
            command_line: "/t/command-line.txt".into(),
            pid: "/t/qemu.pid".into(),
            change: Change::Screen(800, 600),
            hidden: true,
        };
        assert_eq!(Settings::parse(&settings.to_text()).unwrap(), settings);
        assert_eq!(settings.to_text().lines().count(), SETTINGS_LINES);
        for change in [
            Change::Nothing,
            Change::Without("nvme,".into()),
            Change::Cpu("Westmere".into()),
            Change::Memory(64),
            Change::Disk("/t/b.img".into()),
            Change::Version("8.2.2".into()),
        ] {
            assert_eq!(Change::from_line(&change.to_line()).unwrap(), change);
        }
        assert!(Change::from_line("explode").is_err());
        assert!(Change::from_line("memory lots").is_err());
    }

    #[test]
    fn never_runs_itself() {
        let me = std::env::current_exe().unwrap();
        assert!(refuse_itself(&me, &me).is_err());
        let folder = crate::system::temporary("itself").unwrap();
        let link = folder.join(NAME);
        std::os::unix::fs::symlink(&me, &link).unwrap();
        assert!(
            refuse_itself(&link, &me)
                .unwrap_err()
                .0
                .contains("this tool itself")
        );
        let hard = folder.join("hard");
        if std::fs::hard_link(&me, &hard).is_ok() {
            assert!(refuse_itself(&hard, &me).is_err());
        }
        let other = folder.join("other");
        std::fs::write(&other, b"#!/bin/sh\n").unwrap();
        assert!(refuse_itself(&other, &me).is_ok());
        // Installing a stand-in whose real QEMU is the tool is refused at once.
        let settings = Settings {
            real: me.clone(),
            socket: folder.join("m.sock"),
            command_line: folder.join("c.txt"),
            pid: folder.join("p.txt"),
            change: Change::Nothing,
            hidden: false,
        };
        assert!(install(&folder.join("x"), &settings, true).is_err());
        std::fs::remove_dir_all(folder).unwrap();
    }
}
