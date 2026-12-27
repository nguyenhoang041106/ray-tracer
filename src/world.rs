//! Everything there is to see.

use crate::object::{Hit, Object};
use crate::ray::Ray;
use crate::tree::Tree;
use crate::vec3::{Color, Vec3};

/// The light that comes from everywhere around the scene. It fades from one
/// colour straight below to another straight above.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sky {
    pub below: Color,
    pub above: Color,
}

/// White below and blue above.
impl Default for Sky {
    fn default() -> Sky {
        Sky {
            below: Vec3::new(1.0, 1.0, 1.0),
            above: Vec3::new(0.5, 0.7, 1.0),
        }
    }
}

impl Sky {
    /// What a ray sees that meets nothing.
    pub fn light(&self, ray: Ray) -> Color {
        let height = (ray.direction.unit().y + 1.0) / 2.0;
        self.below.lerp(self.above, height)
    }
}

#[derive(Clone, Debug, Default)]
pub struct World {
    objects: Tree,
    pub sky: Sky,
}

impl World {
    /// Under the usual sky.
    pub fn new(objects: Vec<Object>) -> World {
        World {
            objects: Tree::new(objects),
            sky: Sky::default(),
        }
    }

    /// The first thing that the ray meets between `t_min` and `t_max`. Where
    /// two meet it in the same place, the one that was first in the list.
    pub fn hit(&self, ray: Ray, t_min: f64, t_max: f64) -> Option<Hit> {
        self.objects.hit(ray, t_min, t_max)
    }
}
