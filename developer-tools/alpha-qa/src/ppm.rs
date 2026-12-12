//! The pictures QEMU's monitor writes with `screendump`: binary PPM (`P6`), eight bits a colour.

use crate::{Result, error};

/// A picture, three bytes a pixel (red, green, blue), row by row from the top left.
#[derive(Clone, PartialEq, Eq)]
pub struct Image {
    /// Pixels in a row.
    pub width: usize,
    /// Rows.
    pub height: usize,
    /// `width * height * 3` bytes.
    pub rgb: Vec<u8>,
}

impl std::fmt::Debug for Image {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Image({} by {})", self.width, self.height)
    }
}

/// The largest picture read: far above any screen the package's machine is given.
const MOST_PIXELS: usize = 8192 * 8192;

impl Image {
    /// A picture of one colour.
    #[must_use]
    pub fn filled(width: usize, height: usize, colour: [u8; 3]) -> Self {
        let mut rgb = Vec::with_capacity(width * height * 3);
        for _ in 0..width * height {
            rgb.extend_from_slice(&colour);
        }
        Self { width, height, rgb }
    }

    /// The pixel at `x`, `y`, or `None` outside the picture.
    #[must_use]
    pub fn pixel(&self, x: usize, y: usize) -> Option<[u8; 3]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let at = (y * self.width + x) * 3;
        Some([self.rgb[at], self.rgb[at + 1], self.rgb[at + 2]])
    }

    /// Sets the pixel at `x`, `y`; outside the picture it does nothing.
    pub fn set(&mut self, x: usize, y: usize, colour: [u8; 3]) {
        if x < self.width && y < self.height {
            let at = (y * self.width + x) * 3;
            self.rgb[at..at + 3].copy_from_slice(&colour);
        }
    }

    /// The part of the picture `width` by `height` from `x`, `y`, cut at its edges.
    #[must_use]
    pub fn crop(&self, x: usize, y: usize, width: usize, height: usize) -> Self {
        let width = width.min(self.width.saturating_sub(x));
        let height = height.min(self.height.saturating_sub(y));
        let mut rgb = Vec::with_capacity(width * height * 3);
        for row in y..y + height {
            let at = (row * self.width + x) * 3;
            rgb.extend_from_slice(&self.rgb[at..at + width * 3]);
        }
        Self { width, height, rgb }
    }

    /// The colour most pixels have, from every seventh pixel: the page's background.
    #[must_use]
    pub fn background(&self) -> [u8; 3] {
        let mut counts: std::collections::BTreeMap<[u8; 3], usize> = Default::default();
        let pixels = self.width * self.height;
        let mut i = 0;
        while i < pixels {
            let at = i * 3;
            *counts
                .entry([self.rgb[at], self.rgb[at + 1], self.rgb[at + 2]])
                .or_default() += 1;
            i += 7;
        }
        counts
            .into_iter()
            .max_by_key(|&(_, n)| n)
            .map_or([0, 0, 0], |(colour, _)| colour)
    }

    /// The picture as a `P6` file.
    #[must_use]
    pub fn to_ppm(&self) -> Vec<u8> {
        let mut out = format!("P6\n{} {}\n255\n", self.width, self.height).into_bytes();
        out.extend_from_slice(&self.rgb);
        out
    }
}

/// Reads a `P6` file with a largest value of 255, as QEMU writes it. Comments in its head are
/// skipped; anything else that is not such a file is refused.
pub fn parse(bytes: &[u8]) -> Result<Image> {
    let mut at = 0;
    let mut fields = [0usize; 3];
    if bytes.get(..2) != Some(b"P6") {
        return error("not a binary PPM picture (no P6 at its start)");
    }
    at += 2;
    for field in &mut fields {
        loop {
            match bytes.get(at) {
                Some(b) if b.is_ascii_whitespace() => at += 1,
                Some(b'#') => {
                    while bytes.get(at).is_some_and(|&b| b != b'\n') {
                        at += 1;
                    }
                }
                _ => break,
            }
        }
        let start = at;
        while bytes.get(at).is_some_and(u8::is_ascii_digit) {
            at += 1;
        }
        let digits = std::str::from_utf8(&bytes[start..at]).unwrap_or("");
        *field = match digits.parse() {
            Ok(n) if digits.len() <= 6 => n,
            _ => return error("a PPM picture whose head has no number where one belongs"),
        };
    }
    // One white-space byte ends the head.
    if !bytes.get(at).is_some_and(u8::is_ascii_whitespace) {
        return error("a PPM picture whose head does not end in white space");
    }
    at += 1;
    let [width, height, most] = fields;
    if most != 255 {
        return error(format!(
            "a PPM picture with {most} as its largest value, not 255"
        ));
    }
    if width == 0 || height == 0 || width.saturating_mul(height) > MOST_PIXELS {
        return error(format!("a PPM picture of {width} by {height} pixels"));
    }
    let size = width * height * 3;
    match bytes.get(at..) {
        Some(rest) if rest.len() == size => Ok(Image {
            width,
            height,
            rgb: rest.to_vec(),
        }),
        Some(rest) => error(format!(
            "a PPM picture of {width} by {height} with {} bytes of pixels, not {size}",
            rest.len()
        )),
        None => error("a PPM picture with no pixels"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_it_writes() {
        let mut image = Image::filled(3, 2, [1, 2, 3]);
        image.set(2, 1, [200, 100, 50]);
        let read = parse(&image.to_ppm()).unwrap();
        assert_eq!(read, image);
        assert_eq!(read.pixel(2, 1), Some([200, 100, 50]));
        assert_eq!(read.pixel(3, 0), None);
    }

    #[test]
    fn skips_comments_in_the_head() {
        let mut bytes = b"P6\n# made by a test\n2 1\n255\n".to_vec();
        bytes.extend_from_slice(&[9, 9, 9, 8, 8, 8]);
        let read = parse(&bytes).unwrap();
        assert_eq!((read.width, read.height), (2, 1));
        assert_eq!(read.pixel(1, 0), Some([8, 8, 8]));
    }

    #[test]
    fn refuses_what_is_not_one() {
        assert!(parse(b"P3\n1 1\n255\n0 0 0").is_err());
        assert!(parse(b"P6\n1 1\n65535\n\0\0\0\0\0\0").is_err());
        assert!(parse(b"P6\n2 2\n255\n\0\0\0").is_err());
        assert!(parse(b"P6\n0 2\n255\n").is_err());
        assert!(parse(b"P6\n99999999 2\n255\n").is_err());
        assert!(parse(b"P6").is_err());
    }

    #[test]
    fn crops_and_finds_the_background() {
        let mut image = Image::filled(10, 10, [5, 5, 5]);
        image.set(4, 4, [255, 255, 255]);
        let part = image.crop(3, 3, 3, 3);
        assert_eq!((part.width, part.height), (3, 3));
        assert_eq!(part.pixel(1, 1), Some([255, 255, 255]));
        assert_eq!(image.crop(8, 8, 5, 5).width, 2);
        assert_eq!(image.background(), [5, 5, 5]);
    }
}
