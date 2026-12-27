//! Which kind of file to write.

use crate::image::Image;
use crate::{png, ppm};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Png,
    Ppm,
}

impl Format {
    /// Goes by the ending of the file name.
    pub fn from_path(path: &Path) -> Result<Format, String> {
        let ending = path.extension().unwrap_or_default().to_ascii_lowercase();
        match ending.to_str() {
            Some("png") => Ok(Format::Png),
            Some("ppm") => Ok(Format::Ppm),
            _ => Err(format!(
                "the file name must end in .png or .ppm: {}",
                path.display()
            )),
        }
    }

    pub fn encode(self, image: &Image) -> Vec<u8> {
        match self {
            Format::Png => png::encode(image),
            Format::Ppm => ppm::encode(image),
        }
    }
}
