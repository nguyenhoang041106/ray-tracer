//! Everything there is to see.

use crate::lamps::Lamps;
use crate::object::{Hit, Object};
use crate::ray::Ray;
use crate::rng::Rng;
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
    lamps: Lamps,
    pub sky: Sky,
}

impl World {
    /// Under the usual sky.
    pub fn new(objects: Vec<Object>) -> World {
        let objects = Tree::new(objects);
        World {
            lamps: Lamps::new(objects.objects()),
            objects,
            sky: Sky::default(),
        }
    }

    /// The first thing that the ray meets between `t_min` and `t_max`. Where
    /// two meet it in the same place, the one that was first in the list.
    pub fn hit(&self, ray: Ray, t_min: f64, t_max: f64) -> Option<Hit<'_>> {
        self.objects.hit(ray, t_min, t_max)
    }

    /// One of the lamps, more likely one that gives more light. None if
    /// there is no lamp with an end.
    pub fn pick_lamp(&self, rng: &mut Rng) -> Option<&Object> {
        let place = self.lamps.pick(rng)?;
        Some(self.objects.object(place))
    }

    /// How likely a ray to a random point of a picked lamp is to go the way
    /// of this one, which has hit a lamp: the chance for each unit of solid
    /// angle.
    pub fn lamp_density(&self, ray: Ray, hit: &Hit) -> f64 {
        self.lamps.density(ray, hit)
    }
}
