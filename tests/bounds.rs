use ray_tracer::bounds::{Bounds, Line};
use ray_tracer::ray::Ray;
use ray_tracer::vec3::Vec3;

const INF: f64 = f64::INFINITY;

const fn v(x: f64, y: f64, z: f64) -> Vec3 {
    Vec3::new(x, y, z)
}

const BOX: Bounds = Bounds {
    low: v(1.0, -2.0, -7.0),
    high: v(3.0, 1.0, -3.0),
};

fn meets(origin: Vec3, direction: Vec3, t_min: f64, t_max: f64) -> bool {
    BOX.meets(&Line::new(Ray::new(origin, direction)), t_min, t_max)
}

#[test]
fn a_box_reaches_around_points_and_other_boxes() {
    let points = [v(1.0, 1.0, -5.0), v(3.0, -2.0, -3.0), v(2.0, 0.0, -7.0)];
    assert_eq!(Bounds::around(points), BOX);
    assert_eq!(BOX.join(Bounds::EMPTY), BOX);
    let other = Bounds::reaching(v(0.0, 0.0, 0.0), v(2.0, 1.0, 0.5));
    let both = Bounds {
        low: v(-2.0, -2.0, -7.0),
        high: v(3.0, 1.0, 0.5),
    };
    assert_eq!(BOX.join(other), both);
    assert_eq!(other.join(BOX), both);
}

#[test]
fn a_box_knows_its_middle_and_its_surface() {
    assert_eq!(BOX.center(), v(2.0, -0.5, -5.0));
    // Its sides are 2, 3 and 4 long.
    assert_eq!(BOX.half_surface(), 6.0 + 12.0 + 8.0);
}

#[test]
fn a_ray_meets_a_box_only_within_the_range() {
    let (origin, direction) = (v(2.0, 0.0, 1.0), v(0.0, 0.0, -2.0));
    // It is inside from 2 to 4.
    for (t_min, t_max, expected) in [
        (0.0, INF, true),
        (0.0, 1.9, false),
        (0.0, 2.0, true),
        (3.0, 3.5, true),
        (4.0, INF, true),
        (4.1, INF, false),
        (-INF, 1.0, false),
    ] {
        assert_eq!(meets(origin, direction, t_min, t_max), expected);
    }
    assert!(!meets(origin, -direction, 0.0, INF));
    assert!(meets(origin, -direction, -INF, INF));
}

#[test]
fn a_ray_beside_a_box_misses_it() {
    for (x, y, expected) in [
        (1.1, 0.9, true),
        (2.9, -1.9, true),
        (0.9, 0.0, false),
        (3.1, 0.0, false),
        (2.0, 1.1, false),
        (2.0, -2.1, false),
        // Along a side.
        (1.0, 0.0, false),
        (2.0, 1.0, false),
    ] {
        let found = meets(v(x, y, 0.0), v(0.0, 0.0, -1.0), 0.0, INF);
        assert_eq!(found, expected, "{x} {y}");
    }
    // Slanted: over the front edge at x = 3, z = -3, or into the box.
    assert!(!meets(v(5.0, 0.0, -0.9), v(-1.0, 0.0, 0.1), 0.0, INF));
    assert!(meets(v(5.0, 0.0, -3.1), v(-1.0, 0.0, 0.0), 0.0, INF));
    assert!(!meets(v(5.0, 0.0, -2.0), v(-1.0, 0.0, -0.4), 0.0, 2.0));
}

#[test]
fn the_margin_is_small_but_much_more_than_rounding() {
    let boxes = [
        BOX,
        // Far to one side, with no thickness, or both.
        Bounds::reaching(v(1e4, 0.0, 0.0), v(1.0, 1.0, 1.0)),
        Bounds::reaching(v(0.0, -1e4, 0.0), v(1.0, 1.0, 1.0)),
        Bounds::reaching(v(0.0, 0.0, -1e4), v(1.0, 1.0, 1.0)),
        Bounds::reaching(v(0.0, 0.0, 0.0), v(5.0, 0.0, 0.0)),
        Bounds::reaching(v(0.0, 0.0, 0.0), v(0.0, 5.0, 0.0)),
        Bounds::reaching(v(0.0, 0.0, 0.0), v(0.0, 0.0, 5.0)),
        Bounds::reaching(v(700.0, 0.0, 0.0), v(0.0, 0.0, 0.0)),
    ];
    for bounds in boxes {
        let numbers = |place: Vec3| [place.x, place.y, place.z];
        let largest = numbers(bounds.low)
            .into_iter()
            .chain(numbers(bounds.high))
            .fold(0.0, |largest: f64, number| largest.max(number.abs()));
        let wide = bounds.with_margin();
        for room in numbers(bounds.low - wide.low)
            .into_iter()
            .chain(numbers(wide.high - bounds.high))
        {
            assert!(room > 0.9e-9 * largest, "{bounds:?} {room}");
            assert!(room < 5e-9 * largest, "{bounds:?} {room}");
        }
    }
}

#[test]
fn a_ray_knows_along_which_axes_it_climbs() {
    let line = Line::new(Ray::new(Vec3::ZERO, v(5.0, -5.0, 0.2)));
    assert_eq!([0, 1, 2].map(|axis| line.climbs(axis)), [true, false, true]);
}
