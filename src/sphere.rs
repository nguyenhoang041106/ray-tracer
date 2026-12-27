//! Spheres, and where a ray meets them.

use crate::material::Material;
use crate::ray::Ray;
use crate::vec3::Vec3;

/// Where a ray met a surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    /// How far along the ray, in lengths of its direction.
    pub t: f64,
    pub point: Vec3,
    /// At right angles to the surface, length 1, on the side the ray came
    /// from.
    pub normal: Vec3,
    /// Whether the ray came from outside.
    pub front_face: bool,
    pub material: Material,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sphere {
    center: Vec3,
    radius: f64,
    material: Material,
}

impl Sphere {
    /// Panics if the radius is not a number above zero.
    pub fn new(center: Vec3, radius: f64, material: Material) -> Sphere {
        assert!(
            radius > 0.0 && radius.is_finite(),
            "the radius of a sphere must be above zero, not {radius}"
        );
        Sphere {
            center,
            radius,
            material,
        }
    }

    /// The first place between `t_min` and `t_max` where the ray meets the
    /// surface, if there is one.
    pub fn hit(&self, ray: Ray, t_min: f64, t_max: f64) -> Option<Hit> {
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

        let point = ray.at(t);
        let outward = (point - self.center).unit();
        let front_face = outward.dot(ray.direction) <= 0.0;
        Some(Hit {
            t,
            point,
            normal: if front_face { outward } else { -outward },
            front_face,
            material: self.material,
        })
    }
}
