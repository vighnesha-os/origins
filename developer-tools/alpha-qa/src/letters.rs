//! Reading the machine's screen into letters.
//!
//! The pages are drawn in the kernel's console font, 8 by 16 pixels a letter, at a whole-number
//! scale from the screen's top left corner: twice its size on the package's 1280 by 800 screen,
//! which makes a page of 80 by 25 cells. The log, where it stands instead, is drawn at its own
//! size. A cell is folded back to 8 by 16 bits and looked up in a table of the glyphs the pages
//! use, `letters.txt`, copied from `framekernel/src/font.rs`. A cell found in no glyph is never
//! guessed: it stands as [`UNKNOWN`], and its row and column are named.

use std::collections::BTreeMap;

use crate::ppm::Image;
use crate::{Error, Result, error};

/// A glyph's width in pixels at its own size.
pub const WIDTH: usize = 8;
/// A glyph's height in pixels at its own size.
pub const HEIGHT: usize = 16;
/// What stands in the text for a cell that is no glyph of the table.
pub const UNKNOWN: char = '\u{fffd}';

/// A cell's pixels at the font's own size: bit `row * 8 + column` is set where it is drawn.
pub type Glyph = u128;

/// The glyphs the pages use, each with its letter.
#[derive(Debug, Clone, Default)]
pub struct Letters {
    by_glyph: BTreeMap<Glyph, char>,
    by_letter: BTreeMap<char, Glyph>,
}

/// What a screen holds, read at one scale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Screen {
    /// How many times the font's size each cell is.
    pub scale: usize,
    /// The rows of cells, each with its trailing spaces taken away.
    pub rows: Vec<String>,
    /// Each cell that is no glyph of the table, by its row and column from 0.
    pub unknown: Vec<(usize, usize)>,
}

impl Screen {
    /// The rows as one text, a row a line, with the empty rows at the end taken away.
    #[must_use]
    pub fn text(&self) -> String {
        let mut rows: &[String] = &self.rows;
        while rows.last().is_some_and(String::is_empty) {
            rows = &rows[..rows.len() - 1];
        }
        let mut text = rows.join("\n");
        text.push('\n');
        text
    }

    /// How many cells hold a letter of the table that is not a space.
    #[must_use]
    pub fn letters(&self) -> usize {
        self.rows
            .iter()
            .map(|row| row.chars().filter(|&c| c != ' ' && c != UNKNOWN).count())
            .sum()
    }
}

impl Letters {
    /// Reads the table: lines `U+XXXX`, each followed by 16 rows of 8 `.` or `#`; lines that begin
    /// with `#` before the first glyph are comments.
    pub fn parse(text: &str) -> Result<Self> {
        let mut letters = Self::default();
        let mut lines = text.lines().enumerate().peekable();
        while let Some((number, line)) = lines.next() {
            if line.starts_with('#') || line.is_empty() {
                continue;
            }
            let wrong = |what: &str| Error(format!("letters, line {}: {what}", number + 1));
            let letter = line
                .strip_prefix("U+")
                .and_then(|hex| u32::from_str_radix(hex, 16).ok())
                .and_then(char::from_u32)
                .ok_or_else(|| wrong("not a letter's name U+XXXX"))?;
            let mut glyph: Glyph = 0;
            for row in 0..HEIGHT {
                let (_, pixels) = lines
                    .next()
                    .ok_or_else(|| wrong("a glyph with fewer than 16 rows"))?;
                if pixels.len() != WIDTH || pixels.chars().any(|c| c != '.' && c != '#') {
                    return Err(wrong("a glyph's row that is not 8 of '.' and '#'"));
                }
                for (column, pixel) in pixels.chars().enumerate() {
                    if pixel == '#' {
                        glyph |= 1 << (row * WIDTH + column);
                    }
                }
            }
            if letters.by_letter.insert(letter, glyph).is_some() {
                return Err(wrong("a letter given twice"));
            }
            if let Some(other) = letters.by_glyph.insert(glyph, letter) {
                return Err(wrong(&format!("the same glyph as {other:?}")));
            }
        }
        if !letters.by_letter.contains_key(&' ') {
            return error("letters: no space among them");
        }
        Ok(letters)
    }

    /// How many letters the table has.
    #[must_use]
    pub fn len(&self) -> usize {
        self.by_letter.len()
    }

    /// Whether the table is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.by_letter.is_empty()
    }

    /// The glyph of `letter`, if the table has it.
    #[must_use]
    pub fn glyph(&self, letter: char) -> Option<Glyph> {
        self.by_letter.get(&letter).copied()
    }

    /// Reads `image` at `scale` from its top left corner, as many whole cells as it holds.
    #[must_use]
    pub fn read_at(&self, image: &Image, scale: usize) -> Screen {
        let background = image.background();
        let (cell_width, cell_height) = (WIDTH * scale, HEIGHT * scale);
        let columns = image.width / cell_width.max(1);
        let rows = image.height / cell_height.max(1);
        let mut screen = Screen {
            scale,
            rows: Vec::with_capacity(rows),
            unknown: Vec::new(),
        };
        for row in 0..rows {
            let mut text = String::with_capacity(columns);
            for column in 0..columns {
                let glyph = fold(
                    image,
                    background,
                    column * cell_width,
                    row * cell_height,
                    scale,
                );
                match self.by_glyph.get(&glyph) {
                    Some(&letter) => text.push(letter),
                    None => {
                        text.push(UNKNOWN);
                        screen.unknown.push((row, column));
                    }
                }
            }
            screen.rows.push(text.trim_end_matches(' ').to_owned());
        }
        screen
    }

    /// Reads `image` at the scale a page of 80 by 25 cells would have on it, and at the font's own
    /// size, and gives the reading with the most letters and the fewest unknown cells.
    #[must_use]
    pub fn read(&self, image: &Image) -> Screen {
        let page = (image.width / (80 * WIDTH)).min(image.height / (25 * HEIGHT));
        let mut best = self.read_at(image, 1);
        if page > 1 {
            let other = self.read_at(image, page);
            let score = |s: &Screen| s.letters() as i64 - 4 * s.unknown.len() as i64;
            if score(&other) >= score(&best) {
                best = other;
            }
        }
        best
    }

    /// Draws `rows` of text at `scale` in `ink` on `paper`, as the kernel draws a page: for tests,
    /// and for a person who wants to see what a reading means. A letter the table lacks is refused.
    pub fn draw(
        &self,
        rows: &[&str],
        columns: usize,
        scale: usize,
        ink: [u8; 3],
        paper: [u8; 3],
    ) -> Result<Image> {
        let mut image = Image::filled(columns * WIDTH * scale, rows.len() * HEIGHT * scale, paper);
        for (row, text) in rows.iter().enumerate() {
            for (column, letter) in text.chars().enumerate().take(columns) {
                let glyph = self
                    .glyph(letter)
                    .ok_or_else(|| Error(format!("letters: no glyph for {letter:?}")))?;
                for bit in 0..WIDTH * HEIGHT {
                    if glyph & (1 << bit) != 0 {
                        let x = (column * WIDTH + bit % WIDTH) * scale;
                        let y = (row * HEIGHT + bit / WIDTH) * scale;
                        for dy in 0..scale {
                            for dx in 0..scale {
                                image.set(x + dx, y + dy, ink);
                            }
                        }
                    }
                }
            }
        }
        Ok(image)
    }
}

/// The cell at `x`, `y` folded to the font's own size: a bit is set where the middle of its
/// `scale` by `scale` square is not the background.
fn fold(image: &Image, background: [u8; 3], x: usize, y: usize, scale: usize) -> Glyph {
    let mut glyph: Glyph = 0;
    for bit in 0..WIDTH * HEIGHT {
        let px = x + (bit % WIDTH) * scale + scale / 2;
        let py = y + (bit / WIDTH) * scale + scale / 2;
        if image.pixel(px, py).is_some_and(|p| differs(p, background)) {
            glyph |= 1 << bit;
        }
    }
    glyph
}

/// Whether `pixel` is far enough from `background` to be drawn.
fn differs(pixel: [u8; 3], background: [u8; 3]) -> bool {
    let distance: u32 = pixel
        .iter()
        .zip(background)
        .map(|(&a, b)| u32::from(a.abs_diff(b)))
        .sum();
    distance > 96
}

#[cfg(test)]
mod tests {
    use super::*;

    fn letters() -> Letters {
        Letters::parse(include_str!("../tests/fixtures/letters.txt")).unwrap()
    }

    #[test]
    fn the_table_has_what_the_pages_need() {
        let letters = letters();
        for letter in "Intuence Operating System 0.1.0-dev, build 0 .X? RESULT: 86 of 87".chars() {
            assert!(letters.glyph(letter).is_some(), "{letter:?}");
        }
        assert!(letters.glyph('j').is_some());
        assert!(letters.glyph('\u{a7}').is_none());
    }

    /// The kernel's console font, `framekernel/src/font.rs`, read when the test runs and never
    /// compiled in: each printable ASCII glyph of its sheet, with its letter.
    fn font() -> Vec<(char, Glyph)> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let source = std::fs::read_to_string(root.join("framekernel/src/font.rs")).unwrap();
        let sheet = &source[source.find("const SHEET").unwrap()..];
        let sheet = &sheet[..sheet.find("];").unwrap()];
        let rows: Vec<&str> = sheet
            .lines()
            .filter_map(|l| l.trim().strip_prefix('"')?.strip_suffix("\","))
            .collect();
        assert_eq!(rows.len(), 12 * HEIGHT);
        (0..95u8)
            .map(|cell| {
                let (band, k) = (usize::from(cell / 8), usize::from(cell % 8));
                let mut glyph: Glyph = 0;
                for row in 0..HEIGHT {
                    let pixels = rows[band * HEIGHT + row].split(' ').nth(k).unwrap();
                    for (column, pixel) in pixels.chars().enumerate() {
                        if pixel == '#' {
                            glyph |= 1 << (row * WIDTH + column);
                        }
                    }
                }
                (char::from(0x20 + cell), glyph)
            })
            .collect()
    }

    #[test]
    fn the_table_has_every_printable_glyph_of_the_font() {
        // Report 6 (TASKS item 258): rows read "rasteri?er" and "ob?ects", since the table had 73
        // of the font's 95 printable glyphs. The font's replacement glyph, drawn for any byte it
        // has no glyph for, stays out of the table: a cell drawn with it is named as unknown.
        let letters = letters();
        for (letter, glyph) in font() {
            assert_eq!(letters.glyph(letter), Some(glyph), "{letter:?}");
        }
    }

    #[test]
    fn reads_what_it_draws_at_both_sizes() {
        let letters = letters();
        let rows = ["  Running 87 checks.", "  3 Processors   ....X..", ""];
        for scale in [1, 2, 3] {
            let image = letters
                .draw(&rows, 30, scale, [230, 230, 230], [11, 17, 26])
                .unwrap();
            let screen = letters.read_at(&image, scale);
            assert_eq!(
                screen.rows,
                ["  Running 87 checks.", "  3 Processors   ....X..", ""]
            );
            assert!(screen.unknown.is_empty());
        }
    }

    #[test]
    fn reads_a_coloured_letter_as_any_other() {
        let letters = letters();
        let image = letters
            .draw(&["X"], 1, 2, [220, 40, 40], [0, 0, 0])
            .unwrap();
        assert_eq!(letters.read_at(&image, 2).rows, ["X"]);
    }

    #[test]
    fn names_a_cell_it_does_not_know() {
        let letters = letters();
        let mut image = letters
            .draw(&["ab"], 2, 2, [255, 255, 255], [0, 0, 0])
            .unwrap();
        image.set(WIDTH * 2 + 1, 1, [255, 255, 255]);
        let screen = letters.read_at(&image, 2);
        assert_eq!(screen.rows, [format!("a{UNKNOWN}")]);
        assert_eq!(screen.unknown, [(0, 1)]);
    }

    #[test]
    fn picks_the_page_scale_where_the_page_is() {
        let letters = letters();
        let rows: Vec<String> = (0..25).map(|n| format!("  row {n} of the page")).collect();
        let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
        let image = letters
            .draw(&rows, 80, 2, [200, 200, 200], [11, 17, 26])
            .unwrap();
        let screen = letters.read(&image);
        assert_eq!(screen.scale, 2);
        assert_eq!(screen.rows[24], "  row 24 of the page");
    }

    #[test]
    fn refuses_a_broken_table() {
        assert!(Letters::parse("U+0041\n........\n").is_err());
        assert!(Letters::parse("U+0020\n........\n").is_err());
        assert!(Letters::parse("A\n").is_err());
        let space = format!("U+0020\n{}", "........\n".repeat(16));
        assert!(Letters::parse(&space).is_ok());
        assert!(Letters::parse(&format!("{space}{space}")).is_err());
        let wrong_row = format!("U+0020\n{}..x.....\n", "........\n".repeat(15));
        assert!(Letters::parse(&wrong_row).is_err());
    }
}
