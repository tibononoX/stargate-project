//! The jumper's places: each is sat in, two of them fly it.
#![allow(clippy::unwrap_used)]
use sim::craft::Craft;
use sim::seated::{pilot_of, places};

/// Every place sat in, but flown only from the cockpit's two front seats (today's `PILOTS`); one's eyes in each as over the pilot's hips,
/// turned as it faces: on a bench, across the cabin, over it.
#[test]
fn every_place_is_sat_in_and_two_fly() {
    let (all, craft) = (places(), Craft::Jumper);
    let pilot = || pilot_of(craft);
    let flown: Vec<usize> = (0..all.len()).filter(|&k| sim::seated::flies_from(craft, k)).collect();
    assert!(flown.len() == 2 && flown.contains(&pilot()) && flown.iter().all(|&k| k < 4 && all[k].way == [0.0, 1.0]), "{flown:?}");
    let pilots = craft.numbers().eyes;
    assert_eq!(sim::seated::eyes_of(craft, pilot()), pilots);
    let p = all[pilot()].hips;
    for (k, place) in all.iter().enumerate() {
        let e = sim::seated::eyes_of(craft, k);
        let ahead = (e[0] - place.hips[0]) * place.way[0] + (e[2] - place.hips[2]) * place.way[1];
        assert!((e[1] - place.hips[1] - (pilots[1] - p[1])).abs() < 1e-12 && (ahead - (pilots[2] - p[2])).abs() < 1e-12, "{k}: {e:?}");
    }
}
