//! Numbers that change at random from place to place, but smoothly: the noise
//! that Ken Perlin invented for the clouds, stones and flames of films.

use crate::rng::Rng;
use crate::vec3::Vec3;

/// The middles of the edges of a cube, seen from its own middle.
const DIRECTIONS: [Vec3; 12] = [
    Vec3::new(1.0, 1.0, 0.0),
    Vec3::new(-1.0, 1.0, 0.0),
    Vec3::new(1.0, -1.0, 0.0),
    Vec3::new(-1.0, -1.0, 0.0),
    Vec3::new(1.0, 0.0, 1.0),
    Vec3::new(-1.0, 0.0, 1.0),
    Vec3::new(1.0, 0.0, -1.0),
    Vec3::new(-1.0, 0.0, -1.0),
    Vec3::new(0.0, 1.0, 1.0),
    Vec3::new(0.0, -1.0, 1.0),
    Vec3::new(0.0, 1.0, -1.0),
    Vec3::new(0.0, -1.0, -1.0),
];

/// About -1 to 1. Hills and valleys are about 1 wide.
///
/// Space is divided into cubes of size 1. At each corner the noise is 0 and
/// climbs in a direction picked at random; in between the eight corners are
/// mixed.
pub fn noise(point: Vec3) -> f64 {
    let cell = [point.x.floor(), point.y.floor(), point.z.floor()];
    let place = [point.x - cell[0], point.y - cell[1], point.z - cell[2]];
    // Flat at both ends, so that no edges of the cubes can be seen.
    let share = place.map(|t| t * t * t * (t * (t * 6.0 - 15.0) + 10.0));
    let mut sum = 0.0;
    for corner in 0..8 {
        let mut weight = 1.0;
        let mut way = place;
        let mut hash = 0;
        for axis in 0..3 {
            let far = corner >> axis & 1;
            weight *= if far == 1 {
                share[axis]
            } else {
                1.0 - share[axis]
            };
            way[axis] -= far as f64;
            let number = (cell[axis] as i64).wrapping_add(far);
            hash = Rng::new(hash ^ number as u64).next_u64();
        }
        let climb = DIRECTIONS[(hash % 12) as usize];
        sum += weight * climb.dot(Vec3::new(way[0], way[1], way[2]));
    }
    sum
}

/// Noise with folds of all sizes, from 1 down to 1/16.
pub fn turbulence(point: Vec3) -> f64 {
    let mut sum = 0.0;
    let mut finer = 1.0;
    for _ in 0..5 {
        sum += noise(point * finer).abs() / finer;
        finer *= 2.0;
    }
    sum
}
