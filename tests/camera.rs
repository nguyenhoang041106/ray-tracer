use ray_tracer::camera::{Camera, View};
use ray_tracer::ray::Ray;
use ray_tracer::rng::Rng;
use ray_tracer::vec3::Vec3;

fn assert_close(a: Vec3, b: Vec3) {
    assert!((a - b).length() < 1e-12, "{a:?} is not {b:?}");
}

fn with_angle(vertical_fov: f64) -> View {
    View {
        vertical_fov,
        ..View::default()
    }
}

fn ray(camera: &Camera, u: f64, v: f64) -> Ray {
    camera.ray(u, v, &mut Rng::new(1))
}

/// From the side and above, tilted, with a lens.
fn tilted() -> View {
    View {
        from: Vec3::new(3.0, 2.0, 5.0),
        to: Vec3::new(1.0, 0.0, 4.0),
        up: Vec3::new(0.0, 1.0, 0.0),
        vertical_fov: 50.0,
        lens_radius: 0.3,
        focus_distance: 7.0,
    }
}

#[test]
fn at_first_it_stands_at_the_origin_and_looks_along_minus_z() {
    let ray = ray(&Camera::new(&with_angle(90.0), 2.0), 0.5, 0.5);
    assert_eq!(ray.origin, Vec3::ZERO);
    assert_close(ray.direction, Vec3::new(0.0, 0.0, -1.0));
}

#[test]
fn the_corners_follow_the_angle_and_the_shape_of_the_picture() {
    // 90 degrees from bottom to top reach 1 up and 1 down at distance 1.
    let camera = Camera::new(&with_angle(90.0), 2.0);
    let corner = |u, v| ray(&camera, u, v).direction;
    assert_close(corner(0.0, 0.0), Vec3::new(-2.0, 1.0, -1.0));
    assert_close(corner(1.0, 0.0), Vec3::new(2.0, 1.0, -1.0));
    assert_close(corner(0.0, 1.0), Vec3::new(-2.0, -1.0, -1.0));
    assert_close(corner(1.0, 1.0), Vec3::new(2.0, -1.0, -1.0));
}

#[test]
fn a_smaller_angle_sees_less() {
    let top = ray(&Camera::new(&with_angle(60.0), 1.0), 0.5, 0.0).direction;
    let angle = (top.y / -top.z).atan().to_degrees();
    assert!((angle - 30.0).abs() < 1e-12, "{angle}");
}

#[test]
fn it_looks_from_one_place_to_another() {
    let view = View {
        from: Vec3::new(5.0, 1.0, 2.0),
        to: Vec3::new(-1.0, 1.0, 2.0),
        ..with_angle(90.0)
    };
    let camera = Camera::new(&view, 1.0);
    let middle = ray(&camera, 0.5, 0.5);
    assert_eq!(middle.origin, view.from);
    assert_close(middle.direction, Vec3::new(-1.0, 0.0, 0.0));
    // Looking along -x with y up, -z is to the right.
    assert_close(ray(&camera, 1.0, 0.5).direction, Vec3::new(-1.0, 0.0, -1.0));
    assert_close(ray(&camera, 0.5, 0.0).direction, Vec3::new(-1.0, 1.0, 0.0));
}

#[test]
fn looking_down_keeps_the_picture_square_and_level() {
    let view = View {
        lens_radius: 0.0,
        ..tilted()
    };
    let camera = Camera::new(&view, 1.0);
    let ahead = ray(&camera, 0.5, 0.5).direction;
    let right = ray(&camera, 1.0, 0.5).direction - ahead;
    let up = ray(&camera, 0.5, 0.0).direction - ahead;
    assert_close(ahead, (view.to - view.from).unit());
    let half = 25f64.to_radians().tan();
    assert!((right.length() - half).abs() < 1e-12);
    assert!((up.length() - half).abs() < 1e-12);
    for (a, b) in [(ahead, right), (ahead, up), (right, up)] {
        assert!(a.dot(b).abs() < 1e-12);
    }
    // The horizon is level, and up in the picture is up in the scene.
    assert!(right.y.abs() < 1e-12 && up.y > 0.0);
    assert_close(right.cross(up).unit(), -ahead);
}

#[test]
fn the_up_direction_can_tilt_the_picture() {
    let view = View {
        up: Vec3::new(5.0, 0.0, 0.0),
        ..with_angle(90.0)
    };
    let top = ray(&Camera::new(&view, 1.0), 0.5, 0.0);
    assert_close(top.direction, Vec3::new(1.0, 0.0, -1.0));
}

#[test]
fn a_lens_keeps_what_is_in_focus_sharp() {
    // All rays for one place in the picture meet at the distance of focus.
    let view = tilted();
    let sharp = Camera::new(
        &View {
            lens_radius: 0.0,
            ..view
        },
        1.5,
    );
    let camera = Camera::new(&view, 1.5);
    let ahead = (view.to - view.from).unit();
    let mut rng = Rng::new(1);
    for (u, v) in [(0.5, 0.5), (0.1, 0.9), (1.0, 0.0)] {
        let meeting = ray(&sharp, u, v).at(7.0);
        assert!(((meeting - view.from).dot(ahead) - 7.0).abs() < 1e-12);
        for _ in 0..100 {
            let ray = camera.ray(u, v, &mut rng);
            assert_close(ray.at(7.0), meeting);
        }
    }
}

#[test]
fn rays_start_all_over_the_lens() {
    let view = tilted();
    let camera = Camera::new(&view, 1.5);
    let ahead = (view.to - view.from).unit();
    let level = ahead.cross(view.up).unit();
    let mut rng = Rng::new(1);
    let (mut farthest, mut sum, mut sideways) = (0.0f64, Vec3::ZERO, 0.0);
    for _ in 0..10_000 {
        let offset = camera.ray(0.3, 0.3, &mut rng).origin - view.from;
        assert!(offset.dot(ahead).abs() < 1e-12);
        farthest = farthest.max(offset.length());
        sum += offset;
        sideways += offset.dot(level).powi(2) / 10_000.0;
    }
    assert!((0.299..0.300_001).contains(&farthest), "{farthest}");
    assert!((sum / 10_000.0).length() < 0.005);
    // For a disc the average square along any line is a quarter of r^2.
    assert!((sideways - 0.0225).abs() < 0.001, "{sideways}");
}

#[test]
#[should_panic(expected = "two different places")]
fn it_must_look_somewhere() {
    let view = View {
        to: Vec3::ZERO,
        ..View::default()
    };
    Camera::new(&view, 1.0);
}

#[test]
#[should_panic(expected = "up")]
fn up_must_not_be_straight_ahead() {
    let view = View {
        up: Vec3::new(0.0, 0.0, 3.0),
        ..View::default()
    };
    Camera::new(&view, 1.0);
}

#[test]
fn angles_lenses_and_distances_are_checked() {
    let good = View::default();
    for bad in [
        with_angle(0.0),
        with_angle(180.0),
        View {
            lens_radius: -0.1,
            ..good
        },
        View {
            focus_distance: 0.0,
            ..good
        },
    ] {
        assert!(std::panic::catch_unwind(|| Camera::new(&bad, 1.0)).is_err());
    }
}
