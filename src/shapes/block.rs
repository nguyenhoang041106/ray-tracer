//! Boxes, straight or turned. (`Box` already means something in Rust.)

use super::span::Span;
use crate::bounds::Bounds;
use crate::ray::Ray;
use crate::rng::Rng;
use crate::vec3::Vec3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block {
    center: Vec3,
    half: [f64; 3],
    /// The directions of its width, height and depth, each of length 1.
    axes: [Vec3; 3],
}

impl Block {
    /// `size` is its width, height and depth, along x, y and z.
    pub fn new(center: Vec3, size: Vec3) -> Block {
        assert!(
            size.x > 0.0 && size.y > 0.0 && size.z > 0.0,
            "a block must be larger than 0 in every direction"
        );
        Block {
            center,
            half: [size.x / 2.0, size.y / 2.0, size.z / 2.0],
            axes: [
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
            ],
        }
    }

    /// Turned about its middle: anticlockwise for someone at whom the axis
    /// points.
    pub fn turned(self, axis: Vec3, degrees: f64) -> Block {
        assert!(axis.length() > 0.0, "the axis of a turn needs a direction");
        let axis = axis.unit();
        let (sin, cos) = degrees.to_radians().sin_cos();
        // Rodrigues' formula.
        let turn = |v: Vec3| v * cos + axis.cross(v) * sin + axis * (axis.dot(v) * (1.0 - cos));
        Block {
            axes: self.axes.map(turn),
            ..self
        }
    }

    pub fn bounds(&self) -> Option<Bounds> {
        let [a, b, c] = self.axes.map(|axis| axis.max(-axis));
        let reach = a * self.half[0] + b * self.half[1] + c * self.half[2];
        Some(Bounds::reaching(self.center, reach))
    }

    pub fn hit(&self, ray: Ray, t_min: f64, t_max: f64) -> Option<(f64, Vec3)> {
        let to_center = self.center - ray.origin;
        let mut inside = Span::new((f64::NEG_INFINITY, Vec3::ZERO), (f64::INFINITY, Vec3::ZERO));
        for (axis, half) in self.axes.into_iter().zip(self.half) {
            let middle = to_center.dot(axis);
            let speed = ray.direction.dot(axis);
            if speed == 0.0 {
                if middle.abs() > half {
                    return None;
                }
                continue;
            }
            let (near, far) = if speed > 0.0 {
                (-half, half)
            } else {
                (half, -half)
            };
            // The side that the ray leaves through faces along the ray.
            let out = axis * speed.signum();
            inside.cut(
                ((middle + near) / speed, -out),
                ((middle + far) / speed, out),
            );
        }
        let (t, outward, _) = inside.first(0.0, t_min, t_max)?;
        Some((t, outward))
    }

    /// The sizes of the two sides across each axis together.
    fn pairs(&self) -> [f64; 3] {
        let [x, y, z] = self.half;
        [8.0 * y * z, 8.0 * x * z, 8.0 * x * y]
    }

    pub fn area(&self) -> Option<f64> {
        Some(self.pairs().iter().sum())
    }

    pub fn random_point(&self, rng: &mut Rng) -> (Vec3, Vec3) {
        let [x, y, z] = self.pairs();
        let place = rng.unit() * (x + y + z);
        let across = usize::from(place >= x) + usize::from(place >= x + y);
        let mut point = self.center;
        for (axis, half) in self.axes.into_iter().zip(self.half) {
            point += axis * half * (2.0 * rng.unit() - 1.0);
        }
        // Move the point to the side, wherever it was across it.
        let out = if rng.unit() < 0.5 { 1.0 } else { -1.0 };
        let outward = self.axes[across] * out;
        let height = (point - self.center).dot(outward);
        (point + outward * (self.half[across] - height), outward)
    }

    /// A whole picture on each side. It stands upright on the four that go
    /// round.
    pub fn picture_place(&self, point: Vec3, outward: Vec3) -> (f64, f64) {
        let [width, height, depth] = self.axes;
        let from_center = point - self.center;
        // From -1 to 1 along each of them.
        let x = from_center.dot(width) / self.half[0];
        let y = from_center.dot(height) / self.half[1];
        let z = from_center.dot(depth) / self.half[2];
        let faces = |axis: Vec3| outward.dot(axis);
        let (right, up) = if faces(height).abs() > 0.5 {
            (x, -z * faces(height).signum())
        } else if faces(depth).abs() > 0.5 {
            (x * faces(depth).signum(), y)
        } else {
            (-z * faces(width).signum(), y)
        };
        ((right + 1.0) / 2.0, (up + 1.0) / 2.0)
    }
}
