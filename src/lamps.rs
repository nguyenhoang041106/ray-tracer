//! The things that shine, and how to pick one to look at.
//!
//! A ray that a matt surface sends on seldom finds a small lamp by chance,
//! which would fill the picture with noise. So the ray tracer also sends a
//! ray straight to a lamp from there.

use crate::material::Material;
use crate::object::{Hit, Object};
use crate::ray::Ray;
use crate::rng::Rng;
use crate::vec3::Color;

/// All lamps that have an end. The others can only be met by chance.
#[derive(Clone, Debug, Default)]
pub struct Lamps {
    /// Where each lamp is in the list that this was made from, with the
    /// power of all lamps up to this one.
    lamps: Vec<(usize, f64)>,
}

impl Lamps {
    pub fn new<'a>(objects: impl Iterator<Item = &'a Object>) -> Lamps {
        let mut lamps = Vec::new();
        let mut power = 0.0;
        for (place, object) in objects.enumerate() {
            let more = object.shape.area().unwrap_or(0.0) * brightness(object);
            if more > 0.0 {
                power += more;
                lamps.push((place, power));
            }
        }
        Lamps { lamps }
    }

    fn power(&self) -> f64 {
        self.lamps.last().map_or(0.0, |&(_, power)| power)
    }

    /// The place of a lamp in the list, if there is one. The more light a
    /// lamp gives, the more likely it is.
    pub fn pick(&self, rng: &mut Rng) -> Option<usize> {
        if self.lamps.is_empty() {
            return None;
        }
        let wanted = rng.unit() * self.power();
        let i = self.lamps.partition_point(|&(_, power)| power <= wanted);
        // Rounding could lead past the last one.
        Some(self.lamps[i.min(self.lamps.len() - 1)].0)
    }

    /// How likely a ray to a random point of a random lamp is to go the way
    /// of this one, which has hit a lamp: the chance for each unit of solid
    /// angle.
    pub fn density(&self, ray: Ray, hit: &Hit) -> f64 {
        if hit.object.shape.area().is_none() || self.lamps.is_empty() {
            return 0.0;
        }
        // The chance to pick this lamp is area * brightness / power. It is
        // spread over the area, as large as that looks from here.
        let way = ray.direction * hit.t;
        let distance = way.length();
        let cos = hit.normal.dot(way).abs() / distance;
        if cos.is_nan() {
            return f64::INFINITY; // The lamp is too small to have sides.
        }
        brightness(hit.object) / self.power() * distance * distance / cos
    }
}

/// How much light a surface gives, whatever the colour.
fn brightness(object: &Object) -> f64 {
    match object.material {
        Material::Light { color } => mean(color),
        _ => 0.0,
    }
}

fn mean(color: Color) -> f64 {
    (color.x + color.y + color.z) / 3.0
}
