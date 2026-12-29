//! The wind's voices (`blown.rs`), held to what they are made from: a pitch that rises with the wind, each its own colour, each as loud as the plain
//! hiss (`made::Leaves`), so that one is told from another by its voice alone.
use rules::environment::Season;
use sound::RATE;
use sound::beds::{BARE, Of, Patch, Water};
use sound::blown::{ALL, Blown, OF_COVERS, Through, nature, pitch};
use sound::covers::COVERS;
use sound::made::{Gen, Leaves};
use sound::render::{band, level, worst_click};

fn voice(t: Through, speed: f32, seconds: f32) -> Vec<f32> {
    // (Four sides, as a bed has: one alone may be between two gusts.)
    let mut sum = vec![0.0; (seconds * RATE) as usize];
    for side in 0..4 {
        let mut g = Blown::new(nature(t), 77 + side * 7919, speed, RATE);
        let mut out = [0.0; 128];
        for (k, o) in sum.iter_mut().enumerate() {
            if k % 128 == 0 {
                g.fill(&mut out, RATE);
            }
            *o += 0.5 * out[k % 128];
        }
    }
    sum
}
fn leaves(speed: f32, seconds: f32) -> Vec<f32> {
    let mut g = Gen::Leaves(Leaves::new(77, speed, RATE));
    let clips = sound::clips::Clips::default();
    let mut all = Vec::new();
    let mut out = [0.0; 128];
    while (all.len() as f32) < seconds * RATE {
        g.fill(&mut out, &clips, RATE);
        all.extend(out);
    }
    all
}
/// Where the middle of its sound is, Hz: as much below as above.
fn middle(x: &[f32]) -> f32 {
    let (mut lo, mut hi) = (60.0f32, 14000.0f32);
    let below = |hz: f32| band(x, 30.0, hz, RATE);
    let whole = below(16000.0);
    for _ in 0..12 {
        let mid = (lo * hi).sqrt();
        if below(mid) < whole - 3.0 { lo = mid } else { hi = mid }
    }
    (lo * hi).sqrt()
}

#[test]
fn each_is_as_loud_as_todays_leaves_and_has_no_click_nor_stop() {
    let mut off = Vec::new();
    for speed in [7.0f32, 12.0] {
        let today = level(&leaves(speed, 12.0));
        for t in ALL {
            // (Its great gusts are some ten seconds each: enough of them.)
            let x = voice(t, speed, 72.0);
            let l = level(&x);
            println!("{t:?} at {speed} m/s: {l:.1} dBFS (today's {today:.1}), its middle at {:.0} Hz, its worst step {:.0} dB", middle(&x), worst_click(&x));
            assert!(x.iter().all(|v| v.is_finite() && v.abs() < 4.0), "{t:?} at {speed} m/s");
            if (l - today).abs() > if speed == 7.0 { 1.5 } else { 5.0 } {
                off.push((t, speed, l - today));
            }
        }
    }
    assert!(off.is_empty(), "dB over today's: {off:.1?}");
}

#[test]
fn needles_sigh_higher_as_the_wind_rises_and_twigs_lower_than_they_do() {
    assert_eq!((pitch(5.0, 1.0), pitch(10.0, 5.0)), (1000.0, 400.0));
    let at = |t, v| middle(&voice(t, v, 10.0));
    let [low, high] = [at(Through::Needles, 4.0), at(Through::Needles, 12.0)];
    assert!(high > 1.6 * low, "needles at {low:.0} then {high:.0} Hz");
    // (A real pine in a strong wind is at some 1 kHz, not at three.)
    let [twigs, needles] = [at(Through::BareTwigs, 10.0), at(Through::Needles, 10.0)];
    assert!(twigs < 0.8 * needles, "twigs at {twigs:.0}, needles at {needles:.0} Hz");
    assert!(at(Through::Gully, 10.0) < at(Through::BareTwigs, 10.0));
}

#[test]
fn each_cover_s_wind_is_its_own_and_a_winter_wood_has_no_leaves() {
    let of = |name: &str| COVERS.iter().position(|c| c.name == name).and_then(|k| OF_COVERS[k]);
    for (cover, t) in [("taiga", Through::Needles), ("woods", Through::BroadLeaves), ("marsh", Through::Reeds), ("steppe", Through::StiffGrass), ("sand sea", Through::Sand)] {
        assert_eq!(of(cover), Some(t), "{cover}");
    }
    assert_eq!(of("ice"), None);
    // (What grows there gives it a voice of what grows; bare ground one of the ground.)
    for (c, t) in COVERS.iter().zip(OF_COVERS) {
        let ground = matches!(t, None | Some(Through::Sand | Through::Edges | Through::Gully));
        assert!(!ground || c.trees < 0.2, "{}: {t:?}, with trees {}", c.name, c.trees);
    }
    // (A beach's sand blows; its sea, of the same cover, does not.)
    let beach = COVERS.iter().position(|c| c.name == "beach").unwrap_or(0) as u8;
    let of = |water| sound::blown::at(&Patch { water, of: Of::Cover(beach), ..BARE }).map(|t| t.1);
    assert_eq!((of(Water::Dry), of(Water::Sea)), (Some(0.3), Some(0.0)));
    assert_eq!(Through::BroadLeaves.in_season(Some(Season::Winter)), Through::BareTwigs);
    assert_eq!(Through::Needles.in_season(Some(Season::Winter)), Through::Needles);
}

#[test]
fn a_calm_has_none_of_it() {
    for t in ALL {
        assert!(level(&voice(t, 0.2, 2.0)) < -70.0, "{t:?}");
    }
    assert!(level(&voice(Through::Sand, 2.0, 2.0)) < -60.0, "sand does not blow in a breeze");
}

/// How much its rustle over 3 kHz jumps in a tenth of a second or so, over its own mean, and when, s.
fn jumps(t: Through, seed: u32) -> (f32, f32) {
    const PART: usize = 480;
    let mut g = Blown::new(nature(t), seed, 7.0, RATE);
    let (mut out, mut all) = ([0.0; 128], Vec::new());
    while (all.len() as f32) < 40.0 * RATE {
        g.fill(&mut out, RATE);
        all.extend(out);
    }
    let mut high = sound::dsp::Biquad::new(sound::dsp::Kind::High, 3000.0, 0.7, RATE);
    let parts: Vec<f32> = all.chunks(PART).map(|c| (c.iter().map(|x| high.run(*x).powi(2)).sum::<f32>() / PART as f32).sqrt()).collect();
    let mean = |p: &[f32]| p.iter().sum::<f32>() / p.len() as f32;
    let (most, k) = parts.windows(28).enumerate().map(|(k, w)| ((mean(&w[16..]) - mean(&w[..12])).abs(), k)).fold((0.0, 0), |a, b| if b.0 > a.0 { b } else { a });
    (most / mean(&parts), (k + 14) as f32 * PART as f32 / RATE)
}
#[test]
fn sand_and_needles_swell_and_are_never_cut() {
    // (A slow one held still, then let go in a twentieth of a second, was heard as a hiss switched on and off.)
    for t in [Through::Sand, Through::Needles, Through::Reeds] {
        let all: Vec<_> = (1..6u32).map(|k| jumps(t, k * 101)).collect();
        println!("{t:?}: it jumps by so much of its mean, at so many s: {all:.2?}");
        // (The quickest swell there is, 1.2 a second, at a gust's height, a loud leaf in it: 1.5. Held and let go it was 2.7.)
        assert!(all.iter().all(|(most, _)| *most < 1.8), "{t:?}: {all:.2?}");
    }
}
