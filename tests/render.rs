use ray_tracer::camera::Camera;
use ray_tracer::image::Image;
use ray_tracer::ray::Ray;
use ray_tracer::render::{Settings, background, render, render_pixel, trace};
use ray_tracer::sample;
use ray_tracer::sphere::Sphere;
use ray_tracer::vec3::{Color, Vec3};
use ray_tracer::world::World;
use std::collections::HashSet;

const WHITE: Color = Vec3::new(1.0, 1.0, 1.0);
const BLUE: Color = Vec3::new(0.5, 0.7, 1.0);

const SMALL: Settings = Settings {
    width: 16,
    height: 9,
    samples: 4,
    seed: 1,
};

fn towards(x: f64, y: f64, z: f64) -> Ray {
    Ray::new(Vec3::ZERO, Vec3::new(x, y, z))
}

fn assert_close(a: Color, b: Color, tolerance: f64) {
    let d = a - b;
    let most = d.x.abs().max(d.y.abs()).max(d.z.abs());
    assert!(most <= tolerance, "{a:?} is not {b:?}");
}

fn one_sphere() -> World {
    World::new(vec![Sphere::new(Vec3::new(0.0, 0.0, -2.0), 1.0)])
}

#[test]
fn the_background_goes_from_white_below_to_blue_above() {
    assert_eq!(background(towards(0.0, -1.0, 0.0)), WHITE);
    assert_eq!(background(towards(0.0, 1.0, 0.0)), BLUE);
    assert_close(
        background(towards(0.0, 0.0, -1.0)),
        Vec3::new(0.75, 0.85, 1.0),
        1e-12,
    );
}

#[test]
fn the_background_does_not_depend_on_the_length_of_the_ray() {
    let short = background(towards(0.3, 0.4, -1.0));
    let long = background(towards(3.0, 4.0, -10.0));
    assert_close(short, long, 1e-12);
}

#[test]
fn a_ray_that_hits_nothing_sees_the_background() {
    let ray = towards(0.0, 1.0, -0.1);
    assert_eq!(trace(&one_sphere(), ray), background(ray));
}

#[test]
fn a_ray_that_hits_shows_the_normal_as_a_colour() {
    // The normal points straight back at the camera: x 0, y 0, z 1.
    let color = trace(&one_sphere(), towards(0.0, 0.0, -1.0));
    assert_eq!(color, Vec3::new(0.5, 0.5, 1.0));
}

#[test]
fn a_sphere_right_in_front_of_the_camera_is_seen() {
    let world = World::new(vec![Sphere::new(Vec3::new(0.0, 0.0, -0.11), 0.1)]);
    let color = trace(&world, towards(0.0, 0.0, -1.0));
    assert_close(color, Vec3::new(0.5, 0.5, 1.0), 1e-12);
}

#[test]
fn what_is_right_and_up_in_the_scene_is_right_and_up_in_the_picture() {
    let world = World::new(vec![Sphere::new(Vec3::new(1.0, 0.5, -2.0), 0.3)]);
    let camera = Camera::new(60.0, 16.0 / 9.0);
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
    let (world, camera) = (one_sphere(), Camera::new(80.0, 1.0));
    let settings = Settings {
        width: 2,
        height: 2,
        samples: 20_000,
        seed: 5,
    };
    let image = render(&world, &camera, &settings);
    for (x, y) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        // The same area, divided into a fine regular grid.
        let n = 300;
        let mut sum = Color::ZERO;
        for i in 0..n * n {
            let u = (x as f64 + (0.5 + (i % n) as f64) / n as f64) / 2.0;
            let v = (y as f64 + (0.5 + (i / n) as f64) / n as f64) / 2.0;
            sum += trace(&world, camera.ray(u, v));
        }
        assert_close(image.pixel(x, y), sum / (n * n) as f64, 0.01);
    }
}

#[test]
fn more_samples_bring_less_noise() {
    let (world, camera) = (one_sphere(), Camera::new(80.0, 16.0 / 9.0));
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
    let camera = Camera::new(60.0, 16.0 / 9.0);
    let first = render(&one_sphere(), &camera, &SMALL);
    let again = render(&one_sphere(), &camera, &SMALL);
    let other = render(&one_sphere(), &camera, &Settings { seed: 2, ..SMALL });
    assert_eq!(first, again);
    assert_ne!(first, other);
}

#[test]
fn a_pixel_does_not_depend_on_the_ones_before_it() {
    // So that later several threads can share the work.
    let camera = Camera::new(60.0, 16.0 / 9.0);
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
        seed: 1,
    };
    let image = render(&World::default(), &Camera::new(1.0, 0.01), &settings);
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
    render(&World::default(), &Camera::new(60.0, 1.0), &settings);
}

#[test]
fn the_sample_scene_shows_spheres_and_sky() {
    let camera = Camera::new(60.0, 16.0 / 9.0);
    let image = render(&sample::world(), &camera, &SMALL);
    let empty = render(&World::default(), &camera, &SMALL);
    assert_eq!(image.pixel(0, 0), empty.pixel(0, 0));
    assert_ne!(image.pixel(8, 4), empty.pixel(8, 4));
    assert_ne!(image.pixel(8, 8), empty.pixel(8, 8));
}
