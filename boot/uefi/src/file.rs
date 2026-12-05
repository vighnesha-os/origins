//! Reading a whole file of the boot volume into memory of its own, with a limit on its size.
//!
//! What calls the firmware is behind [`Source`], so the order of the steps is tested on the build
//! host: the size is judged before anything is allocated, and nothing is left behind the file's end.

use crate::uefi::Status;

/// Bytes in a page.
const PAGE: usize = 4096;

/// An open file, and the memory it is read into.
pub trait Source {
    /// The size the file's information states.
    ///
    /// # Errors
    ///
    /// The firmware's status.
    fn size(&mut self) -> Result<u64, Status>;

    /// `pages` pages that nothing else uses, for as long as the machine runs.
    ///
    /// # Errors
    ///
    /// The firmware's status.
    fn allocate(&mut self, pages: usize) -> Result<&'static mut [u8], Status>;

    /// Reads the file's next bytes into `into`, and says how many.
    ///
    /// # Errors
    ///
    /// The firmware's status.
    fn read(&mut self, into: &mut [u8]) -> Result<usize, Status>;
}

/// Why a file was not read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileError {
    /// It is said to have this many bytes, which is none, or more than the caller takes. Nothing
    /// was allocated for it.
    Size(u64),
    /// It ended before the size it is said to have.
    Short,
    /// What the firmware returned.
    Firmware(Status),
}

impl From<Status> for FileError {
    fn from(status: Status) -> Self {
        Self::Firmware(status)
    }
}

/// A file, read whole into pages of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WholeFile {
    pages: &'static [u8],
    len: usize,
}

impl WholeFile {
    /// The file.
    pub fn bytes(&self) -> &'static [u8] {
        self.pages.get(..self.len).unwrap_or(&[])
    }

    /// The pages that hold it: the file at their start, and zeros from its end to theirs.
    pub const fn pages(&self) -> &'static [u8] {
        self.pages
    }
}

/// Reads all of `source`, which may have up to `limit` bytes, into fresh pages. What follows the
/// file in its last page is cleared after the file is read, whatever the firmware left there.
///
/// # Errors
///
/// [`FileError`]. A file that is too large is refused before anything is allocated.
pub fn read_whole(source: &mut impl Source, limit: u64) -> Result<WholeFile, FileError> {
    let size = source.size()?;
    let len = usize::try_from(size)
        .ok()
        .filter(|_| size != 0 && size <= limit)
        .ok_or(FileError::Size(size))?;
    let pages = source.allocate(len.div_ceil(PAGE))?;
    let no_room = FileError::Firmware(Status::OUT_OF_RESOURCES);
    let (file, rest) = pages.split_at_mut_checked(len).ok_or(no_room)?;
    let mut left = file;
    while !left.is_empty() {
        let read = source.read(left)?;
        if read == 0 {
            return Err(FileError::Short);
        }
        let too_much = FileError::Firmware(Status::DEVICE_ERROR);
        left = left.get_mut(read..).ok_or(too_much)?;
    }
    rest.fill(0);
    Ok(WholeFile { pages, len })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file in memory. It writes past the bytes it says it read, as far as it may, and notes what
    /// is asked of it.
    struct Fake {
        bytes: Vec<u8>,
        stated: u64,
        chunk: usize,
        at: usize,
        asked: Vec<&'static str>,
    }

    impl Fake {
        fn new(len: usize, chunk: usize) -> Self {
            Self {
                bytes: (0..len).map(|i| (i % 251) as u8 + 1).collect(),
                stated: len as u64,
                chunk,
                at: 0,
                asked: Vec::new(),
            }
        }
    }

    impl Source for Fake {
        fn size(&mut self) -> Result<u64, Status> {
            self.asked.push("size");
            Ok(self.stated)
        }

        fn allocate(&mut self, pages: usize) -> Result<&'static mut [u8], Status> {
            self.asked.push("allocate");
            // What was in the memory before: the file's bytes do not reach its end.
            Ok(Box::leak(vec![0xEE; pages * PAGE].into_boxed_slice()))
        }

        fn read(&mut self, into: &mut [u8]) -> Result<usize, Status> {
            self.asked.push("read");
            let left = &self.bytes[self.at..];
            let n = left.len().min(into.len()).min(self.chunk);
            into[..n].copy_from_slice(&left[..n]);
            self.at += n;
            Ok(n)
        }
    }

    #[test]
    fn a_file_is_read_whole_and_nothing_is_left_behind_it() {
        for (len, chunk) in [(1, 1), (4095, 4095), (4096, 100), (4097, 4096), (9000, 7)] {
            let mut source = Fake::new(len, chunk);
            let file = read_whole(&mut source, len as u64).unwrap();
            assert_eq!(file.bytes(), &source.bytes[..], "{len} bytes in {chunk}s");
            let (start, rest) = file.pages().split_at(len);
            assert_eq!(start, file.bytes());
            assert!(rest.iter().all(|&b| b == 0), "{len} bytes in {chunk}s");
            assert_eq!(file.pages().len(), len.next_multiple_of(PAGE));
            assert_eq!(source.asked[..2], ["size", "allocate"]);
        }
    }

    #[test]
    fn a_size_is_judged_before_anything_is_allocated() {
        for (stated, limit) in [(0, 100), (101, 100), (u64::MAX, u64::MAX >> 1)] {
            let mut source = Fake::new(10, 10);
            source.stated = stated;
            assert_eq!(
                read_whole(&mut source, limit),
                Err(FileError::Size(stated)),
                "{stated} of at most {limit}"
            );
            assert_eq!(source.asked, ["size"]);
        }
        assert!(read_whole(&mut Fake::new(100, 100), 100).is_ok());
    }

    #[test]
    fn a_file_shorter_than_it_says_is_refused() {
        let mut source = Fake::new(100, 60);
        source.stated = 101;
        assert_eq!(read_whole(&mut source, 4096), Err(FileError::Short));
        // A longer one gives what it said it has.
        source = Fake::new(100, 60);
        source.stated = 99;
        let file = read_whole(&mut source, 4096).unwrap();
        assert_eq!(file.bytes(), &source.bytes[..99]);
        assert!(file.pages()[99..].iter().all(|&b| b == 0));
    }
}
