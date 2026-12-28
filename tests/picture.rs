use ray_tracer::image::Image;
use ray_tracer::picture::Picture;
use ray_tracer::rng::Rng;
use ray_tracer::vec3::{Color, Vec3};
use ray_tracer::{png, ppm};
use std::fs;

/// The files that tools/make_test_pictures.py made.
fn file(name: &str) -> Vec<u8> {
    let path = format!("{}/tests/pictures/{name}.png", env!("CARGO_MANIFEST_DIR"));
    fs::read(path).unwrap()
}

/// What stands in those files, by the same formula, as 8 bits.
fn sample(x: usize, y: usize, channel: usize, depth: u32) -> u8 {
    let value = x * 7 + y * 13 + channel * 50 + x * y;
    let most = (1 << depth) - 1;
    if depth == 16 {
        (((value * 251) & most) >> 8) as u8
    } else {
        ((value & most) * 255 / most) as u8
    }
}

fn over_white(value: u8, alpha: u8) -> u8 {
    let alpha = alpha as f64 / 255.0;
    (value as f64 * alpha + 255.0 * (1.0 - alpha)).round() as u8
}

fn check(name: &str, expected: impl Fn(usize, usize) -> [u8; 3]) {
    let picture = Picture::read(&file(name)).unwrap_or_else(|error| panic!("{name}: {error}"));
    assert_eq!((picture.width(), picture.height()), (37, 23));
    for y in 0..23 {
        for x in 0..37 {
            assert_eq!(picture.pixel(x, y), expected(x, y), "{name} at {x}, {y}");
        }
    }
}

#[test]
fn every_kind_of_png_is_read() {
    for depth in [1, 2, 4, 8, 16] {
        check(&format!("gray-{depth}"), |x, y| [sample(x, y, 0, depth); 3]);
    }
    for depth in [1, 2, 4, 8] {
        check(&format!("palette-{depth}"), |x, y| {
            let number = (x * 7 + y * 13 + x * y) % (1 << depth);
            [number as u8, 255 - number as u8, (number * 3) as u8]
        });
    }
    for depth in [8, 16] {
        check(&format!("rgb-{depth}"), |x, y| {
            [0, 1, 2].map(|channel| sample(x, y, channel, depth))
        });
        // What shows through is white.
        check(&format!("gray-alpha-{depth}"), |x, y| {
            [over_white(sample(x, y, 0, depth), sample(x, y, 1, depth)); 3]
        });
        check(&format!("rgba-{depth}"), |x, y| {
            let alpha = sample(x, y, 3, depth);
            [0, 1, 2].map(|channel| over_white(sample(x, y, channel, depth), alpha))
        });
    }
    for name in ["rgb-stored", "rgb-fixed", "rgb-pieces"] {
        check(name, |x, y| [0, 1, 2].map(|c| sample(x, y, c, 8)));
    }
    check("rgb-filters", |x, y| {
        [0, 1, 2].map(|c| ((x * 7 + y * 13 + c * 50 + x * y) % 4) as u8)
    });
}

/// One row with copies of every length from every distance, and codes of
/// every length. Its checksum shows that all of it is right.
#[test]
fn every_way_to_pack_is_unpacked() {
    let picture = Picture::read(&file("gray-copies")).unwrap();
    assert_eq!((picture.width(), picture.height()), (33291, 1));
    assert_eq!(picture.pixel(33290, 0), [45; 3]);
}

fn some_image() -> Image {
    Image::from_fn(7, 5, 1, |x, y| {
        Vec3::new(x as f64 / 6.0, y as f64 / 4.0, 0.3)
    })
}

#[test]
fn what_the_program_writes_it_can_read() {
    let image = some_image();
    let expected = image.to_rgb8();
    for bytes in [png::encode(&image), ppm::encode(&image)] {
        let picture = Picture::read(&bytes).unwrap();
        assert_eq!((picture.width(), picture.height()), (7, 5));
        for (i, pixel) in expected.chunks(3).enumerate() {
            assert_eq!(picture.pixel(i % 7, i / 7), pixel);
        }
    }
}

#[test]
fn a_ppm_may_have_comments_and_another_maximum() {
    let bytes = b"P6 # made by hand\n2\t1\n# nothing\n100\n\x00\x32\x64\x64\x01\x00";
    let picture = Picture::read(bytes).unwrap();
    assert_eq!(picture.pixel(0, 0), [0, 128, 255]);
    assert_eq!(picture.pixel(1, 0), [255, 3, 0]);
}

fn error(bytes: &[u8]) -> String {
    Picture::read(bytes).unwrap_err()
}

#[test]
fn what_is_not_a_picture_is_refused() {
    for (bytes, reason) in [
        (&b""[..], "neither a PNG nor a PPM"),
        (b"GIF89a", "neither a PNG nor a PPM"),
        (b"P3\n1 1\n255\n0 0 0", "neither a PNG nor a PPM"),
        (b"P6\n1 1\n255\n\x00\x00", "ends too early"),
        (b"P6\n1", "ends too early"),
        (b"P6\n1 x\n255\n", "whole number"),
        (b"P6\n0 1\n255\n", "no pixels"),
        (b"P6\n1 1\n65535\n\0\0\0\0\0\0", "255"),
        (b"P6\n1 1\n0\n\0\0\0", "255"),
        (b"P6\n1 1\n256\n\0\0\0", "255"),
        (b"P6\n99999999 99999999\n255\n\0\0\0", "too large"),
        (b"P6\n1 999999999\n255\n\0\0\0", "too large"),
        (b"P6\n999999999 1\n255\n\0\0\0", "too large"),
        (
            b"P6\n99999999999999999999999 1\n255\n\0\0\0",
            "whole number",
        ),
    ] {
        let error = error(bytes);
        assert!(error.contains(reason), "{error}, not {reason}");
    }
}

/// A PNG file with these chunks, whose checksums are right.
fn png_of(chunks: &[(&[u8; 4], &[u8])]) -> Vec<u8> {
    let mut file = b"\x89PNG\r\n\x1a\n".to_vec();
    for (name, data) in chunks {
        file.extend((data.len() as u32).to_be_bytes());
        let body = [&name[..], data].concat();
        file.extend(&body);
        file.extend(png::crc32(&body).to_be_bytes());
    }
    file
}

/// One gray pixel, stored: a filter byte and the pixel.
const PIXEL: &[u8] = b"\x78\x01\x01\x02\x00\xfd\xff\x00\x80\x00\x82\x00\x81";

fn header(width: u32, height: u32, rest: [u8; 5]) -> Vec<u8> {
    let mut header = width.to_be_bytes().to_vec();
    header.extend(height.to_be_bytes());
    header.extend(rest);
    header
}

#[test]
fn a_broken_png_is_refused() {
    let good = header(1, 1, [8, 0, 0, 0, 0]);
    let png =
        |header: &[u8], data: &[u8]| png_of(&[(b"IHDR", header), (b"IDAT", data), (b"IEND", b"")]);
    assert_eq!(
        Picture::read(&png(&good, PIXEL)).unwrap().pixel(0, 0),
        [128; 3]
    );

    let changed = |place: usize, byte: u8| {
        let mut data = PIXEL.to_vec();
        data[place] = byte;
        data
    };
    let mut wrong_sum = png(&good, PIXEL);
    wrong_sum[20] ^= 1;
    let end = png(&good, PIXEL).len();
    for (bytes, reason) in [
        (wrong_sum, "damaged"),
        (png(&good, PIXEL)[..end - 12].to_vec(), "ends too early"),
        (png(&good, PIXEL)[..40].to_vec(), "ends too early"),
        (png(&header(0, 1, [8, 0, 0, 0, 0]), PIXEL), "no pixels"),
        (
            png(&header(u32::MAX, u32::MAX, [8, 0, 0, 0, 0]), PIXEL),
            "too large",
        ),
        (
            png(&header(1, u32::MAX, [8, 0, 0, 0, 0]), PIXEL),
            "too large",
        ),
        (
            png(&header(u32::MAX, 1, [8, 0, 0, 0, 0]), PIXEL),
            "too large",
        ),
        (png(&header(1, 1, [8, 0, 0, 0, 1]), PIXEL), "interlaced"),
        (png(&header(1, 1, [8, 0, 1, 0, 0]), PIXEL), "compression"),
        (png(&header(1, 1, [8, 0, 0, 1, 0]), PIXEL), "filter"),
        (png(&header(1, 1, [3, 0, 0, 0, 0]), PIXEL), "kind of pixel"),
        (png(&header(1, 1, [4, 2, 0, 0, 0]), PIXEL), "kind of pixel"),
        (png(&header(1, 1, [16, 3, 0, 0, 0]), PIXEL), "kind of pixel"),
        (png(&header(1, 1, [8, 5, 0, 0, 0]), PIXEL), "kind of pixel"),
        (png(&good[..12], PIXEL), "header"),
        (png(&header(1, 1, [8, 3, 0, 0, 0]), PIXEL), "palette"),
        (png(&header(2, 1, [8, 0, 0, 0, 0]), PIXEL), "ends too early"),
        (png(&good, &PIXEL[..8]), "ends too early"),
        (png(&good, b""), "ends too early"),
        // Not zlib, a wrong length, an unknown block, a wrong checksum, and
        // an unknown filter.
        (png(&good, &changed(0, 0x79)), "damaged"),
        (png(&good, &changed(3, 3)), "damaged"),
        (png(&good, &changed(2, 7)), "damaged"),
        (png(&good, &changed(12, 0)), "damaged"),
        // Four codes of one bit each.
        (png(&good, b"\x78\x01\x05\x00\x92\x04"), "damaged"),
        (
            png(
                &good,
                b"\x78\x01\x01\x02\x00\xfd\xff\x05\x80\x00\x8c\x00\x86",
            ),
            "filter",
        ),
        (png_of(&[(b"IDAT", PIXEL), (b"IEND", b"")]), "header"),
        (png_of(&[(b"IEND", b"")]), "header"),
        (
            png_of(&[(b"IHDR", &good), (b"NEWS", b""), (b"IDAT", PIXEL)]),
            "NEWS",
        ),
    ] {
        let error = error(&bytes);
        assert!(error.contains(reason), "{error}, not {reason}");
    }
}

#[test]
fn a_number_outside_the_palette_is_refused() {
    let file = png_of(&[
        (b"IHDR", &header(1, 1, [8, 3, 0, 0, 0])),
        (b"PLTE", &[0; 3 * 128]),
        (b"IDAT", PIXEL),
        (b"IEND", b""),
    ]);
    assert!(error(&file).contains("palette"));
}

/// Whatever a file holds, the program must not stop with a panic.
#[test]
fn no_file_makes_the_reader_panic() {
    let mut rng = Rng::new(21);
    let mut read = 0;
    for name in ["rgb-fixed", "rgba-8", "palette-2", "gray-16", "rgb-stored"] {
        let original = file(name);
        for _ in 0..400 {
            let mut bytes = original.clone();
            for _ in 0..=rng.next_u64() % 3 {
                let place = rng.next_u64() as usize % bytes.len();
                bytes[place] = rng.next_u64() as u8;
            }
            if rng.unit() < 0.2 {
                bytes.truncate(rng.next_u64() as usize % bytes.len());
            }
            // With the checksums made right, so that more of the reader is
            // reached.
            mend(&mut bytes);
            read += usize::from(Picture::read(&bytes).is_ok());
        }
    }
    assert!(read > 0);
}

fn mend(file: &mut [u8]) {
    let mut start = 8;
    while let Some(length) = file.get(start..start + 4) {
        let length = u32::from_be_bytes(length.try_into().unwrap()) as usize;
        let end = start + 8 + length;
        if end + 4 > file.len() {
            return;
        }
        let sum = png::crc32(&file[start + 4..end]);
        file[end..end + 4].copy_from_slice(&sum.to_be_bytes());
        start = end + 4;
    }
}

fn assert_close(a: Color, b: Color) {
    assert!((a - b).length() < 1e-9, "{a:?} is not {b:?}");
}

#[test]
fn colours_are_found_by_place() {
    // Red and black above, white and blue below.
    let picture = Picture::new(2, 2, vec![[255, 0, 0], [0; 3], [255; 3], [0, 0, 255]]);
    let red = Vec3::new(1.0, 0.0, 0.0);
    let white = Vec3::new(1.0, 1.0, 1.0);
    let blue = Vec3::new(0.0, 0.0, 1.0);
    // The middles of the pixels, and the corners of the picture.
    for (x, y, expected) in [
        (0.25, 0.75, red),
        (0.75, 0.75, Color::ZERO),
        (0.25, 0.25, white),
        (0.75, 0.25, blue),
        (0.0, 0.0, white),
        (1.0, 0.0, blue),
        (0.0, 1.0, red),
        (1.0, 1.0, Color::ZERO),
        // In between they are mixed, as light and not as numbers.
        (0.5, 0.75, red * 0.5),
        (0.25, 0.5, (red + white) * 0.5),
        (0.5, 0.5, (red + white + blue) * 0.25),
        (0.375, 0.25, white * 0.75 + blue * 0.25),
    ] {
        assert_close(picture.color_at(x, y), expected);
    }
}

#[test]
fn a_picture_shows_the_light_that_its_numbers_stand_for() {
    let picture = Picture::new(1, 1, vec![[188, 10, 255]]);
    // The sRGB formula, worked out by hand.
    let expected = Vec3::new(0.502886458033, 0.003035269835, 1.0);
    assert_close(picture.color_at(0.3, 0.6), expected);
}

#[test]
fn a_long_row_of_pixels_is_mixed_in_pairs() {
    let grays = [0, 255, 0, 255, 255].map(|gray| [gray; 3]);
    for picture in [
        Picture::new(5, 1, grays.to_vec()),
        Picture::new(1, 5, grays.iter().rev().copied().collect()),
    ] {
        for (place, expected) in [(0.1, 0.0), (0.4, 0.5), (0.55, 0.25), (0.7, 1.0), (0.8, 1.0)] {
            let color = if picture.width() == 5 {
                picture.color_at(place, 0.5)
            } else {
                picture.color_at(0.5, place)
            };
            assert_close(color, Vec3::new(expected, expected, expected));
        }
    }
}

#[test]
#[should_panic]
fn a_picture_with_too_few_pixels_is_refused() {
    Picture::new(2, 2, vec![[0; 3]; 3]);
}
