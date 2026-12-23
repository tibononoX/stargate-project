//! The Audio Tuner (docs/ascended-editor-plan/10-the-audio-tuner.md): every cover of the game's at each named hour is heard by the game's own rule, one layer
//! alone among them, and what is drawn is where it is heard from.
use std::sync::Arc;

use ascended::sounds::Sounds;
use ascended::sounds::look::{LAYERS, Look};
use ascended::sounds::map::Seen;
use ascended::sounds::places::{JUMPER, TIMES, biome_of, hour_of, names, set};
use base::glam::Vec3;
use rules::environment::Biome;
use sound::clips::Clips;
use sound::ears::{Ears, HEADS};
use sound::layers::{Layer, Place};
use sound::loudness::Range;
use sound::made::{Gen, Leaves};
use sound::render::{Between, band, channel};
use sound::RATE;
use world::numbers::covers::COVERS;

/// Heard some seconds, with no device and no world.
fn heard(s: &mut Sounds, seconds: f64) {
    for _ in 0..(seconds * 20.0) as usize {
        s.beat(None, 0.05);
    }
}

#[test]
fn every_cover_is_heard_at_each_hour_as_the_game_would() {
    let mut s = Sounds::unplayed(Clips::default());
    for (k, name) in names().iter().enumerate() {
        for (t, (hour, _)) in TIMES.iter().enumerate() {
            s.look.placed(k);
            s.look.hour = hour_of(t, None);
            s.again();
            heard(&mut s, 4.0);
            assert!(s.settled(), "{name}, {hour}");
            let f = s.figures.unwrap_or_else(|| panic!("{name}: nothing"));
            assert_eq!(f.biome, biome_of(COVERS[k]), "{name}");
            assert!(f.lasting.is_finite() && f.lasting > 0.0 && f.wind > 0.0, "{name}, {hour}: {f:?}");
            let level = |l: Layer| s.levels[LAYERS.iter().position(|o| *o == l).unwrap_or(0)];
            // (The game tells the leaves by a biome's trees and grass, the water by its sea: here where the cover lies by it.)
            let (trees, grass) = desk::round::cover(f.biome);
            assert_eq!(level(Layer::Leaves) > 0.0, trees + grass > 0.0, "{name}: {}", s.said());
            assert_eq!(level(Layer::Water) > 0.0, s.look.shore, "{name}: {}", s.said());
        }
    }
}

/// How many of a layer call in a minute on a cover at one of the named hours.
fn calls(cover: usize, time: usize, layer: Layer) -> usize {
    let mut s = Sounds::unplayed(Clips::default());
    s.look.placed(cover);
    s.look.hour = hour_of(time, None);
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..600 {
        heard(&mut s, 0.1);
        seen.extend(s.marks.iter().filter(|m| m.told.layer == layer).map(|m| m.told.id));
    }
    seen.len()
}

#[test]
fn a_wood_wakes_at_dawn_and_nothing_calls_on_the_ice() {
    let (woods, ice) = (4, 0);
    let [dawn, noon] = [0, 1].map(|t| calls(woods, t, Layer::Birds));
    assert!(dawn > 10 && dawn > noon + 3, "{dawn} calls at dawn, {noon} at noon");
    assert_eq!(calls(ice, 0, Layer::Birds), 0);
}

#[test]
fn one_layer_alone_is_the_only_one_played() {
    let mut s = Sounds::unplayed(Clips::default());
    s.look = Look { gate: true, jumper: true, steps: true, brook: true, ..s.look };
    for alone in [None, Some(Layer::Water), Some(Layer::Jumper), Some(Layer::Steps)] {
        s.look.alone = alone;
        heard(&mut s, 2.0);
        assert!(s.marks.len() > 3);
        for m in s.marks.iter().filter(|m| m.since == 0.0) {
            assert_eq!(m.told.played, alone.is_none_or(|l| l == m.told.layer), "{alone:?}: {:?}", m.told);
        }
        assert!(alone.is_none_or(|l| s.marks.iter().any(|m| m.told.layer == l)), "{alone:?} is there");
    }
    // (Silenced, it goes on, unheard.)
    s.look.on = false;
    heard(&mut s, 0.1);
    assert!(s.said().contains("silenced") && s.hearing().is_some_and(|h| h.levels.whole == 0.0));
}

/// The jumper's place, the head turned so: where it is drawn on the map, how much louder it is in the left ear than in the right, dB (where a head shadows).
fn beside(turned: f64) -> (Vec3, f32, f32) {
    let mut b = Between::new(Ears::Headphones(HEADS[1]), Range::Normal, Arc::new(Clips::default()), RATE);
    let p = set(Biome::Rocky, (false, false, false), (1.0, 15.0), (None, 1), (turned, 0.0));
    let moment = p.moment(None, 0.0);
    b.hearing.world(&p.world);
    let mut stands = false;
    let pcm = b.render(3.0, |h, t| {
        h.beat(t, &p.listener, &p.land, &p.land, &moment, &p.spot);
        if !stands {
            stands = true;
            h.play("engine", Some([JUMPER[0], 1.2, -JUMPER[1]]), 0.0, Gen::Leaves(Leaves::new(3, 10.0, RATE)), true);
        }
    });
    let from = 2 * RATE as usize;
    let of = |c: usize| band(&channel(&pcm, 2, c)[from..], 2000.0, 8000.0, RATE);
    let told = b.hearing.told();
    let engine = told.iter().find(|t| t.row.name == "engine").unwrap_or_else(|| panic!("{told:?}"));
    let Place::At(at) = engine.place else { panic!("it is somewhere") };
    let seen = Seen { middle: egui::pos2(0.0, 0.0), radius: 100.0, reach: 100.0, turned };
    (at, seen.at(at).0.x, of(0) - of(1))
}

#[test]
fn what_is_heard_at_the_left_is_drawn_at_the_left() {
    // (It stands to the north-west: at the left of who looks north, at the right of who looks south-west.)
    let (at, x, left) = beside(0.0);
    assert!((at.x - JUMPER[0] as f32).abs() < 0.01 && (at.z - JUMPER[1] as f32).abs() < 0.01, "{at}");
    assert!(x < -10.0 && left > 4.0, "drawn {x:.0}, the left ear {left:.1} dB over the right");
    let (_, x, left) = beside(225.0);
    assert!(x > 10.0 && left < -4.0, "drawn {x:.0}, the left ear {left:.1} dB over the right");
}
