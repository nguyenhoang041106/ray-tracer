//! The shapes that things can have.
//!
//! Each shape answers one question: where between `t_min` and `t_max` does a
//! ray first cross your surface, and which way is out there? The direction
//! out has length 1.
//!
//! Lamps ask two more: how large is the surface, and can I have a place on it
//! picked at random, everywhere with the same chance?
//!
//! Pictures on things ask the last one: which place of the picture is at this
//! point? (0, 0) is its lower left corner and (1, 1) the upper right one, for
//! someone who looks from outside. Each shape carries the picture in its own
//! way.

mod block;
mod cone;
mod flat;
mod span;
mod sphere;

pub use block::Block;
pub use cone::Cone;
pub use flat::{Plane, Quad, Triangle, in_line};
pub use sphere::Sphere;

use crate::bounds::Bounds;
use crate::ray::Ray;
use crate::rng::Rng;
use crate::vec3::Vec3;

/// Makes the list of shapes, and turns each of them into a `Shape`.
macro_rules! shapes {
    ($($name:ident),*) => {
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub enum Shape {
            $($name($name),)*
        }

        impl Shape {
            /// The smallest upright box around it, or none if it has no end.
            pub fn bounds(&self) -> Option<Bounds> {
                match self {
                    $(Shape::$name(shape) => shape.bounds(),)*
                }
            }

            pub fn hit(&self, ray: Ray, t_min: f64, t_max: f64) -> Option<(f64, Vec3)> {
                match self {
                    $(Shape::$name(shape) => shape.hit(ray, t_min, t_max),)*
                }
            }

            /// The size of the surface, or none if it has no end.
            pub fn area(&self) -> Option<f64> {
                match self {
                    $(Shape::$name(shape) => shape.area(),)*
                }
            }

            /// A point on the surface, and the way out there. Every place is
            /// equally likely. Panics if the shape has no end.
            pub fn random_point(&self, rng: &mut Rng) -> (Vec3, Vec3) {
                match self {
                    $(Shape::$name(shape) => shape.random_point(rng),)*
                }
            }

            /// The place of a picture that is at a point of the surface,
            /// where that is the way out.
            pub fn picture_place(&self, point: Vec3, outward: Vec3) -> (f64, f64) {
                match self {
                    $(Shape::$name(shape) => shape.picture_place(point, outward),)*
                }
            }
        }

        $(impl From<$name> for Shape {
            fn from(shape: $name) -> Shape {
                Shape::$name(shape)
            }
        })*
    };
}

shapes!(Sphere, Plane, Quad, Triangle, Block, Cone);

/// To the right and up on a surface, for someone who looks at it from
/// outside. Up is as close to +y as it can be; on floors it is -z, which is
/// away from someone who looks that way.
fn right_and_up(outward: Vec3) -> (Vec3, Vec3) {
    let wanted = if outward.y.abs() < 0.9 {
        Vec3::new(0.0, 1.0, 0.0)
    } else {
        Vec3::new(0.0, 0.0, -outward.y.signum())
    };
    let up = (wanted - outward * outward.dot(wanted)).unit();
    (up.cross(outward), up)
}
