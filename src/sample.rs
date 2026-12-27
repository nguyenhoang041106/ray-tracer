//! The scene that the program draws until it can read scene files.

use crate::material::Material;
use crate::sphere::Sphere;
use crate::vec3::{Color, Vec3};
use crate::world::World;

/// Three large balls side by side, a glass bubble between brushed gold and
/// matt red, and small ones in front of and behind them. The ground is itself
/// a sphere, so large that it looks almost flat.
pub fn world() -> World {
    const GROUND: f64 = -1.0;
    let gold = Color::new(1.0, 0.71, 0.29);
    let silver = Color::new(0.95, 0.93, 0.88);
    let copper = Color::new(0.95, 0.64, 0.54);
    let red = Color::new(0.65, 0.05, 0.05);
    let teal = Color::new(0.03, 0.35, 0.38);
    let blue = Color::new(0.05, 0.13, 0.5);
    let yellow = Color::new(0.8, 0.5, 0.04);
    let green = Color::new(0.12, 0.4, 0.08);
    let violet = Color::new(0.3, 0.1, 0.45);
    let white = Color::new(0.75, 0.75, 0.75);
    let ground = Color::new(0.38, 0.38, 0.4);

    let middle = Vec3::new(0.0, 0.0, -6.0);
    let mut spheres = vec![
        Sphere::new(
            Vec3::new(0.0, GROUND - 1000.0, middle.z),
            1000.0,
            Material::matt(ground),
        ),
        // Glass around a ball of air.
        Sphere::new(middle, 1.0, Material::glass(1.5)),
        Sphere::new(middle, 0.88, Material::glass(1.0 / 1.5)),
    ];
    for (x, z, radius, material) in [
        (-2.25, -6.3, 1.0, Material::metal(gold, 0.12)),
        (2.25, -6.3, 1.0, Material::matt(red)),
        (-1.15, -4.7, 0.3, Material::matt(teal)),
        (-0.4, -4.3, 0.2, Material::metal(silver, 0.0)),
        (0.35, -4.5, 0.25, Material::matt(yellow)),
        (1.15, -4.6, 0.32, Material::glass(1.5)),
        (1.85, -4.7, 0.2, Material::matt(blue)),
        (-1.9, -4.5, 0.18, Material::glass(1.5)),
        (-0.95, -8.6, 0.5, Material::matt(violet)),
        (0.9, -8.8, 0.55, Material::metal(copper, 0.35)),
        (-3.6, -8.4, 0.6, Material::matt(green)),
        (3.7, -8.2, 0.6, Material::metal(silver, 0.05)),
        (0.05, -10.5, 0.7, Material::matt(white)),
    ] {
        let center = Vec3::new(x, GROUND + radius, z);
        spheres.push(Sphere::new(center, radius, material));
    }
    World::new(spheres)
}
