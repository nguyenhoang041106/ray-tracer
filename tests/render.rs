use ray_tracer::camera::{Camera, View};
use ray_tracer::image::Image;
use ray_tracer::material::Material;
use ray_tracer::object::Object;
use ray_tracer::ray::Ray;
use ray_tracer::render::{Settings, render, render_pixel, trace};
use ray_tracer::rng::Rng;
use ray_tracer::scene::Scene;
use ray_tracer::shapes::{Block, Cone, Sphere};
use ray_tracer::texture::Texture;
use ray_tracer::vec3::{Color, Vec3};
use ray_tracer::world::{Sky, World};
use std::collections::HashSet;
use std::path::Path;

const WHITE: Color = Vec3::new(1.0, 1.0, 1.0);
const ORANGE: Color = Vec3::new(0.9, 0.5, 0.1);

const SMALL: Settings = Settings {
    width: 16,
    height: 9,
    samples: 4,
    bounces: 10,
    seed: 1,
    threads: 1,
};

/// Sends every ray one way only, so that a test knows what to expect.
const MIRROR: Material = Material::Metal {
    color: Texture::Plain(ORANGE),
    roughness: 0.0,
};

fn towards(x: f64, y: f64, z: f64) -> Ray {
    Ray::new(Vec3::ZERO, Vec3::new(x, y, z))
}

fn assert_close(a: Color, b: Color, tolerance: f64) {
    let d = a - b;
    let most = d.x.abs().max(d.y.abs()).max(d.z.abs());
    assert!(most <= tolerance, "{a:?} is not {b:?}");
}

fn ball(center: Vec3, radius: f64, material: Material) -> Object {
    Object::new(Sphere::new(center, radius), material)
}

/// At the origin, looking along -z.
fn camera(vertical_fov: f64, aspect_ratio: f64) -> Camera {
    let view = View {
        vertical_fov,
        ..View::default()
    };
    Camera::new(&view, aspect_ratio)
}

fn one_sphere() -> World {
    World::new(vec![ball(Vec3::new(0.0, 0.0, -2.0), 1.0, MIRROR)])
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

/// Spheres in a sky that is equally bright everywhere.
fn in_even_light(objects: Vec<Object>) -> World {
    let mut world = World::new(objects);
    world.sky = Sky {
        below: WHITE,
        above: WHITE,
    };
    world
}

fn shapes() -> (World, Camera) {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/scenes/shapes.txt");
    let scene = Scene::open(Path::new(path)).unwrap();
    (scene.world(), Camera::new(&scene.view, 16.0 / 9.0))
}

#[test]
fn a_ray_that_hits_nothing_sees_the_sky() {
    let ray = towards(0.0, 1.0, -0.1);
    let world = one_sphere();
    assert_eq!(look(&world, ray, 10, 1), world.sky.light(ray));
}

#[test]
fn a_mirror_shows_the_sky_behind_the_camera_in_its_own_colour() {
    let world = one_sphere();
    let behind = world.sky.light(towards(0.0, 0.0, 1.0));
    let color = look(&world, towards(0.0, 0.0, -1.0), 10, 1);
    assert_close(color, ORANGE * behind, 1e-12);
}

#[test]
fn a_sphere_right_in_front_of_the_camera_is_seen() {
    let ball = ball(Vec3::new(0.0, 0.0, -0.11), 0.1, Material::matt(Color::ZERO));
    let color = look(&World::new(vec![ball]), towards(0.0, 0.0, -1.0), 10, 1);
    assert_eq!(color, Color::ZERO);
}

#[test]
fn in_even_light_a_matt_ball_shows_exactly_its_colour() {
    // Each ray leaves the ball and reaches the sky. A ray that got caught by
    // the surface it starts from would come back darker. The large ball is
    // where rounding does most.
    for (radius, distance) in [(1.0, 2.0), (1000.0, 1001.0)] {
        let ball = ball(
            Vec3::new(0.0, 0.0, -distance),
            radius,
            Material::matt(ORANGE),
        );
        let world = in_even_light(vec![ball]);
        for x in [0.0, 0.3, 0.5] {
            let color = look(&world, towards(x, 0.0, -1.0), 50, 10_000);
            assert_close(color, ORANGE, 1e-9);
        }
    }
}

#[test]
fn in_even_light_a_glass_ball_cannot_be_seen() {
    // Glass only sends light another way, so nothing gets lost or added.
    let ball = ball(Vec3::new(0.0, 0.0, -2.0), 1.0, Material::glass(1.5));
    let world = in_even_light(vec![ball]);
    for x in [0.0, 0.3, 0.55] {
        let color = look(&world, towards(x, 0.0, -1.0), 200, 10_000);
        assert_close(color, WHITE, 1e-9);
    }
}

#[test]
fn glass_that_bends_nothing_cannot_be_seen() {
    let ball = ball(Vec3::new(0.0, 0.0, -2.0), 1.0, Material::glass(1.0));
    let ray = towards(0.2, 0.3, -1.0);
    let world = World::new(vec![ball]);
    assert_close(look(&world, ray, 10, 100), world.sky.light(ray), 1e-9);
}

#[test]
fn a_glass_ball_shows_the_world_upside_down() {
    let ball = ball(Vec3::new(0.0, 0.0, -2.0), 1.0, Material::glass(1.5));
    let world = World::new(vec![ball]);
    let above = look(&world, towards(0.0, 0.25, -1.0), 50, 20_000);
    let below = look(&world, towards(0.0, -0.25, -1.0), 50, 20_000);
    // Red falls from 1 at the bottom of the sky to 0.5 at the top. The upper
    // half of the ball shows the lower sky, so it has more than the horizon.
    assert!(above.x > 0.76 && below.x < 0.74, "{above:?} {below:?}");
}

#[test]
fn light_loses_a_share_at_every_bounce() {
    // Between two mirrors that face each other a ray never gets out.
    let world = in_even_light(vec![
        ball(Vec3::new(0.0, 0.0, -2.0), 1.0, MIRROR),
        ball(Vec3::new(0.0, 0.0, 2.0), 1.0, MIRROR),
    ]);
    let ray = towards(0.0, 0.0, -1.0);
    assert_eq!(look(&world, ray, 1000, 1), Color::ZERO);

    // Off the first mirror, into the sky.
    let ray = towards(0.4, 0.0, -1.0);
    assert_close(look(&world, ray, 1000, 1), ORANGE, 1e-12);
}

#[test]
fn a_ray_may_bounce_as_often_as_allowed() {
    let world = in_even_light(vec![ball(Vec3::new(0.0, 0.0, -2.0), 1.0, MIRROR)]);
    let ray = towards(0.0, 0.0, -1.0);
    assert_eq!(look(&world, ray, 0, 1), Color::ZERO);
    assert_eq!(look(&world, ray, 1, 1), ORANGE);
    let past = towards(0.0, 1.0, 0.0);
    assert_eq!(look(&world, past, 0, 1), WHITE);
}

#[test]
fn a_ball_casts_a_shadow_on_the_ground() {
    let matt = Material::matt(WHITE * 0.5);
    let ground = ball(Vec3::new(0.0, -1001.0, -5.0), 1000.0, matt.clone());
    let ball = ball(Vec3::new(0.0, 0.0, -5.0), 1.0, matt);
    // Right beside the place where the ball touches the ground.
    let ray = Ray::new(Vec3::ZERO, Vec3::new(0.3, -1.0, -4.5));
    let open = look(&in_even_light(vec![ground.clone()]), ray, 50, 5_000);
    let shaded = look(&in_even_light(vec![ground, ball]), ray, 50, 5_000);
    assert_close(open, WHITE * 0.5, 1e-9);
    assert!(shaded.x < 0.4, "{shaded:?}");
}

#[test]
fn what_is_right_and_up_in_the_scene_is_right_and_up_in_the_picture() {
    let world = World::new(vec![ball(
        Vec3::new(1.0, 0.5, -2.0),
        0.3,
        Material::matt(ORANGE),
    )]);
    let camera = camera(60.0, 16.0 / 9.0);
    let image = render(&world, &camera, &SMALL);
    let empty = render(&World::default(), &camera, &SMALL);
    let mut changed = Vec::new();
    for y in 0..9 {
        for x in 0..16 {
            if image.pixel(x, y) != empty.pixel(x, y) {
                changed.push((x, y));
            }
        }
    }
    assert!(!changed.is_empty());
    assert!(changed.iter().all(|&(x, y)| x > 8 && y < 4), "{changed:?}");
}

#[test]
fn a_pixel_is_the_average_over_its_whole_area() {
    // Every pixel of this tiny picture holds part of the sphere's edge.
    let (world, camera) = (one_sphere(), camera(80.0, 1.0));
    let settings = Settings {
        width: 2,
        height: 2,
        samples: 20_000,
        bounces: 10,
        seed: 5,
        threads: 1,
    };
    let image = render(&world, &camera, &settings);
    for (x, y) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        // The same area, divided into a fine regular grid.
        let n = 300;
        let mut sum = Color::ZERO;
        for i in 0..n * n {
            let u = (x as f64 + (0.5 + (i % n) as f64) / n as f64) / 2.0;
            let v = (y as f64 + (0.5 + (i / n) as f64) / n as f64) / 2.0;
            sum += trace(
                &world,
                camera.ray(u, v, &mut Rng::new(0)),
                10,
                &mut Rng::new(0),
            );
        }
        assert_close(image.pixel(x, y), sum / (n * n) as f64, 0.01);
    }
}

#[test]
fn more_samples_bring_less_noise() {
    let (world, camera) = (one_sphere(), camera(80.0, 16.0 / 9.0));
    let with = |samples, seed| {
        let settings = Settings {
            samples,
            seed,
            ..SMALL
        };
        render(&world, &camera, &settings)
    };
    let difference = |a: &Image, b: &Image| -> f64 {
        (0..9 * 16)
            .map(|i| (a.pixel(i % 16, i / 16) - b.pixel(i % 16, i / 16)).length())
            .sum()
    };
    let few = difference(&with(4, 1), &with(4, 2));
    let many = difference(&with(400, 1), &with(400, 2));
    // A hundred times the samples should bring a tenth of the noise.
    assert!(many < few / 5.0 && many > 0.0, "{few} {many}");
}

#[test]
fn the_same_seed_gives_the_same_picture() {
    let camera = camera(60.0, 16.0 / 9.0);
    let first = render(&one_sphere(), &camera, &SMALL);
    let again = render(&one_sphere(), &camera, &SMALL);
    let other = render(&one_sphere(), &camera, &Settings { seed: 2, ..SMALL });
    assert_eq!(first, again);
    assert_ne!(first, other);
}

#[test]
fn a_pixel_does_not_depend_on_the_ones_before_it() {
    // So that later several threads can share the work.
    let camera = camera(60.0, 16.0 / 9.0);
    let image = render(&one_sphere(), &camera, &SMALL);
    for (x, y) in [(15, 8), (7, 4), (0, 0)] {
        assert_eq!(
            render_pixel(&one_sphere(), &camera, &SMALL, x, y),
            image.pixel(x, y)
        );
    }
}

#[test]
fn every_pixel_has_a_seed_of_its_own() {
    for (width, height) in [(16, 9), (9, 16)] {
        let settings = Settings {
            width,
            height,
            ..SMALL
        };
        let seeds: HashSet<u64> = (0..width * height)
            .map(|i| settings.pixel_seed(i % width, i / width))
            .collect();
        assert_eq!(seeds.len(), width * height);
    }
}

#[test]
fn neighbours_do_not_share_their_random_numbers() {
    // In an empty world, equal offsets would give equal steps from pixel to
    // pixel along the middle column.
    let settings = Settings {
        width: 1,
        height: 100,
        samples: 1,
        bounces: 10,
        seed: 1,
        threads: 1,
    };
    let image = render(&World::default(), &camera(1.0, 0.01), &settings);
    let step = |y| image.pixel(0, y + 1).x - image.pixel(0, y).x;
    let average = (image.pixel(0, 99).x - image.pixel(0, 0).x) / 99.0;
    let uneven = (0..99)
        .filter(|&y| (step(y) - average).abs() > average / 10.0)
        .count();
    assert!(uneven > 70, "{uneven}");
}

#[test]
#[should_panic(expected = "at least one sample")]
fn a_picture_needs_samples() {
    let settings = Settings {
        samples: 0,
        ..SMALL
    };
    render(&World::default(), &camera(60.0, 1.0), &settings);
}

#[test]
fn the_scene_with_all_shapes_shows_things_and_sky() {
    let (world, camera) = shapes();
    let image = render(&world, &camera, &SMALL);
    let empty = render(&World::default(), &camera, &SMALL);
    assert_eq!(image.pixel(0, 0), empty.pixel(0, 0));
    assert_ne!(image.pixel(8, 4), empty.pixel(8, 4));
    assert_ne!(image.pixel(8, 8), empty.pixel(8, 8));
}

#[test]
fn in_even_light_every_solid_shows_its_colour_and_glass_none() {
    let turned = Block::new(Vec3::new(0.0, 0.0, -3.0), Vec3::new(1.0, 1.5, 0.8))
        .turned(Vec3::new(1.0, 2.0, 0.5), 35.0);
    let cone = Cone::new(
        Vec3::new(0.2, -0.9, -3.0),
        Vec3::new(-0.1, 0.9, -2.6),
        0.8,
        0.2,
    );
    for (material, expected) in [
        (Material::matt(ORANGE), ORANGE),
        (Material::glass(1.5), WHITE),
    ] {
        for solid in [
            Object::new(turned, material.clone()),
            Object::new(cone, material),
        ] {
            let world = in_even_light(vec![solid]);
            for x in [-0.08, 0.0, 0.1] {
                // Light can go round and round in a glass block for long.
                let color = look(&world, towards(x, 0.03, -1.0), 2_000, 5_000);
                assert_close(color, expected, 1e-3);
            }
        }
    }
}

#[test]
fn pictures_with_different_seeds_share_no_random_numbers() {
    let mut seen = HashSet::new();
    for seed in 0..20 {
        let settings = Settings { seed, ..SMALL };
        for y in 0..settings.height {
            for x in 0..settings.width {
                assert!(seen.insert(settings.pixel_seed(x, y)), "{seed} {x} {y}");
            }
        }
    }
}

#[test]
fn the_number_of_threads_does_not_change_the_picture() {
    let (world, camera) = shapes();
    let picture = |threads| render(&world, &camera, &Settings { threads, ..SMALL });
    let expected = picture(1);
    for threads in [2, 5, 100] {
        assert_eq!(picture(threads), expected);
    }
}
