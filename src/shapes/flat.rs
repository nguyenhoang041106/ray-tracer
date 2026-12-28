//! Flat shapes: endless planes, and pieces of a plane with straight sides.
//! They have no thickness, so glass makes no sense for them. The side they
//! call "out" is the one that the direction across them points to.

use super::right_and_up;
use crate::bounds::Bounds;
use crate::ray::Ray;
use crate::rng::Rng;
use crate::vec3::Vec3;

/// An endless flat surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plane {
    point: Vec3,
    normal: Vec3,
}

impl Plane {
    /// The plane through `point` at right angles to `normal`, which can have
    /// any length but 0.
    pub fn new(point: Vec3, normal: Vec3) -> Plane {
        assert!(normal.length() > 0.0, "a plane needs a direction across it");
        Plane {
            point,
            normal: normal.unit(),
        }
    }

    pub fn bounds(&self) -> Option<Bounds> {
        None
    }

    pub fn hit(&self, ray: Ray, t_min: f64, t_max: f64) -> Option<(f64, Vec3)> {
        let speed = ray.direction.dot(self.normal);
        if speed == 0.0 {
            return None;
        }
        let t = (self.point - ray.origin).dot(self.normal) / speed;
        (t_min < t && t < t_max).then_some((t, self.normal))
    }

    pub fn area(&self) -> Option<f64> {
        None
    }

    pub fn random_point(&self, _: &mut Rng) -> (Vec3, Vec3) {
        panic!("no point of an endless plane can be picked at random");
    }

    /// One picture after another, each 1 wide and high.
    pub fn picture_place(&self, point: Vec3, _: Vec3) -> (f64, f64) {
        let (right, up) = right_and_up(self.normal);
        (point.dot(right), point.dot(up))
    }
}

/// Four corners with opposite sides parallel, such as a rectangle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quad {
    plane: Plane,
    corners: [Vec3; 4],
}

impl Quad {
    /// From one corner and the two sides that start there. Seen from
    /// outside, `v` is to the left of `u`.
    pub fn new(corner: Vec3, u: Vec3, v: Vec3) -> Quad {
        Quad {
            plane: Plane::new(corner, across(u, v)),
            corners: [corner, corner + u, corner + u + v, corner + v],
        }
    }

    pub fn bounds(&self) -> Option<Bounds> {
        Some(Bounds::around(self.corners))
    }

    pub fn hit(&self, ray: Ray, t_min: f64, t_max: f64) -> Option<(f64, Vec3)> {
        let hit = self.plane.hit(ray, t_min, t_max)?;
        passes_between(ray, &self.corners).then_some(hit)
    }

    pub fn area(&self) -> Option<f64> {
        let [corner, a, _, b] = self.corners;
        Some((a - corner).cross(b - corner).length())
    }

    pub fn random_point(&self, rng: &mut Rng) -> (Vec3, Vec3) {
        let [corner, a, _, b] = self.corners;
        let point = corner + (a - corner) * rng.unit() + (b - corner) * rng.unit();
        (point, self.plane.normal)
    }

    /// The picture fills it, wide along the first side.
    pub fn picture_place(&self, point: Vec3, _: Vec3) -> (f64, f64) {
        let [corner, a, _, b] = self.corners;
        along_sides(point - corner, a - corner, b - corner)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Triangle {
    plane: Plane,
    corners: [Vec3; 3],
}

impl Triangle {
    /// Seen from outside, the corners go round anticlockwise.
    pub fn new(a: Vec3, b: Vec3, c: Vec3) -> Triangle {
        Triangle {
            plane: Plane::new(a, across(b - a, c - a)),
            corners: [a, b, c],
        }
    }

    pub fn bounds(&self) -> Option<Bounds> {
        Some(Bounds::around(self.corners))
    }

    pub fn hit(&self, ray: Ray, t_min: f64, t_max: f64) -> Option<(f64, Vec3)> {
        let hit = self.plane.hit(ray, t_min, t_max)?;
        passes_between(ray, &self.corners).then_some(hit)
    }

    pub fn area(&self) -> Option<f64> {
        let [a, b, c] = self.corners;
        Some((b - a).cross(c - a).length() / 2.0)
    }

    pub fn random_point(&self, rng: &mut Rng) -> (Vec3, Vec3) {
        let [a, b, c] = self.corners;
        let (mut u, mut v) = (rng.unit(), rng.unit());
        // Half of the points are in the other half of a quad. Turning that
        // half round its middle brings them here.
        if u + v > 1.0 {
            (u, v) = (1.0 - u, 1.0 - v);
        }
        (a + (b - a) * u + (c - a) * v, self.plane.normal)
    }

    /// The picture is as wide and high as the first two sides, so there is
    /// only half of it.
    pub fn picture_place(&self, point: Vec3, _: Vec3) -> (f64, f64) {
        let [a, b, c] = self.corners;
        along_sides(point - a, b - a, c - a)
    }
}

/// The direction at right angles to two sides, which must not be in line.
fn across(u: Vec3, v: Vec3) -> Vec3 {
    assert!(
        !in_line(u, v),
        "two sides of a flat shape are in line, or one has no length"
    );
    u.cross(v)
}

/// Whether two sides are so close to one line that they span nothing.
pub fn in_line(u: Vec3, v: Vec3) -> bool {
    let span_something = u.cross(v).length() > 1e-12 * u.length() * v.length();
    !span_something
}

/// How many times to go along `u` and along `v` to get to a point in their
/// plane.
fn along_sides(point: Vec3, u: Vec3, v: Vec3) -> (f64, f64) {
    let across = u.cross(v);
    let size = across.length_squared();
    (
        point.cross(v).dot(across) / size,
        u.cross(point).dot(across) / size,
    )
}

/// Whether the line of the ray goes through the shape with these corners,
/// which means past all its sides on the same hand.
///
/// Two shapes that share a side get exactly opposite numbers for it, however
/// they are rounded, so no ray slips through between them.
fn passes_between(ray: Ray, corners: &[Vec3]) -> bool {
    let (mut left, mut right) = (false, false);
    let mut from = corners[corners.len() - 1] - ray.origin;
    for &corner in corners {
        let to = corner - ray.origin;
        let side = ray.direction.dot(from.cross(to));
        left |= side > 0.0;
        right |= side < 0.0;
        from = to;
    }
    !(left && right)
}
