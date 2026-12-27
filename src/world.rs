//! Everything there is to see.

use crate::ray::Ray;
use crate::sphere::{Hit, Sphere};

#[derive(Clone, Debug, Default)]
pub struct World {
    pub spheres: Vec<Sphere>,
}

impl World {
    pub fn new(spheres: Vec<Sphere>) -> World {
        World { spheres }
    }

    /// The first thing that the ray meets between `t_min` and `t_max`.
    pub fn hit(&self, ray: Ray, t_min: f64, t_max: f64) -> Option<Hit> {
        let mut nearest: Option<Hit> = None;
        for sphere in &self.spheres {
            let limit = nearest.map_or(t_max, |hit| hit.t);
            nearest = sphere.hit(ray, t_min, limit).or(nearest);
        }
        nearest
    }
}
