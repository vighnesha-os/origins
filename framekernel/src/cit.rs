//! The Code Integrity Table: the images whose pages may ever be mapped executable, by the root of
//! each image's Merkle tree (ONBF §8.2; ADR-0002 Amendment 8, F3 to F5).
//!
//! The boot loader verifies a signature and describes the image in the boot info. This module makes
//! the table from that, once, at boot. Nothing adds to it afterwards, and no system call reaches it
//! (F5): [`Cit`] has one constructor, which takes the boot data, and no method that changes it.
//!
//! What the loader says of an image is trusted, and its shape is checked all the same: in
//! `origin_boot_info::check_cit_roots`, before anything the entry names is read, and here, where the
//! root is computed again from the page hashes. So a root the table holds is the root of the hashes
//! it holds, and pages are checked against those: each page of a sealed mapping the first time it is
//! filled (ADR-0005 K6), and here the first and the last, so that the image is known to lie where the
//! entry says, at both ends. An entry that fails any of it is refused, and so is one whose memory the
//! kernel has not kept; the boot goes on without it.

use core::fmt;

use origin_boot_info::{CitArrayError, CitRoot, CitRootError, MAX_CIT_ROOTS};

#[cfg(target_os = "none")]
use core::fmt::Write;
#[cfg(target_os = "none")]
use core::sync::atomic::{AtomicBool, Ordering};
#[cfg(target_os = "none")]
use origin_frame::early::{BootData, VerifiedImage};
#[cfg(target_os = "none")]
use origin_frame::once::SetOnce;
#[cfg(target_os = "none")]
use origin_frame::sealed::{NotSealed, SealedImage};

/// One image of the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Listed {
    /// The root of the Merkle tree over the whole file.
    root: [u8; 32],
    /// The file's length in bytes.
    len: u64,
    /// The pages of the file that may be mapped executable: the first, and how many.
    execute: (u64, u64),
    /// The hash of each of the file's pages, whose root is `root`.
    page_hashes: &'static [[u8; 32]],
}

/// Why an image the loader verified is not in the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The loader's entry has the wrong shape.
    Shape(CitRootError),
    /// The entry's root is not the root of its page hashes.
    Root,
    /// The image's page with this number is not what its hash says.
    Page(u64),
    /// The kernel does not keep the image's pages or those of its hashes, so anything may be in
    /// them.
    NotKept,
    /// The kernel keeps no more lists of checked pages.
    TooMany,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Shape(error) => say_shape(*error, f),
            Self::Root => f.write_str("its root is not that of its page hashes"),
            Self::Page(at) => write!(f, "page {at} is not what its hash says"),
            Self::NotKept => f.write_str("its memory was not kept"),
            Self::TooMany => f.write_str("there are too many"),
        }
    }
}

/// Says why an entry has the wrong shape. The words are here and not beside the check, because the
/// crate that checks is one of those whose object holds no formatting code (the no-panic check).
fn say_shape(error: CitRootError, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match error {
        CitRootError::Kind(kind) => write!(f, "kind {kind} is not supported"),
        CitRootError::Reserved => f.write_str("a reserved field is not zero"),
        CitRootError::ImageLength(len) => write!(f, "an image of {len} bytes"),
        CitRootError::ImageMemory(at) => {
            write!(f, "the image at {at:#x} is not whole pages of loader data")
        }
        CitRootError::PageHashCount(count) => {
            write!(f, "{count} page hashes do not fit the image's length")
        }
        CitRootError::PageHashMemory(at) => write!(
            f,
            "the page hashes at {at:#x} are not whole pages of loader data"
        ),
        CitRootError::ExecuteRange => {
            f.write_str("the executable range is not whole pages of the image")
        }
        CitRootError::Overlap => f.write_str("its memory is not its own"),
        CitRootError::Duplicate => f.write_str("an entry before it has the same root"),
    }
}

/// Why the loader's whole list is refused, in words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListRefusal(pub CitArrayError);

impl fmt::Display for ListRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            CitArrayError::Count(count) => {
                write!(f, "{count} entries, where {MAX_CIT_ROOTS} are the most")
            }
            CitArrayError::Address(at) => write!(f, "no list of entries may be at {at:#x}"),
        }
    }
}

impl Listed {
    /// Takes `entry`, whose shape has been checked, if its root is the root of `page_hashes` and
    /// the first and the last of `pages`, the image's, are the ones their hashes say.
    ///
    /// # Errors
    ///
    /// [`Refusal::Root`] or [`Refusal::Page`].
    pub fn check(
        entry: &CitRoot,
        pages: &[u8],
        page_hashes: &'static [[u8; 32]],
    ) -> Result<Self, Refusal> {
        if onbf_merkle::root_of_leaves(entry.image_len, page_hashes) != Ok(entry.root) {
            return Err(Refusal::Root);
        }
        for at in [0, entry.page_hash_count.saturating_sub(1)] {
            let right = u32::try_from(at).is_ok_and(|number| {
                pages
                    .chunks(onbf_merkle::BLOCK_SIZE)
                    .nth(number as usize)
                    .is_some_and(|page| page_is_right(page_hashes, number, page))
            });
            if !right {
                return Err(Refusal::Page(at));
            }
        }
        Ok(Self {
            root: entry.root,
            len: entry.image_len,
            execute: (entry.execute_offset / PAGE, entry.execute_len / PAGE),
            page_hashes,
        })
    }
}

/// Whether `page` is what `page_hashes` says page number `at` is: the one comparison of a page with
/// its hash, here for an image's ends and in `sealed` for each page that is touched.
pub fn page_is_right(page_hashes: &[[u8; 32]], at: u32, page: &[u8]) -> bool {
    page_hashes
        .get(at as usize)
        .is_some_and(|hash| onbf_merkle::leaf_hash(u64::from(at), page) == *hash)
}

/// The run of pages that may be mapped executable of the image with the root `root`, as the first
/// and how many: `None` if it is not among `images`. This is what a map asks the table (ADR-0005 K6).
pub fn executable<'a>(
    mut images: impl Iterator<Item = &'a Listed>,
    root: &[u8; 32],
) -> Option<(u64, u64)> {
    images
        .find(|listed| listed.root == *root)
        .map(|listed| listed.execute)
}

const PAGE: u64 = onbf_merkle::BLOCK_SIZE as u64;

/// A listed image as the boot names it: the first eight bytes of its root, and what it is.
impl fmt::Display for Listed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("root ")?;
        for byte in self.root.iter().take(8) {
            write!(f, "{byte:02x}")?;
        }
        let (first, count) = self.execute;
        write!(
            f,
            ": a program of {} bytes, {} pages, {count} of them executable from page {first}",
            self.len,
            self.page_hashes.len()
        )
    }
}

/// An image of the table, with its memory.
#[cfg(target_os = "none")]
#[derive(Debug)]
struct Image {
    listed: Listed,
    memory: SealedImage,
}

/// The table.
#[cfg(target_os = "none")]
#[derive(Debug)]
pub struct Cit {
    /// What became of each of the loader's entries, in its order; or why there are none.
    images: Result<[Option<Result<Image, Refusal>>; MAX_CIT_ROOTS], CitArrayError>,
}

#[cfg(target_os = "none")]
impl Cit {
    /// Makes the table from what the boot loader said. Called after the loader's memory was taken
    /// back: what the table names must not have gone with it.
    fn new(data: &BootData) -> Self {
        let images = data.verified_images().map(|images| {
            let mut slots = [const { None }; MAX_CIT_ROOTS];
            for (slot, image) in slots.iter_mut().zip(images) {
                *slot = Some(image.map_err(Refusal::Shape).and_then(list));
            }
            slots
        });
        Self { images }
    }

    /// The images, in the loader's order.
    fn images(&self) -> impl Iterator<Item = &Image> {
        self.images
            .iter()
            .flatten()
            .filter_map(|slot| slot.as_ref()?.as_ref().ok())
    }

    /// The memory of each image, in the loader's order: what a sealed memory object is made of.
    pub fn sealed(&self) -> impl Iterator<Item = &SealedImage> {
        self.images().map(|image| &image.memory)
    }

    /// The run of pages that may be mapped executable of the image with the root `root`, or `None` if
    /// the table does not list it, or if the boot proof of sealed images failed ([`withhold`]).
    pub fn executable(&self, root: &[u8; 32]) -> Option<(u64, u64)> {
        if WITHHELD.load(Ordering::Relaxed) {
            return None;
        }
        executable(self.images().map(|image| &image.listed), root)
    }
}

/// The entry of `image`, if its memory is the kernel's to keep and its root is right.
#[cfg(target_os = "none")]
fn list(image: VerifiedImage) -> Result<Image, Refusal> {
    let memory = SealedImage::new(image).map_err(|why| match why {
        NotSealed::NotKept => Refusal::NotKept,
        NotSealed::TooMany => Refusal::TooMany,
    })?;
    let listed = Listed::check(image.entry(), image.pages(), image.page_hashes())?;
    Ok(Image { listed, memory })
}

/// Set once, by [`start`].
#[cfg(target_os = "none")]
static CIT: SetOnce<Cit> = SetOnce::new();

/// The boot proof of sealed images failed (ADR-0013 R2).
#[cfg(target_os = "none")]
static WITHHELD: AtomicBool = AtomicBool::new(false);

/// From now on the table lists nothing to a map, so nothing more is mapped executable from an image:
/// what the boot proof of sealed images comes to if it fails.
#[cfg(target_os = "none")]
pub(crate) fn withhold() {
    WITHHELD.store(true, Ordering::Relaxed);
}

/// The table, once it has been made.
#[cfg(target_os = "none")]
pub fn table() -> Option<&'static Cit> {
    CIT.get()
}

/// Makes the table, once, and says what is in it, and what is not and why. The boot goes on either
/// way: nothing but a program's start needs the table (F3).
#[cfg(target_os = "none")]
pub fn start(com1: &mut dyn Write, data: &BootData) {
    let before = crate::time::monotonic_nanos();
    // A second call makes nothing: the table is the first one's.
    let _ = CIT.set(Cit::new(data));
    let took = crate::time::monotonic_nanos().saturating_sub(before) / 1000;
    let Some(cit) = table() else {
        return;
    };
    match &cit.images {
        Err(error) => {
            let _ = writeln!(
                com1,
                "origin-kernel: code integrity: the boot loader's list is refused: {}",
                ListRefusal(*error)
            );
        }
        Ok(images) => {
            for (i, image) in images.iter().flatten().enumerate() {
                let _ = match image {
                    Ok(Image { listed, .. }) => {
                        writeln!(com1, "origin-kernel: code integrity: image {i}: {listed}")
                    }
                    Err(why) => writeln!(
                        com1,
                        "origin-kernel: code integrity: image {i} is refused: {why}"
                    ),
                };
            }
        }
    }
    let _ = writeln!(
        com1,
        "origin-kernel: code integrity: {} in the table, in {took} us",
        cit.images().count()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An entry for `content`, with its whole pages and its page hashes.
    fn verified(content: &[u8]) -> (CitRoot, std::vec::Vec<u8>, &'static [[u8; 32]]) {
        let hashes = std::vec![[0u8; 32]; content.len().div_ceil(4096)].leak();
        let mut pages = content.to_vec();
        pages.resize(hashes.len() * 4096, 0);
        let root = onbf_merkle::root_and_leaves(content, hashes).unwrap();
        let entry = CitRoot {
            root,
            kind: 1,
            reserved: 0,
            image: 0x10_0000,
            image_len: content.len() as u64,
            page_hashes: 0x20_0000,
            page_hash_count: hashes.len() as u64,
            execute_offset: 0x2000,
            execute_len: 0x3000,
            reserved_tail: 0,
        };
        (entry, pages, hashes)
    }

    /// Each refusal is told from the others by its line alone, with the number it names.
    #[test]
    fn each_refusal_says_what_it_is() {
        let shapes = [
            (CitRootError::Kind(7), "kind 7 is"),
            (CitRootError::Reserved, "a reserved field"),
            (CitRootError::ImageLength(9), "an image of 9 bytes"),
            (CitRootError::ImageMemory(0x1001), "the image at 0x1001"),
            (CitRootError::PageHashCount(3), "3 page hashes"),
            (
                CitRootError::PageHashMemory(0x2001),
                "the page hashes at 0x2001",
            ),
            (CitRootError::ExecuteRange, "the executable range"),
            (CitRootError::Overlap, "its memory is not its own"),
            (CitRootError::Duplicate, "an entry before it"),
        ];
        for (error, words) in shapes {
            let said = std::format!("{}", Refusal::Shape(error));
            assert!(said.starts_with(words), "{said}");
        }
        for (error, words) in [
            (CitArrayError::Count(9), "9 entries, where 8 are the most"),
            (
                CitArrayError::Address(0x18),
                "no list of entries may be at 0x18",
            ),
        ] {
            assert_eq!(std::format!("{}", ListRefusal(error)), words);
        }
        for (refusal, words) in [
            (Refusal::Root, "its root"),
            (Refusal::Page(4), "page 4 is"),
            (Refusal::NotKept, "its memory was not kept"),
            (Refusal::TooMany, "there are too many"),
        ] {
            let said = std::format!("{refusal}");
            assert!(said.starts_with(words), "{said}");
        }
    }

    #[test]
    fn an_image_is_listed_with_its_hashes() {
        let content: std::vec::Vec<u8> = (0..700_001u32).map(|i| (i % 251) as u8).collect();
        let (entry, pages, hashes) = verified(&content);
        assert!(hashes.len() > 128, "the tree has two levels");
        let listed = Listed::check(&entry, &pages, hashes).unwrap();
        assert_eq!(listed.root, onbf_merkle::root(&content).unwrap());
        assert_eq!((listed.len, listed.execute), (700_001, (2, 3)));
        assert_eq!(listed.page_hashes, hashes);
        let said = std::format!("{listed}");
        let root: std::string::String = entry.root[..8]
            .iter()
            .map(|b| std::format!("{b:02x}"))
            .collect();
        assert_eq!(
            said,
            std::format!(
                "root {root}: a program of 700001 bytes, 171 pages, 3 of them executable from page 2"
            )
        );
    }

    /// A root that is not the hashes' own, a changed hash, one too few, and another length: each
    /// would leave a root in the table that no check of a page is against.
    #[test]
    fn a_root_that_is_not_its_hashes_is_refused() {
        let content = [0x5A; 3 * 4096 + 7];
        let (entry, pages, hashes) = verified(&content);
        let check = |entry: &CitRoot, hashes| Listed::check(entry, &pages, hashes);
        assert!(check(&entry, hashes).is_ok());

        let mut other = entry;
        other.root[31] ^= 1;
        assert_eq!(check(&other, hashes), Err(Refusal::Root));
        for at in 0..hashes.len() {
            let changed = hashes.to_vec().leak();
            changed[at][0] ^= 0x80;
            assert_eq!(check(&entry, changed), Err(Refusal::Root), "{at}");
        }
        assert_eq!(check(&entry, &hashes[1..]), Err(Refusal::Root));
        other = entry;
        other.image_len += 1;
        assert_eq!(check(&other, hashes), Err(Refusal::Root));
    }

    /// The table answers for the images it has and no other: the run of the image asked for, and
    /// nothing for a root that differs in one bit.
    #[test]
    fn the_table_is_asked_by_root() {
        let listed = |content: &[u8], execute| {
            let (mut entry, pages, hashes) = verified(content);
            (entry.execute_offset, entry.execute_len) = execute;
            Listed::check(&entry, &pages, hashes).unwrap()
        };
        let table = [
            listed(&[1; 9 * 4096], (0x2000, 0x3000)),
            listed(&[2; 5 * 4096], (0x1000, 0x1000)),
        ];
        let ask = |root: &[u8; 32]| executable(table.iter(), root);
        assert_eq!(ask(&table[0].root), Some((2, 3)));
        assert_eq!(ask(&table[1].root), Some((1, 1)));
        for bit in 0..256 {
            let mut other = table[0].root;
            other[bit / 8] ^= 1 << (bit % 8);
            assert_eq!(ask(&other), None, "bit {bit}");
        }
        assert_eq!(executable([].iter(), &table[0].root), None);
    }

    /// A page's hash covers its number: one page's bytes are right for that page alone, though another
    /// has the same, and a page past the list has no hash to be right by.
    #[test]
    fn a_page_is_right_only_under_its_own_number() {
        let content = [0x77; 4 * 4096];
        let (_, pages, hashes) = verified(&content);
        for at in 0..4 {
            assert!(page_is_right(hashes, at, &pages[..4096]), "{at}");
            assert!(!page_is_right(&hashes[1..], at, &pages[..4096]), "{at}");
        }
        assert!(!page_is_right(hashes, 4, &pages[..4096]));
        let mut changed = pages[..4096].to_vec();
        changed[4095] ^= 1;
        assert!(!page_is_right(hashes, 0, &changed));
        assert!(!page_is_right(hashes, 0, &pages[..4095]));
    }

    /// An image that is not where the entry says is refused: one changed byte in its first page, one
    /// in its last, one after the file's end, and an image a page off. A page between the ends is
    /// checked when it is first filled, and not here.
    #[test]
    fn an_image_that_is_not_there_is_refused() {
        let content: std::vec::Vec<u8> = (0..3 * 4096 + 7u32).map(|i| (i % 251) as u8).collect();
        let (entry, pages, hashes) = verified(&content);
        for (at, found) in [
            (0, Err(Refusal::Page(0))),
            (4095, Err(Refusal::Page(0))),
            (3 * 4096, Err(Refusal::Page(3))),
            (content.len(), Err(Refusal::Page(3))),
            (4 * 4096 - 1, Err(Refusal::Page(3))),
            (4096, Listed::check(&entry, &pages, hashes)),
        ] {
            let mut changed = pages.clone();
            changed[at] ^= 1;
            assert_eq!(Listed::check(&entry, &changed, hashes), found, "{at}");
        }
        assert!(Listed::check(&entry, &pages, hashes).is_ok());
        assert_eq!(
            Listed::check(&entry, &pages[4096..], hashes),
            Err(Refusal::Page(0))
        );
        assert_eq!(
            Listed::check(&entry, &pages[..3 * 4096], hashes),
            Err(Refusal::Page(3))
        );
        // The only page of a small image is both its first and its last.
        let (entry, pages, hashes) = verified(b"one page");
        assert!(Listed::check(&entry, &pages, hashes).is_ok());
        assert_eq!(
            Listed::check(&entry, &[0; 4096], hashes),
            Err(Refusal::Page(0))
        );
    }
}
