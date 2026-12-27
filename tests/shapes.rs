use ray_tracer::ray::Ray;
use ray_tracer::rng::Rng;
use ray_tracer::shapes::{Block, Cone, Plane, Quad, Shape, Sphere, Triangle};
use ray_tracer::vec3::Vec3;

const INF: f64 = f64::INFINITY;
const X: Vec3 = Vec3::new(1.0, 0.0, 0.0);
const Y: Vec3 = Vec3::new(0.0, 1.0, 0.0);
const Z: Vec3 = Vec3::new(0.0, 0.0, 1.0);

const fn v(x: f64, y: f64, z: f64) -> Vec3 {
    Vec3::new(x, y, z)
}

fn hit(shape: impl Into<Shape>, origin: Vec3, direction: Vec3) -> Option<(f64, Vec3)> {
    shape.into().hit(Ray::new(origin, direction), 0.0, INF)
}

fn assert_hit(found: Option<(f64, Vec3)>, t: f64, outward: Vec3) {
    let (found_t, found_outward) = found.expect("the ray should hit");
    assert!((found_t - t).abs() < 1e-12, "{found_t} is not {t}");
    assert!(
        (found_outward - outward).length() < 1e-12,
        "{found_outward:?} is not {outward:?}"
    );
}

// Flat shapes

#[test]
fn a_plane_goes_on_for_ever() {
    let floor = Plane::new(v(0.0, -1.0, 0.0), v(0.0, 3.0, 0.0));
    assert_hit(hit(floor, Vec3::ZERO, -Y), 1.0, Y);
    assert_hit(hit(floor, Vec3::ZERO, v(1000.0, -0.5, 0.0)), 2.0, Y);
    assert_hit(hit(floor, v(0.0, -3.0, 0.0), Y), 2.0, Y);
    assert_eq!(hit(floor, Vec3::ZERO, Y), None);
    assert_eq!(hit(floor, Vec3::ZERO, X), None);
}

#[test]
fn a_quad_ends_at_its_four_sides() {
    // Slanted: the corners are (0,0), (2,0), (3,1) and (1,1) on z = -4.
    let quad = Quad::new(v(0.0, 0.0, -4.0), v(2.0, 0.0, 0.0), v(1.0, 1.0, 0.0));
    let at = |x, y| hit(quad, v(x, y, 0.0), -Z);
    for (x, y) in [(0.02, 0.01), (1.98, 0.01), (2.98, 0.99), (1.0, 0.98)] {
        assert_hit(at(x, y), 4.0, Z);
    }
    for (x, y) in [(1.0, -0.01), (1.0, 1.01), (0.48, 0.5), (2.52, 0.5)] {
        assert_eq!(at(x, y), None);
    }
}

#[test]
fn the_sides_of_a_quad_belong_to_it() {
    let quad = Quad::new(v(0.0, 0.0, -4.0), X * 2.0, Y);
    for (x, y) in [(1.0, 0.0), (2.0, 0.5), (1.0, 1.0), (0.0, 0.5), (2.0, 1.0)] {
        assert_hit(hit(quad, v(x, y, 0.0), -Z), 4.0, Z);
        assert_hit(hit(quad, v(x, y, -9.0), Z), 5.0, Z);
    }
}

#[test]
fn random_rays_meet_flat_shapes_only_inside_their_sides() {
    let (corner, one, two) = (v(1.0, -2.0, 0.5), v(0.3, 0.1, 0.2), v(-0.1, 0.4, 0.1));
    let quad = Quad::new(corner, one, two);
    let triangle = Triangle::new(corner, corner + one, corner + two);
    let outward = one.cross(two).unit();
    let mut rng = Rng::new(3);
    let mut inside = 0;
    for _ in 0..20_000 {
        let (a, b) = (2.0 * rng.unit() - 0.5, 2.0 * rng.unit() - 0.5);
        let origin = rng.unit_vector() * 5.0;
        let ray = Ray::new(origin, corner + one * a + two * b - origin);
        let in_quad = (0.0..1.0).contains(&a) && (0.0..1.0).contains(&b);
        let in_triangle = a > 0.0 && b > 0.0 && a + b < 1.0;
        for (found, expected) in [
            (quad.hit(ray, 0.0, INF), in_quad),
            (triangle.hit(ray, 0.0, INF), in_triangle),
        ] {
            assert_eq!(found.is_some(), expected, "{a} {b}");
            if let Some((t, out)) = found {
                assert!((t - 1.0).abs() < 1e-9 && (out - outward).length() < 1e-12);
            }
        }
        inside += usize::from(in_quad);
    }
    assert!((4_600..5_400).contains(&inside));
}

#[test]
fn a_triangle_ends_at_its_three_sides() {
    let (a, b, c) = (v(0.0, 0.0, -4.0), v(2.0, 0.0, -4.0), v(1.0, 1.0, -4.0));
    let triangle = Triangle::new(a, b, c);
    let at = |x, y| hit(triangle, v(x, y, 0.0), -Z);
    for (x, y) in [(0.03, 0.01), (1.97, 0.01), (1.0, 0.99), (1.0, 0.3)] {
        assert_hit(at(x, y), 4.0, Z);
    }
    for (x, y) in [(1.0, -0.01), (0.48, 0.5), (1.52, 0.5), (1.0, 1.01)] {
        assert_eq!(at(x, y), None);
    }
}

#[test]
fn flat_shapes_keep_to_the_range() {
    let shapes: [Shape; 3] = [
        Plane::new(v(0.0, 0.0, -4.0), Z).into(),
        Quad::new(v(-1.0, -1.0, -4.0), X * 2.0, Y * 2.0).into(),
        Triangle::new(v(-1.0, -1.0, -4.0), v(1.0, -1.0, -4.0), v(0.0, 2.0, -4.0)).into(),
    ];
    let ray = Ray::new(Vec3::ZERO, -Z);
    for shape in shapes {
        assert!(shape.hit(ray, 3.9, 4.1).is_some());
        assert_eq!(shape.hit(ray, 0.0, 4.0), None);
        assert_eq!(shape.hit(ray, 4.0, INF), None);
        assert_eq!(hit(shape, Vec3::ZERO, Z), None);
        assert_eq!(hit(shape, Vec3::ZERO, X), None);
        assert_eq!(hit(shape, v(0.0, 0.0, -4.0), X), None);
    }
}

#[test]
fn two_triangles_that_share_a_side_leave_no_gap() {
    let (a, b) = (v(-1.3, -0.7, -3.1), v(1.1, 0.9, -2.7));
    let one = Triangle::new(a, b, v(-1.0, 1.0, -3.0));
    let other = Triangle::new(b, a, v(1.0, -1.0, -3.3));
    let mut rng = Rng::new(2);
    let mut lost = 0;
    for _ in 0..100_000 {
        let direction = a.lerp(b, rng.unit());
        if hit(one, Vec3::ZERO, direction).is_none() && hit(other, Vec3::ZERO, direction).is_none()
        {
            lost += 1;
        }
    }
    assert_eq!(lost, 0);
}

// Solids

#[test]
fn a_block_is_hit_on_each_of_its_sides() {
    let block = Block::new(v(1.0, 2.0, 3.0), v(2.0, 4.0, 6.0));
    for (side, half) in [(X, 1.0), (Y, 2.0), (Z, 3.0)] {
        for side in [side, -side] {
            let origin = v(1.0, 2.0, 3.0) + side * 10.0 + v(0.1, 0.2, 0.3);
            let t = 10.0 + v(0.1, 0.2, 0.3).dot(side) - half;
            assert_hit(hit(block, origin, -side), t, side);
        }
    }
}

#[test]
fn from_inside_a_block_the_far_side_is_hit() {
    let block = Block::new(Vec3::ZERO, v(2.0, 4.0, 6.0));
    assert_hit(hit(block, Vec3::ZERO, X), 1.0, X);
    assert_hit(hit(block, Vec3::ZERO, -Y), 2.0, -Y);
    assert_hit(hit(block, Vec3::ZERO, v(0.1, 0.1, 2.0)), 1.5, Z);
}

#[test]
fn a_block_keeps_to_the_range() {
    let block = Block::new(v(0.0, 0.0, -5.0), v(2.0, 2.0, 2.0));
    let ray = Ray::new(Vec3::ZERO, -Z);
    assert_eq!(block.hit(ray, 0.0, 4.0), None);
    assert_eq!(block.hit(ray, 5.0, 6.0), None);
    assert_hit(block.hit(ray, 4.0, INF), 6.0, -Z);
    assert_eq!(block.hit(ray, 6.0, INF), None);
    assert_hit(block.hit(ray, 4.5, INF), 6.0, -Z);
    assert_eq!(hit(block, Vec3::ZERO, Z), None);
    assert_eq!(hit(block, v(1.1, 0.0, 0.0), -Z), None);
}

#[test]
fn a_block_turns_like_a_right_handed_screw() {
    let half = 0.5f64.sqrt();
    let long = Block::new(Vec3::ZERO, v(4.0, 1.0, 1.0));
    // A quarter turn around y brings the long side from x to z.
    let quarter = long.turned(Y * 5.0, 90.0);
    assert_hit(hit(quarter, v(0.0, 0.0, 9.0), -Z), 7.0, Z);
    assert_hit(hit(quarter, v(9.0, 0.0, 0.0), -X), 8.5, X);
    // An eighth of a turn around z: the end that was at +x now points up
    // and to the right.
    let eighth = long.turned(Z, 45.0);
    let end = v(half, half, 0.0);
    assert_hit(hit(eighth, end * 9.0, -end), 7.0, end);
    // Two turns add up.
    let twice = long.turned(Z, 20.0).turned(Z, 25.0);
    assert_hit(hit(twice, end * 9.0, -end), 7.0, end);
}

#[test]
fn a_cylinder_has_a_round_side_and_two_flat_ends() {
    let cylinder = Cone::cylinder(v(1.0, 0.0, 0.0), v(1.0, 3.0, 0.0), 0.5);
    assert_hit(hit(cylinder, v(9.0, 1.0, 0.0), -X), 7.5, X);
    assert_hit(hit(cylinder, v(9.0, 0.1, 0.0), -X), 7.5, X);
    assert_hit(hit(cylinder, v(1.0, 2.0, 7.0), -Z), 6.5, Z);
    assert_hit(hit(cylinder, v(1.4, 9.0, 0.0), -Y), 6.0, Y);
    assert_hit(hit(cylinder, v(1.0, -9.0, 0.4), Y), 9.0, -Y);
    assert_eq!(hit(cylinder, v(1.6, 9.0, 0.0), -Y), None);
    assert_eq!(hit(cylinder, v(9.0, 3.1, 0.0), -X), None);
    assert_eq!(hit(cylinder, v(9.0, -0.1, 0.0), -X), None);
}

#[test]
fn the_side_of_a_cone_leans() {
    // As high as it is wide at the bottom, so its side leans by 45 degrees.
    let half = 0.5f64.sqrt();
    let cone = Cone::new(Vec3::ZERO, v(0.0, 2.0, 0.0), 2.0, 0.0);
    assert_hit(hit(cone, v(9.0, 1.0, 0.0), -X), 8.0, v(half, half, 0.0));
    assert_hit(hit(cone, v(0.0, 1.5, 9.0), -Z), 8.5, v(0.0, half, half));
    assert_hit(hit(cone, v(1.0, -4.0, 0.0), Y), 4.0, -Y);
    // Above the tip the formula describes a second cone, which is not there.
    assert_eq!(hit(cone, v(9.0, 3.0, 0.0), -X), None);
}

#[test]
fn a_ray_along_the_side_of_a_cone_can_hit_it() {
    // Parallel to one line of the side, so the equation is not quadratic.
    let cone = Cone::new(Vec3::ZERO, v(0.0, 2.0, 0.0), 2.0, 0.0);
    let half = 0.5f64.sqrt();
    let left = v(-half, half, 0.0);
    for speed in [0.25, 1.0, 2.0] {
        // From outside on the left, down to the right.
        let down = v(speed, -speed, 0.0);
        assert_hit(hit(cone, v(-1.5, 2.5, 0.0), down), 1.0 / speed, left);
        assert_hit(hit(cone, v(0.5, 0.5, 0.0), down), 0.5 / speed, -Y);
        // The other way, from inside and from below.
        assert_hit(hit(cone, v(0.5, 0.5, 0.0), -down), 1.0 / speed, left);
        assert_hit(hit(cone, v(2.5, -1.5, 0.0), -down), 1.5 / speed, -Y);
    }
    // Almost parallel, the quadratic part is tiny and must not spoil the
    // answer.
    for speed in [0.3, 0.7, 1.7] {
        let down = v(speed, -speed + 1e-12, 0.0);
        let (t, _) = hit(cone, v(-1.5, 2.5, 0.0), down).unwrap();
        assert!((t - 1.0 / speed).abs() < 1e-10, "{t}");
        let (t, _) = hit(cone, v(0.5, 0.5, 0.0), -down).unwrap();
        assert!((t - 1.0 / speed).abs() < 1e-10, "{t}");
    }
}

#[test]
fn the_tip_of_a_cone_can_be_hit() {
    let cone = Cone::new(Vec3::ZERO, v(0.0, 2.0, 0.0), 2.0, 0.0);
    assert_hit(hit(cone, v(0.0, 9.0, 0.0), -Y), 7.0, Y);
    assert_hit(hit(cone, v(9.0, 2.0, 0.0), -X), 9.0, Y);
    let along = Ray::new(v(9.0, 2.0, 0.0), -X);
    assert_eq!(cone.hit(along, 9.0, INF), None);
}

#[test]
fn a_cylinder_keeps_to_the_range() {
    let cylinder = Cone::cylinder(v(1.0, 0.0, 0.0), v(1.0, 3.0, 0.0), 0.5);
    let ray = Ray::new(v(9.0, 1.0, 0.0), -X);
    assert_eq!(cylinder.hit(ray, 0.0, 7.5), None);
    assert_eq!(cylinder.hit(ray, 8.0, 8.5), None);
    assert_eq!(cylinder.hit(ray, 8.5, INF), None);
    assert_hit(cylinder.hit(ray, 7.5, INF), 8.5, -X);
    assert_hit(cylinder.hit(ray, 7.4, 7.6), 7.5, X);
}

#[test]
fn a_thin_cylinder_far_away_is_hit_precisely() {
    let cylinder = Cone::cylinder(v(1.0, 0.0, 0.0), v(1.0, 3.0, 0.0), 0.01);
    let (t, outward) = hit(cylinder, v(1e6, 1.0, 0.0), -X * 2.0).unwrap();
    assert!((t - (1e6 - 1.01) / 2.0).abs() < 1e-9, "{t}");
    assert!((outward - X).length() < 1e-7);
    assert!(hit(cylinder, v(1e6, 1.0, 0.0099), -X).is_some());
    assert_eq!(hit(cylinder, v(1e6, 1.0, 0.0101), -X), None);
}

#[test]
fn a_cone_without_its_tip_has_two_ends() {
    let bucket = Cone::new(Vec3::ZERO, v(0.0, 2.0, 0.0), 1.0, 2.0);
    let slope = v(2.0, -1.0, 0.0).unit();
    assert_hit(hit(bucket, v(1.9, 9.0, 0.0), -Y), 7.0, Y);
    assert_hit(hit(bucket, v(9.0, 1.0, 0.0), -X), 7.5, slope);
    assert_hit(hit(bucket, v(0.9, -9.0, 0.0), Y), 9.0, -Y);
    assert_hit(hit(bucket, v(0.0, 1.0, 0.0), X), 1.5, slope);
}

/// Sends random rays at a solid and checks every answer against a function
/// that only knows which points are inside.
fn check_solid(shape: impl Into<Shape>, center: Vec3, size: f64, inside: impl Fn(Vec3) -> bool) {
    let shape = shape.into();
    let mut rng = Rng::new(6);
    let (mut from_outside, mut from_inside, mut misses) = (0, 0, 0);
    for _ in 0..20_000 {
        let origin = center + rng.unit_vector() * (rng.unit() * 3.0 * size);
        let target = center + rng.unit_vector() * (rng.unit() * size);
        let ray = Ray::new(origin, (target - origin) * (0.2 + rng.unit()));
        let starts_inside = inside(origin);
        let end = match hit(shape, origin, ray.direction) {
            Some((t, outward)) => {
                let point = ray.at(t);
                let tiny = 1e-7 * size;
                assert!((outward.length() - 1.0).abs() < 1e-12);
                assert!(!inside(point + outward * tiny));
                assert!(inside(point - outward * tiny));
                assert_eq!(outward.dot(ray.direction) > 0.0, starts_inside);
                if starts_inside {
                    from_inside += 1;
                } else {
                    from_outside += 1;
                }
                t
            }
            None => {
                misses += 1;
                assert!(!starts_inside);
                4.0 * size / ray.direction.length()
            }
        };
        // Nothing was crossed on the way.
        for i in 1..50 {
            let point = ray.at(end * i as f64 / 50.0);
            assert_eq!(inside(point), starts_inside, "{ray:?}");
        }
    }
    assert!(from_outside > 1000 && from_inside > 500 && misses > 1000);
}

#[test]
fn random_rays_meet_a_turned_block_where_it_begins() {
    let center = v(1.0, -2.0, 0.5);
    let block = Block::new(center, v(1.0, 2.0, 0.6)).turned(Z, 30.0);
    let (sin, cos) = 30f64.to_radians().sin_cos();
    check_solid(block, center, 1.2, |p| {
        let p = p - center;
        let (x, y) = (cos * p.x + sin * p.y, cos * p.y - sin * p.x);
        x.abs() < 0.5 && y.abs() < 1.0 && p.z.abs() < 0.3
    });
}

#[test]
fn random_rays_meet_cones_where_they_begin() {
    let (bottom, top) = (v(1.0, 0.0, -1.0), v(2.0, 1.5, 0.0));
    let axis = top - bottom;
    for (r0, r1) in [(0.7, 0.7), (0.9, 0.0), (0.3, 1.0)] {
        check_solid(
            Cone::new(bottom, top, r0, r1),
            bottom.lerp(top, 0.5),
            1.4,
            |p| {
                let along = (p - bottom).dot(axis) / axis.length_squared();
                let beside = (p - bottom - axis * along).length();
                (0.0..1.0).contains(&along) && beside < r0 + (r1 - r0) * along
            },
        );
    }
}

#[test]
fn shapes_that_make_no_sense_are_refused() {
    type Make = fn() -> Shape;
    let bad: [Make; 13] = [
        || Sphere::new(Vec3::ZERO, -1.0).into(),
        || Plane::new(Vec3::ZERO, Vec3::ZERO).into(),
        || Quad::new(Vec3::ZERO, X, X * 2.0).into(),
        || Triangle::new(X, Y, X).into(),
        || Block::new(Vec3::ZERO, v(0.0, 1.0, 1.0)).into(),
        || Block::new(Vec3::ZERO, v(1.0, 0.0, 1.0)).into(),
        || Block::new(Vec3::ZERO, v(1.0, 1.0, 0.0)).into(),
        || Block::new(Vec3::ZERO, v(1.0, -1.0, 1.0)).into(),
        || Block::new(Vec3::ZERO, v(1.0, 1.0, f64::NAN)).into(),
        || {
            Block::new(Vec3::ZERO, X + Y + Z)
                .turned(Vec3::ZERO, 10.0)
                .into()
        },
        || Cone::new(X, X, 1.0, 1.0).into(),
        || Cone::new(X, Y, 0.0, 0.0).into(),
        || Cone::new(X, Y, 1.0, -0.5).into(),
    ];
    for (number, make) in bad.into_iter().enumerate() {
        assert!(std::panic::catch_unwind(make).is_err(), "number {number}");
    }
}

// The box around a shape

/// Where two things touch, this decides which one a ray meets.
#[test]
fn a_hit_exactly_at_an_end_of_the_range_does_not_count() {
    let corner = v(-1.0, -0.3, 0.2);
    let shapes: [Shape; 7] = [
        Sphere::new(v(0.1, 0.2, 0.0), 0.9).into(),
        Plane::new(v(0.0, -0.4, 0.0), v(0.2, 1.0, 0.1)).into(),
        Quad::new(corner, v(2.0, 0.1, 0.0), v(0.3, 1.0, 0.4)).into(),
        Triangle::new(corner, v(1.5, 0.0, 0.3), v(0.0, 1.4, -0.2)).into(),
        Block::new(v(0.1, 0.0, 0.2), v(1.1, 0.7, 0.9))
            .turned(v(1.0, 2.0, 0.5), 40.0)
            .into(),
        Cone::cylinder(v(0.1, -0.7, 0.0), v(0.3, 0.6, 0.2), 0.7).into(),
        Cone::new(v(0.0, 0.0, 0.0), v(0.0, 0.8, 0.0), 0.8, 0.3).into(),
    ];
    let mut rng = Rng::new(12);
    for shape in shapes {
        let mut hits = 0;
        for _ in 0..5_000 {
            let origin = rng.unit_vector() * 3.0;
            let ray = Ray::new(origin, rng.unit_vector() * 0.8 - origin);
            let Some((t, _)) = shape.hit(ray, 0.0, INF) else {
                continue;
            };
            hits += 1;
            assert_eq!(shape.hit(ray, 0.0, t), None, "{shape:?} {ray:?}");
            assert!(
                shape
                    .hit(ray, 0.0, f64::from_bits(t.to_bits() + 1))
                    .is_some()
            );
            if let Some((next, _)) = shape.hit(ray, t, INF) {
                assert!(next > t, "{shape:?} {ray:?}");
            }
        }
        assert!(hits > 1_000, "{shape:?} was hit {hits} times");
    }
}

#[test]
fn the_box_around_a_shape_is_known() {
    let half = 0.5f64.sqrt();
    let cases: [(Shape, Vec3, Vec3); 7] = [
        (
            Sphere::new(v(1.0, 2.0, 3.0), 0.5).into(),
            v(0.5, 1.5, 2.5),
            v(1.5, 2.5, 3.5),
        ),
        (
            Quad::new(v(1.0, 1.0, 1.0), v(2.0, 0.0, -1.0), v(-3.0, 1.0, 0.0)).into(),
            v(-2.0, 1.0, 0.0),
            v(3.0, 2.0, 1.0),
        ),
        (
            Triangle::new(v(0.0, 5.0, 1.0), v(1.0, 2.0, -1.0), v(-1.0, 3.0, 0.0)).into(),
            v(-1.0, 2.0, -1.0),
            v(1.0, 5.0, 1.0),
        ),
        (
            Block::new(v(1.0, 2.0, 3.0), v(2.0, 4.0, 6.0)).into(),
            Vec3::ZERO,
            v(2.0, 4.0, 6.0),
        ),
        (
            Block::new(Vec3::ZERO, v(2.0, 2.0, 1.0))
                .turned(Z, 45.0)
                .into(),
            v(-2.0 * half, -2.0 * half, -0.5),
            v(2.0 * half, 2.0 * half, 0.5),
        ),
        (
            Cone::new(Vec3::ZERO, v(0.0, 2.0, 0.0), 1.0, 3.0).into(),
            v(-3.0, 0.0, -3.0),
            v(3.0, 2.0, 3.0),
        ),
        (
            Cone::new(Vec3::ZERO, v(4.0, 4.0, 0.0), 1.0, 0.0).into(),
            v(-half, -half, -1.0),
            v(4.0, 4.0, 1.0),
        ),
    ];
    for (shape, low, high) in cases {
        let bounds = shape.bounds().unwrap();
        assert!((bounds.low - low).length() < 1e-12, "{shape:?} {bounds:?}");
        assert!(
            (bounds.high - high).length() < 1e-12,
            "{shape:?} {bounds:?}"
        );
    }
    let endless: Shape = Plane::new(Vec3::ZERO, Y).into();
    assert_eq!(endless.bounds(), None);
}
