use ray_tracer::image::Image;
use ray_tracer::output::Format;
use ray_tracer::rng::Rng;
use ray_tracer::vec3::Vec3;
use ray_tracer::{png, ppm};
use std::path::Path;

fn noise(width: usize, height: usize) -> Image {
    Image::from_fn(width, height, 1, |x, y| {
        let mut rng = Rng::new((y * width + x) as u64);
        Vec3::new(rng.unit(), rng.unit(), rng.unit())
    })
}

#[test]
fn ppm_is_a_short_header_and_the_bytes() {
    let image = Image::from_fn(2, 1, 1, |x, _| Vec3::new(x as f64, 0.0, 1.0));
    assert_eq!(
        ppm::encode(&image),
        b"P6\n2 1\n255\n\x00\x00\xff\xff\x00\xff"
    );
}

#[test]
fn checksums_match_their_published_examples() {
    assert_eq!(png::crc32(b"123456789"), 0xcbf4_3926);
    assert_eq!(png::crc32(b"IEND"), 0xae42_6082);
    assert_eq!(png::adler32(b"Wikipedia"), 0x11e6_0398);
    assert_eq!(png::adler32(b""), 1);
}

#[test]
fn adler_does_not_overflow_on_long_data() {
    // Checked with zlib: zlib.adler32(b"\xff" * 1000000)
    assert_eq!(png::adler32(&vec![0xff; 1_000_000]), 0x3843_e1be);
}

/// Reads a PNG the way a viewer does, as far as this project writes them.
fn decode(file: &[u8]) -> (u32, u32, Vec<u8>) {
    let number = |bytes: &[u8]| u32::from_be_bytes(bytes.try_into().unwrap());
    assert_eq!(&file[..8], b"\x89PNG\r\n\x1a\n");
    let mut rest = &file[8..];
    let mut chunks: Vec<(&[u8], &[u8])> = Vec::new();
    while !rest.is_empty() {
        let length = number(&rest[..4]) as usize;
        assert_eq!(
            png::crc32(&rest[4..8 + length]),
            number(&rest[8 + length..12 + length])
        );
        chunks.push((&rest[4..8], &rest[8..8 + length]));
        rest = &rest[12 + length..];
    }
    let names: Vec<_> = chunks.iter().map(|(name, _)| *name).collect();
    assert_eq!(names, [b"IHDR", b"sRGB", b"IDAT", b"IEND"]);
    let header = chunks[0].1;
    assert_eq!(header[8..], [8, 2, 0, 0, 0]);
    assert_eq!(chunks[1].1, [0]);
    let (width, height) = (number(&header[..4]), number(&header[4..8]));

    let zlib = chunks[2].1;
    assert_eq!(u16::from_be_bytes([zlib[0], zlib[1]]) % 31, 0);
    assert_eq!(zlib[0], 0x78);
    let (mut blocks, sum) = zlib[2..].split_at(zlib.len() - 6);
    let mut data = Vec::new();
    loop {
        let last = blocks[0];
        assert!(last <= 1);
        let length = u16::from_le_bytes([blocks[1], blocks[2]]);
        assert_eq!(u16::from_le_bytes([blocks[3], blocks[4]]), !length);
        data.extend(&blocks[5..5 + length as usize]);
        blocks = &blocks[5 + length as usize..];
        assert_eq!(last == 1, blocks.is_empty());
        if last == 1 {
            break;
        }
    }
    assert_eq!(png::adler32(&data), number(sum));

    let mut rgb = Vec::new();
    for row in data.chunks(1 + 3 * width as usize) {
        assert_eq!(row[0], 0);
        rgb.extend(&row[1..]);
    }
    (width, height, rgb)
}

#[test]
fn png_gives_back_a_small_picture() {
    let image = noise(3, 2);
    assert_eq!(decode(&png::encode(&image)), (3, 2, image.to_rgb8()));
}

#[test]
fn png_gives_back_a_picture_that_needs_several_blocks() {
    let image = noise(301, 157);
    assert_eq!(decode(&png::encode(&image)), (301, 157, image.to_rgb8()));
}

#[test]
fn png_gives_back_a_picture_that_fills_a_block_exactly() {
    // 65535 bytes: 15 rows of 1 + 3 * 1456 bytes.
    let image = noise(1456, 15);
    assert_eq!(decode(&png::encode(&image)), (1456, 15, image.to_rgb8()));
}

#[test]
fn the_ending_of_the_name_chooses_the_format() {
    assert_eq!(Format::from_path(Path::new("a/b.png")), Ok(Format::Png));
    assert_eq!(Format::from_path(Path::new("b.PPM")), Ok(Format::Ppm));
    let image = noise(2, 2);
    assert_eq!(Format::Png.encode(&image), png::encode(&image));
    assert_eq!(Format::Ppm.encode(&image), ppm::encode(&image));
}

#[test]
fn other_endings_are_refused_with_a_reason() {
    for name in ["b.jpg", "b", ".png", ""] {
        let reason = Format::from_path(Path::new(name)).unwrap_err();
        assert!(reason.contains(".png or .ppm"), "{reason}");
    }
}
