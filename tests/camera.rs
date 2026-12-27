use ray_tracer::camera::Camera;
use ray_tracer::vec3::Vec3;

fn assert_close(a: Vec3, b: Vec3) {
    assert!((a - b).length() < 1e-12, "{a:?} is not {b:?}");
}

#[test]
fn the_middle_of_the_picture_is_straight_ahead() {
    let ray = Camera::new(90.0, 2.0).ray(0.5, 0.5);
    assert_eq!(ray.origin, Vec3::ZERO);
    assert_close(ray.direction, Vec3::new(0.0, 0.0, -1.0));
}

#[test]
fn the_corners_follow_the_angle_and_the_shape_of_the_picture() {
    // 90 degrees from bottom to top reach 1 up and 1 down at distance 1.
    let camera = Camera::new(90.0, 2.0);
    assert_close(camera.ray(0.0, 0.0).direction, Vec3::new(-2.0, 1.0, -1.0));
    assert_close(camera.ray(1.0, 0.0).direction, Vec3::new(2.0, 1.0, -1.0));
    assert_close(camera.ray(0.0, 1.0).direction, Vec3::new(-2.0, -1.0, -1.0));
    assert_close(camera.ray(1.0, 1.0).direction, Vec3::new(2.0, -1.0, -1.0));
}

#[test]
fn a_smaller_angle_sees_less() {
    let top = Camera::new(60.0, 1.0).ray(0.5, 0.0).direction;
    let angle = (top.y / -top.z).atan().to_degrees();
    assert!((angle - 30.0).abs() < 1e-12, "{angle}");
}
