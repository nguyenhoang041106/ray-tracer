use ray_tracer::material::Material;
use ray_tracer::object::Object;
use ray_tracer::ray::Ray;
use ray_tracer::render::trace;
use ray_tracer::rng::Rng;
use ray_tracer::shapes::{Block, Cone, Plane, Quad, Shape, Sphere, Triangle};
use ray_tracer::vec3::{Color, Vec3};
use ray_tracer::world::{Sky, World};

const UP: Vec3 = Vec3::new(0.0, 1.0, 0.0);
const ORANGE: Color = Vec3::new(0.9, 0.5, 0.1);
const WHITE: Color = Vec3::new(1.0, 1.0, 1.0);
const LIGHT: Color = Vec3::new(20.0, 30.0, 10.0);

fn v(x: f64, y: f64, z: f64) -> Vec3 {
    Vec3::new(x, y, z)
}

fn assert_close(a: Vec3, b: Vec3, tolerance: f64) {
    let d = a - b;
    let most = d.x.abs().max(d.y.abs()).max(d.z.abs());
    assert!(most <= tolerance, "{a:?} is not {b:?}");
}

/// One of each shape that has an end, all of them near the origin.
fn shapes() -> Vec<Shape> {
    vec![
        Sphere::new(v(0.2, 0.1, -0.3), 0.8).into(),
        Quad::new(v(-0.7, 0.1, 0.5), v(1.2, 0.3, -0.2), v(0.5, 0.4, -1.1)).into(),
        Triangle::new(v(-0.7, 0.1, 0.5), v(1.2, 0.3, -0.2), v(0.5, 0.4, -1.1)).into(),
        Block::new(v(0.1, 0.1, 0.0), v(1.5, 0.4, 0.9))
            .turned(v(1.0, 2.0, 0.5), 35.0)
            .into(),
        Cone::cylinder(v(-0.5, -0.2, 0.1), v(0.4, 0.6, 0.3), 0.4).into(),
        Cone::new(v(-0.5, -0.2, 0.1), v(0.4, 0.6, 0.3), 0.7, 0.3).into(),
        Cone::new(v(-0.5, -0.2, 0.1), v(0.4, 0.6, 0.3), 0.0, 0.7).into(),
    ]
}

/// A scene without a sky.
fn dark(objects: Vec<Object>) -> World {
    let mut world = World::new(objects);
    world.sky = Sky {
        below: Color::ZERO,
        above: Color::ZERO,
    };
    world
}

/// The floor at height 0, with a lamp of this shape.
fn over_the_floor(lamp: impl Into<Shape>) -> World {
    dark(vec![
        Object::new(Plane::new(Vec3::ZERO, UP), Material::matt(ORANGE)),
        Object::new(lamp, Material::light(LIGHT)),
    ])
}

/// A ray that meets the floor at this place, from close above it.
fn onto_the_floor(x: f64, z: f64) -> Ray {
    Ray::new(v(x, 0.01, z), v(0.0, -1.0, 0.0))
}

/// The average of what many rays along the same line see.
fn look(world: &World, ray: Ray, bounces: u32, rays: u32) -> Color {
    let mut rng = Rng::new(11);
    let mut sum = Color::ZERO;
    for _ in 0..rays {
        sum += trace(world, ray, bounces, &mut rng);
    }
    sum / rays as f64
}

#[test]
fn a_random_point_is_on_the_surface() {
    let mut rng = Rng::new(3);
    for shape in shapes() {
        for _ in 0..2_000 {
            let (point, outward) = shape.random_point(&mut rng);
            assert!((outward.length() - 1.0).abs() < 1e-12);
            let ray = Ray::new(point + outward * 5.0, -outward);
            let (t, met) = shape.hit(ray, 4.9, 5.1).expect("a surface at the point");
            assert!((t - 5.0).abs() < 1e-9, "{shape:?}: {t}");
            assert_close(met, outward, 1e-6);
        }
    }
}

/// Parallel rays that rain on a surface everywhere alike meet a piece of it
/// as often as its size, seen from their side, says. So the rain must agree
/// with the area and the random points, wherever on the surface one looks.
#[test]
fn random_points_and_areas_agree_with_a_rain_of_rays() {
    let mut rng = Rng::new(4);
    let direction = v(0.5, -0.7, 0.3).unit();
    let side = direction.cross(UP).unit();
    let other_side = direction.cross(side);
    const HALF: f64 = 2.0;
    const COUNT: usize = 200_000;
    for shape in shapes() {
        let mut points = [0.0; 4];
        for _ in 0..COUNT {
            let (point, outward) = shape.random_point(&mut rng);
            let seen = outward.dot(direction).abs();
            for (sum, part) in points.iter_mut().zip([1.0, point.x, point.y, point.z]) {
                *sum += part * seen;
            }
        }
        let mut rain = [0.0; 4];
        for _ in 0..COUNT {
            let (a, b) = (2.0 * rng.unit() - 1.0, 2.0 * rng.unit() - 1.0);
            let start = side * (a * HALF) + other_side * (b * HALF) - direction * 5.0;
            let ray = Ray::new(start, direction);
            let mut from = 0.0;
            while let Some((t, _)) = shape.hit(ray, from, f64::INFINITY) {
                let point = ray.at(t);
                for (sum, part) in rain.iter_mut().zip([1.0, point.x, point.y, point.z]) {
                    *sum += part;
                }
                from = t + 1e-9;
            }
        }
        let area = shape.area().expect("a shape with an end has an area");
        for (points, rain) in points.iter().zip(rain) {
            let points = points / COUNT as f64 * area;
            let rain = rain / COUNT as f64 * (2.0 * HALF) * (2.0 * HALF);
            assert!((points - rain).abs() < 0.04, "{shape:?}: {points}, {rain}");
        }
    }
}

#[test]
fn areas_are_exact() {
    let area = |shape: Shape| shape.area();
    let pi = std::f64::consts::PI;
    for (shape, expected) in [
        (Sphere::new(Vec3::ZERO, 3.0).into(), 36.0 * pi),
        (
            Quad::new(UP, v(3.0, 0.0, 0.0), v(1.0, 0.0, 2.0)).into(),
            6.0,
        ),
        (
            Triangle::new(Vec3::ZERO, v(3.0, 0.0, 0.0), v(1.0, 0.0, 2.0)).into(),
            3.0,
        ),
        (
            Block::new(UP, v(1.0, 2.0, 3.0)).turned(UP, 20.0).into(),
            22.0,
        ),
        (Cone::cylinder(Vec3::ZERO, UP * 5.0, 2.0).into(), 28.0 * pi),
        // The side is 5 long: 3 up and 4 inwards.
        (Cone::new(Vec3::ZERO, UP * 3.0, 4.0, 0.0).into(), 36.0 * pi),
    ] {
        assert!((area(shape).unwrap() - expected).abs() < 1e-12 * expected);
    }
    assert_eq!(area(Plane::new(Vec3::ZERO, UP).into()), None);
}

#[test]
fn a_lamp_is_seen_as_bright_as_it_is() {
    for shape in shapes() {
        let world = over_the_floor(shape);
        let (point, outward) = shape.random_point(&mut Rng::new(5));
        for side in [1.0, -1.0] {
            // From inside too, and through a flat one from behind.
            let ray = Ray::new(point + outward * side * 0.01, -outward * side);
            assert_eq!(look(&world, ray, 0, 1), LIGHT);
            assert_eq!(look(&world, ray, 9, 1), LIGHT);
        }
    }
}

#[test]
fn a_ball_lights_the_floor_as_much_as_the_formula_says() {
    let (height, radius) = (3.0, 0.5);
    let world = over_the_floor(Sphere::new(UP * height, radius));
    for x in [0.0, 1.5, 6.0] {
        let distance_squared = x * x + height * height;
        let cos = height / f64::sqrt(distance_squared);
        let expected = ORANGE * LIGHT * (cos * radius * radius / distance_squared);
        // The floor sends nothing back to itself, so more bounces add nothing.
        for bounces in [1, 5] {
            let color = look(&world, onto_the_floor(x, 0.0), bounces, 40_000);
            assert_close(color, expected, 0.01 * expected.y);
        }
        // Without a bounce no light gets to the floor.
        assert_eq!(look(&world, onto_the_floor(x, 0.0), 0, 100), Color::ZERO);
    }
}

#[test]
fn a_small_lamp_makes_little_noise() {
    // One ray in 40 000 would find it by chance.
    let world = over_the_floor(Sphere::new(UP * 2.0, 0.01));
    let expected = ORANGE * LIGHT * (0.01 * 0.01 / 4.0);
    let color = look(&world, onto_the_floor(0.0, 0.0), 1, 4_000);
    assert_close(color, expected, 0.1 * expected.y);
}

#[test]
fn every_shape_lights_as_much_as_rays_that_find_it_by_chance() {
    let mut rng = Rng::new(6);
    for shape in shapes() {
        // The floor's place is below the shapes, close to them.
        let floor = Object::new(Plane::new(UP * -1.0, UP), Material::matt(WHITE));
        let world = dark(vec![floor, Object::new(shape, Material::light(WHITE))]);
        let place = v(0.6, -1.0, 0.2);
        const COUNT: u32 = 200_000;
        let mut found = 0.0;
        for _ in 0..COUNT {
            let ray = Ray::new(place, UP + rng.unit_vector());
            found += f64::from(shape.hit(ray, 1e-6, f64::INFINITY).is_some());
        }
        let expected = WHITE * (found / COUNT as f64);
        let ray = Ray::new(place + UP * 0.01, -UP);
        assert_close(look(&world, ray, 1, 100_000), expected, 0.005);
    }
}

#[test]
fn many_lamps_give_as_much_as_each_of_them_alone() {
    let lamps = [
        (
            Shape::from(Sphere::new(v(1.0, 2.0, 0.0), 0.3)),
            v(9.0, 0.0, 2.0),
        ),
        (
            Shape::from(Sphere::new(v(-2.0, 1.0, 1.0), 0.1)),
            v(0.0, 200.0, 0.0),
        ),
        (
            Shape::from(Quad::new(v(0.0, 3.0, -2.0), v(1.0, 0.0, 0.0), UP)),
            v(4.0, 4.0, 40.0),
        ),
        // This one shines no light.
        (
            Shape::from(Sphere::new(v(-2.0, 1.0, -1.0), 0.1)),
            Color::ZERO,
        ),
    ];
    let floor = Object::new(Plane::new(Vec3::ZERO, UP), Material::matt(ORANGE));
    let object = |(shape, color)| Object::new(shape, Material::light(color));
    let ray = onto_the_floor(0.0, 0.0);
    let mut expected = Color::ZERO;
    for lamp in lamps {
        expected += look(&dark(vec![floor.clone(), object(lamp)]), ray, 1, 200_000);
    }
    let mut all: Vec<Object> = lamps.map(object).into();
    all.push(floor);
    let color = look(&dark(all), ray, 1, 800_000);
    assert_close(color, expected, 0.01 * expected.x);
}

#[test]
fn things_cast_shadows() {
    let mut objects = vec![
        Object::new(Plane::new(Vec3::ZERO, UP), Material::matt(ORANGE)),
        Object::new(Sphere::new(UP * 3.0, 0.5), Material::light(LIGHT)),
    ];
    let screen = Quad::new(v(-1.0, 1.0, -1.0), v(2.0, 0.0, 0.0), v(0.0, 0.0, 2.0));
    objects.push(Object::new(screen, Material::matt(Color::ZERO)));
    let world = dark(objects);
    assert_eq!(
        look(&world, onto_the_floor(0.0, 0.0), 5, 5_000),
        Color::ZERO
    );
    assert!(look(&world, onto_the_floor(4.0, 0.0), 5, 5_000).y > 0.01);
}

/// Light that a mirror throws on the floor or that shines through glass can
/// only be found by chance. It must count in full, and only once.
#[test]
fn light_by_way_of_a_mirror_counts_in_full() {
    let lamp = Sphere::new(v(0.0, 2.0, 0.0), 0.5);
    let mirror = Plane::new(v(2.0, 0.0, 0.0), v(-1.0, 0.0, 0.0));
    let mut objects = vec![
        Object::new(Plane::new(Vec3::ZERO, UP), Material::matt(ORANGE)),
        Object::new(lamp, Material::light(LIGHT)),
        Object::new(mirror, Material::metal(WHITE, 0.0)),
    ];
    let place = onto_the_floor(1.0, 0.0);
    let mirrored = look(&dark(objects.clone()), place, 2, 400_000);
    // The same as a second lamp behind the mirror.
    objects[2] = Object::new(Sphere::new(v(4.0, 2.0, 0.0), 0.5), Material::light(LIGHT));
    let expected = look(&dark(objects), place, 2, 100_000);
    assert_close(mirrored, expected, 0.02 * expected.y);
}

#[test]
fn only_lamps_with_an_end_are_picked() {
    let lamp = Object::new(Sphere::new(UP * 5.0, 1.0), Material::light(LIGHT));
    let world = dark(vec![
        Object::new(Plane::new(UP * 9.0, -UP), Material::light(LIGHT)),
        Object::new(Sphere::new(Vec3::ZERO, 1.0), Material::matt(ORANGE)),
        lamp.clone(),
        Object::new(Sphere::new(-UP * 5.0, 1.0), Material::glass(1.5)),
    ]);
    let mut rng = Rng::new(3);
    for _ in 0..100 {
        assert_eq!(world.pick_lamp(&mut rng), Some(&lamp));
    }
}

/// So that rays go where most of the light is.
#[test]
fn lamps_that_give_more_light_are_picked_more_often() {
    let lamp = |x: f64, radius: f64, color| {
        Object::new(Sphere::new(v(x, 0.0, 0.0), radius), Material::light(color))
    };
    // They give 1, 4, 3 and 3 parts of the light.
    let lamps = vec![
        lamp(0.0, 1.0, v(1.0, 1.0, 1.0)),
        lamp(9.0, 2.0, v(1.0, 1.0, 1.0)),
        lamp(20.0, 1.0, v(0.0, 9.0, 0.0)),
        lamp(30.0, 1.0, v(4.0, 0.0, 5.0)),
    ];
    let world = dark(lamps.clone());
    let mut rng = Rng::new(4);
    let mut picked = [0; 4];
    for _ in 0..11_000 {
        let lamp = world.pick_lamp(&mut rng);
        picked[lamps.iter().position(|one| Some(one) == lamp).unwrap()] += 1;
    }
    for (times, expected) in picked.into_iter().zip([1000, 4000, 3000, 3000_i32]) {
        assert!((times - expected).abs() < 250, "{picked:?}");
    }
}

#[test]
fn an_endless_lamp_is_found_by_chance() {
    let ceiling = Plane::new(UP * 2.0, UP);
    let world = over_the_floor(ceiling);
    // It fills all that the floor can see.
    let color = look(&world, onto_the_floor(0.0, 0.0), 1, 2_000);
    assert_close(color, ORANGE * LIGHT, 1e-9);
}

#[test]
fn inside_a_shining_ball_everything_shows_its_colour() {
    let things = |objects: Vec<Object>| {
        let mut all = vec![Object::new(
            Sphere::new(Vec3::ZERO, 10.0),
            Material::light(WHITE),
        )];
        all.extend(objects);
        dark(all)
    };
    let ball = |material| Object::new(Sphere::new(v(0.0, 0.0, -3.0), 1.0), material);
    let ray = Ray::new(Vec3::ZERO, v(0.1, 0.05, -1.0));
    for (material, expected) in [
        (Material::matt(ORANGE), ORANGE),
        (Material::metal(ORANGE, 0.0), ORANGE),
        (Material::glass(1.5), WHITE),
    ] {
        let color = look(&things(vec![ball(material)]), ray, 2_000, 50_000);
        assert_close(color, expected, 0.01);
    }
}

#[test]
#[should_panic(expected = "light")]
fn a_lamp_can_not_take_light_away() {
    Material::light(v(1.0, -0.1, 1.0));
}

#[test]
#[should_panic(expected = "light")]
fn a_lamp_can_not_be_endlessly_bright() {
    Material::light(v(1.0, f64::INFINITY, 1.0));
}

/// In a hollow ball with a lamp in the middle, every place sends on the same
/// light. A lamp with radius r is hit by the share r * r of what a hollow
/// ball with radius 1 sends on, so light = color * (r * r * lamp + (1 - r * r)
/// * light).
#[test]
fn a_closed_room_is_as_bright_as_the_formula_says() {
    let (color, radius) = (v(0.9, 0.4, 0.1), 0.3);
    let world = dark(vec![
        Object::new(Sphere::new(Vec3::ZERO, 1.0), Material::matt(color)),
        Object::new(
            Sphere::new(Vec3::ZERO, radius),
            Material::light(v(5.0, 5.0, 5.0)),
        ),
    ]);
    let caught = radius * radius;
    let light = |color: f64| 5.0 * caught * color / (1.0 - color * (1.0 - caught));
    let expected = v(light(color.x), light(color.y), light(color.z));
    let ray = Ray::new(v(0.5, 0.0, 0.0), v(0.3, 0.5, 0.6));
    let seen = look(&world, ray, 1_000, 200_000);
    assert_close(seen, expected, 0.005);
}

/// If every ray had to go on until its bounces are used up, this would take
/// hours.
#[test]
fn a_ray_without_much_light_left_can_end() {
    let grey = Material::matt(v(0.5, 0.5, 0.5));
    let world = dark(vec![Object::new(Sphere::new(Vec3::ZERO, 1.0), grey)]);
    let ray = Ray::new(Vec3::ZERO, v(0.3, 0.5, 0.6));
    assert_eq!(look(&world, ray, u32::MAX, 100), Vec3::ZERO);
}

/// So far away, rounding puts every point of the lamp into its centre, from
/// where no direction leads out.
#[test]
fn a_lamp_too_small_for_its_distance_does_no_harm() {
    let world = over_the_floor(Sphere::new(v(1e9, 1e9, 1e9), 1e-9));
    for place in 0..1_000 {
        let color = look(&world, onto_the_floor(place as f64, 0.0), 1, 100);
        assert_close(color, Vec3::ZERO, 1e-9);
    }
}
