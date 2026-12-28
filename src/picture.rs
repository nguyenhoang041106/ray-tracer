//! A picture from a file, to put on things.

use crate::srgb;
use crate::vec3::{Color, Vec3};
use crate::{png, ppm};

#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    width: usize,
    height: usize,
    /// Row by row from the top left, as sRGB numbers.
    pixels: Vec<[u8; 3]>,
}

impl Picture {
    /// Panics if there are not that many pixels, or none.
    pub fn new(width: usize, height: usize, pixels: Vec<[u8; 3]>) -> Picture {
        assert!(
            !pixels.is_empty() && pixels.len() == width * height,
            "{} pixels do not make a picture of {width} by {height}",
            pixels.len()
        );
        Picture {
            width,
            height,
            pixels,
        }
    }

    /// Reads what a PNG or PPM file holds.
    pub fn read(file: &[u8]) -> Result<Picture, String> {
        if file.starts_with(png::SIGNATURE) {
            png::decode(file)
        } else if file.starts_with(b"P6") {
            ppm::decode(file)
        } else {
            Err("it is neither a PNG nor a PPM file that starts with P6".to_string())
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    /// By column and row from the top left.
    pub fn pixel(&self, x: usize, y: usize) -> [u8; 3] {
        self.pixels[y * self.width + x]
    }

    /// The light at a place, where (0, 0) is the lower left corner and (1, 1)
    /// the upper right one. Between the middles of four pixels it is a mix.
    pub fn color_at(&self, x: f64, y: f64) -> Color {
        let (left, right, x) = neighbours(x, self.width);
        let (above, below, y) = neighbours(1.0 - y, self.height);
        let light = |x, y| {
            let [red, green, blue] = self.pixel(x, y).map(srgb::to_light);
            Vec3::new(red, green, blue)
        };
        let upper = light(left, above).lerp(light(right, above), x);
        let lower = light(left, below).lerp(light(right, below), x);
        upper.lerp(lower, y)
    }
}

/// The two pixels in a row of `count` that are closest to a place from 0 to
/// 1, and how far it is on the way from one to the other.
fn neighbours(place: f64, count: usize) -> (usize, usize, f64) {
    let place = (place * count as f64 - 0.5).clamp(0.0, (count - 1) as f64);
    let first = place as usize;
    (first, (first + 1).min(count - 1), place - first as f64)
}

/// Whether a file may have this size.
pub fn check_size(width: usize, height: usize) -> Result<(), String> {
    const MOST: usize = 100_000_000;
    match width.checked_mul(height) {
        Some(0) => Err("it has no pixels".to_string()),
        Some(1..=MOST) => Ok(()),
        _ => Err(format!(
            "{width} by {height} pixels is too large, more than 100 million"
        )),
    }
}
