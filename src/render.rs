//! From a scene to a picture.

use crate::camera::Camera;
use crate::image::Image;
use crate::material::Material;
use crate::object::Hit;
use crate::ray::Ray;
use crate::rng::Rng;
use crate::vec3::{Color, Vec3};
use crate::world::World;
use std::f64::consts::PI;
use std::ptr;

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

/// A ray whose share of the light falls below this ends by chance. The rays
/// that go on count for the ended ones too, so the picture gets no darker.
const DIM: f64 = 0.1;

/// The light that comes back along a ray. The ray is followed from surface to
/// surface until it reaches a lamp or the sky, and every surface on the way
/// takes its share of the light.
///
/// There are two ways to find the light that a lamp throws on a matt
/// surface: by a ray straight to it, and by the ray that goes on from there,
/// if it happens to meet the lamp. Large lamps that are close are easier to
/// find by the second way, all others by the first. Both are used, and each
/// counts for the more, the more likely it is to find the lamp there
/// ("multiple importance sampling" by Eric Veach).
pub fn trace(world: &World, mut ray: Ray, bounces: u32, rng: &mut Rng) -> Color {
    let mut light = Color::ZERO;
    let mut share = Vec3::new(1.0, 1.0, 1.0);
    // How likely a matt surface was to send the ray this way.
    let mut sent_by_matt = None;
    for left in (0..=bounces).rev() {
        let Some(hit) = world.hit(ray, NEAREST, f64::INFINITY) else {
            return light + share * world.sky.light(ray);
        };
        let material = &hit.object.material;
        if let Material::Light { color } = *material {
            let weight = match sent_by_matt {
                Some(density) => weight(density, world.lamp_density(ray, &hit)),
                None => 1.0,
            };
            return light + share * color * weight;
        }
        let Some((color, next)) = material.scatter(ray, &hit, rng) else {
            return light;
        };
        share = share * color;
        sent_by_matt = None;
        if let Material::Matt { .. } = material {
            // Light from a lamp comes by one more bounce.
            if left > 0 {
                light += share * straight_from_a_lamp(world, &hit, rng);
            }
            sent_by_matt = Some(matt_density(&hit, next));
        }
        // Little of the light would come through from here on.
        let most = share.x.max(share.y).max(share.z);
        if most < DIM {
            let chance = most / DIM;
            if rng.unit() >= chance {
                return light;
            }
            share = share / chance;
        }
        ray = next;
    }
    light
}

/// The light that a matt surface sends on because a lamp shines on it, as
/// far as a ray straight to a lamp finds it.
fn straight_from_a_lamp(world: &World, hit: &Hit, rng: &mut Rng) -> Color {
    let Some(lamp) = world.pick_lamp(rng) else {
        return Color::ZERO;
    };
    let (point, outward) = lamp.shape.random_point(rng);
    let ray = Ray::new(hit.point, (point - hit.point).unit());
    let matt = matt_density(hit, ray);
    if matt == 0.0 {
        return Color::ZERO;
    }
    let (Some(seen), Material::Light { color }) =
        (world.hit(ray, NEAREST, f64::INFINITY), &lamp.material)
    else {
        return Color::ZERO;
    };
    // The point may be hidden by something else, or be on the far side of
    // the lamp.
    let same_side = seen.front_face == (outward.dot(ray.direction) <= 0.0);
    if !ptr::eq(seen.object, lamp) || !same_side {
        return Color::ZERO;
    }
    // What the ray finds is color * matt / density, and it counts by
    // density / (density + matt).
    *color * weight(matt, world.lamp_density(ray, &seen))
}

/// How likely a matt surface is to send a ray this way: the chance for each
/// unit of solid angle, by Lambert's cosine law.
fn matt_density(hit: &Hit, next: Ray) -> f64 {
    next.direction.dot(hit.normal).max(0.0) / PI
}

/// How much a ray counts that was found in one way, if another way could
/// have found it too.
fn weight(density: f64, other: f64) -> f64 {
    if other == 0.0 {
        1.0
    } else {
        density / (density + other)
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
