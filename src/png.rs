//! PNG files. Those that the program writes are not compressed, so they are
//! about as large as the same picture as PPM. It reads all but interlaced
//! ones.

use crate::image::Image;
use crate::inflate::inflate;
use crate::picture::{Picture, check_size};

pub const SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
/// The most that one uncompressed block can hold.
const BLOCK: usize = 65_535;

pub fn encode(image: &Image) -> Vec<u8> {
    let mut header = Vec::new();
    header.extend(size(image.width()).to_be_bytes());
    header.extend(size(image.height()).to_be_bytes());
    // 8 bits each of red, green and blue; the usual compression and filter
    // methods; not interlaced.
    header.extend([8, 2, 0, 0, 0]);

    let mut rows = Vec::new();
    for row in image.to_rgb8().chunks(3 * image.width()) {
        rows.push(0); // This row is not filtered.
        rows.extend(row);
    }

    let mut file = SIGNATURE.to_vec();
    chunk(&mut file, b"IHDR", &header);
    chunk(&mut file, b"sRGB", &[0]);
    chunk(&mut file, b"IDAT", &zlib(&rows));
    chunk(&mut file, b"IEND", &[]);
    file
}

fn size(pixels: usize) -> u32 {
    u32::try_from(pixels).expect("a PNG is at most 4294967295 pixels wide and high")
}

fn chunk(file: &mut Vec<u8>, name: &[u8; 4], data: &[u8]) {
    let length = u32::try_from(data.len()).expect("a PNG chunk holds at most 4 GB");
    file.extend(length.to_be_bytes());
    let start = file.len();
    file.extend(name);
    file.extend(data);
    let checksum = crc32(&file[start..]);
    file.extend(checksum.to_be_bytes());
}

/// Wraps the data as zlib wants it, in blocks that are not compressed.
fn zlib(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    let mut blocks = data.chunks(BLOCK).peekable();
    while let Some(block) = blocks.next() {
        let is_last = blocks.peek().is_none();
        let length = block.len() as u16;
        out.push(is_last as u8);
        out.extend(length.to_le_bytes());
        out.extend((!length).to_le_bytes());
        out.extend(block);
    }
    out.extend(adler32(data).to_be_bytes());
    out
}

/// Reads a file that starts with the signature. What shows through where the
/// picture is not solid is white.
pub fn decode(file: &[u8]) -> Result<Picture, String> {
    let mut header = None;
    let mut palette: &[u8] = &[];
    let mut data = Vec::new();
    let mut rest = &file[SIGNATURE.len()..];
    loop {
        let (name, content) = next_chunk(&mut rest)?;
        match name {
            b"IHDR" => header = Some(Header::read(content)?),
            b"PLTE" => palette = content,
            b"IDAT" => data.extend(content),
            b"IEND" => break,
            // A small first letter marks what a reader may skip.
            _ if name[0].is_ascii_lowercase() => {}
            _ => {
                let name = String::from_utf8_lossy(name);
                return Err(format!("it has a part of an unknown kind: {name}"));
            }
        }
    }
    let header = header.ok_or("it has no header")?;
    let bytes = unfilter(&header, unzlib(&data, header.length())?)?;
    let pixels = header.pixels(&bytes, palette)?;
    Ok(Picture::new(header.width, header.height, pixels))
}

const TOO_SHORT: &str = "it ends too early";
const DAMAGED: &str = "it is damaged: a checksum is wrong";

/// Takes the first `count` bytes off.
fn take<'a>(rest: &mut &'a [u8], count: usize) -> Result<&'a [u8], String> {
    let (first, after) = rest.split_at_checked(count).ok_or(TOO_SHORT)?;
    *rest = after;
    Ok(first)
}

fn take_number(rest: &mut &[u8]) -> Result<u32, String> {
    let bytes = take(rest, 4)?;
    Ok(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn next_chunk<'a>(rest: &mut &'a [u8]) -> Result<(&'a [u8], &'a [u8]), String> {
    let length = take_number(rest)? as usize;
    let body = take(rest, length.saturating_add(4))?;
    if take_number(rest)? != crc32(body) {
        return Err(DAMAGED.to_string());
    }
    Ok(body.split_at(4))
}

struct Header {
    width: usize,
    height: usize,
    /// How many bits each number has.
    depth: usize,
    kind: Kind,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Gray,
    Rgb,
    Palette,
    GrayAlpha,
    Rgba,
}

impl Header {
    fn read(mut content: &[u8]) -> Result<Header, String> {
        if content.len() != 13 {
            return Err("its header has a wrong length".to_string());
        }
        let width = take_number(&mut content)? as usize;
        let height = take_number(&mut content)? as usize;
        check_size(width, height)?;
        let kind = match (content[1], content[0]) {
            (0, 1 | 2 | 4 | 8 | 16) => Kind::Gray,
            (2, 8 | 16) => Kind::Rgb,
            (3, 1 | 2 | 4 | 8) => Kind::Palette,
            (4, 8 | 16) => Kind::GrayAlpha,
            (6, 8 | 16) => Kind::Rgba,
            _ => return Err("it has an unknown kind of pixel".to_string()),
        };
        match content[2..] {
            [0, 0, 0] => {}
            [0, 0, _] => return Err("it is interlaced, which can not be read".to_string()),
            [0, ..] => return Err("it uses an unknown filter".to_string()),
            _ => return Err("it uses an unknown compression".to_string()),
        }
        Ok(Header {
            width,
            height,
            depth: content[0] as usize,
            kind,
        })
    }

    /// How many numbers a pixel has.
    fn channels(&self) -> usize {
        match self.kind {
            Kind::Gray | Kind::Palette => 1,
            Kind::GrayAlpha => 2,
            Kind::Rgb => 3,
            Kind::Rgba => 4,
        }
    }

    /// How many bytes a row has, without the one that names its filter.
    fn row(&self) -> usize {
        (self.width * self.channels() * self.depth).div_ceil(8)
    }

    /// How many bytes there are in all.
    fn length(&self) -> usize {
        self.height * (1 + self.row())
    }

    fn pixels(&self, bytes: &[u8], palette: &[u8]) -> Result<Vec<[u8; 3]>, String> {
        let mut pixels = Vec::with_capacity(self.width * self.height);
        for row in bytes.chunks_exact(self.row()) {
            for x in 0..self.width {
                let first = x * self.channels();
                let part = |i| self.part(row, first + i);
                pixels.push(match self.kind {
                    Kind::Gray => [part(0); 3],
                    Kind::Rgb => [part(0), part(1), part(2)],
                    Kind::GrayAlpha => [over_white(part(0), part(1)); 3],
                    Kind::Rgba => [0, 1, 2].map(|i| over_white(part(i), part(3))),
                    Kind::Palette => {
                        let start = 3 * self.number(row, first) as usize;
                        let color = palette.get(start..start + 3);
                        let color = color.ok_or("it uses a colour that its palette lacks")?;
                        [color[0], color[1], color[2]]
                    }
                });
            }
        }
        Ok(pixels)
    }

    /// The number at this place in the row, of which it keeps 8 bits.
    fn number(&self, row: &[u8], place: usize) -> u8 {
        match self.depth {
            16 => row[2 * place],
            8 => row[place],
            depth => {
                let bit = place * depth;
                let shift = 8 - depth - bit % 8;
                (row[bit / 8] >> shift) & ((1 << depth) - 1)
            }
        }
    }

    /// The same, with 255 for the most that there can be.
    fn part(&self, row: &[u8], place: usize) -> u8 {
        let number = self.number(row, place);
        match self.depth {
            8 | 16 => number,
            depth => number * (255 / ((1 << depth) - 1)),
        }
    }
}

fn over_white(part: u8, alpha: u8) -> u8 {
    let (part, alpha) = (part as u32, alpha as u32);
    ((part * alpha + 255 * (255 - alpha) + 127) / 255) as u8
}

/// Unpacks what zlib packed, of which the length is known.
fn unzlib(data: &[u8], length: usize) -> Result<Vec<u8>, String> {
    let (&[method, flags], data) = data.split_first_chunk().ok_or(TOO_SHORT)?;
    if method & 0xf != 8 || flags & 0x20 != 0 || u16::from_be_bytes([method, flags]) % 31 != 0 {
        return Err("its data is damaged or packed in an unknown way".to_string());
    }
    let (bytes, mut rest) = inflate(data, length)?;
    if bytes.len() < length {
        return Err(TOO_SHORT.to_string());
    }
    if take_number(&mut rest)? != adler32(&bytes) {
        return Err(DAMAGED.to_string());
    }
    Ok(bytes)
}

/// Each row names a filter, which was used to make it easier to pack: it
/// tells what was taken from each byte. This puts it back.
fn unfilter(header: &Header, bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    // From a byte to the same part of the pixel before.
    let step = (header.channels() * header.depth).div_ceil(8);
    let length = header.row();
    let mut out: Vec<u8> = Vec::with_capacity(header.height * length);
    let mut above = vec![0; length];
    for row in bytes.chunks_exact(1 + length) {
        let (filter, mut row) = (row[0], row[1..].to_vec());
        for i in 0..length {
            let (left, corner) = match i.checked_sub(step) {
                Some(j) => (row[j], above[j]),
                None => (0, 0),
            };
            let taken = match filter {
                0 => 0,
                1 => left,
                2 => above[i],
                3 => ((left as u32 + above[i] as u32) / 2) as u8,
                4 => paeth(left, above[i], corner),
                _ => return Err("a row in it has an unknown filter".to_string()),
            };
            row[i] = row[i].wrapping_add(taken);
        }
        out.extend(&row);
        above = row;
    }
    Ok(out)
}

/// The one of the three neighbours that is closest to left + above - corner.
fn paeth(left: u8, above: u8, corner: u8) -> u8 {
    let guess = left as i32 + above as i32 - corner as i32;
    let away = |neighbour: u8| (guess - neighbour as i32).abs();
    if away(left) <= away(above) && away(left) <= away(corner) {
        left
    } else if away(above) <= away(corner) {
        above
    } else {
        corner
    }
}

/// The checksum of each chunk.
pub fn crc32(data: &[u8]) -> u32 {
    const TABLE: [u32; 256] = crc_table();
    !data.iter().fold(!0, |crc, &byte| {
        TABLE[((crc ^ byte as u32) & 0xff) as usize] ^ (crc >> 8)
    })
}

const fn crc_table() -> [u32; 256] {
    let mut table = [0; 256];
    let mut i = 0;
    while i < 256 {
        let mut value = i as u32;
        let mut bit = 0;
        while bit < 8 {
            value = if value & 1 == 1 {
                (value >> 1) ^ 0xedb8_8320
            } else {
                value >> 1
            };
            bit += 1;
        }
        table[i] = value;
        i += 1;
    }
    table
}

/// The checksum of the data inside zlib.
pub fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1, 0);
    for &byte in data {
        a = (a + byte as u32) % 65_521;
        b = (b + a) % 65_521;
    }
    b << 16 | a
}
