//! The scene that the program draws until it can read scene files.

use crate::sphere::Sphere;
use crate::vec3::Vec3;
use crate::world::World;
use std::f64::consts::TAU;

/// A large sphere with a ring of small ones around it, on ground that is
/// itself a sphere, so large that it looks almost flat.
pub fn world() -> World {
    const GROUND: f64 = -1.0;
    let center = Vec3::new(0.0, 0.0, -6.0);
    let mut spheres = vec![
        Sphere::new(Vec3::new(0.0, GROUND - 1000.0, center.z), 1000.0),
        Sphere::new(center, 1.0),
    ];
    let count = 14;
    for i in 0..count {
        let angle = TAU * (i as f64 + 0.5) / count as f64;
        let radius = if i % 2 == 0 { 0.32 } else { 0.2 };
        let place = Vec3::new(
            center.x + 2.1 * angle.cos(),
            GROUND + radius,
            center.z + 2.1 * angle.sin(),
        );
        spheres.push(Sphere::new(place, radius));
    }
    World::new(spheres)
}
