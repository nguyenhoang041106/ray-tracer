//! The shapes that things can have.
//!
//! Each shape answers one question: where between `t_min` and `t_max` does a
//! ray first cross your surface, and which way is out there? The direction
//! out has length 1.
//!
//! Lamps ask two more: how large is the surface, and can I have a place on it
//! picked at random, everywhere with the same chance?

mod block;
mod cone;
mod flat;
mod span;
mod sphere;

pub use block::Block;
pub use cone::Cone;
pub use flat::{Plane, Quad, Triangle};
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
        }

        $(impl From<$name> for Shape {
            fn from(shape: $name) -> Shape {
                Shape::$name(shape)
            }
        })*
    };
}

shapes!(Sphere, Plane, Quad, Triangle, Block, Cone);
