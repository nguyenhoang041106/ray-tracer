use ray_tracer::ray::Ray;
use ray_tracer::vec3::Vec3;

const A: Vec3 = Vec3::new(1.0, 2.0, 3.0);
const B: Vec3 = Vec3::new(4.0, -5.0, 6.0);

#[test]
fn adds_each_component() {
    assert_eq!(A + B, Vec3::new(5.0, -3.0, 9.0));
}

#[test]
fn adds_in_place() {
    let mut sum = A;
    sum += B;
    assert_eq!(sum, Vec3::new(5.0, -3.0, 9.0));
}

#[test]
fn subtracts_each_component() {
    assert_eq!(A - B, Vec3::new(-3.0, 7.0, -3.0));
}

#[test]
fn negates_each_component() {
    assert_eq!(-B, Vec3::new(-4.0, 5.0, -6.0));
}

#[test]
fn multiplies_colours_component_by_component() {
    assert_eq!(A * B, Vec3::new(4.0, -10.0, 18.0));
}

#[test]
fn scales_from_either_side() {
    assert_eq!(A * 2.0, Vec3::new(2.0, 4.0, 6.0));
    assert_eq!(2.0 * A, Vec3::new(2.0, 4.0, 6.0));
}

#[test]
fn divides_by_a_number() {
    assert_eq!(B / 2.0, Vec3::new(2.0, -2.5, 3.0));
}

#[test]
fn dot_product() {
    assert_eq!(A.dot(B), 12.0);
}

#[test]
fn cross_product_follows_the_right_hand_rule() {
    let x = Vec3::new(1.0, 0.0, 0.0);
    let y = Vec3::new(0.0, 1.0, 0.0);
    assert_eq!(x.cross(y), Vec3::new(0.0, 0.0, 1.0));
    assert_eq!(A.cross(B), Vec3::new(27.0, 6.0, -13.0));
}

#[test]
fn cross_product_is_at_right_angles_to_both() {
    let c = A.cross(B);
    assert_eq!(c.dot(A), 0.0);
    assert_eq!(c.dot(B), 0.0);
}

#[test]
fn length_and_its_square() {
    let v = Vec3::new(2.0, 3.0, 6.0);
    assert_eq!(v.length_squared(), 49.0);
    assert_eq!(v.length(), 7.0);
}

#[test]
fn unit_keeps_the_direction_and_has_length_one() {
    assert_eq!(Vec3::new(0.0, 3.0, -4.0).unit(), Vec3::new(0.0, 0.6, -0.8));
}

#[test]
fn lerp_goes_from_the_first_to_the_second() {
    assert_eq!(A.lerp(B, 0.0), A);
    assert_eq!(A.lerp(B, 1.0), B);
    assert_eq!(A.lerp(B, 0.25), Vec3::new(1.75, 0.25, 3.75));
}

#[test]
fn a_ray_moves_along_its_direction() {
    let ray = Ray::new(A, Vec3::new(0.0, 0.0, -2.0));
    assert_eq!(ray.at(0.0), A);
    assert_eq!(ray.at(1.5), Vec3::new(1.0, 2.0, 0.0));
    assert_eq!(ray.at(-1.0), Vec3::new(1.0, 2.0, 5.0));
}

#[test]
fn a_reflection_turns_round_only_the_part_along_the_normal() {
    let up = Vec3::new(0.0, 1.0, 0.0);
    let falling = Vec3::new(3.0, -2.0, 1.0);
    assert_eq!(falling.reflect(up), Vec3::new(3.0, 2.0, 1.0));
    assert_eq!(falling.reflect(-up), Vec3::new(3.0, 2.0, 1.0));
}

#[test]
fn two_directions_across_another_are_at_right_angles() {
    for direction in [
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(0.5, -2.0, 0.3).unit(),
        Vec3::new(-3.0, 0.1, 0.2).unit(),
    ] {
        let (a, b) = direction.two_across();
        for (one, other, expected) in [
            (a, a, 1.0),
            (b, b, 1.0),
            (a, b, 0.0),
            (a, direction, 0.0),
            (b, direction, 0.0),
        ] {
            assert!((one.dot(other) - expected).abs() < 1e-15);
        }
    }
}
