//! Where the picture is taken from, and the ray through each place in it.

use crate::ray::Ray;
use crate::rng::Rng;
use crate::vec3::Vec3;

/// How the camera is set up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub from: Vec3,
    /// What is in the middle of the picture.
    pub to: Vec3,
    /// What should point up in the picture. It need not be exactly at right
    /// angles to the view.
    pub up: Vec3,
    /// The angle between the bottom and the top of the picture, in degrees.
    pub vertical_fov: f64,
    /// The larger the lens, the more blurred is everything out of focus. With
    /// 0, everything is sharp.
    pub lens_radius: f64,
    /// How far ahead things are sharp.
    pub focus_distance: f64,
}

impl Default for View {
    /// From the origin along -z, with y up and everything sharp.
    fn default() -> View {
        View {
            from: Vec3::ZERO,
            to: Vec3::new(0.0, 0.0, -1.0),
            up: Vec3::new(0.0, 1.0, 0.0),
            vertical_fov: 40.0,
            lens_radius: 0.0,
            focus_distance: 1.0,
        }
    }
}

impl View {
    /// Says what is wrong if there can be no such camera.
    pub fn check(&self) -> Result<(), String> {
        let ahead = self.to - self.from;
        let sideways = ahead.unit().cross(self.up).length();
        let up_is_clear = sideways > 1e-9 * self.up.length();
        let wrong = if ahead == Vec3::ZERO {
            "the camera must look from one place to another: give two different places"
        } else if !(self.vertical_fov > 0.0 && self.vertical_fov < 180.0) {
            "the angle of view must be between 0 and 180 degrees"
        } else if !(0.0..).contains(&self.lens_radius) {
            "a lens can not be smaller than 0"
        } else if self.focus_distance <= 0.0 || self.focus_distance.is_nan() {
            "the focus must be ahead"
        } else if !up_is_clear {
            "up must not point along the view, and needs a direction"
        } else {
            return Ok(());
        };
        Err(wrong.to_string())
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    from: Vec3,
    /// Length 1, like `right` and `up`, and at right angles to both.
    ahead: Vec3,
    right: Vec3,
    up: Vec3,
    /// Half the size of the picture at distance 1.
    half_width: f64,
    half_height: f64,
    lens_radius: f64,
    focus_distance: f64,
}

impl Camera {
    /// `aspect_ratio` is the width of the picture divided by its height.
    /// Panics if the view does not pass its check.
    pub fn new(view: &View, aspect_ratio: f64) -> Camera {
        if let Err(reason) = view.check() {
            panic!("{reason}");
        }
        let ahead = (view.to - view.from).unit();
        let right = ahead.cross(view.up).unit();
        let half_height = (view.vertical_fov.to_radians() / 2.0).tan();
        Camera {
            from: view.from,
            ahead,
            right,
            up: right.cross(ahead),
            half_width: half_height * aspect_ratio,
            half_height,
            lens_radius: view.lens_radius,
            focus_distance: view.focus_distance,
        }
    }

    /// A ray through a place in the picture: `u` goes from 0 at the left to 1
    /// at the right, `v` from 0 at the top to 1 at the bottom. It starts at a
    /// random place on the lens, and gets 1 further ahead for each length of
    /// its direction.
    pub fn ray(&self, u: f64, v: f64, rng: &mut Rng) -> Ray {
        let direction = self.ahead
            + self.right * ((2.0 * u - 1.0) * self.half_width)
            + self.up * ((1.0 - 2.0 * v) * self.half_height);
        if self.lens_radius == 0.0 {
            return Ray::new(self.from, direction);
        }
        let (x, y) = rng.in_disc();
        let offset = (self.right * x + self.up * y) * self.lens_radius;
        // Wherever it starts, it goes through the same place in focus.
        Ray::new(self.from + offset, direction - offset / self.focus_distance)
    }
}
