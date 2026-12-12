//! What the start does to the computer it runs on: QEMU's sockets (H1), the person's own values
//! in what the package writes (E9, A3), and the person's folders before and after (F3).
//!
//! The person's values are read from the system, held in memory, and never written anywhere: a
//! result names only the kind of value found, never the value. Nothing here changes a setting.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

use crate::system;

/// QEMU's internet sockets, each as its kind and state alone ("TCP LISTEN", "UDP"): no address,
/// no user. An error says why they were not listed.
pub fn sockets(pid: u32) -> std::result::Result<Vec<String>, String> {
    let said = system::run(
        Command::new("lsof").args(["-nP", "-a", "-p", &pid.to_string(), "-i"]),
        Duration::from_secs(20),
    )
    .map_err(|e| e.0)?;
    // lsof ends with status 1 when it finds nothing to list.
    if !said.ok() && !said.out.trim().is_empty() {
        return Err("lsof could not list QEMU's sockets".to_owned());
    }
    Ok(said
        .out
        .lines()
        .skip(1)
        .map(|line| {
            let words: Vec<&str> = line.split_whitespace().collect();
            let kind = words
                .iter()
                .find(|w| matches!(**w, "TCP" | "UDP"))
                .copied()
                .unwrap_or("other");
            if line.contains("(LISTEN)") {
                format!("{kind} LISTEN")
            } else {
                kind.to_owned()
            }
        })
        .collect())
}

/// Where the project's own public address is read from, from the repository's root: the
/// package's source of `START-HERE.txt`. A value that stands only inside that address, as a
/// user name can stand in the name of a GitHub organisation, is the project's, not the
/// person's.
pub const PUBLIC_ADDRESS_SOURCE: &str = "developer-tools/alpha-package/src/START-HERE.txt";

/// Each GitHub address in `text`, cut to its owner and repository, once.
#[must_use]
pub fn public_addresses(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for (at, _) in text.match_indices("https://github.com/") {
        let rest = &text[at..];
        let end = rest
            .find(|c: char| c.is_whitespace() || matches!(c, ')' | '>' | '"' | '\'' | '`'))
            .unwrap_or(rest.len());
        let parts: Vec<&str> = rest[..end].split('/').take(5).collect();
        if parts.len() == 5 && parts[3..].iter().all(|p| !p.is_empty()) {
            let address = parts.join("/");
            if !found.contains(&address) {
                found.push(address);
            }
        }
    }
    found
}

/// The person's own values, which nothing of the package may hold, and the project's public
/// addresses, inside which a value is not looked for.
#[derive(Default)]
pub struct Personal {
    values: Vec<(&'static str, String)>,
    public: Vec<String>,
}

impl std::fmt::Debug for Personal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // The values themselves are never shown.
        write!(
            f,
            "Personal({} values of kinds {:?})",
            self.values.len(),
            self.kinds()
        )
    }
}

impl Personal {
    /// Reads them from the system: the user's name and home folder, the computer's names, its
    /// network addresses, and on macOS its serial number.
    #[must_use]
    pub fn read() -> Self {
        let mut personal = Self::default();
        let said = |program: &str, args: &[&str]| {
            system::run(Command::new(program).args(args), Duration::from_secs(20))
                .ok()
                .filter(system::Said::ok)
                .map(|s| s.out)
        };
        if let Some(user) = said("id", &["-un"]) {
            personal.add("user name", user.trim());
        }
        if let Some(home) = std::env::var_os("HOME") {
            personal.add("home folder", &home.to_string_lossy());
        }
        if let Some(host) = said("hostname", &[]) {
            personal.add("computer name", host.trim());
            personal.add("computer name", host.trim().split('.').next().unwrap_or(""));
        }
        if cfg!(target_os = "macos") {
            for key in ["ComputerName", "LocalHostName"] {
                if let Some(name) = said("scutil", &["--get", key]) {
                    personal.add("computer name", name.trim());
                }
            }
            if let Some(ioreg) = said("ioreg", &["-c", "IOPlatformExpertDevice", "-d", "2"]) {
                for line in ioreg
                    .lines()
                    .filter(|l| l.contains("\"IOPlatformSerialNumber\""))
                {
                    if let Some(serial) = line.rsplit('"').nth(1) {
                        personal.add("serial number", serial);
                    }
                }
            }
        }
        let interfaces = said("ifconfig", &["-a"]).or_else(|| said("/sbin/ifconfig", &["-a"]));
        for line in interfaces.unwrap_or_default().lines() {
            let words: Vec<&str> = line.split_whitespace().collect();
            match words.as_slice() {
                ["ether", mac, ..] => personal.add("network address", mac),
                ["inet", ip, ..] | ["inet6", ip, ..] => {
                    let ip = ip.split('%').next().unwrap_or(ip);
                    if !matches!(ip, "127.0.0.1" | "::1" | "fe80::1") {
                        personal.add("network address", ip);
                    }
                }
                _ => {}
            }
        }
        personal
    }

    /// The same values, not looked for inside the project's `public` addresses.
    #[must_use]
    pub fn outside(mut self, public: Vec<String>) -> Self {
        self.public = public;
        self
    }

    /// Adds a value, if it is long enough to mean something in a search.
    fn add(&mut self, kind: &'static str, value: &str) {
        let value = value.trim();
        if value.len() >= 3 && !self.values.iter().any(|(_, v)| v == value) {
            self.values.push((kind, value.to_owned()));
        }
    }

    /// The kinds of value it holds.
    #[must_use]
    pub fn kinds(&self) -> Vec<&'static str> {
        let mut kinds: Vec<&'static str> = self.values.iter().map(|(k, _)| *k).collect();
        kinds.dedup();
        kinds
    }

    /// The kinds of value that stand in `text`, each once; never the values.
    #[must_use]
    pub fn found_in(&self, text: &str) -> Vec<&'static str> {
        let mut lower = text.to_ascii_lowercase();
        for address in &self.public {
            lower = lower.replace(&address.to_ascii_lowercase(), " ");
        }
        let mut kinds = Vec::new();
        for (kind, value) in &self.values {
            if lower.contains(&value.to_ascii_lowercase()) && !kinds.contains(kind) {
                kinds.push(*kind);
            }
        }
        kinds
    }
}

/// The places the person's own files are looked at for F3: the home folder's top and the folders
/// of it where programs keep what they write, and the temporary folders.
#[must_use]
pub fn places() -> Vec<PathBuf> {
    let mut places = Vec::new();
    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        for sub in [
            "",
            ".config",
            ".cache",
            ".local/share",
            "Library/Preferences",
            "Library/Saved Application State",
            "Library/Application Support",
            "Library/Caches",
        ] {
            places.push(home.join(sub));
        }
    }
    places.push(std::env::temp_dir());
    places.push(PathBuf::from("/tmp"));
    places
}

/// Each entry at the top of `places`, with when it last changed.
#[must_use]
pub fn snapshot(places: &[PathBuf]) -> BTreeMap<PathBuf, Option<SystemTime>> {
    let mut entries = BTreeMap::new();
    for place in places {
        let Ok(read) = std::fs::read_dir(place) else {
            continue;
        };
        for entry in read.flatten() {
            let changed = entry.metadata().ok().and_then(|m| m.modified().ok());
            entries.insert(entry.path(), changed);
        }
    }
    entries
}

/// What changed between two snapshots, outside `own` (this tool's folders): the entries whose
/// names say QEMU or the product, by name with the home folder as `~`, and a count of the others,
/// which other programs may have written.
#[must_use]
pub fn changed(
    before: &BTreeMap<PathBuf, Option<SystemTime>>,
    after: &BTreeMap<PathBuf, Option<SystemTime>>,
    own: &[PathBuf],
) -> (Vec<String>, usize) {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let mut ours = Vec::new();
    let mut others = 0;
    for (path, when) in after {
        if before.get(path) == Some(when) || own.iter().any(|o| path.starts_with(o)) {
            continue;
        }
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        if name.starts_with("alpha-qa-") {
            // This tool's own temporary folders, which it deletes.
            continue;
        }
        if ["qemu", "intuence"].iter().any(|w| name.contains(w)) {
            let shown = match &home {
                Some(home) if path.starts_with(home) => Path::new("~")
                    .join(path.strip_prefix(home).unwrap_or(path))
                    .display()
                    .to_string(),
                _ => path.display().to_string(),
            };
            ours.push(shown);
        } else {
            others += 1;
        }
    }
    (ours, others)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_kinds_and_never_values() {
        let mut personal = Personal::default();
        personal.add("user name", "someone");
        personal.add("network address", "AA:BB:CC:DD:EE:01");
        personal.add("user name", "x");
        assert_eq!(personal.kinds(), ["user name", "network address"]);
        let found = personal.found_in("intuence-kernel: mac aa:bb:cc:dd:ee:01 for SOMEONE");
        assert_eq!(found, ["user name", "network address"]);
        assert!(personal.found_in("nothing of theirs").is_empty());
        assert!(!format!("{personal:?}").contains("someone"));
    }

    #[test]
    fn a_value_inside_the_projects_address_is_the_projects() {
        let page = "Report it at https://github.com/someone-os/project/issues, please.";
        let public = public_addresses(page);
        assert_eq!(public, ["https://github.com/someone-os/project"]);
        let mut personal = Personal::default();
        personal.add("user name", "someone");
        let personal = personal.outside(public);
        assert!(personal.found_in(page).is_empty());
        assert_eq!(personal.found_in("Built by someone."), ["user name"]);
        assert_eq!(
            personal.found_in("https://github.com/someone/other"),
            ["user name"]
        );
        assert!(public_addresses("https://github.com/ and https://github.com/x").is_empty());
    }

    #[test]
    fn a_new_file_of_ours_is_named_and_others_are_counted() {
        let folder = system::temporary("places").unwrap();
        let places = vec![folder.clone()];
        let before = snapshot(&places);
        std::fs::write(folder.join("qemu-leftover.txt"), b"x").unwrap();
        std::fs::write(folder.join("someone-elses.txt"), b"x").unwrap();
        let after = snapshot(&places);
        let (ours, others) = changed(&before, &after, &[]);
        assert_eq!(ours.len(), 1);
        assert!(ours[0].ends_with("qemu-leftover.txt"));
        assert_eq!(others, 1);
        assert_eq!(
            changed(&before, &after, std::slice::from_ref(&folder)),
            (Vec::new(), 0)
        );
        std::fs::remove_dir_all(folder).unwrap();
    }
}
