//! How a dead star is shown to turn and to flash: never faster than an eye's comfort allows.
use rules::dead::{FLASH_SEEN, LEAN, beam, flash, looks_at, turns_in};
use rules::stars::{Star, StellarKind};
use rules::vec3::dot3;

/// The first of each kind among the gate worlds, with its world's seed.
fn some(kind: StellarKind, many: usize) -> Vec<(u32, Star)> {
    let of = |seed: u32| rules::system::star_system(&rules::environment::seeded_planet(seed), seed).stars.into_iter().find(|s| s.kind == kind).map(|s| (seed, s));
    (1..20_000).filter_map(of).take(many).collect()
}

/// A turn takes 2.4 to 9 seconds, the fastest pulsars the least, a magnetar as long as it truly does; a plain neutron star has no beams.
#[test]
fn each_turns_as_an_eye_can_bear() {
    let mut pulsars: Vec<[f64; 2]> = some(StellarKind::Pulsar, 30).iter().map(|(_, s)| [s.spin.expect("its spin"), turns_in(s).expect("its turn")]).collect();
    pulsars.sort_by(|a, b| a[0].total_cmp(&b[0]));
    assert!(pulsars.len() == 30 && pulsars.iter().all(|p| (2.4..=9.0).contains(&p[1])) && pulsars.is_sorted_by(|a, b| a[1] <= b[1]), "{pulsars:?}");
    assert!(pulsars[29][1] > 2.0 * pulsars[0][1], "all as fast: {pulsars:?}");
    for (_, s) in some(StellarKind::Magnetar, 5) {
        assert_eq!(turns_in(&s), s.spin.map(|t| t.clamp(2.4, 9.0)));
    }
    let plain = some(StellarKind::NeutronStar, 1);
    assert!(plain.iter().all(|(_, s)| turns_in(s).is_none()));
}

/// Its beam keeps its lean as it goes round, and comes back where it was; what it does to its light goes softly: by less than a twentieth in a sixtieth of a second.
#[test]
fn its_beam_sweeps_softly() {
    let axis = [0.12, -0.16, 0.979_795_897_113_271_2];
    let to = [0.6, 0.0, 0.8];
    let steps = (2.4 * 60.0) as usize;
    let mut was = looks_at(beam(axis, 0.0), to);
    for k in 1..=steps {
        let b = beam(axis, k as f64 / steps as f64);
        assert!((dot3(b, axis) - LEAN.cos()).abs() < 1e-9 && (dot3(b, b) - 1.0).abs() < 1e-9, "{b:?}");
        let now = looks_at(b, to);
        assert!((now - was).abs() < 0.05, "at {k} of {steps}: {was} to {now}");
        was = now;
    }
    assert!((was - looks_at(beam(axis, 0.0), to)).abs() < 1e-9);
}

/// A magnetar flashes once in a minute or two, each time softly, never two in ten seconds; no other star does.
#[test]
fn a_magnetar_flashes_now_and_then() {
    let (seed, star) = some(StellarKind::Magnetar, 1).pop().expect("a magnetar");
    let (from, beat) = (1.765e12, 1000.0 / 60.0);
    let (mut was, mut begun, mut last) = (0.0, 0, f64::NEG_INFINITY);
    for k in 0..(1800 * 60) {
        let now = from + f64::from(k) * beat;
        let its = flash(&star, seed, now);
        let bright = its.map_or(0.0, |f| f.now());
        assert!((0.0..=1.0).contains(&bright) && (bright - was).abs() < 0.05, "at {k}: {was} to {bright}");
        if its.is_some_and(|f| f.since < beat / 1000.0) {
            assert!(now - last > 10_000.0, "two within {} ms", now - last);
            (begun, last) = (begun + 1, now);
        }
        assert!(its.is_none_or(|f| f.since < FLASH_SEEN));
        was = bright;
    }
    assert!((15..36).contains(&begun), "{begun} in half an hour");
    let (seed, star) = some(StellarKind::Pulsar, 1).pop().expect("a pulsar");
    assert!((0..200).all(|k| flash(&star, seed, from + f64::from(k) * 1000.0).is_none()));
}
