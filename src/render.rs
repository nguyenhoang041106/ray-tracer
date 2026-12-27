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
    /// How often a ray may bounce before it counts as dark.
    pub bounces: u32,
    /// Another seed gives other noise; the same one gives the same picture.
    pub seed: u64,
    /// How many threads share the work. It makes no difference to the
    /// picture.
    pub threads: usize,
}

impl Settings {
    /// Each pixel has random numbers of its own, so the picture does not
    /// depend on the order in which the pixels are made.
    pub fn pixel_seed(&self, x: usize, y: usize) -> u64 {
        let index = (y * self.width + x) as u64;
        // Mixed twice, or pictures with seeds 1 and 2 would have the same
        // random numbers in other pixels.
        let picture = Rng::new(self.seed).next_u64();
        Rng::new(picture ^ index).next_u64()
    }
}

/// How far a ray must go before it can hit something. Because of rounding, a
/// ray that leaves a surface would else hit that same surface now and then.
const NEAREST: f64 = 1e-6;

/// The light that comes back along a ray. The ray is followed from surface to
/// surface until it reaches the sky, and every surface on the way takes its
/// share of the light.
pub fn trace(world: &World, mut ray: Ray, bounces: u32, rng: &mut Rng) -> Color {
    let mut share = Vec3::new(1.0, 1.0, 1.0);
    for _ in 0..=bounces {
        let Some(hit) = world.hit(ray, NEAREST, f64::INFINITY) else {
            return share * world.sky.light(ray);
        };
        let Some((color, next)) = hit.material.scatter(ray, &hit, rng) else {
            return Color::ZERO;
        };
        share = share * color;
        ray = next;
    }
    Color::ZERO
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
        let ray = camera.ray(u, v, &mut rng);
        sum += trace(world, ray, settings.bounces, &mut rng);
    }
    sum / settings.samples as f64
}

/// Panics if the settings ask for no pixels or no samples.
pub fn render(world: &World, camera: &Camera, settings: &Settings) -> Image {
    assert!(
        settings.samples > 0,
        "a picture needs at least one sample per pixel"
    );
    Image::from_fn(settings.width, settings.height, settings.threads, |x, y| {
        render_pixel(world, camera, settings, x, y)
    })
}
