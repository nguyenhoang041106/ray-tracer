//! Spheres.

use crate::bounds::Bounds;
use crate::ray::Ray;
use crate::rng::Rng;
use crate::vec3::Vec3;
use std::f64::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sphere {
    center: Vec3,
    radius: f64,
}

impl Sphere {
    /// Panics if the radius is not a number above zero.
    pub fn new(center: Vec3, radius: f64) -> Sphere {
        assert!(
            radius > 0.0 && radius.is_finite(),
            "the radius of a sphere must be above zero, not {radius}"
        );
        Sphere { center, radius }
    }

    pub fn bounds(&self) -> Option<Bounds> {
        let reach = Vec3::new(self.radius, self.radius, self.radius);
        Some(Bounds::reaching(self.center, reach))
    }

    pub fn hit(&self, ray: Ray, t_min: f64, t_max: f64) -> Option<(f64, Vec3)> {
        // Solves a t^2 - 2 b t + c = 0. The usual formula loses its digits
        // for spheres that are far away or large, so the discriminant comes
        // from the distance between the centre and the ray, and the nearer
        // solution from the farther one (Haines et al., "Precision
        // Improvements for Ray/Sphere Intersection", 2019).
        let to_center = self.center - ray.origin;
        let a = ray.direction.length_squared();
        let b = to_center.dot(ray.direction);
        let c = to_center.length_squared() - self.radius * self.radius;
        let from_ray_to_center = to_center - ray.direction * (b / a);
        let discriminant = self.radius * self.radius - from_ray_to_center.length_squared();
        if discriminant < 0.0 {
            return None;
        }
        let q = b + (a * discriminant).sqrt().copysign(b);
        let (one, other) = (c / q, q / a);
        let (near, far) = (one.min(other), one.max(other));

        // A ray without a direction gives NaN, which is never in the range.
        let t = [near, far].into_iter().find(|&t| t_min < t && t < t_max)?;

        Some((t, (ray.at(t) - self.center).unit()))
    }

    pub fn area(&self) -> Option<f64> {
        Some(4.0 * PI * self.radius * self.radius)
    }

    pub fn random_point(&self, rng: &mut Rng) -> (Vec3, Vec3) {
        let outward = rng.unit_vector();
        (self.center + outward * self.radius, outward)
    }

    /// Like a globe that carries a map, with the middle of the map at +z.
    pub fn picture_place(&self, _: Vec3, outward: Vec3) -> (f64, f64) {
        let across = outward.x.atan2(outward.z) / TAU;
        let up = outward.y.clamp(-1.0, 1.0).asin() / PI;
        (0.5 + across, 0.5 + up)
    }
}
