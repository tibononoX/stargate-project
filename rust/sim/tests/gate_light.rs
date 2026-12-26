//! The Stargate's own light on what stands round it: of its sources' colours, in step with what is seen, flickering a little at its calm.
#![allow(clippy::unwrap_used)]
use forms::gate::told::Footing;
use sim::gate_light::{
    DEFAULT_GLOW_COLOR, Glow, Lit, block, light_at, shines,
};
use sim::gate_light::seen::{BESIDE_IT, PATCHES, Seen, flicker, seen};
use sim::vortex::behind::Vortex;
use sim::vortex::{Kind, Passage};

fn told(kind: Kind, ms: f64) -> (Seen, sim::gate_light::Block) {
    told_at(kind, ms, 0.0)
}
fn told_at(kind: Kind, ms: f64, clock: f64) -> (Seen, sim::gate_light::Block) {
    let (passage, vortex) = (Passage { kind, at: 0.0 }, Vortex { at: 0.0, clear: true });
    let lit = Lit { lit: 7, lock: true, horizon: true, vortex: (kind == Kind::Opening).then_some(vortex), ms, footing: Footing::Buried, glow: Some(Glow { color: DEFAULT_GLOW_COLOR, level: 1.0 }) };
    let seen = seen(&passage, ms);
    (seen, block(&lit, 1.0, &[]).as_seen(&seen, clock))
}
fn bright(c: [f64; 3]) -> f64 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

/// Its light is of the colours of what gives it (the owner, 2026-12-25): its calm water's blue, white while its disc is, the chevrons' orange.
#[test]
fn its_light_is_of_its_sources_colours() {
    let calm = told(Kind::Opening, 60_000.0).1;
    assert!(calm.gate_disc[2] > 10.0 * calm.gate_disc[0] && calm.gate_disc[2] > 4.0 * calm.gate_disc[1], "blue: {:?}", calm.gate_disc);
    assert!(calm.gate_chevrons[0] > 2.5 * calm.gate_chevrons[1] && calm.gate_chevrons[1] > 5.0 * calm.gate_chevrons[2], "orange: {:?}", calm.gate_chevrons);
    for (kind, ms) in [(Kind::Opening, 1500.0), (Kind::Closing, 2150.0)] {
        let white = told(kind, ms).1.gate_disc;
        assert!(white[2] < 1.3 * white[0], "white: {white:?}");
    }
}

/// What it casts goes with what is seen of it as it opens and shuts (the owner, 2026-12-25): none before its water is there, strongest as that is; no jump from one frame to
/// the next; none once it is gone.
#[test]
fn its_light_is_in_step_with_what_is_seen() {
    let there = |ms: f64, kind: Kind| {
        let (seen, b) = told(kind, ms);
        // (From far before it: nearer, the kawoosh lights the more for coming closer. None of it is in the ground, as the foot of the disc is.)
        let cast = bright(light_at(&b, [0.0, 3.0, 45.0], [0.0, 0.0, -1.0]).0);
        (seen.water + seen.plume, cast)
    };
    let calm = there(60_000.0, Kind::Opening).1;
    for (kind, long) in [(Kind::Opening, 8000.0), (Kind::Closing, 2920.0)] {
        let mut was = None::<f64>;
        for ms in (0..(long / 16.0) as u32).map(|k| f64::from(k) * 16.0) {
            let (seen, cast) = there(ms, kind);
            let cast = cast / calm;
            assert!((cast - seen).abs() <= 0.25 * seen + 1e-9, "{kind:?}, {ms} ms: seen {seen:.2}, cast {cast:.2}, of its calm water's");
            assert!(was.is_none_or(|w| (cast - w).abs() < 0.8), "{kind:?}, {ms} ms: {was:?}, then {cast}");
            was = Some(cast);
        }
    }
    assert!(there(540.0, Kind::Opening).1 == 0.0 && there(2900.0, Kind::Closing).1 < 1e-9, "none before it, none after");
}

/// Its calm water's light flickers a little (the owner, 2026-12-25), all of it by less than a tenth from its least to its most (docs/LOOK_RULES.md: nothing makes the whole
/// view flicker), in patches by more; its disc all white does not; and its clock comes round with no jump.
#[test]
fn its_calm_light_flickers_a_little() {
    let all: Vec<f64> = (0..60_000).map(|k| flicker(f64::from(k) * 0.01)).collect();
    let [least, most] = [all.iter().copied().fold(f64::MAX, f64::min), all.iter().copied().fold(0.0, f64::max)];
    assert!(most - least > 0.04 && most - least < 0.1 * least, "{least} to {most}");
    assert!((all.iter().sum::<f64>() / all.len() as f64 - 1.0).abs() < 1e-3);
    assert!((flicker(599.999) - flicker(600.001)).abs() < 1e-3);
    let two = |kind: Kind, ms: f64| [1.0, 1.3].map(|clock| told_at(kind, ms, clock).1);
    let calm = two(Kind::Opening, 60_000.0);
    assert!(calm[0].gate_disc != calm[1].gate_disc && (f64::from(calm[0].gate_on[1]) - PATCHES).abs() < 1e-6, "calm, it flickers");
    let white = two(Kind::Closing, 2000.0);
    assert!(white[0].gate_disc == white[1].gate_disc && white[0].gate_on[1] == 0.0, "white, it is steady");
}

/// By an open gate its chevrons light what is beside them alone; before it opens, as far as their light shows.
#[test]
fn its_chevrons_are_drowned_by_the_open_gates_light() {
    let far = |ms: f64| {
        let mut b = told(Kind::Opening, ms).1;
        b.gate_chevrons[..3].iter_mut().for_each(|c| *c *= 100.0);
        b.as_far_as_it_shows().1.iter().map(|l| l.far).fold(0.0, f64::max)
    };
    assert!(far(0.0) > 4.0 * BESIDE_IT, "as far as their light shows: {}", far(0.0));
    assert!((far(60_000.0) - BESIDE_IT).abs() < 1e-6, "beside them: {}", far(60_000.0));
}

#[test]
fn what_shines() {
    let (none, keys, dome) = ([0.0; 9], [0.0f32; 8], [0.0f32; 4]);
    assert!(!shines(None, 0.0, &none, &keys, &dome));
    assert!(shines(None, 0.0, &[0.0, 0.0, 0.2, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], &keys, &dome));
    // (A key's lights are its first two numbers; held down or the keyboard on it shines nothing.)
    assert!(shines(None, 0.0, &none, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0], &dome));
    assert!(!shines(None, 0.0, &none, &[0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 1.0], &dome));
    assert!(shines(None, 0.0, &none, &keys, &[0.0, 1.0, 0.0, 0.0]));
    assert!(!shines(None, 0.0, &none, &keys, &[0.0, 0.0, 1.0, 1.0]));
}
