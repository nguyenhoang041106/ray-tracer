//! What a surface does with the light that meets it.

use crate::object::Hit;
use crate::ray::Ray;
use crate::rng::Rng;
use crate::texture::Texture;
use crate::vec3::{Color, Vec3};

#[derive(Clone, Debug, PartialEq)]
pub enum Material {
    /// Like paper or chalk: sends light everywhere, most of it straight up.
    Matt { color: Texture },
    /// A mirror at roughness 0, and more and more blurred up to 1.
    Metal { color: Texture, roughness: f64 },
    /// Clear, and bends light by its index of refraction: about 1.5 for
    /// window glass, 1.33 for water, 2.4 for diamond. The index is relative
    /// to what is around it, so a bubble of air in glass has 1 / 1.5.
    Glass { index: f64 },
    /// Shines with this much light in all directions, however bright, and
    /// sends back none that it gets.
    Light { color: Color },
}

impl Material {
    /// Panics if a part of the colour is not between 0 and 1.
    pub fn matt(color: impl Into<Texture>) -> Material {
        Material::Matt {
            color: color.into(),
        }
    }

    /// Panics if the roughness or a part of the colour is not between 0 and 1.
    pub fn metal(color: impl Into<Texture>, roughness: f64) -> Material {
        assert!(
            (0.0..=1.0).contains(&roughness),
            "the roughness of metal must be from 0 to 1, not {roughness}"
        );
        Material::Metal {
            color: color.into(),
            roughness,
        }
    }

    /// Panics if the index is not a number above zero.
    pub fn glass(index: f64) -> Material {
        assert!(
            index > 0.0 && index.is_finite(),
            "the index of refraction must be above zero, not {index}"
        );
        Material::Glass { index }
    }

    /// Panics if a part of the colour is below 0 or endless.
    pub fn light(color: Color) -> Material {
        let valid = |part: f64| part >= 0.0 && part.is_finite();
        assert!(
            valid(color.x) && valid(color.y) && valid(color.z),
            "each part of the light of a lamp must be 0 or more, not {color:?}"
        );
        Material::Light { color }
    }

    /// Where to look for the light that this surface sends back along the
    /// ray, and how much of each colour arrives. `None` if there is none.
    pub fn scatter(&self, ray: Ray, hit: &Hit, rng: &mut Rng) -> Option<(Color, Ray)> {
        let (color, direction) = match self {
            Material::Matt { color } => {
                let color = color.color(hit);
                // A point on a ball that lies on the surface: this follows
                // Lambert's cosine law.
                let direction = hit.normal + rng.unit_vector();
                if direction.length_squared() < 1e-20 {
                    (color, hit.normal)
                } else {
                    (color, direction.unit())
                }
            }
            &Material::Metal {
                ref color,
                roughness,
            } => {
                let mirrored = ray.direction.unit().reflect(hit.normal);
                let direction = (mirrored + rng.unit_vector() * roughness).unit();
                if direction.dot(hit.normal) <= 0.0 {
                    return None;
                }
                (color.color(hit), direction)
            }
            &Material::Glass { index } => {
                let ratio = if hit.front_face { 1.0 / index } else { index };
                let incoming = ray.direction.unit();
                let cos = (-incoming.dot(hit.normal)).min(1.0);
                // Light splits into two parts here. The ray follows one of
                // them, picked at random by how bright they are.
                let direction = if rng.unit() < reflectance(cos, ratio) {
                    incoming.reflect(hit.normal)
                } else {
                    let along = (incoming + hit.normal * cos) * ratio;
                    // Rounding could make it a little longer than 1.
                    along - hit.normal * (1.0 - along.length_squared()).max(0.0).sqrt()
                };
                (Vec3::new(1.0, 1.0, 1.0), direction.unit())
            }
            Material::Light { .. } => return None,
        };
        Some((color, Ray::new(hit.point, direction)))
    }
}

/// The share of the light that a clear surface mirrors, by Fresnel's
/// equations for light without polarisation. `cos` belongs to the angle
/// between the ray and the normal; `ratio` is the index on the side the ray
/// comes from, divided by the one on the other side.
pub fn reflectance(cos: f64, ratio: f64) -> f64 {
    let sin_beyond = ratio * (1.0 - cos * cos).sqrt();
    if sin_beyond >= 1.0 {
        return 1.0; // Total reflection.
    }
    let cos_beyond = (1.0 - sin_beyond * sin_beyond).sqrt();
    let across = (ratio * cos - cos_beyond) / (ratio * cos + cos_beyond);
    let parallel = (cos - ratio * cos_beyond) / (cos + ratio * cos_beyond);
    (across * across + parallel * parallel) / 2.0
}
