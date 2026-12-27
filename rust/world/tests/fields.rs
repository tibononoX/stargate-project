//! How much of its open ground a world's fields of flowers take (world/rules/fields.wgsl; docs/plant-maker-plan/27), asked of the rule alone: no world is made.
use base::bytemuck::Zeroable;
use base::num::V3;
use world::fields::one::State;
use world::given::{Frame, World_};
use world::numbers::fields::{laid, rich};

/// The share of the ground well in a field, over some 30 km each way.
fn share(w: &World_, ground: i32) -> f64 {
    let frame = Box::new(Frame::zeroed());
    let mut rule = State::new(&frame, w);
    let places = || (0..300).flat_map(|i| (0..300).map(move |j| V3::new(97.0 * i as f32, 0.0, 97.0 * j as f32)));
    places().filter(|q| rule.fieldAt_(*q, ground) > 0.5).count() as f64 / places().count() as f64
}

/// From hardly any of it to about a sixth, more on a richer world; fewer in a desert; none on other ground, in today's game, nor where no small plant grows.
#[test]
fn some_worlds_have_few_fields_and_some_many() {
    let mut w = Box::new(World_::zeroed());
    laid(&mut w, 3000);
    assert_eq!(share(&w, 0), 0.0);
    w.herbMany_ = 1.0;
    let mut seeds: Vec<u32> = (0..400).collect();
    seeds.sort_by(|a, b| rich(*a).total_cmp(&rich(*b)));
    let told: Vec<[f64; 2]> = [0, 200, 399]
        .iter()
        .map(|k| {
            laid(&mut w, seeds[*k]);
            assert_eq!(share(&w, -1), 0.0);
            [share(&w, 0), share(&w, 3)]
        })
        .collect();
    println!("the fewest, the middle one, the most; open ground, desert: {told:.3?}");
    assert!((0.001..0.02).contains(&told[0][0]) && (0.01..0.06).contains(&told[1][0]) && (0.08..0.2).contains(&told[2][0]));
    assert!(told.iter().all(|[open, desert]| desert < open));
}
