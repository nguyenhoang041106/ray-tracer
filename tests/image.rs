use ray_tracer::image::Image;
use ray_tracer::vec3::{Color, Vec3};

fn grey(light: f64) -> Color {
    Vec3::new(light, light, light)
}

fn byte(light: f64) -> u8 {
    Image::from_fn(1, 1, |_, _| grey(light)).to_rgb8()[0]
}

#[test]
fn pixels_are_found_by_column_and_row() {
    let image = Image::from_fn(3, 2, |x, y| Vec3::new(x as f64, y as f64, 0.0));
    assert_eq!((image.width(), image.height()), (3, 2));
    assert_eq!(image.pixel(2, 0), Vec3::new(2.0, 0.0, 0.0));
    assert_eq!(image.pixel(0, 1), Vec3::new(0.0, 1.0, 0.0));
}

#[test]
fn bytes_run_from_the_top_left_row_by_row() {
    let image = Image::from_fn(2, 2, |x, y| Vec3::new(x as f64, y as f64, 0.0));
    assert_eq!(
        image.to_rgb8(),
        [0, 0, 0, 255, 0, 0, 0, 255, 0, 255, 255, 0]
    );
}

#[test]
fn light_becomes_srgb() {
    assert_eq!(byte(0.0), 0);
    assert_eq!(byte(1.0), 255);
    // Known pairs of the sRGB standard: half the light looks much brighter
    // than half the number, and the darkest part is a straight line.
    assert_eq!(byte(0.5), 188);
    assert_eq!(byte(0.214_041_140_5), 128);
    assert_eq!(byte(0.002), 7);
    assert_eq!(byte(0.9), 243);
}

#[test]
fn light_outside_the_range_is_cut_off() {
    assert_eq!(byte(-0.5), 0);
    assert_eq!(byte(7.0), 255);
    assert_eq!(byte(f64::INFINITY), 255);
}

#[test]
#[should_panic(expected = "at least one pixel")]
fn a_picture_needs_a_width() {
    Image::from_fn(0, 4, |_, _| grey(0.0));
}

#[test]
#[should_panic(expected = "at least one pixel")]
fn a_picture_needs_a_height() {
    Image::from_fn(4, 0, |_, _| grey(0.0));
}
