//! Where bushes that spread stand as thickets (world/rules/bushPlaces.wgsl; docs/plant-maker-plan/16), asked of the rule alone: no world is made.
use base::bytemuck::Zeroable;
use base::num::{V3, V4};
use world::bushPlaces::one::State;
use world::given::{Frame, World_};

/// How many of the big cells are drawn for a bush, and how many of those of a thicket (`BUSHY_`, `THICKETS_FULL_`).
const DRAWN: [f64; 2] = [0.1, 0.9];

/// As many on the whole as if they did not gather, however thick they stand and however much of them gathers; most of these in few places; and where no kind of a
/// world spreads there is no thicket, each cell as it was.
#[test]
fn bushes_that_spread_gather_and_are_as_many() {
    let (mut world, frame) = (Box::new(World_::zeroed()), Box::new(Frame::zeroed()));
    world.bushMany_ = 1.0;
    let places = || (0..400).flat_map(|i| (0..400).map(move |j| V3::new(3.7 * i as f32, 0.0, 3.7 * j as f32)));
    let mut none = State::new(&frame, &world);
    assert!(places().step_by(97).all(|q| none.thicketAt_(q).x == 0.0 && (none.thicketKept_(0.4, 0.0, q) - 0.4).abs() < 1e-6));
    world.bushKinds_[1] = V4::new(0.5, 0.5, 0.7, 0.8);
    let mut rule = State::new(&frame, &world);
    let n = places().count() as f64;
    let there = places().filter(|q| rule.thicketAt_(*q).x > 0.0).count() as f64 / n;
    println!("{there:.3} of the ground may have one");
    assert!((there - 0.18).abs() < 0.015, "{there}");
    for (kept, gathers) in [(0.1, 0.8), (0.4, 0.8), (0.9, 0.95), (0.4, 0.3)] {
        let (mut all, mut close) = (0.0, 0.0);
        for q in places() {
            let within = rule.thicketAt_(q).x > 0.0;
            let k = f64::from(rule.thicketKept_(kept, gathers, q));
            all += DRAWN[usize::from(within)] * k / n;
            close += if k == 1.0 { DRAWN[1] / n } else { 0.0 };
        }
        let [kept, gathers] = [kept, gathers].map(f64::from);
        println!("{kept} kept, {gathers} of them gathered: {:.3} of as many, {:.2} in thickets", all / (0.1 * kept), close / all);
        assert!((all / (0.1 * kept) - 1.0).abs() < 0.12 && (close / all - gathers).abs() < 0.1);
    }
}
