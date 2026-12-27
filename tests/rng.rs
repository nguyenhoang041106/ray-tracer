use ray_tracer::rng::Rng;

#[test]
fn matches_the_published_splitmix64_numbers() {
    // The first outputs of the reference implementation for this seed.
    let mut rng = Rng::new(1234567);
    let first: Vec<u64> = (0..5).map(|_| rng.next_u64()).collect();
    assert_eq!(
        first,
        [
            6457827717110365317,
            3203168211198807973,
            9817491932198370423,
            4593380528125082431,
            16408922859458223821,
        ]
    );
}

#[test]
fn different_seeds_give_different_numbers() {
    assert_ne!(Rng::new(1).next_u64(), Rng::new(2).next_u64());
}

#[test]
fn unit_stays_from_zero_up_to_but_not_one() {
    let mut rng = Rng::new(7);
    for _ in 0..100_000 {
        let x = rng.unit();
        assert!((0.0..1.0).contains(&x), "{x}");
    }
}

#[test]
fn unit_is_spread_evenly() {
    let mut rng = Rng::new(7);
    let mut tenths = [0; 10];
    for _ in 0..100_000 {
        tenths[(rng.unit() * 10.0) as usize] += 1;
    }
    // About 95 is one standard deviation.
    for count in tenths {
        assert!((9_600..10_400).contains(&count), "{tenths:?}");
    }
}
