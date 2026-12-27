use ray_tracer::ray::Ray;
use ray_tracer::sphere::Sphere;
use ray_tracer::vec3::Vec3;
use ray_tracer::world::World;

const INF: f64 = f64::INFINITY;

fn forward() -> Ray {
    Ray::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0))
}

fn at_distance(z: f64) -> Sphere {
    Sphere::new(Vec3::new(0.0, 0.0, -z), 1.0)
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
