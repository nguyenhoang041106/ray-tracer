//! A finished picture, still as amounts of light.

use crate::vec3::Color;
use std::sync::Mutex;
use std::thread;

#[derive(Clone, Debug, PartialEq)]
pub struct Image {
    width: usize,
    height: usize,
    /// Row by row from the top left.
    pixels: Vec<Color>,
}

impl Image {
    /// Asks `color_at` for every pixel by column and row. That many threads
    /// ask at the same time, each for one row after another. Panics if there
    /// are no pixels or no threads.
    pub fn from_fn(
        width: usize,
        height: usize,
        threads: usize,
        color_at: impl Fn(usize, usize) -> Color + Sync,
    ) -> Image {
        assert!(
            width > 0 && height > 0,
            "a picture needs at least one pixel, not {width} by {height}"
        );
        assert!(threads > 0, "a picture needs at least one thread");
        let mut pixels = vec![Color::ZERO; width * height];
        // Rows take different times, so a thread takes the next one whenever
        // it is done with one.
        let rows = Mutex::new(pixels.chunks_mut(width).enumerate());
        let next_row = || rows.lock().unwrap().next();
        thread::scope(|scope| {
            for _ in 0..threads.min(height) {
                scope.spawn(|| {
                    while let Some((y, row)) = next_row() {
                        for (x, pixel) in row.iter_mut().enumerate() {
                            *pixel = color_at(x, y);
                        }
                    }
                });
            }
        });
        Image {
            width,
            height,
            pixels,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn pixel(&self, x: usize, y: usize) -> Color {
        self.pixels[y * self.width + x]
    }

    /// Red, green and blue of every pixel as a file or a screen wants them.
    pub fn to_rgb8(&self) -> Vec<u8> {
        self.pixels
            .iter()
            .flat_map(|color| [color.x, color.y, color.z])
            .map(srgb_byte)
            .collect()
    }
}

/// Screens do not show twice the light for twice the number. The sRGB
/// standard says which number stands for which amount of light.
fn srgb_byte(light: f64) -> u8 {
    let light = light.clamp(0.0, 1.0);
    let encoded = if light <= 0.003_130_8 {
        12.92 * light
    } else {
        1.055 * light.powf(1.0 / 2.4) - 0.055
    };
    (encoded * 255.0).round() as u8
}
