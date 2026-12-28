//! The scene that the program draws for now.

use crate::camera::View;
use crate::material::Material;
use crate::object::Object;
use crate::shapes::{Block, Cone, Plane, Quad, Sphere, Triangle};
use crate::vec3::Vec3;
use crate::world::World;

const fn v(x: f64, y: f64, z: f64) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Every shape and every material, on an endless floor.
pub fn world() -> World {
    let red = Material::matt(v(0.7, 0.12, 0.08));
    let mut objects = vec![
        Object::new(
            Plane::new(Vec3::ZERO, v(0.0, 1.0, 0.0)),
            Material::matt(v(0.34, 0.31, 0.28)),
        ),
        // A mirror that stands behind the rest.
        Object::new(
            Quad::new(v(-2.9, 0.0, -1.6), v(3.4, 0.0, -1.0), v(0.0, 2.0, 0.0)),
            Material::metal(v(0.86, 0.88, 0.9), 0.0),
        ),
        Object::new(
            Block::new(v(-1.75, 0.5, 0.2), v(1.0, 1.0, 1.0)).turned(v(0.0, 1.0, 0.0), 28.0),
            Material::matt(v(0.1, 0.25, 0.6)),
        ),
        Object::new(
            Cone::cylinder(v(2.05, 0.0, -0.7), v(2.05, 1.5, -0.7), 0.45),
            Material::metal(v(0.95, 0.7, 0.3), 0.12),
        ),
        Object::new(
            Cone::new(v(0.75, 0.0, -1.3), v(0.75, 1.7, -1.3), 0.6, 0.0),
            Material::matt(v(0.9, 0.45, 0.08)),
        ),
        Object::new(
            Cone::new(v(2.0, 0.0, 1.5), v(2.0, 0.55, 1.5), 0.25, 0.4),
            Material::metal(v(0.8, 0.45, 0.35), 0.3),
        ),
        Object::new(Sphere::new(v(-0.1, 0.65, 0.6), 0.65), Material::glass(1.5)),
    ];

    // A pyramid with three sides; its bottom is on the floor.
    let top = v(0.95, 0.8, 1.25);
    let corners = [v(0.85, 0.0, 1.8), v(1.45, 0.0, 1.05), v(0.5, 0.0, 0.95)];
    for i in 0..3 {
        objects.push(Object::new(
            Triangle::new(corners[i], corners[(i + 1) % 3], top),
            red.clone(),
        ));
    }

    // Balls from near to far, which show where the focus is.
    for i in 0..7 {
        let i = i as f64;
        objects.push(Object::new(
            Sphere::new(v(-1.2 - 0.8 * i, 0.16, 3.2 - 1.8 * i), 0.16),
            Material::matt(v(0.8, 0.75 - 0.1 * i, 0.15 + 0.1 * i)),
        ));
    }
    World::new(objects)
}

/// From above the floor, with the glass ball in focus.
pub fn view() -> View {
    View {
        from: v(0.6, 2.1, 7.4),
        to: v(0.0, 0.72, 0.0),
        vertical_fov: 30.0,
        lens_radius: 0.09,
        focus_distance: 6.9,
        ..View::default()
    }
}
