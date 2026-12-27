//! A shape made of a material, and where a ray meets it.

use crate::material::Material;
use crate::ray::Ray;
use crate::shapes::Shape;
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
pub struct Object {
    shape: Shape,
    material: Material,
}

impl Object {
    pub fn new(shape: impl Into<Shape>, material: Material) -> Object {
        Object {
            shape: shape.into(),
            material,
        }
    }

    /// The first place between `t_min` and `t_max` where the ray meets the
    /// surface, if there is one.
    pub fn hit(&self, ray: Ray, t_min: f64, t_max: f64) -> Option<Hit> {
        let (t, outward) = self.shape.hit(ray, t_min, t_max)?;
        let front_face = outward.dot(ray.direction) <= 0.0;
        Some(Hit {
            t,
            point: ray.at(t),
            normal: if front_face { outward } else { -outward },
            front_face,
            material: self.material,
        })
    }
}
