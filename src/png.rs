//! PNG files that every viewer opens. The pixels are stored uncompressed,
//! so a file is about as large as the same picture as PPM.

use crate::image::Image;

const SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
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
