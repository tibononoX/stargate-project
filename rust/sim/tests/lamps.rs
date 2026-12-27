//! The small lamps' boxes (`sim::lamps`): a place asks every lamp that reaches it and few more; a camp of thirty fires all light; none is cut off where it shows.
use sim::lamps::{Block, LEAST, Lamp, MOST, asked, block, light_at, reach};

/// Thirty fires in two rings before the gate, each so bright a metre off.
fn camp(bright: f64) -> Vec<Lamp> {
    (0..30)
        .map(|k| {
            let (ring, a) = (if k < 12 { 9.0 } else { 17.0 }, f64::from(k) * 2.39996);
            Lamp { at: [ring * a.cos(), 0.6, 14.0 + ring * a.sin()], light: [bright, 0.45 * bright, 0.12 * bright], far: f64::INFINITY, soft: 0.0 }
        })
        .collect()
}
fn places(b: &Block) -> impl Iterator<Item = [f64; 3]> {
    let [x, z, by] = [b.grid[0], b.grid[1], b.grid[2]].map(f64::from);
    (0..200).flat_map(move |i| (0..200).map(move |j| [x - 3.0 + f64::from(i) * 25.0 / 200.0 / by * 1.08, 0.0, z - 3.0 + f64::from(j) * 25.0 / 200.0 / by * 1.08]))
}

#[test]
fn a_place_asks_every_lamp_that_reaches_it() {
    let all = camp(0.3);
    let b = block(&all);
    assert_eq!(b.grid[3], 30.0, "thirty fires, all lit");
    let (mut some, mut asks) = (0, 0);
    for at in places(&b) {
        let (own, every) = (light_at(&b, at, [0.0, 1.0, 0.0], false), light_at(&b, at, [0.0, 1.0, 0.0], true));
        for c in 0..3 {
            assert!((own[c] - every[c]).abs() < 1e-9, "{at:?}: {own:?} by its box, {every:?} by all");
        }
        some += usize::from(every[0] > 0.0);
        asks += asked(&b, [at[0], at[2]]).len();
    }
    println!("{some} of 40000 places lit, {:.1} lamps asked of each, of 30", asks as f64 / some as f64);
    assert!(some > 10_000 && (asks as f64) < 0.7 * 30.0 * some as f64);
}

/// Against a lamp's light with no end to it: never as much as shows apart.
#[test]
fn where_a_lamp_s_light_ends_none_is_seen_to() {
    for bright in [0.002, 0.3, 40.0] {
        let b = block(&[Lamp { at: [0.0, 1.0, 0.0], light: [bright; 3], far: f64::INFINITY, soft: 0.0 }]);
        for k in 1..4000 {
            let d = f64::from(k) * 1.5 * reach([bright; 3]) / 4000.0;
            let at = [d, 1.0, 0.0];
            let without = bright * d / (d * d + 0.01).sqrt() / (d * d + 0.05);
            let ours = light_at(&b, at, [-1.0, 0.0, 0.0], false)[0];
            assert!((ours - without).abs() < 1.15 * LEAST, "{bright}, {d} m off: {ours}, {without} without end");
        }
    }
}

#[test]
fn a_lamp_that_shows_nothing_asks_for_nothing_and_no_more_than_there_is_room_for() {
    assert_eq!(block(&[]), Block::default());
    assert_eq!(block(&[Lamp { at: [1.0; 3], light: [0.5 * LEAST * 0.05; 3], far: f64::INFINITY, soft: 0.0 }]), Block::default(), "a chevron by day");
    let many = vec![Lamp { at: [2.0; 3], light: [1.0; 3], far: f64::INFINITY, soft: 0.0 }; 3 * MOST];
    assert_eq!(block(&many).grid[3], MOST as f32);
}
