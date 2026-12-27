use ray_tracer::material::Material;
use ray_tracer::object::Object;
use ray_tracer::ray::Ray;
use ray_tracer::shapes::Sphere;
use ray_tracer::vec3::Vec3;
use ray_tracer::world::{Sky, World};

const INF: f64 = f64::INFINITY;

fn sphere(center: Vec3, radius: f64) -> Object {
    Object::new(Sphere::new(center, radius), Material::matt(Vec3::ZERO))
}

fn forward() -> Ray {
    Ray::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0))
}

fn at_distance(z: f64) -> Object {
    sphere(Vec3::new(0.0, 0.0, -z), 1.0)
}

#[test]
fn an_empty_world_is_never_hit() {
    assert_eq!(World::default().hit(forward(), 0.0, INF), None);
}

#[test]
fn the_nearest_sphere_wins_in_any_order() {
    let near_first = World::new(vec![at_distance(5.0), at_distance(9.0)]);
    let far_first = World::new(vec![at_distance(9.0), at_distance(5.0)]);
    assert_eq!(near_first.hit(forward(), 0.0, INF).unwrap().t, 4.0);
    assert_eq!(far_first.hit(forward(), 0.0, INF).unwrap().t, 4.0);
}

#[test]
fn a_sphere_before_the_range_is_skipped() {
    let world = World::new(vec![at_distance(5.0), at_distance(9.0)]);
    assert_eq!(world.hit(forward(), 7.0, INF).unwrap().t, 8.0);
}

#[test]
fn a_sphere_after_the_range_is_skipped() {
    let world = World::new(vec![at_distance(5.0)]);
    assert_eq!(world.hit(forward(), 0.0, 3.0), None);
}

#[test]
fn the_sky_goes_from_one_colour_below_to_another_above() {
    let sky = Sky {
        below: Vec3::new(1.0, 0.0, 0.0),
        above: Vec3::new(0.0, 0.0, 1.0),
    };
    let towards = |y, z| sky.light(Ray::new(Vec3::ZERO, Vec3::new(0.0, y, z)));
    assert_eq!(towards(-1.0, 0.0), sky.below);
    assert_eq!(towards(1.0, 0.0), sky.above);
    assert_eq!(towards(0.0, -1.0), Vec3::new(0.5, 0.0, 0.5));
    // The length of the ray makes no difference.
    assert_eq!(towards(3.0, -4.0), towards(6.0, -8.0));
}

#[test]
fn the_usual_sky_is_white_below_and_blue_above() {
    let sky = World::new(Vec::new()).sky;
    assert_eq!(sky.below, Vec3::new(1.0, 1.0, 1.0));
    assert_eq!(sky.above, Vec3::new(0.5, 0.7, 1.0));
}
