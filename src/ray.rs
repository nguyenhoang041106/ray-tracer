//! A half-line through the scene.

use crate::vec3::Vec3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray {
    pub origin: Vec3,
    /// Need not have length 1; distances along the ray count in its lengths.
    pub direction: Vec3,
}

impl Ray {
    pub fn new(origin: Vec3, direction: Vec3) -> Ray {
        Ray { origin, direction }
    }

    /// The point `t` lengths of the direction away from the origin.
    pub fn at(self, t: f64) -> Vec3 {
        self.origin + self.direction * t
    }
}
