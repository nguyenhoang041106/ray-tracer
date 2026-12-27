//! Upright boxes around things. A ray that misses the box misses the thing.

use crate::ray::Ray;
use crate::vec3::Vec3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub low: Vec3,
    pub high: Vec3,
}

impl Bounds {
    /// Holds nothing. Joined with something, it gives just that.
    pub const EMPTY: Bounds = Bounds {
        low: Vec3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY),
        high: Vec3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY),
    };

    /// The smallest box around some points.
    pub fn around(points: impl IntoIterator<Item = Vec3>) -> Bounds {
        points.into_iter().fold(Bounds::EMPTY, |bounds, point| {
            bounds.join(Bounds {
                low: point,
                high: point,
            })
        })
    }

    /// The box that reaches from `center` as far as `reach` to both sides.
    pub fn reaching(center: Vec3, reach: Vec3) -> Bounds {
        Bounds {
            low: center - reach,
            high: center + reach,
        }
    }

    /// The smallest box around both.
    pub fn join(self, other: Bounds) -> Bounds {
        Bounds {
            low: self.low.min(other.low),
            high: self.high.max(other.high),
        }
    }

    /// A little larger, by much more than rounding can move a hit.
    pub fn with_margin(self) -> Bounds {
        let largest = self.high.max(-self.low);
        let size = self.high - self.low;
        let margin = 1e-9 * (largest.x.max(largest.y).max(largest.z) + size.x + size.y + size.z);
        let margin = Vec3::new(margin, margin, margin);
        Bounds {
            low: self.low - margin,
            high: self.high + margin,
        }
    }

    pub fn center(self) -> Vec3 {
        (self.low + self.high) / 2.0
    }

    /// Half of its surface. How likely a ray that comes from anywhere hits
    /// the box grows with it.
    pub fn half_surface(self) -> f64 {
        let size = self.high - self.low;
        size.x * size.y + size.y * size.z + size.z * size.x
    }

    /// Whether the ray is inside at any time from `t_min` to `t_max`. One
    /// that runs exactly along a side is not; with a margin around the thing
    /// in the box, such a ray misses it anyway.
    pub fn meets(&self, line: &Line, t_min: f64, t_max: f64) -> bool {
        let to_low = (self.low - line.origin) * line.steps;
        let to_high = (self.high - line.origin) * line.steps;
        let (near, far) = (to_low.min(to_high), to_low.max(to_high));
        let enter = near.x.max(near.y).max(near.z).max(t_min);
        let leave = far.x.min(far.y).min(far.z).min(t_max);
        // The farther away, the more a hit can be moved by rounding.
        enter <= leave + 1e-12 * leave.abs()
    }
}

/// A ray made ready for many boxes.
#[derive(Clone, Copy, Debug)]
pub struct Line {
    origin: Vec3,
    /// How much of the ray it takes to get 1 further along x, y and z.
    steps: Vec3,
}

impl Line {
    pub fn new(ray: Ray) -> Line {
        let d = ray.direction;
        Line {
            origin: ray.origin,
            steps: Vec3::new(1.0 / d.x, 1.0 / d.y, 1.0 / d.z),
        }
    }

    /// Whether the ray goes towards higher numbers along an axis: 0 for x,
    /// 1 for y, 2 for z.
    pub fn climbs(&self, axis: usize) -> bool {
        self.steps.along(axis) > 0.0
    }
}
