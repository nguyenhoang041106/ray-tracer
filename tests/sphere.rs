use ray_tracer::material::Material;
use ray_tracer::object::Object;
use ray_tracer::ray::Ray;
use ray_tracer::rng::Rng;
use ray_tracer::shapes::Sphere;
use ray_tracer::vec3::Vec3;

const INF: f64 = f64::INFINITY;

fn sphere(center: Vec3, radius: f64) -> Object {
    Object::new(Sphere::new(center, radius), Material::matt(Vec3::ZERO))
}

fn unit_sphere_ahead() -> Object {
    sphere(Vec3::new(0.0, 0.0, -5.0), 1.0)
}

fn forward() -> Ray {
    Ray::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0))
}

#[test]
fn a_ray_hits_the_near_side() {
    let ball = unit_sphere_ahead();
    let hit = ball.hit(forward(), 0.0, INF).unwrap();
    assert_eq!(hit.t, 4.0);
    assert_eq!(hit.point, Vec3::new(0.0, 0.0, -4.0));
    assert_eq!(hit.normal, Vec3::new(0.0, 0.0, 1.0));
    assert!(hit.front_face);
}

#[test]
fn from_inside_it_hits_the_far_side_and_the_normal_faces_the_ray() {
    let ray = Ray::new(Vec3::new(0.0, 0.0, -5.0), Vec3::new(0.0, 0.0, -1.0));
    let ball = unit_sphere_ahead();
    let hit = ball.hit(ray, 0.0, INF).unwrap();
    assert_eq!(hit.t, 1.0);
    assert_eq!(hit.normal, Vec3::new(0.0, 0.0, 1.0));
    assert!(!hit.front_face);
}

#[test]
fn a_sphere_behind_the_ray_is_not_hit() {
    let ray = Ray::new(Vec3::ZERO, Vec3::new(0.0, 0.0, 1.0));
    assert_eq!(unit_sphere_ahead().hit(ray, 0.0, INF), None);
}

#[test]
fn a_ray_that_passes_beside_it_misses() {
    let ray = Ray::new(Vec3::new(1.001, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
    assert_eq!(unit_sphere_ahead().hit(ray, 0.0, INF), None);
}

#[test]
fn a_ray_just_inside_the_edge_hits() {
    let ray = Ray::new(Vec3::new(0.999, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
    assert!(unit_sphere_ahead().hit(ray, 0.0, INF).is_some());
}

#[test]
fn a_ray_that_touches_the_edge_hits() {
    let ray = Ray::new(Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
    let ball = unit_sphere_ahead();
    let hit = ball.hit(ray, 0.0, INF).unwrap();
    assert_eq!(hit.t, 5.0);
    assert_eq!(hit.normal, Vec3::new(1.0, 0.0, 0.0));
    assert!(hit.front_face);
}

#[test]
fn distance_counts_in_lengths_of_the_direction() {
    let ray = Ray::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -2.0));
    let ball = unit_sphere_ahead();
    let hit = ball.hit(ray, 0.0, INF).unwrap();
    assert_eq!(hit.t, 2.0);
    assert_eq!(hit.point, Vec3::new(0.0, 0.0, -4.0));
    assert_eq!(hit.normal.length(), 1.0);
}

#[test]
fn a_near_side_before_the_range_leaves_the_far_side() {
    let ball = unit_sphere_ahead();
    let hit = ball.hit(forward(), 4.5, INF).unwrap();
    assert_eq!(hit.t, 6.0);
    assert!(!hit.front_face);
}

#[test]
fn nothing_outside_the_range_is_hit() {
    assert_eq!(unit_sphere_ahead().hit(forward(), 0.0, 3.9), None);
    assert_eq!(unit_sphere_ahead().hit(forward(), 4.5, 5.5), None);
    assert_eq!(unit_sphere_ahead().hit(forward(), 6.5, INF), None);
}

#[test]
fn the_ends_of_the_range_do_not_count() {
    assert_eq!(unit_sphere_ahead().hit(forward(), 0.0, 4.0), None);
    assert_eq!(unit_sphere_ahead().hit(forward(), 4.0, 6.0), None);
}

#[test]
fn a_ray_without_a_direction_hits_nothing() {
    let ray = Ray::new(Vec3::new(0.0, 0.0, -5.0), Vec3::ZERO);
    assert_eq!(unit_sphere_ahead().hit(ray, 0.0, INF), None);
}

#[test]
fn a_small_sphere_far_away_is_hit_on_its_surface() {
    // The textbook formula subtracts two huge numbers here and is off by
    // more than the whole sphere.
    let small = sphere(Vec3::new(0.0, 0.0, -1e9), 0.5);
    let ray = Ray::new(Vec3::new(0.3, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
    let hit = small.hit(ray, 0.0, INF).unwrap();
    assert!((hit.t - (1e9 - 0.4)).abs() < 1e-6, "{}", hit.t);
    assert!((hit.normal - Vec3::new(0.6, 0.0, 0.8)).length() < 1e-6);
}

#[test]
fn a_huge_sphere_close_by_is_hit_at_the_right_distance() {
    let ground = sphere(Vec3::new(0.0, -1e8, 0.0), 1e8);
    let ray = Ray::new(Vec3::new(0.0, 0.001, 0.0), Vec3::new(0.0, -1.0, 0.0));
    let hit = ground.hit(ray, 0.0, INF).unwrap();
    assert!((hit.t - 0.001).abs() < 1e-7, "{}", hit.t);
}

#[test]
fn random_rays_agree_with_the_distance_to_the_centre() {
    let mut rng = Rng::new(1);
    let mut point =
        |size: f64| Vec3::new(rng.unit() - 0.5, rng.unit() - 0.5, rng.unit() - 0.5) * (2.0 * size);
    let (mut hits, mut misses) = (0, 0);
    for _ in 0..100_000 {
        let center = point(10.0);
        let radius = 0.1 + point(1.0).x.abs() * 5.0;
        let origin = point(10.0);
        // Towards somewhere around the sphere, so that many rays hit it.
        let ray = Ray::new(origin, center + point(2.0 * radius) - origin);
        // Where the ray comes closest to the centre, worked out without
        // looking for the points on the surface.
        let nearest = (center - ray.origin).dot(ray.direction) / ray.direction.length_squared();
        let from_outside = (ray.origin - center).length() > radius;
        let closest = (ray.at(nearest.max(0.0)) - center).length();
        let expected = !from_outside || closest < radius;

        match sphere(center, radius).hit(ray, 0.0, INF) {
            Some(hit) => {
                hits += 1;
                assert!(expected);
                assert!(((hit.point - center).length() - radius).abs() < 1e-9);
                assert!((hit.point - ray.at(hit.t)).length() < 1e-9);
                assert!((hit.normal.length() - 1.0).abs() < 1e-12);
                assert!(hit.normal.dot(ray.direction) <= 0.0);
                assert_eq!(hit.front_face, from_outside);
                assert_eq!(hit.t < nearest, from_outside);
            }
            None => {
                misses += 1;
                assert!(!expected);
            }
        }
    }
    assert!(hits > 10_000 && misses > 10_000, "{hits} {misses}");
}

#[test]
#[should_panic(expected = "radius")]
fn a_sphere_needs_a_radius_above_zero() {
    sphere(Vec3::ZERO, 0.0);
}

#[test]
#[should_panic(expected = "radius")]
fn a_sphere_needs_a_radius_that_is_a_number() {
    sphere(Vec3::ZERO, f64::NAN);
}

#[test]
fn a_hit_knows_the_material() {
    let glass = Material::glass(1.5);
    let ball = Object::new(Sphere::new(Vec3::new(0.0, 0.0, -5.0), 1.0), glass.clone());
    assert_eq!(
        ball.hit(forward(), 0.0, INF).unwrap().object.material,
        glass
    );
}
