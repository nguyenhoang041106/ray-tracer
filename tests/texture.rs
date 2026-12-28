use ray_tracer::material::Material;
use ray_tracer::noise::noise;
use ray_tracer::object::Object;
use ray_tracer::picture::Picture;
use ray_tracer::ray::Ray;
use ray_tracer::rng::Rng;
use ray_tracer::shapes::{Block, Cone, Plane, Quad, Shape, Sphere, Triangle};
use ray_tracer::texture::Texture;
use ray_tracer::vec3::{Color, Vec3};
use std::sync::Arc;

const UP: Vec3 = Vec3::new(0.0, 1.0, 0.0);
const RIGHT: Vec3 = Vec3::new(1.0, 0.0, 0.0);
/// Out of the screen, towards someone who looks along -z.
const FRONT: Vec3 = Vec3::new(0.0, 0.0, 1.0);
const RED: Color = Vec3::new(1.0, 0.0, 0.0);
const BLUE: Color = Vec3::new(0.0, 0.0, 1.0);
const ORANGE: Color = Vec3::new(0.9, 0.5, 0.1);

fn v(x: f64, y: f64, z: f64) -> Vec3 {
    Vec3::new(x, y, z)
}

fn assert_close(a: Vec3, b: Vec3) {
    assert!((a - b).length() < 1e-9, "{a:?} is not {b:?}");
}

/// The colour that a ray finds that comes from outside.
fn color(shape: impl Into<Shape>, texture: &Texture, point: Vec3, outward: Vec3) -> Color {
    let object = Object::new(shape, Material::matt(texture.clone()));
    let ray = Ray::new(point + outward * 0.5, -outward);
    let hit = object.hit(ray, 0.0, f64::INFINITY).expect("a hit");
    texture.color(&hit)
}

#[test]
fn materials_show_the_colour_of_the_place() {
    let floor = Plane::new(Vec3::ZERO, UP);
    let checks = Texture::checks(RED, BLUE, 1.0);
    let mut rng = Rng::new(1);
    for material in [Material::matt(checks.clone()), Material::metal(checks, 0.0)] {
        let object = Object::new(floor, material.clone());
        let mut color_at = |x: f64| {
            let ray = Ray::new(v(x, 1.0, 0.5), -UP);
            let hit = object.hit(ray, 0.0, 9.0).unwrap();
            material.scatter(ray, &hit, &mut rng).unwrap().0
        };
        assert_ne!(color_at(0.5), color_at(1.5));
        assert_eq!(color_at(0.5), color_at(2.5));
    }
}

#[test]
fn checks_change_at_every_step_along_each_axis() {
    let checks = Texture::checks(RED, BLUE, 0.5);
    let floor = Plane::new(UP * -0.2, UP);
    let mut rng = Rng::new(2);
    for _ in 0..1_000 {
        let (x, z) = (rng.unit() * 20.0 - 10.0, rng.unit() * 20.0 - 10.0);
        let at = |x, z| color(floor, &checks, v(x, -0.2, z), UP);
        let here = at(x, z);
        assert!(here == RED || here == BLUE);
        for (x, z) in [(x + 0.5, z), (x - 0.5, z), (x, z + 0.5), (x, z - 0.5)] {
            assert_eq!(at(x, z) + here, RED + BLUE);
        }
        // One layer higher or lower.
        let above = color(Plane::new(UP * 0.3, UP), &checks, v(x, 0.3, z), UP);
        assert_eq!(above + here, RED + BLUE);
    }
}

/// A thing looks as if it were cut from a pile of cubes: each side shows the
/// cubes that are in it, and not those that would be in front of it.
#[test]
fn checks_show_what_is_inside() {
    let checks = Texture::checks(RED, BLUE, 1.0);
    let block = Block::new(v(0.5, 0.5, 0.5), v(1.0, 1.0, 1.0));
    let object = Object::new(block, Material::matt(checks.clone()));
    for way in [UP, RIGHT, FRONT, -UP, -RIGHT, -FRONT] {
        let center = v(0.5, 0.5, 0.5);
        assert_eq!(color(block, &checks, center + way * 0.5, way), RED);
        // The same from within.
        let hit = object.hit(Ray::new(center, way), 0.0, 9.0).unwrap();
        assert_eq!(checks.color(&hit), RED);
    }
}

/// The floor at height 0 is exactly between two layers of checks. Rounding
/// must not decide which one shows.
#[test]
fn a_surface_between_two_layers_of_checks_has_no_noise() {
    let checks = Texture::checks(RED, BLUE, 1.0);
    let block = Block::new(v(0.5, 0.5, 0.5), v(1.0, 1.0, 1.0)).turned(FRONT, 90.0);
    let mut rng = Rng::new(3);
    let expected = color(block, &checks, v(0.5, 1.0, 0.5), UP);
    for _ in 0..500 {
        let mut place = || 0.01 + 0.98 * rng.unit();
        let (a, b) = (place(), place());
        for (point, outward) in [
            (v(a, 1.0, b), UP),
            (v(a, 0.0, b), -UP),
            (v(0.0, a, b), -RIGHT),
            (v(1.0, a, b), RIGHT),
            (v(a, b, 0.0), -FRONT),
            (v(a, b, 1.0), FRONT),
        ] {
            assert_eq!(color(block, &checks, point, outward), expected);
        }
    }
}

#[test]
fn noise_is_the_same_as_in_another_program() {
    // From a few lines of Python that follow Perlin's description.
    for (point, expected) in [
        (v(0.5, 0.25, 0.75), 0.37373924255371094),
        (v(-3.2, 7.9, 0.4), -0.1640266675199998),
        (v(100.4, -0.6, -55.5), 0.47507836928000136),
    ] {
        let value = noise(point);
        assert!((value - expected).abs() < 1e-13, "{value}, not {expected}");
    }
}

#[test]
fn noise_is_smooth_and_balanced() {
    let mut rng = Rng::new(4);
    let (mut sum, mut squares) = (0.0, 0.0);
    let mut place = || rng.unit() * 200.0 - 100.0;
    for _ in 0..50_000 {
        let point = v(place(), place(), place());
        let value = noise(point);
        assert!(value.abs() <= 1.1);
        // No jumps, also not from one cell to the next.
        for step in [UP, RIGHT, FRONT] {
            assert!((noise(point + step * 1e-6) - value).abs() < 1e-5);
        }
        sum += value;
        squares += value * value;
        assert_eq!(
            noise(v(point.x.round(), point.y.round(), point.z.round())),
            0.0
        );
    }
    assert!((sum / 50_000.0).abs() < 0.01);
    let spread = f64::sqrt(squares / 50_000.0);
    assert!((0.2..0.35).contains(&spread), "{spread}");
}

#[test]
fn marble_has_thin_veins_in_a_stone() {
    let marble = Texture::marble(RED, BLUE, 1.0);
    let floor = Plane::new(Vec3::ZERO, UP);
    let mut rng = Rng::new(5);
    let (mut veins, mut stone) = (0, 0);
    for _ in 0..5_000 {
        let point = v(rng.unit() * 9.0, 0.0, rng.unit() * 9.0);
        let here = color(floor, &marble, point, UP);
        assert!((here.x + here.z - 1.0).abs() < 1e-12 && here.y == 0.0);
        assert!((0.0..=1.0).contains(&here.x));
        let near = color(floor, &marble, point + RIGHT * 1e-7, UP);
        assert!((near - here).length() < 1e-4);
        veins += usize::from(here.z > 0.8);
        stone += usize::from(here.x > 0.8);
        // Twice as large, all is twice as far away.
        let large = Texture::marble(RED, BLUE, 2.0);
        assert_close(color(floor, &large, point * 2.0, UP), here);
    }
    assert!(veins > 50, "{veins} in veins");
    assert!(stone > 5 * veins, "{stone} in the stone, {veins} in veins");
}

#[test]
fn marble_is_the_same_as_in_another_program() {
    let marble = Texture::marble(RED, BLUE, 1.0);
    for (point, vein) in [
        (v(0.5, 0.25, 0.75), 0.8486032456632567),
        (v(-3.2, 7.9, 0.4), 0.010116041499720554),
    ] {
        let shape = Plane::new(point, UP);
        let expected = v(1.0 - vein, 0.0, vein);
        let found = color(shape, &marble, point, UP);
        assert!((found - expected).length() < 1e-9, "{found:?}");
    }
}

/// Where in a picture the middle and the edges of the shapes are.
#[test]
fn each_shape_has_its_own_way_to_carry_a_picture() {
    let near = |shape: Shape, point: Vec3, outward: Vec3, expected: (f64, f64)| {
        let (x, y) = shape.picture_place(point, outward);
        let off = (x - expected.0).abs().max((y - expected.1).abs());
        assert!(off < 1e-12, "{shape:?} at {point:?}: {x}, {y}");
    };
    // A sphere like a globe, with the middle of the picture in front.
    let center = v(4.0, 5.0, 6.0);
    let sphere = Sphere::new(center, 2.0);
    for (outward, place) in [
        (FRONT, (0.5, 0.5)),
        (RIGHT, (0.75, 0.5)),
        (-RIGHT, (0.25, 0.5)),
        ((UP + FRONT).unit(), (0.5, 0.75)),
        ((UP * 3.0_f64.sqrt() + RIGHT).unit(), (0.75, 5.0 / 6.0)),
    ] {
        near(sphere.into(), center + outward * 2.0, outward, place);
    }
    // All of the upper edge is at the top.
    assert_eq!(sphere.picture_place(center + UP * 2.0, UP).1, 1.0);
    assert_eq!(sphere.picture_place(center - UP * 2.0, -UP).1, 0.0);
    // Also where rounding makes a direction longer than 1.
    let long = UP * (1.0 + f64::EPSILON);
    assert_eq!(sphere.picture_place(center + UP * 2.0, long).1, 1.0);
    assert_eq!(sphere.picture_place(center - UP * 2.0, -long).1, 0.0);

    // Flat shapes along their first two sides.
    let (corner, a, b) = (v(1.0, 2.0, 3.0), v(2.0, 0.0, 0.0), v(1.0, 3.0, 0.0));
    for shape in [
        Shape::from(Quad::new(corner, a, b)),
        Triangle::new(corner, corner + a, corner + b).into(),
    ] {
        near(shape, corner, FRONT, (0.0, 0.0));
        near(shape, corner + a, FRONT, (1.0, 0.0));
        near(shape, corner + b, FRONT, (0.0, 1.0));
        near(shape, corner + a * 0.3 + b * 0.6, FRONT, (0.3, 0.6));
    }

    // One picture after another on an endless plane, upright on walls.
    let plane = |outward| Plane::new(v(9.0, 9.0, 9.0), outward).into();
    near(plane(UP), v(3.25, 9.0, -2.5), UP, (3.25, 2.5));
    near(plane(FRONT), v(3.25, -2.5, 9.0), FRONT, (3.25, -2.5));
    near(plane(RIGHT), v(9.0, 2.5, -3.0), RIGHT, (3.0, 2.5));

    // Neither larger nor smaller where it leans, and still upright.
    let start = v(9.0, 9.0, 9.0);
    for (outward, right, up) in [
        (v(0.0, 0.6, 0.8), RIGHT, v(0.0, 0.8, -0.6)),
        (v(0.8, 0.6, 0.0), -FRONT, v(-0.6, 0.8, 0.0)),
        (v(0.0, 0.96, 0.28), RIGHT, v(0.0, 0.28, -0.96)),
    ] {
        let shape: Shape = plane(outward);
        let (x, y) = shape.picture_place(start, outward);
        let point = start + right * 0.25 + up * 0.5;
        near(shape, point, outward, (x + 0.25, y + 0.5));
    }

    // A whole picture on each side of a block.
    let block = Shape::from(Block::new(center, v(1.0, 4.0, 6.0)));
    let at = |x, y, z| center + v(x, y, z);
    near(block, at(0.25, 1.0, 3.0), FRONT, (0.75, 0.75));
    near(block, at(0.25, 1.0, -3.0), -FRONT, (0.25, 0.75));
    near(block, at(0.5, 1.0, 1.5), RIGHT, (0.25, 0.75));
    near(block, at(-0.5, 1.0, 1.5), -RIGHT, (0.75, 0.75));
    near(block, at(0.25, 2.0, 1.5), UP, (0.75, 0.25));
    near(block, at(0.25, -2.0, 1.5), -UP, (0.75, 0.75));

    // Around a cylinder, and a round piece on each end.
    let cylinder = Shape::from(Cone::cylinder(center, center + UP * 4.0, 2.0));
    near(cylinder, at(0.0, 1.0, 2.0), FRONT, (0.5, 0.25));
    near(cylinder, at(2.0, 3.0, 0.0), RIGHT, (0.75, 0.75));
    near(cylinder, at(1.0, 4.0, 0.0), UP, (0.75, 0.5));
    near(cylinder, at(0.0, 4.0, 1.0), UP, (0.5, 0.25));
    near(cylinder, at(0.0, 0.0, 1.0), -UP, (0.5, 0.75));
    // The ends of a cone have sizes of their own.
    let cone = Shape::from(Cone::new(center, center + UP * 4.0, 2.0, 1.0));
    near(cone, at(1.0, 4.0, 0.0), UP, (1.0, 0.5));
    near(cone, at(1.0, 0.0, 0.0), -UP, (0.75, 0.5));
}

#[test]
fn no_picture_is_mirrored_from_outside() {
    let mut rng = Rng::new(6);
    let shapes: [Shape; 8] = [
        Sphere::new(v(1.0, 2.0, 3.0), 2.0).into(),
        Plane::new(UP, v(1.0, 2.0, 0.5)).into(),
        Plane::new(UP, v(-1.0, -0.2, 0.5)).into(),
        Quad::new(UP, v(2.0, 0.5, 1.0), v(-0.5, 1.0, 2.0)).into(),
        Triangle::new(UP, v(2.0, 0.5, 1.0), v(-0.5, 1.0, 2.0)).into(),
        Block::new(UP, v(1.0, 2.0, 3.0))
            .turned(v(1.0, 2.0, 3.0), 50.0)
            .into(),
        Cone::new(UP, v(1.0, 3.0, 2.0), 1.0, 0.4).into(),
        Cone::new(v(1.0, 3.0, 2.0), UP, 1.0, 0.4).into(),
    ];
    for shape in shapes {
        for _ in 0..500 {
            let (point, outward) = match shape {
                Shape::Plane(_) => {
                    let ray = Ray::new(rng.unit_vector() * 9.0, rng.unit_vector());
                    let Some((t, outward)) = shape.hit(ray, f64::NEG_INFINITY, f64::INFINITY)
                    else {
                        continue;
                    };
                    (ray.at(t), outward)
                }
                _ => shape.random_point(&mut rng),
            };
            // How the place changes with a small step to the right and up,
            // for someone who looks at the surface from outside.
            let (a, b) = outward.two_across();
            let place = |point: Vec3| {
                let ray = Ray::new(point + outward * 1e-3, -outward);
                let (t, outward) = shape.hit(ray, 0.0, 1.0).unwrap();
                shape.picture_place(ray.at(t), outward)
            };
            let (x, y) = place(point);
            let change = |step: Vec3| {
                let (next_x, next_y) = place(point + step * 1e-6);
                (next_x - x, next_y - y)
            };
            let ((ax, ay), (bx, by)) = (change(a), change(b));
            if ax.abs().max(bx.abs()) > 0.1 {
                continue; // Over the seam at the back.
            }
            assert!(ax * by - ay * bx > 0.0, "{shape:?} at {point:?}");
        }
    }
}

#[test]
fn a_tip_shows_the_middle_of_a_picture() {
    let cone = Shape::from(Cone::new(Vec3::ZERO, UP, 1.0, 0.0));
    assert_eq!(cone.picture_place(UP, UP), (0.5, 0.5));
}

#[test]
fn a_picture_repeats_as_often_as_it_should() {
    // Red on the left and blue on the right.
    let picture = Arc::new(Picture::new(2, 1, vec![[255, 0, 0], [0, 0, 255]]));
    let wall = Quad::new(Vec3::ZERO, RIGHT * 6.0, UP);
    let at = |across, up, x: f64| {
        let texture = Texture::picture(picture.clone(), across, up);
        color(wall, &texture, v(x, 0.5, 0.0), FRONT)
    };
    assert_eq!(at(1.0, 1.0, 1.0), RED);
    assert_eq!(at(1.0, 1.0, 5.0), BLUE);
    assert_eq!(at(3.0, 1.0, 0.4), RED);
    assert_eq!(at(3.0, 1.0, 1.6), BLUE);
    assert_eq!(at(3.0, 1.0, 2.4), RED);
    assert_eq!(at(3.0, 1.0, 5.6), BLUE);
    // The far edge belongs to the last copy.
    assert_eq!(at(1.0, 1.0, 6.0), BLUE);
    // The same upward, with red below.
    let high = Arc::new(Picture::new(1, 2, vec![[0, 0, 255], [255, 0, 0]]));
    let texture = Texture::picture(high, 1.0, 3.0);
    for (y, expected) in [(0.05, RED), (0.28, BLUE), (0.38, RED), (0.95, BLUE)] {
        assert_eq!(color(wall, &texture, v(1.0, y, 0.0), FRONT), expected);
    }
    // On planes, places can be below 0.
    let plane = Plane::new(Vec3::ZERO, FRONT);
    let texture = Texture::picture(picture, 1.0, 1.0);
    assert_eq!(color(plane, &texture, v(-0.9, 0.5, 0.0), FRONT), RED);
    assert_eq!(color(plane, &texture, v(-0.1, 0.5, 0.0), FRONT), BLUE);
}

#[test]
fn a_colour_can_be_used_as_a_texture() {
    let texture = Texture::from(ORANGE);
    let floor = Plane::new(Vec3::ZERO, UP);
    assert_eq!(color(floor, &texture, v(1.0, 0.0, 2.0), UP), ORANGE);
}

#[test]
fn textures_that_make_no_sense_are_refused() {
    let picture = Arc::new(Picture::new(1, 1, vec![[0; 3]]));
    let bright = v(0.5, 1.5, 0.5);
    let bad: [Box<dyn Fn() -> Texture + std::panic::RefUnwindSafe>; 9] = [
        Box::new(|| Texture::checks(RED, BLUE, 0.0)),
        Box::new(|| Texture::checks(RED, BLUE, f64::NAN)),
        Box::new(move || Texture::checks(bright, BLUE, 1.0)),
        Box::new(move || Texture::checks(RED, bright, 1.0)),
        Box::new(|| Texture::marble(RED, BLUE, f64::INFINITY)),
        Box::new(move || Texture::marble(bright, BLUE, 1.0)),
        Box::new(move || Texture::marble(RED, bright, 1.0)),
        Box::new({
            let picture = picture.clone();
            move || Texture::picture(picture.clone(), 0.0, 1.0)
        }),
        Box::new(move || Texture::picture(picture.clone(), 1.0, -1.0)),
    ];
    for (i, make) in bad.iter().enumerate() {
        assert!(std::panic::catch_unwind(make).is_err(), "number {i}");
    }
}
