//! D7: the size of QEMU's window at its first size, on macOS, where the system gives it without
//! any right being asked for (C3).
//!
//! One `osascript` script in JavaScript first asks whether the screen is on, unlocked and on the
//! console. If not, nothing more is asked, and D7 is "not run". Otherwise it lists the windows on
//! the screen, keeps only those whose owner is QEMU's process, found by the number the stand-in
//! recorded, and gives back only their width and height in points and the main display's size.
//! No window's name is read, and nothing of another program's window leaves the script. Nothing
//! is woken, unlocked, clicked or photographed.

use std::process::Command;
use std::time::Duration;

use crate::system;

/// The window's size, or why it was not read.
pub type Size = std::result::Result<Measured, String>;

/// QEMU's window and the main display, in points.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Measured {
    /// The window's width.
    pub width: u32,
    /// The window's height, its title bar included.
    pub height: u32,
    /// The main display's width.
    pub display_width: u32,
    /// The main display's height.
    pub display_height: u32,
}

/// The script. Its argument is QEMU's process number; it prints "locked", "asleep", "away", "none"
/// or four numbers.
const SCRIPT: &str = r"
ObjC.import('CoreGraphics');
ObjC.import('Foundation');
function run(argv) {
    var pid = parseInt(argv[0], 10);
    var session = ObjC.deepUnwrap(ObjC.castRefToObject($.CGSessionCopyCurrentDictionary()));
    if (!session) { return 'away'; }
    if (session['CGSSessionScreenIsLocked']) { return 'locked'; }
    if (!session['kCGSSessionOnConsoleKey']) { return 'away'; }
    var main = $.CGMainDisplayID();
    if ($.CGDisplayIsAsleep(main)) { return 'asleep'; }
    var list = ObjC.castRefToObject($.CGWindowListCopyWindowInfo($.kCGWindowListOptionOnScreenOnly, 0));
    for (var i = 0; i < list.count; i++) {
        var w = list.objectAtIndex(i);
        var owner = w.objectForKey('kCGWindowOwnerPID');
        if (!owner || owner.intValue !== pid) { continue; }
        var layer = w.objectForKey('kCGWindowLayer');
        if (layer && layer.intValue !== 0) { continue; }
        var b = ObjC.deepUnwrap(w.objectForKey('kCGWindowBounds'));
        return Math.round(b.Width) + ' ' + Math.round(b.Height) + ' ' +
            $.CGDisplayPixelsWide(main) + ' ' + $.CGDisplayPixelsHigh(main);
    }
    return 'none';
}
";

/// QEMU's window's size, for QEMU's process `pid`.
pub fn size(pid: u32) -> Size {
    if !cfg!(target_os = "macos") {
        return Err("the window's size is read on macOS only".to_owned());
    }
    let said = system::run(
        Command::new("/usr/bin/osascript")
            .args(["-l", "JavaScript", "-e", SCRIPT])
            .arg(pid.to_string()),
        Duration::from_secs(20),
    )
    .map_err(|e| e.0)?;
    if !said.ok() {
        return Err("osascript could not read the windows".to_owned());
    }
    parse(said.out.trim())
}

/// The script's answer.
fn parse(answer: &str) -> Size {
    match answer {
        "locked" => Err("the screen is locked, so it was not read".to_owned()),
        "asleep" => Err("the display is asleep, so it was not read".to_owned()),
        "away" => Err("the session is not on the console, so it was not read".to_owned()),
        "none" => Err("QEMU had no window on the screen".to_owned()),
        numbers => {
            let n: Vec<u32> = numbers.split(' ').filter_map(|w| w.parse().ok()).collect();
            match n.as_slice() {
                &[width, height, display_width, display_height] => Ok(Measured {
                    width,
                    height,
                    display_width,
                    display_height,
                }),
                _ => Err("the script's answer did not read".to_owned()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_each_answer_and_nothing_else() {
        assert_eq!(
            parse("640 432 1920 1080"),
            Ok(Measured {
                width: 640,
                height: 432,
                display_width: 1920,
                display_height: 1080
            })
        );
        assert!(parse("locked").unwrap_err().contains("locked"));
        assert!(parse("asleep").is_err());
        assert!(parse("away").is_err());
        assert!(parse("none").is_err());
        assert!(parse("640 432").is_err());
        assert!(parse("Terminal 640 432 1920").is_err());
    }

    #[test]
    fn the_script_reads_no_window_name() {
        assert!(!SCRIPT.contains("kCGWindowName"));
        assert!(!SCRIPT.contains("kCGWindowOwnerName"));
        assert!(!SCRIPT.contains("CGWindowListCreateImage"));
    }
}
