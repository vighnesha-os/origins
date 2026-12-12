//! The package's files, put together from what a build made.
//!
//! Everything is in one folder, so that a system which unpacks a ZIP file where it lies leaves
//! one thing beside it. The names are fixed here, because the launcher, the first page and the
//! tests all say them.

use crate::launcher::{self, Texts};
use crate::manifest::{self, Identity};
use crate::notices;
use crate::zip::{self, Entry};

/// The folder that holds the boot partition's files.
pub const BOOT_FOLDER: &str = "boot";
/// The disk the storage proofs read and write.
pub const TEST_DISK: &str = "test-disk.img";
/// The folder QEMU's own network serves files from.
pub const NETWORK_FOLDER: &str = "net";
/// The folder, made at the first start, for what the machine writes to.
pub const RUN_FOLDER: &str = "run";
/// The firmware's variables, in [`RUN_FOLDER`].
pub const FIRMWARE_VARIABLES: &str = "firmware-variables.fd";
/// The record of the last start: what the machine said on its serial port.
pub const LOG: &str = "intuence-log.txt";
/// The record of the start before that.
pub const LOG_BEFORE: &str = "intuence-log-before.txt";

/// What a build made, for [`write`].
#[derive(Clone, Debug)]
pub struct Parts {
    /// The release, and what it was built from.
    pub identity: Identity,
    /// What the files for the person say.
    pub texts: Texts,
    /// The boot partition's files, named from its root.
    pub boot: Vec<Entry>,
    /// The test disk's image.
    pub test_disk: Vec<u8>,
    /// The files QEMU's own network serves.
    pub network: Vec<Entry>,
    /// This project's licences, by the names they have in the repository.
    pub licences: Vec<Entry>,
}

/// The package's name: its ZIP file's, without the ending, and its folder's. It says which commit
/// it is, and that nobody has published it (the ruling of 2026-12-03, §10).
#[must_use]
pub fn name(product: &str, version: &str, commit: &str) -> String {
    let product = product.to_ascii_lowercase().replace(' ', "-");
    let commit = commit.get(..12).unwrap_or(commit);
    format!("{product}-{version}-{commit}-not-for-publication")
}

/// `entries`, each in `folder`.
fn below(folder: &str, entries: &[Entry]) -> Vec<Entry> {
    entries
        .iter()
        .map(|entry| Entry {
            name: format!("{folder}/{}", entry.name),
            ..entry.clone()
        })
        .collect()
}

/// The package's files, named from its folder, the manifest first.
#[must_use]
pub fn files(parts: &Parts) -> Vec<Entry> {
    let mut entries = launcher::write(&parts.texts);
    entries.extend(below(BOOT_FOLDER, &parts.boot));
    entries.push(Entry {
        name: TEST_DISK.into(),
        bytes: parts.test_disk.clone(),
        executable: false,
    });
    entries.extend(below(NETWORK_FOLDER, &parts.network));
    entries.extend_from_slice(&parts.licences);
    entries.push(Entry {
        name: notices::NAME.into(),
        bytes: notices::write().into_bytes(),
        executable: false,
    });
    let manifest = manifest::write(&parts.identity, &entries);
    // First in the file, as APPNOTE §4.1.11 advises for a manifest.
    entries.insert(
        0,
        Entry {
            name: manifest::NAME.into(),
            bytes: manifest.into_bytes(),
            executable: false,
        },
    );
    entries
}

/// The package's ZIP file, whose folder is `folder`.
///
/// # Errors
///
/// [`zip::Error`], for a file's name that some system would not unpack where another does.
pub fn write(parts: &Parts, folder: &str) -> Result<Vec<u8>, zip::Error> {
    zip::write(&below(folder, &files(parts)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str, bytes: &[u8]) -> Entry {
        Entry {
            name: name.into(),
            bytes: bytes.into(),
            executable: false,
        }
    }

    fn parts() -> Parts {
        Parts {
            identity: Identity {
                release: "The system 1.2.3, build 0".into(),
                commit: "0123456789abcdef".into(),
                compiler: "rustc 9".into(),
            },
            texts: Texts {
                name: "The System".into(),
                version: "1.2.3, build 0".into(),
                limits: vec!["Never use it.".into()],
                result: "The result: ".into(),
                passed: "All passed.".into(),
                expected: "as expected.".into(),
                parts: "The parts: ".into(),
                verdict: "result: ".into(),
                last_line: "the end".into(),
                late: "came late".into(),
                timer_wrong: ": the timer is wrong".into(),
                too_little: "too little memory: ".into(),
                unmeasured: "not measured: ".into(),
                unmeasured_text: vec!["It was not measured.".into()],
                stops: crate::launcher::EXAMPLE_STOPS,
            },
            boot: vec![file("EFI/BOOT/BOOTX64.EFI", b"loader")],
            test_disk: b"disk".into(),
            network: vec![file("initramfs.tar", b"tar")],
            licences: vec![file("LICENSE-MIT", b"mit")],
        }
    }

    #[test]
    fn the_name_says_the_commit_and_that_it_is_not_published() {
        assert_eq!(
            name("The System", "1.2.3-dev", "0123456789abcdef"),
            "the-system-1.2.3-dev-0123456789ab-not-for-publication"
        );
    }

    /// The names in the central directory, in order, read by their place in each record.
    fn names(zip: &[u8]) -> Vec<String> {
        let end = zip.len() - 22;
        let long = |at: usize| u32::from_le_bytes(zip[at..at + 4].try_into().unwrap()) as usize;
        let mut at = long(end + 16);
        let mut names = Vec::new();
        while at < end {
            let length = usize::from(u16::from_le_bytes(
                zip[at + 28..at + 30].try_into().unwrap(),
            ));
            names.push(String::from_utf8(zip[at + 46..at + 46 + length].into()).unwrap());
            at += 46 + length;
        }
        names
    }

    #[test]
    fn every_file_is_in_the_one_folder_and_the_manifest_is_first() {
        let zip = write(&parts(), "p").unwrap();
        assert_eq!(
            names(&zip),
            [
                "p/MANIFEST.txt",
                "p/START-HERE.txt",
                "p/start.cmd",
                "p/start.sh",
                "p/boot/EFI/BOOT/BOOTX64.EFI",
                "p/test-disk.img",
                "p/net/initramfs.tar",
                "p/LICENSE-MIT",
                "p/THIRD-PARTY.txt",
            ]
        );
        // The manifest names every other file, by its name below the folder.
        let text = String::from_utf8_lossy(&zip);
        for name in &names(&zip)[1..] {
            let line = format!("  {}\n", name.strip_prefix("p/").unwrap());
            assert!(text.contains(&line), "{line:?}");
        }
    }

    #[test]
    fn a_changed_byte_in_any_part_changes_the_package() {
        let zip = write(&parts(), "p").unwrap();
        let mut changed = [(); 6].map(|()| parts());
        changed[0].boot[0].bytes[0] ^= 1;
        changed[1].test_disk[0] ^= 1;
        changed[2].network[0].bytes[0] ^= 1;
        changed[3].licences[0].bytes[0] ^= 1;
        changed[4].identity.commit.push('0');
        changed[5].texts.version.push('0');
        for parts in &changed {
            assert_ne!(write(parts, "p").unwrap(), zip);
        }
        assert_eq!(write(&parts(), "p").unwrap(), zip);
    }
}
