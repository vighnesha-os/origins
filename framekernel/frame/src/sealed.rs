//! The memory of an image the boot loader verified, as ring 3 may be given it (ADR-0005 K5; TASKS
//! item 244): its pages as they lie, read-only, and never anything else.
//!
//! [`SealedImage`] is made here only, from what the framework itself read of the loader's list
//! ([`VerifiedImage`], which no caller can make), and only if the frame allocator keeps that
//! memory for good. [`UserSpace::map_sealed`] maps that type and nothing else. So the safe kernel
//! above can map an image's pages into a process, and can name no other physical memory that way.
//!
//! **Whether a page is what its hash says is the kernel's to find out,** before it is entered
//! ([`UserSpace::enter_sealed`]). What this module keeps of that is two bits a page, found right and found
//! wrong, and the rule that a page that was not found right is never entered. Both stay as they are
//! for as long as the machine runs: nothing changes the page, and nothing repairs it yet (ADR-0005 K6).
//!
//! [`UserSpace::map_sealed`]: crate::userspace::UserSpace::map_sealed
//! [`UserSpace::enter_sealed`]: crate::userspace::UserSpace::enter_sealed
#![forbid(unsafe_code)]

use core::ops::Deref;
use core::sync::atomic::{AtomicUsize, Ordering};

use origin_boot_info::{MAX_CIT_ROOTS, MAX_PROGRAM_IMAGE};
use origin_paging::PAGE;

use crate::addr::PhysAddr;
use crate::early::VerifiedImage;
use crate::memory;
use crate::sealedpage::PageSet;

/// Pages of the largest image, one bit each.
type Pages = PageSet<{ (MAX_PROGRAM_IMAGE / PAGE / 64) as usize }>;

/// What the pages of one image were found to be, when they were compared with their hashes.
#[derive(Debug)]
struct Checked {
    right: Pages,
    wrong: Pages,
}

/// The images a boot proof makes of one of the loader's ([`SealedImage::with_page_hashes`]).
const PROOF_IMAGES: usize = 4;

/// The most sealed images of one boot: the loader's list, and the proof's.
const IMAGES: usize = MAX_CIT_ROOTS + PROOF_IMAGES;

/// What each sealed image was found to be, in the order they were made.
static CHECKED: [Checked; IMAGES] = [const {
    Checked {
        right: Pages::new(),
        wrong: Pages::new(),
    }
}; IMAGES];

/// How many of them have been given out.
static MADE: AtomicUsize = AtomicUsize::new(0);

/// Those of one more sealed image, or `None` after the last.
fn unchecked() -> Option<&'static Checked> {
    let next = MADE
        .try_update(Ordering::Relaxed, Ordering::Relaxed, |made| {
            (made < IMAGES).then_some(made + 1)
        })
        .ok()?;
    CHECKED.get(next)
}

/// Why there is no sealed image to map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotSealed {
    /// The frame allocator does not keep its memory, so anything may come to be in it.
    NotKept,
    /// There are as many as a boot has.
    TooMany,
}

/// An image's pages, which nothing writes and no allocator hands out for as long as the machine runs.
#[derive(Debug)]
pub struct SealedImage {
    image: VerifiedImage,
    /// What its pages are checked against, and the root of these hashes: the image's own, but for a
    /// boot proof's.
    page_hashes: &'static [[u8; 32]],
    root: [u8; 32],
    checked: &'static Checked,
}

impl SealedImage {
    /// `image`, if its pages and its page hashes are kept.
    ///
    /// # Errors
    ///
    /// [`NotSealed`].
    pub fn new(image: VerifiedImage) -> Result<Self, NotSealed> {
        let kept = |(base, pages)| memory::is_run_kept(PhysAddr::new(base), pages);
        if !image
            .entry()
            .memory()
            .is_some_and(|runs| runs.into_iter().all(kept))
        {
            return Err(NotSealed::NotKept);
        }
        Ok(Self {
            image,
            page_hashes: image.page_hashes(),
            root: image.entry().root,
            checked: unchecked().ok_or(NotSealed::TooMany)?,
        })
    }

    /// The same pages, to be checked against `page_hashes`, whose root is `root`: for the boot proof
    /// alone. It needs images whose pages are not what their hashes say, when no image may be written;
    /// one that the Code Integrity Table does not list; and ones of which no page was compared yet. Its
    /// pages have been found neither right nor wrong, whatever `self`'s have.
    ///
    /// # Errors
    ///
    /// [`NotSealed::TooMany`].
    pub fn with_page_hashes(
        &self,
        page_hashes: &'static [[u8; 32]],
        root: [u8; 32],
    ) -> Result<Self, NotSealed> {
        Ok(Self {
            image: self.image,
            page_hashes,
            root,
            checked: unchecked().ok_or(NotSealed::TooMany)?,
        })
    }

    /// Its root, which the Code Integrity Table is asked for.
    pub const fn root(&self) -> &[u8; 32] {
        &self.root
    }

    /// How many pages it has: at most as many as the largest image.
    pub fn pages(&self) -> u32 {
        u32::try_from(self.image.page_hashes().len()).unwrap_or(0)
    }

    /// The bytes of page `at`.
    pub fn page(&self, at: u32) -> Option<&'static [u8]> {
        self.image
            .pages()
            .as_chunks::<{ PAGE as usize }>()
            .0
            .get(at as usize)
            .map(<[u8; PAGE as usize]>::as_slice)
    }

    /// What its pages are to be checked against, in page order.
    pub const fn page_hashes(&self) -> &'static [[u8; 32]] {
        self.page_hashes
    }

    /// Whether page `at` has been found to be what its hash says ([`mark_right`](Self::mark_right)).
    pub fn is_right(&self, at: u32) -> bool {
        self.checked.right.has(at)
    }

    /// Page `at` is what its hash says: the caller has compared them.
    pub fn mark_right(&self, at: u32) {
        self.checked.right.add(at);
    }

    /// How many of its pages have been found right.
    pub fn right(&self) -> u64 {
        self.checked.right.count()
    }

    /// Whether page `at` has been found not to be what its hash says ([`mark_wrong`](Self::mark_wrong)).
    pub fn is_wrong(&self, at: u32) -> bool {
        self.checked.wrong.has(at)
    }

    /// Page `at` is not what its hash says: the caller has compared them. Returns whether this is the
    /// first that is known of it.
    pub fn mark_wrong(&self, at: u32) -> bool {
        self.checked.wrong.add(at)
    }

    /// How many of its pages have been found wrong.
    pub fn wrong(&self) -> u64 {
        self.checked.wrong.count()
    }

    /// Where page `at` is. The caller has an `at` of this image's.
    pub(crate) fn phys(&self, at: u32) -> PhysAddr {
        PhysAddr::new(self.image.entry().image + u64::from(at) * PAGE)
    }
}

/// A sealed image, told from another by which one it is, and not by what is in it.
#[derive(Clone, Copy, Debug)]
pub struct ImageRef(pub &'static SealedImage);

impl PartialEq for ImageRef {
    fn eq(&self, other: &Self) -> bool {
        core::ptr::eq(self.0, other.0)
    }
}

impl Eq for ImageRef {}

impl Deref for ImageRef {
    type Target = SealedImage;

    fn deref(&self) -> &SealedImage {
        self.0
    }
}
