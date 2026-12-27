//! Random numbers that are the same in every run, so that a picture can be
//! made again exactly. This is SplitMix64 by Sebastiano Vigna: small, fast
//! and good enough for pictures, but not for secrets.

use crate::vec3::Vec3;
use std::f64::consts::TAU;

#[derive(Clone, Debug)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A number from 0 up to, but never, 1.
    pub fn unit(&mut self) -> f64 {
        // The top 53 bits, as many as an f64 can hold exactly.
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// A place in the disc of radius 1 around (0, 0), all equally likely.
    pub fn in_disc(&mut self) -> (f64, f64) {
        // The area grows with the square of the radius.
        let radius = self.unit().sqrt();
        let (sin, cos) = (TAU * self.unit()).sin_cos();
        (radius * cos, radius * sin)
    }

    /// A direction of length 1; every direction is equally likely.
    pub fn unit_vector(&mut self) -> Vec3 {
        // Slices of equal height of a sphere have equal surfaces.
        let z = 2.0 * self.unit() - 1.0;
        let (sin, cos) = (TAU * self.unit()).sin_cos();
        let radius = (1.0 - z * z).sqrt();
        Vec3::new(radius * cos, radius * sin, z)
    }
}
