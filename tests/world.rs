use ray_tracer::material::Material;
use ray_tracer::object::{Hit, Object};
use ray_tracer::ray::Ray;
use ray_tracer::rng::Rng;
use ray_tracer::shapes::{Block, Cone, Plane, Quad, Shape, Sphere, Triangle};
use ray_tracer::vec3::Vec3;
use ray_tracer::world::{Sky, World};
use std::time::Instant;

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

// Finding the nearest thing quickly. The answers must be exactly those of
// trying one thing after another.

fn one_by_one(objects: &[Object], ray: Ray, t_min: f64, t_max: f64) -> Option<Hit<'_>> {
    let mut nearest: Option<Hit> = None;
    for object in objects {
        let limit = nearest.map_or(t_max, |hit| hit.t);
        nearest = object.hit(ray, t_min, limit).or(nearest);
    }
    nearest
}

/// Each object has a colour of its own, which shows which one was hit.
fn numbered(number: usize, shape: impl Into<Shape>) -> Object {
    Object::new(
        shape,
        Material::matt(Vec3::new(number as f64 / 1e6, 0.0, 0.0)),
    )
}

fn somewhere(rng: &mut Rng, size: f64) -> Vec3 {
    rng.unit_vector() * (rng.unit() * size)
}

fn random_objects(rng: &mut Rng, count: usize) -> Vec<Object> {
    let size = 10.0 / (count as f64).cbrt();
    (0..count)
        .map(|number| {
            let place = somewhere(rng, 10.0);
            let (a, b) = (rng.unit_vector() * size, rng.unit_vector() * size);
            let shape: Shape = match number % 7 {
                0 => Sphere::new(place, size * rng.unit() + 1e-3).into(),
                1 => Quad::new(place, a, b).into(),
                2 => Triangle::new(place, place + a, place + b).into(),
                3 => Block::new(place, Vec3::new(size, 0.5 * size, 0.2 * size))
                    .turned(a, 360.0 * rng.unit())
                    .into(),
                4 => Cone::new(place, place + a, 0.3 * size, 0.0).into(),
                5 => Cone::cylinder(place, place + b, 0.1 * size).into(),
                _ if number < 14 => Plane::new(place * 3.0, a).into(),
                // Straight flat things have a box without any thickness.
                _ => Quad::new(place, Vec3::new(size, 0.0, 0.0), Vec3::new(0.0, 0.0, size)).into(),
            };
            numbered(number, shape)
        })
        .collect()
}

#[test]
fn a_world_finds_the_same_as_trying_one_after_another() {
    let mut rng = Rng::new(11);
    for count in [1, 2, 3, 6, 7, 30, 300, 2000] {
        let objects = random_objects(&mut rng, count);
        let world = World::new(objects.clone());
        let mut hits = 0;
        for i in 0..3000 {
            let origin = somewhere(&mut rng, 30.0);
            let direction = match i % 4 {
                // Along an axis, where the ray never crosses the sides of
                // most boxes.
                0 => Vec3::new(0.0, -2.0, 0.0),
                1 => Vec3::new(0.3, 0.0, 0.0),
                _ => somewhere(&mut rng, 10.0) - origin,
            };
            let ray = Ray::new(origin, direction);
            for (t_min, t_max) in [(1e-6, INF), (0.4, 0.9), (-INF, INF)] {
                let expected = one_by_one(&objects, ray, t_min, t_max);
                assert_eq!(world.hit(ray, t_min, t_max), expected, "{count} {ray:?}");
                hits += usize::from(expected.is_some());
            }
        }
        assert!(hits > 200, "{count} things were hit {hits} times");
    }
}

#[test]
fn of_things_in_the_same_place_the_first_wins() {
    let mut rng = Rng::new(12);
    let mut objects = Vec::new();
    for shape in 0..40 {
        // All thirty copies of a ball have different colours.
        let place = somewhere(&mut rng, 3.0);
        for copy in 0..30 {
            objects.push(numbered(30 * shape + copy, Sphere::new(place, 0.8)));
        }
    }
    let world = World::new(objects.clone());
    for _ in 0..2000 {
        let origin = somewhere(&mut rng, 10.0);
        let ray = Ray::new(origin, somewhere(&mut rng, 3.0) - origin);
        assert_eq!(
            world.hit(ray, 0.0, INF),
            one_by_one(&objects, ray, 0.0, INF)
        );
    }
}

/// A box around a flat thing has no thickness but its margin, and at the
/// sides of the thing it ends where the thing ends.
#[test]
fn rays_at_the_very_edge_of_flat_things_find_the_same() {
    let mut rng = Rng::new(16);
    for (size, away) in [(1.0, 10.0), (1.0, 1e3), (1e-3, 1.0)] {
        let mut objects = Vec::new();
        let mut corners = Vec::new();
        for i in 0..60 {
            let corner = somewhere(&mut rng, 10.0 * size);
            let (a, b) = (rng.unit() * size, rng.unit() * size);
            let (u, w) = match i % 3 {
                0 => (Vec3::new(a, 0.0, 0.0), Vec3::new(0.0, b, 0.0)),
                1 => (Vec3::new(a, 0.0, 0.0), Vec3::new(0.0, 0.0, b)),
                _ => (Vec3::new(0.0, a, 0.0), Vec3::new(0.0, 0.0, b)),
            };
            // Twice, so that the second lies behind a box that begins
            // exactly where the first was hit.
            for copy in 0..2 {
                objects.push(numbered(2 * i + copy, Quad::new(corner, u, w)));
            }
            corners.push((corner, u, w));
        }
        let world = World::new(objects.clone());
        let mut hits = 0;
        for (corner, u, w) in corners {
            for _ in 0..200 {
                let target = corner + u * rng.unit() + w * f64::from(rng.unit() < 0.5);
                let origin = target + rng.unit_vector() * away;
                let ray = Ray::new(origin, (target - origin) / 3.0);
                let expected = one_by_one(&objects, ray, 0.0, INF);
                assert_eq!(world.hit(ray, 0.0, INF), expected, "{ray:?}");
                hits += usize::from(expected.is_some());
            }
        }
        assert!(hits > 3_000, "{hits} hits");
    }
}

#[test]
fn an_endless_thing_wins_only_if_it_comes_first() {
    let floor = numbered(
        1,
        Plane::new(Vec3::new(0.0, 0.0, -4.0), Vec3::new(0.0, 0.0, 1.0)),
    );
    let tile = numbered(
        2,
        Quad::new(
            Vec3::new(-1.0, -1.0, -4.0),
            Vec3::new(2.0, 0.0, 0.0),
            Vec3::new(0.0, 2.0, 0.0),
        ),
    );
    for objects in [vec![floor.clone(), tile.clone()], vec![tile, floor]] {
        let first = objects[0].hit(forward(), 0.0, INF);
        assert!(first.is_some());
        assert_eq!(World::new(objects.clone()).hit(forward(), 0.0, INF), first);
    }
}

#[test]
fn things_far_away_are_found_too() {
    let mut rng = Rng::new(13);
    let far = Vec3::new(1e5, -2e5, 3e5);
    let objects: Vec<Object> = (0..200)
        .map(|number| numbered(number, Sphere::new(far + somewhere(&mut rng, 5.0), 0.3)))
        .collect();
    let world = World::new(objects.clone());
    for _ in 0..20_000 {
        let target = far + somewhere(&mut rng, 5.0);
        let origin = target + Vec3::new(rng.unit() * 1e6, 0.0, 0.0);
        let ray = Ray::new(origin, Vec3::new(-1.0, 0.0, 0.0));
        assert_eq!(
            world.hit(ray, 0.0, INF),
            one_by_one(&objects, ray, 0.0, INF)
        );
    }
}

#[test]
fn worlds_that_are_hard_to_divide_work_too() {
    let mut worlds: Vec<Vec<Object>> = Vec::new();
    // Ever smaller balls, thousands in one place, and none at all. Where each
    // ball is half as large as the one before, only a few can be cut off at a
    // time, which would make the tree very deep.
    for (count, ratio) in [(600, 0.95f64), (400, 0.5)] {
        worlds.push(
            (0..count)
                .map(|i| {
                    let size = ratio.powi(i);
                    sphere(Vec3::new(3.0 * size, size, -5.0 * size), size)
                })
                .collect(),
        );
    }
    worlds.push((0..5000).map(|_| at_distance(5.0)).collect());
    worlds.push(Vec::new());
    let mut rng = Rng::new(14);
    for objects in worlds {
        let world = World::new(objects.clone());
        for _ in 0..200 {
            let ray = Ray::new(
                Vec3::ZERO,
                somewhere(&mut rng, 1.0) + Vec3::new(0.5, 0.2, -1.5),
            );
            assert_eq!(
                world.hit(ray, 0.0, INF),
                one_by_one(&objects, ray, 0.0, INF)
            );
        }
    }
}

#[test]
fn many_things_take_little_longer_than_few() {
    let mut rng = Rng::new(15);
    let objects = random_objects(&mut rng, 20_000);
    let world = World::new(objects.clone());
    let rays: Vec<Ray> = (0..300)
        .map(|_| {
            let origin = somewhere(&mut rng, 30.0);
            Ray::new(origin, somewhere(&mut rng, 10.0) - origin)
        })
        .collect();
    let time = |find: &dyn Fn(Ray) -> bool| {
        let start = Instant::now();
        let hits = rays.iter().filter(|&&ray| find(ray)).count();
        (hits, start.elapsed().as_secs_f64())
    };
    let (slow_hits, slow) = time(&|ray| one_by_one(&objects, ray, 0.0, INF).is_some());
    let (hits, quick) = time(&|ray| world.hit(ray, 0.0, INF).is_some());
    assert_eq!(hits, slow_hits);
    // In fact it is hundreds of times.
    assert!(
        slow > 20.0 * quick,
        "{slow} s one by one, {quick} s in a world"
    );
}
