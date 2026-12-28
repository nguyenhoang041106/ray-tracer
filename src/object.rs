//! A shape made of a material, and where a ray meets it.

use crate::bounds::Bounds;
use crate::material::Material;
use crate::ray::Ray;
use crate::shapes::Shape;
use crate::vec3::Vec3;

/// Where a ray met a surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit<'a> {
    /// How far along the ray, in lengths of its direction.
    pub t: f64,
    pub point: Vec3,
    /// At right angles to the surface, length 1, on the side the ray came
    /// from.
    pub normal: Vec3,
    /// Whether the ray came from outside.
    pub front_face: bool,
    /// What was met.
    pub object: &'a Object,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Object {
    pub shape: Shape,
    pub material: Material,
}

impl Object {
    pub fn new(shape: impl Into<Shape>, material: Material) -> Object {
        Object {
            shape: shape.into(),
            material,
        }
    }

    /// A box around it, or none if it has no end.
    pub fn bounds(&self) -> Option<Bounds> {
        self.shape.bounds()
    }

    /// The first place between `t_min` and `t_max` where the ray meets the
    /// surface, if there is one.
    pub fn hit(&self, ray: Ray, t_min: f64, t_max: f64) -> Option<Hit<'_>> {
        let (t, outward) = self.first_crossing(ray, t_min, t_max)?;
        Some(self.hit_at(ray, t, outward))
    }

    /// The same, but only how far away it is and which way is out.
    pub fn first_crossing(&self, ray: Ray, t_min: f64, t_max: f64) -> Option<(f64, Vec3)> {
        self.shape.hit(ray, t_min, t_max)
    }

    /// All about a crossing that `first_crossing` found.
    pub fn hit_at(&self, ray: Ray, t: f64, outward: Vec3) -> Hit<'_> {
        let front_face = outward.dot(ray.direction) <= 0.0;
        Hit {
            t,
            point: ray.at(t),
            normal: if front_face { outward } else { -outward },
            front_face,
            object: self,
        }
    }
}
