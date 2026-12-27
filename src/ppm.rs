//! PPM, the simplest picture format there is.

use crate::image::Image;

pub fn encode(image: &Image) -> Vec<u8> {
    let mut file = format!("P6\n{} {}\n255\n", image.width(), image.height()).into_bytes();
    file.extend(image.to_rgb8());
    file
}
