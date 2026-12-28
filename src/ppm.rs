//! PPM, the simplest picture format there is.

use crate::image::Image;
use crate::picture::{Picture, check_size};

pub fn encode(image: &Image) -> Vec<u8> {
    let mut file = format!("P6\n{} {}\n255\n", image.width(), image.height()).into_bytes();
    file.extend(image.to_rgb8());
    file
}

/// Reads a file that starts with "P6", with up to 256 steps of each colour.
pub fn decode(file: &[u8]) -> Result<Picture, String> {
    let mut rest = &file[2..];
    let width = number(&mut rest)?;
    let height = number(&mut rest)?;
    let most = number(&mut rest)?;
    check_size(width, height)?;
    if !(1..=255).contains(&most) {
        return Err(format!(
            "it has steps up to {most}, but only 1 to 255 can be read"
        ));
    }
    // Exactly one space or end of line comes before the pixels.
    let bytes = rest.get(1..1 + 3 * width * height).ok_or(TOO_SHORT)?;
    let part = |byte: u8| ((byte as usize * 255 + most / 2) / most).min(255) as u8;
    let pixels = bytes
        .chunks_exact(3)
        .map(|pixel| [part(pixel[0]), part(pixel[1]), part(pixel[2])])
        .collect();
    Ok(Picture::new(width, height, pixels))
}

const TOO_SHORT: &str = "it ends too early";

/// Takes the next number of the header, after spaces and comments.
fn number(rest: &mut &[u8]) -> Result<usize, String> {
    loop {
        match rest.first() {
            Some(b'#') => {
                let end = rest.iter().position(|&byte| byte == b'\n');
                *rest = &rest[end.ok_or(TOO_SHORT)?..];
            }
            Some(byte) if byte.is_ascii_whitespace() => *rest = &rest[1..],
            Some(_) => break,
            None => return Err(TOO_SHORT.to_string()),
        }
    }
    let end = rest
        .iter()
        .position(|byte| !byte.is_ascii_digit())
        .ok_or(TOO_SHORT)?;
    let (digits, after) = rest.split_at(end);
    *rest = after;
    std::str::from_utf8(digits)
        .ok()
        .and_then(|digits| digits.parse().ok())
        .ok_or_else(|| "a size in it is not a whole number that can be used".to_string())
}
