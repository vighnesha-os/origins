//! The first frame a program draws (ADR-0021 G4, TASKS item 240): an ocean at dawn. It is one function of
//! the screen's size, so whoever draws it at that size has the same pixels, at every boot. It has no text,
//! no name and no logo.
//!
//! - **The sky,** the upper half: even bands, from deep blue at the top to pale yellow at the horizon.
//! - **The sun,** half above the horizon, in the middle: rows of pixels, by integer arithmetic, with a glow
//!   around it that lets the sky through.
//! - **The sea,** the lower half: bands of darker blue that widen toward whoever looks. The last one reaches
//!   the last line of every screen, so a line that is missing there shows.
//! - **The sun's reflection:** a column of short strips that let the sea through.

use crate::{Rect, Surface, color};

/// The sky's bands, from the top of the screen to the horizon.
const SKY: [u32; 12] = [
    color::rgb(0x14, 0x1E, 0x4A),
    color::rgb(0x1F, 0x2B, 0x5E),
    color::rgb(0x2F, 0x3A, 0x72),
    color::rgb(0x45, 0x49, 0x82),
    color::rgb(0x60, 0x58, 0x8E),
    color::rgb(0x80, 0x67, 0x94),
    color::rgb(0xA2, 0x76, 0x94),
    color::rgb(0xC2, 0x87, 0x8F),
    color::rgb(0xDC, 0x9B, 0x88),
    color::rgb(0xEE, 0xB2, 0x84),
    color::rgb(0xF8, 0xCB, 0x8C),
    color::rgb(0xFC, 0xE2, 0xA4),
];

/// The sea's bands, from the horizon to the bottom of the screen.
const SEA: [u32; 10] = [
    color::rgb(0x5A, 0x78, 0x9C),
    color::rgb(0x4A, 0x6A, 0x92),
    color::rgb(0x3C, 0x5C, 0x87),
    color::rgb(0x30, 0x4F, 0x7B),
    color::rgb(0x26, 0x43, 0x6E),
    color::rgb(0x1E, 0x38, 0x61),
    color::rgb(0x17, 0x2E, 0x54),
    color::rgb(0x12, 0x25, 0x47),
    color::rgb(0x0D, 0x1D, 0x3B),
    color::rgb(0x09, 0x16, 0x30),
];

const SUN: u32 = color::rgb(0xFF, 0xF6, 0xDC);
/// The sun's glow: how far it reaches, in eighths of the sun's radius, and its colour.
const GLOW: [(i32, u32); 3] = [
    (20, color::argb(0x20, 0xFF, 0xE8, 0xB0)),
    (15, color::argb(0x30, 0xFF, 0xE8, 0xB0)),
    (11, color::argb(0x48, 0xFF, 0xF0, 0xC8)),
];

/// The reflection's strips, from the horizon down: how wide each is, and how far to the right of the middle,
/// in hundredths of the sun's width.
const STRIPS: [(i32, i32); 16] = [
    (96, 0),
    (70, -4),
    (88, 3),
    (58, 6),
    (80, -5),
    (46, -9),
    (72, 5),
    (54, 10),
    (64, -8),
    (38, 4),
    (60, 9),
    (44, -12),
    (50, 2),
    (30, 12),
    (42, -6),
    (26, 5),
];
/// The colour of the first strip, whose alpha the later ones have less and less of.
const REFLECTION: (u8, u8, u8) = (0xFF, 0xEC, 0xC0);
const STRONGEST: i32 = 0xD0;

/// The size at which the frame's CRC is proven, the usual one of a virtual machine's screen.
pub const FIRST_FRAME_WIDTH: i32 = 1280;
/// Its lines.
pub const FIRST_FRAME_HEIGHT: i32 = 800;
/// The CRC-32 of the frame's pixels at that size, each as its four bytes, little-endian. A host test of the
/// kernel's proves it, with the kernel's own CRC-32, and `cargo xtask` asks it of QEMU's picture.
pub const FIRST_FRAME_CRC: u32 = 0xc1df_e321;

/// Draws the frame on all of `s`.
///
/// Its coordinates saturate, as drawing coordinates may, because a release build checks for
/// overflow (TASKS item 22). Each is within the surface's sides, so none does, and the pixels are
/// those of plain arithmetic. The parts are numbered by ranges as long as their lists.
pub fn first_frame(s: &mut Surface<'_>) {
    let (width, height) = (s.width(), s.height());
    let horizon = height / 2;
    let sea = height.saturating_sub(horizon);

    let sky = SKY.len() as i32;
    for (colour, k) in SKY.into_iter().zip(0..sky) {
        let (from, to) = (share(horizon, k, sky), share(horizon, k + 1, sky));
        s.fill_rect(Rect::new(0, from, width, to.saturating_sub(from)), colour);
    }

    let radius = (width.min(height) / 7).max(1);
    for (reach, colour) in GLOW {
        half_disc(s, horizon, radius.saturating_mul(reach) / 8, |s, row| {
            s.blend_rect(row, colour)
        });
    }
    half_disc(s, horizon, radius, |s, row| s.fill_rect(row, SUN));

    let bands = SEA.len() as i32;
    for (colour, k) in SEA.into_iter().zip(0..bands) {
        let from = horizon.saturating_add(widening(sea, k, bands));
        let to = horizon.saturating_add(widening(sea, k + 1, bands));
        s.fill_rect(Rect::new(0, from, width, to.saturating_sub(from)), colour);
    }

    let strips = STRIPS.len() as i32;
    let (red, green, blue) = REFLECTION;
    let sun = radius.saturating_mul(2);
    for ((wide, right), k) in STRIPS.into_iter().zip(0..strips) {
        let from = horizon.saturating_add(widening(sea, k, strips));
        let to = horizon.saturating_add(widening(sea, k + 1, strips));
        let across = share(sun, wide, 100);
        let alpha = STRONGEST * (strips - k) / strips;
        s.blend_rect(
            Rect::new(
                (width.saturating_sub(across) / 2).saturating_add(share(sun, right, 100)),
                from,
                across,
                to.saturating_sub(from).saturating_add(1) / 2,
            ),
            color::argb(alpha as u8, red, green, blue),
        );
    }
}

/// `k` of `parts` equal parts of `whole`, so that the last one ends at `whole` itself.
fn share(whole: i32, k: i32, parts: i32) -> i32 {
    (i64::from(whole) * i64::from(k) / i64::from(parts)) as i32
}

/// Where part `k` of `parts` of `whole` begins, if each is wider than the one before by as much as the
/// first is wide. The last one ends at `whole` itself.
fn widening(whole: i32, k: i32, parts: i32) -> i32 {
    share(whole, k * (k + 1), parts * (parts + 1))
}

/// Gives `draw` the rows of the upper half of a disc of `radius` in the middle of the screen, which stands
/// on the line above `horizon`: every pixel whose middle is no farther from the disc's than `radius`.
fn half_disc(
    s: &mut Surface<'_>,
    horizon: i32,
    radius: i32,
    draw: impl Fn(&mut Surface<'_>, Rect),
) {
    let width = s.width();
    // In half pixels: a row's middle is an odd number of them above the horizon. So is a pixel's beside
    // the middle of a screen of even width. One of odd width has a pixel there.
    // Unsigned, as the root of a signed number can panic. The squares saturate because a release
    // build checks for overflow (TASKS item 22): twice a positive `i32`, squared, fits a `u64`, so
    // neither does while there are rows. `up` is less than `reach`, so neither does the difference.
    let reach = u64::from(radius.unsigned_abs()) * 2;
    for row in 0..radius {
        let up = u64::from(row.unsigned_abs()) * 2 + 1;
        let across = reach
            .saturating_mul(reach)
            .saturating_sub(up.saturating_mul(up))
            .isqrt() as i32;
        let pixels = if width % 2 == 0 {
            across.saturating_add(1) / 2 * 2
        } else {
            across / 2 * 2 + 1
        };
        draw(
            s,
            Rect::new(
                width.saturating_sub(pixels) / 2,
                horizon.saturating_sub(1).saturating_sub(row),
                pixels,
                1,
            ),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    extern crate std;
    use std::vec::Vec;

    /// The frame at `width` by `height`, as its lines.
    fn lines(width: i32, height: i32) -> Vec<Vec<u32>> {
        let mut pixels = std::vec![0u32; (width * height) as usize];
        let mut s = Surface::new(&mut pixels, width, height, width).unwrap();
        first_frame(&mut s);
        pixels.chunks(width as usize).map(<[u32]>::to_vec).collect()
    }

    /// How many lines each run of one colour has, down the screen's first column.
    fn runs(lines: &[Vec<u32>]) -> Vec<(u32, usize)> {
        let mut runs: Vec<(u32, usize)> = Vec::new();
        for line in lines {
            match runs.last_mut() {
                Some((colour, count)) if *colour == line[0] => *count += 1,
                _ => runs.push((line[0], 1)),
            }
        }
        runs
    }

    /// Sizes of real screens, some with an odd number of pixels or lines, and some smaller than any.
    const SIZES: [(i32, i32); 9] = [
        (1280, 800),
        (1367, 771),
        (1366, 768),
        (1080, 1920),
        (640, 480),
        (321, 199),
        (7, 5),
        (3, 64),
        (1, 1),
    ];

    #[test]
    fn the_frame_covers_every_pixel_of_every_size() {
        for (width, height) in SIZES {
            let lines = lines(width, height);
            assert_eq!(lines.len(), height as usize);
            assert!(
                lines.iter().flatten().all(|pixel| pixel >> 24 == 0xFF),
                "{width} by {height}"
            );
        }
    }

    #[test]
    fn the_last_band_of_the_sea_reaches_the_last_line() {
        // Its line is the sea's own colour at both ends, so a line that is missing is seen.
        for (width, height) in SIZES {
            let lines = lines(width, height);
            let last = lines.last().unwrap();
            if width > 8 {
                assert_eq!(last[0], SEA[9], "{width} by {height}");
                assert_eq!(last.last(), Some(&SEA[9]), "{width} by {height}");
            }
            assert_ne!(last[0], 0, "{width} by {height}");
        }
    }

    #[test]
    fn the_sky_has_even_bands_and_the_sea_s_widen() {
        // 800 lines, and 771, whose halves no number of these bands divides.
        for (width, height) in [(1280, 800), (1367, 771)] {
            let lines = lines(width, height);
            let runs = runs(&lines);
            let colours: Vec<u32> = runs.iter().map(|(colour, _)| *colour).collect();
            assert_eq!(colours, [SKY.as_slice(), SEA.as_slice()].concat());
            let (sky, sea) = runs.split_at(SKY.len());
            let thick = |band: &[(u32, usize)]| band.iter().map(|b| b.1).collect::<Vec<_>>();
            let (sky, sea) = (thick(sky), thick(sea));
            assert_eq!(sky.iter().sum::<usize>(), (height / 2) as usize);
            assert!(sky.iter().max().unwrap() - sky.iter().min().unwrap() <= 1);
            assert!(sea.windows(2).all(|two| two[0] < two[1]), "{sea:?}");
        }
    }

    #[test]
    fn the_sun_stands_half_above_the_horizon_in_the_middle() {
        // A screen of even width has no pixel in its middle, and one of odd width has.
        for (width, height) in [(1280, 800), (1367, 771), (321, 199)] {
            let lines = lines(width, height);
            let horizon = (height / 2) as usize;
            let radius = (width.min(height) / 7) as usize;
            let mut above = 0;
            for (up, line) in lines[..horizon].iter().rev().enumerate() {
                // The sky, its glow and the sun are the same from both sides.
                assert!(line.iter().eq(line.iter().rev()), "{width}: {up} above");
                let sun = line.iter().filter(|pixel| **pixel == SUN).count();
                assert_eq!(sun > 0, up < radius, "{width}: {up} above");
                if up == 0 {
                    assert!(sun.abs_diff(2 * radius) <= 1, "{width}: {sun} at its foot");
                    above = sun;
                }
                assert!(sun <= above, "{width}: {up} above");
                above = sun;
            }
            assert!(lines[horizon..].iter().flatten().all(|pixel| *pixel != SUN));
        }
    }

    #[test]
    fn the_reflection_lets_the_sea_through() {
        let (width, height) = (1280, 800);
        let lines = lines(width, height);
        let middle = (width / 2) as usize;
        let sea = &lines[(height / 2) as usize..];
        // It lies on some lines and not on others, and its colour is of neither alone.
        let on: Vec<bool> = sea.iter().map(|line| line[middle] != line[0]).collect();
        assert!(on[0] && on.iter().filter(|on| !**on).count() > 100);
        let (red, green, blue) = REFLECTION;
        assert!(
            sea.iter()
                .flatten()
                .all(|pixel| *pixel != color::rgb(red, green, blue))
        );
    }
}
