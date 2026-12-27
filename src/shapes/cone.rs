//! Cones with or without a tip, and cylinders, which are cones that do not
//! get narrower. All of them are closed at both ends.

use super::span::Span;
use crate::bounds::Bounds;
use crate::ray::Ray;
use crate::vec3::Vec3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cone {
    bottom: Vec3,
    /// From the bottom to the top, length 1.
    axis: Vec3,
    height: f64,
    bottom_radius: f64,
    /// How much the radius grows for each step of 1 along the axis.
    growth: f64,
}

/// The surfaces of a cone.
#[derive(Clone, Copy, Debug)]
enum Face {
    Side,
    End,
}

impl Cone {
    /// `bottom` and `top` are the middles of the two ends. A radius of 0
    /// makes a tip.
    pub fn new(bottom: Vec3, top: Vec3, bottom_radius: f64, top_radius: f64) -> Cone {
        let height = (top - bottom).length();
        assert!(height > 0.0, "a cone needs a height");
        assert!(
            bottom_radius >= 0.0 && top_radius >= 0.0 && bottom_radius + top_radius > 0.0,
            "a cone needs a radius above 0 at one end, and none below 0"
        );
        Cone {
            bottom,
            axis: (top - bottom) / height,
            height,
            bottom_radius,
            growth: (top_radius - bottom_radius) / height,
        }
    }

    pub fn cylinder(bottom: Vec3, top: Vec3, radius: f64) -> Cone {
        Cone::new(bottom, top, radius, radius)
    }

    pub fn bounds(&self) -> Option<Bounds> {
        // A disc reaches less far along an axis the more it faces it.
        let flat = |along: f64| (1.0 - along * along).max(0.0).sqrt();
        let reach = Vec3::new(flat(self.axis.x), flat(self.axis.y), flat(self.axis.z));
        let top_radius = self.bottom_radius + self.growth * self.height;
        let bottom = Bounds::reaching(self.bottom, reach * self.bottom_radius);
        let top = Bounds::reaching(self.bottom + self.axis * self.height, reach * top_radius);
        Some(bottom.join(top))
    }

    pub fn hit(&self, ray: Ray, t_min: f64, t_max: f64) -> Option<(f64, Vec3)> {
        // Start counting where the ray passes the bottom, since far away the
        // squares below would lose the digits that matter.
        let skipped =
            (self.bottom - ray.origin).dot(ray.direction) / ray.direction.length_squared();
        let start = ray.at(skipped) - self.bottom;

        let (level, climb) = (start.dot(self.axis), ray.direction.dot(self.axis));
        let mut inside = if climb != 0.0 {
            let (a, b) = (-level / climb, (self.height - level) / climb);
            Span::new((a.min(b), Face::End), (a.max(b), Face::End))
        } else if (0.0..=self.height).contains(&level) {
            Span::new((f64::NEG_INFINITY, Face::End), (f64::INFINITY, Face::End))
        } else {
            return None;
        };
        let (enter, leave) = self.inside_the_side(start, ray.direction, level, climb)?;
        inside.cut((enter, Face::Side), (leave, Face::Side));

        let (t, face, going_in) = inside.first(skipped, t_min, t_max)?;
        let outward = match face {
            // Going up, the ray comes in at the bottom and leaves at the top.
            Face::End if (climb > 0.0) == going_in => -self.axis,
            Face::End => self.axis,
            Face::Side => {
                let from_bottom = start + ray.direction * t;
                let beside = from_bottom - self.axis * from_bottom.dot(self.axis);
                // Exactly at the tip there is no way out to the side.
                let out = if beside == Vec3::ZERO {
                    beside
                } else {
                    beside.unit()
                };
                (out - self.axis * self.growth).unit()
            }
        };
        Some((skipped + t, outward))
    }

    /// Where the ray is closer to the axis than the side is, if it were
    /// endless. Of the mirrored cone beyond the tip only the ends of the
    /// solid cut off, so this may still hold part of it.
    fn inside_the_side(
        &self,
        start: Vec3,
        direction: Vec3,
        level: f64,
        climb: f64,
    ) -> Option<(f64, f64)> {
        let beside = start - self.axis * level;
        let drift = direction - self.axis * climb;
        let radius = self.bottom_radius + self.growth * level;
        let widening = self.growth * climb;
        // (beside + drift t)^2 <= (radius + widening t)^2, that is,
        // a t^2 + 2 b t + c <= 0.
        let a = drift.length_squared() - widening * widening;
        let b = beside.dot(drift) - radius * widening;
        let c = beside.length_squared() - radius * radius;
        const FOREVER: f64 = f64::INFINITY;
        if a == 0.0 {
            return if b > 0.0 {
                Some((-FOREVER, -c / (2.0 * b)))
            } else if b < 0.0 {
                Some((-c / (2.0 * b), FOREVER))
            } else {
                (c <= 0.0).then_some((-FOREVER, FOREVER))
            };
        }
        let discriminant = b * b - a * c;
        if a > 0.0 && discriminant < 0.0 {
            return None;
        }
        // Adding numbers of the same sign keeps all their digits.
        let q = -(b + discriminant.max(0.0).sqrt().copysign(b));
        let (one, other) = if q == 0.0 { (0.0, 0.0) } else { (q / a, c / q) };
        let (low, high) = (one.min(other), one.max(other));
        if a > 0.0 {
            Some((low, high))
        } else if widening > 0.0 {
            // Steeper than the side: once inside, the ray stays inside.
            Some((high, FOREVER))
        } else {
            Some((-FOREVER, low))
        }
    }
}
