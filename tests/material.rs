use ray_tracer::material::{Material, reflectance};
use ray_tracer::object::{Hit, Object};
use ray_tracer::ray::Ray;
use ray_tracer::rng::Rng;
use ray_tracer::shapes::Plane;
use ray_tracer::vec3::{Color, Vec3};
use std::sync::LazyLock;

const UP: Vec3 = Vec3::new(0.0, 1.0, 0.0);
const ORANGE: Color = Vec3::new(0.9, 0.5, 0.1);
const WHITE: Color = Vec3::new(1.0, 1.0, 1.0);

/// Something to be hit.
static FLOOR: LazyLock<Object> =
    LazyLock::new(|| Object::new(Plane::new(Vec3::ZERO, UP), Material::matt(ORANGE)));

/// A flat surface at the origin, met from above.
fn floor(front_face: bool) -> Hit<'static> {
    Hit {
        t: 1.0,
        point: Vec3::ZERO,
        normal: UP,
        front_face,
        object: &FLOOR,
    }
}

/// A ray that falls on the floor at this angle from straight down.
fn falling(degrees: f64) -> Ray {
    let direction = Vec3::new(degrees.to_radians().sin(), -degrees.to_radians().cos(), 0.0);
    Ray::new(-direction, direction)
}

fn assert_close(a: Vec3, b: Vec3) {
    assert!((a - b).length() < 1e-12, "{a:?} is not {b:?}");
}

/// Where many rays go, without those that end.
fn scattered(material: Material, ray: Ray, hit: &Hit) -> Vec<Vec3> {
    let mut rng = Rng::new(4);
    (0..100_000)
        .filter_map(|_| material.scatter(ray, hit, &mut rng))
        .map(|(_, ray)| ray.direction)
        .collect()
}

fn mean(values: impl ExactSizeIterator<Item = f64>) -> f64 {
    let count = values.len() as f64;
    values.sum::<f64>() / count
}

#[test]
fn every_material_sends_rays_on_from_the_place_that_was_hit() {
    let hit = Hit {
        point: Vec3::new(1.0, 2.0, 3.0),
        ..floor(true)
    };
    for material in [
        Material::matt(ORANGE),
        Material::metal(ORANGE, 0.3),
        Material::glass(1.5),
    ] {
        let mut rng = Rng::new(1);
        for _ in 0..100 {
            let (_, ray) = material.scatter(falling(30.0), &hit, &mut rng).unwrap();
            assert_eq!(ray.origin, hit.point);
            assert!((ray.direction.length() - 1.0).abs() < 1e-12);
        }
    }
}

#[test]
fn matt_and_metal_colour_the_light_and_glass_does_not() {
    let color = |material: Material| {
        let mut rng = Rng::new(1);
        material
            .scatter(falling(30.0), &floor(true), &mut rng)
            .unwrap()
            .0
    };
    assert_eq!(color(Material::matt(ORANGE)), ORANGE);
    assert_eq!(color(Material::metal(ORANGE, 0.0)), ORANGE);
    assert_eq!(color(Material::glass(1.5)), WHITE);
}

#[test]
fn matt_scatters_by_the_cosine_law_wherever_the_ray_came_from() {
    for degrees in [0.0, 80.0] {
        let directions = scattered(Material::matt(ORANGE), falling(degrees), &floor(true));
        assert_eq!(directions.len(), 100_000);
        assert!(directions.iter().all(|d| d.y >= 0.0));
        // By Lambert's law the square of the cosine is spread evenly.
        let mut tenths = [0; 10];
        for d in &directions {
            tenths[(d.y * d.y * 10.0).min(9.0) as usize] += 1;
        }
        for count in tenths {
            assert!((9_600..10_400).contains(&count), "{tenths:?}");
        }
        assert!(mean(directions.iter().map(|d| d.x)).abs() < 0.01);
        assert!(mean(directions.iter().map(|d| d.z)).abs() < 0.01);
    }
}

#[test]
fn smooth_metal_is_a_mirror() {
    let ray = falling(35.0);
    let mirrored = Vec3::new(ray.direction.x, -ray.direction.y, 0.0);
    for direction in scattered(Material::metal(ORANGE, 0.0), ray, &floor(true)) {
        assert_close(direction, mirrored);
    }
}

#[test]
fn the_length_of_the_ray_makes_no_difference_to_the_materials() {
    let short = falling(35.0);
    let long = Ray::new(short.origin, short.direction * 8.0);
    for material in [Material::metal(ORANGE, 0.4), Material::glass(1.5)] {
        let go = |ray| {
            material
                .scatter(ray, &floor(true), &mut Rng::new(3))
                .unwrap()
                .1
        };
        assert_close(go(short).direction, go(long).direction);
    }
}

#[test]
fn rough_metal_spreads_around_the_mirrored_direction() {
    let ray = falling(20.0);
    let mirrored = Vec3::new(ray.direction.x, -ray.direction.y, 0.0);
    let spread = |roughness| {
        let directions = scattered(Material::metal(ORANGE, roughness), ray, &floor(true));
        assert_eq!(directions.len(), 100_000);
        // Never farther off than the roughness allows.
        let limit = (1.0 - roughness * roughness).sqrt() - 1e-9;
        assert!(directions.iter().all(|d| d.dot(mirrored) >= limit));
        mean(directions.iter().map(|d| d.dot(mirrored).min(1.0).acos()))
    };
    let (little, much) = (spread(0.1), spread(0.4));
    assert!(little > 0.05 && much > 3.5 * little, "{little} {much}");
}

#[test]
fn rough_metal_swallows_rays_that_would_go_into_it() {
    let directions = scattered(Material::metal(ORANGE, 0.5), falling(85.0), &floor(true));
    assert!((50_000..80_000).contains(&directions.len()));
    assert!(directions.iter().all(|d| d.y > 0.0));
}

#[test]
fn glass_bends_rays_by_the_law_of_snell() {
    // Into the glass and out of it again; the numbers are sin(30)/1.5 and
    // sin(30)*1.5.
    for (front_face, sine) in [(true, 1.0 / 3.0), (false, 0.75)] {
        let directions = scattered(Material::glass(1.5), falling(30.0), &floor(front_face));
        let through: Vec<_> = directions.iter().filter(|d| d.y < 0.0).collect();
        assert!(through.len() > 90_000);
        for &direction in through {
            let depth = (1.0f64 - sine * sine).sqrt();
            assert_close(direction, Vec3::new(sine, -depth, 0.0));
        }
    }
}

#[test]
fn glass_mirrors_as_many_rays_as_the_formula_says() {
    for degrees in [0.0, 60.0, 85.0] {
        let ray = falling(degrees);
        let mirrored = Vec3::new(ray.direction.x, -ray.direction.y, 0.0);
        let directions = scattered(Material::glass(1.5), ray, &floor(true));
        assert_eq!(directions.len(), 100_000);
        let up: Vec<_> = directions.iter().filter(|d| d.y > 0.0).collect();
        up.iter().for_each(|&&d| assert_close(d, mirrored));
        let share = up.len() as f64 / 100_000.0;
        let expected = reflectance(degrees.to_radians().cos(), 1.0 / 1.5);
        assert!((share - expected).abs() < 0.006, "{share} {expected}");
    }
}

#[test]
fn at_a_flat_angle_nothing_leaves_the_glass() {
    // From 41.8 degrees on, for glass with an index of 1.5.
    let leaving = |degrees| {
        scattered(Material::glass(1.5), falling(degrees), &floor(false))
            .iter()
            .filter(|d| d.y < 0.0)
            .count()
    };
    assert!(leaving(41.0) > 0);
    assert_eq!(leaving(42.5), 0);
}

#[test]
fn the_formula_for_mirrored_light_gives_the_known_values() {
    let close = |a: f64, b: f64| assert!((a - b).abs() < 1e-9, "{a} is not {b}");
    // Straight on: ((1.5 - 1) / (1.5 + 1))^2, the same both ways.
    close(reflectance(1.0, 1.0 / 1.5), 0.04);
    close(reflectance(1.0, 1.5), 0.04);
    // Along the surface everything is mirrored.
    close(reflectance(0.0, 1.0 / 1.5), 1.0);
    // At Brewster's angle one of the two halves of the light is not mirrored
    // at all, the other by ((n^2 - 1) / (n^2 + 1))^2.
    let brewster = 1.5f64.atan().cos();
    close(
        reflectance(brewster, 1.0 / 1.5),
        (1.25f64 / 3.25).powi(2) / 2.0,
    );
    // Beyond the angle of total reflection.
    close(reflectance(0.5, 1.5), 1.0);
    // No difference between inside and outside, nothing to mirror.
    close(reflectance(0.3, 1.0), 0.0);
}

#[test]
fn every_part_of_a_colour_is_checked() {
    for color in [
        Vec3::new(1.1, 0.5, 0.5),
        Vec3::new(0.5, 1.1, 0.5),
        Vec3::new(0.5, 0.5, 1.1),
        Vec3::new(0.5, 0.5, f64::NAN),
    ] {
        assert!(std::panic::catch_unwind(|| Material::matt(color)).is_err());
    }
}

#[test]
#[should_panic(expected = "between 0 and 1")]
fn metal_cannot_give_back_less_than_nothing() {
    Material::metal(Vec3::new(0.5, 0.5, -0.1), 0.0);
}

#[test]
#[should_panic(expected = "roughness")]
fn roughness_ends_at_one() {
    Material::metal(ORANGE, 1.5);
}

#[test]
#[should_panic(expected = "index")]
fn glass_needs_an_index_above_zero() {
    Material::glass(0.0);
}

/// Where the last light leaves the glass, it runs along the surface. Rounding
/// must not make it more than that.
#[test]
fn glass_sends_every_ray_somewhere() {
    let mut rng = Rng::new(3);
    for index in [1.0, 1.5] {
        for _ in 0..200_000 {
            let normal = rng.unit_vector();
            let along = normal.cross(rng.unit_vector()).unit();
            let sin = (1.0 - 1e-16 * 10.0_f64.powf(8.0 * rng.unit())) / index;
            let direction = along * sin - normal * (1.0 - sin * sin).sqrt();
            let ray = Ray::new(-direction, direction);
            let hit = Hit {
                normal,
                ..floor(false)
            };
            let scattered = Material::glass(index).scatter(ray, &hit, &mut rng);
            let length = scattered.unwrap().1.direction.length();
            assert!((length - 1.0).abs() < 1e-9, "{ray:?}");
        }
    }
}
