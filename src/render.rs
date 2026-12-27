//! From a scene to a picture.

use crate::camera::Camera;
use crate::image::Image;
use crate::ray::Ray;
use crate::rng::Rng;
use crate::vec3::{Color, Vec3};
use crate::world::World;

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    /// In pixels.
    pub width: usize,
    pub height: usize,
    /// How many rays to send through each pixel. More rays give smoother
    /// edges and take longer.
    pub samples: u32,
    /// Another seed gives other noise; the same one gives the same picture.
    pub seed: u64,
}

impl Settings {
    /// Each pixel has random numbers of its own, so the picture does not
    /// depend on the order in which the pixels are made.
    pub fn pixel_seed(&self, x: usize, y: usize) -> u64 {
        let index = (y * self.width + x) as u64;
        Rng::new(self.seed ^ index).next_u64()
    }
}

const WHITE: Color = Vec3::new(1.0, 1.0, 1.0);
const BLUE: Color = Vec3::new(0.5, 0.7, 1.0);

/// The sky, which fades from blue overhead to white below.
pub fn background(ray: Ray) -> Color {
    let height = (ray.direction.unit().y + 1.0) / 2.0;
    WHITE.lerp(BLUE, height)
}

/// What a ray sees. There are no materials yet, so a surface shows which
/// way it faces: red for right, green for up, blue for towards the camera.
pub fn trace(world: &World, ray: Ray) -> Color {
    match world.hit(ray, 0.0, f64::INFINITY) {
        Some(hit) => (hit.normal + WHITE) / 2.0,
        None => background(ray),
    }
}

/// The average of what rays through random places in the pixel see.
pub fn render_pixel(
    world: &World,
    camera: &Camera,
    settings: &Settings,
    x: usize,
    y: usize,
) -> Color {
    let mut rng = Rng::new(settings.pixel_seed(x, y));
    let mut sum = Color::ZERO;
    for _ in 0..settings.samples {
        let u = (x as f64 + rng.unit()) / settings.width as f64;
        let v = (y as f64 + rng.unit()) / settings.height as f64;
        sum += trace(world, camera.ray(u, v));
    }
    sum / settings.samples as f64
}

/// Panics if the settings ask for no pixels or no samples.
pub fn render(world: &World, camera: &Camera, settings: &Settings) -> Image {
    assert!(
        settings.samples > 0,
        "a picture needs at least one sample per pixel"
    );
    Image::from_fn(settings.width, settings.height, |x, y| {
        render_pixel(world, camera, settings, x, y)
    })
}
