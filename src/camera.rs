//! Where the picture is taken from.

use crate::ray::Ray;
use crate::vec3::Vec3;

/// Stands at the origin and looks along -z, with x to the right and y up.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    /// Half the size of what is seen at distance 1.
    half_width: f64,
    half_height: f64,
}

impl Camera {
    /// `vertical_fov` is the angle from the bottom to the top of the picture
    /// in degrees, `aspect_ratio` its width divided by its height.
    pub fn new(vertical_fov: f64, aspect_ratio: f64) -> Camera {
        let half_height = (vertical_fov.to_radians() / 2.0).tan();
        Camera {
            half_width: half_height * aspect_ratio,
            half_height,
        }
    }

    /// The ray through a place in the picture: `u` runs from 0 at the left
    /// to 1 at the right, `v` from 0 at the top to 1 at the bottom.
    pub fn ray(&self, u: f64, v: f64) -> Ray {
        let direction = Vec3::new(
            (2.0 * u - 1.0) * self.half_width,
            (1.0 - 2.0 * v) * self.half_height,
            -1.0,
        );
        Ray::new(Vec3::ZERO, direction)
    }
}
