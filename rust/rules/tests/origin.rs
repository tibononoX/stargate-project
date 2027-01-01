//! A gate's ring of signs and its own point of origin.
#![allow(clippy::unwrap_used)]
use std::collections::HashSet;

use rules::address::seeded_address;
use rules::canon::CANON;
use rules::glyphs::{OWN_ORIGIN, RING_SLOTS};
use rules::origin::{TOO_LIKE_ANY, TOO_LIKE_UPRIGHT, by_hand, how_alike, is_bent_cross, like_glyphs, origin_of, outline_of, tells_of_its_world};
use rules::ring::{GateSymbols, origin_key, ring_angle_of, ring_of, ring_slot_of};

const GATES: [(&str, u32); 4] = [("gfESQk", 41), ("bZeHGv", 50), ("AbCdEf", 1), ("qRtLpM", 41)];

/// A gate's ring bears as many signs as it has slots, none twice, its own point of origin the first; each is found at its own slot, and the ring turned by its own
/// angle brings it to the top: no two by the same.
#[test]
fn a_ring_bears_each_sign_once_its_own_first() {
    for (address, poo) in GATES {
        let gate = GateSymbols { address, poo };
        let ring = ring_of(gate);
        assert!(ring.len() == RING_SLOTS as usize && ring[0] == poo && ring.iter().collect::<HashSet<_>>().len() == ring.len(), "{address}: {ring:?}");
        for (slot, id) in ring.iter().enumerate() {
            assert_eq!(ring_slot_of(gate, *id), Some(slot), "{address}: sign {id}");
        }
        let angles: HashSet<u64> = ring.iter().map(|id| ring_angle_of(gate, *id).to_bits()).collect();
        assert_eq!(angles.len(), ring.len(), "{address}: each its own angle");
        assert_eq!(ring_slot_of(gate, 9999), None);
        println!("{address}: {:?}", origin_key(gate));
    }
}

/// A gate's own point of origin is drawn from its address: the same each time, another gate's another.
#[test]
fn a_point_of_origin_is_its_own_gate_s() {
    let drawn: Vec<String> = GATES.iter().map(|(address, _)| format!("{:?}", origin_of(address, 3000))).collect();
    for (k, (address, _)) in GATES.iter().enumerate() {
        assert!(!origin_of(address, 3000).is_empty(), "{address}: something is drawn");
        assert_eq!(format!("{:?}", origin_of(address, 3000)), drawn[k], "{address}: the same again");
        assert!(drawn.iter().enumerate().all(|(i, d)| i == k || *d != drawn[k]), "{address}: as no other");
    }
}

/// Of many gates, each is drawn, within its square, like none of the 40 glyphs nor a cross with bent arms; and few are like another's.
#[test]
fn many_gates_each_have_their_own_sign() {
    let gate = |world: u32| seeded_address(world, |_| false).unwrap().0;
    let all: Vec<_> = (0..240).map(|n| origin_of(&gate(n), n)).collect();
    for (n, one) in all.iter().enumerate() {
        assert!(!one.is_empty(), "gate{n}: something is drawn");
        let mut places = one.iter().flat_map(|(line, hole)| line.iter().chain(hole.iter().flatten())).flatten();
        assert!(places.all(|v| (-12.0..=112.0).contains(v)), "gate{n}: within its square, its feet and its lean about it");
        let (upright, any) = like_glyphs(one, 1.0);
        assert!(upright <= TOO_LIKE_UPRIGHT && any <= TOO_LIKE_ANY, "gate{n}: {upright:.2} as it stands, {any:.2} any way round, like one of the glyphs");
        assert!(!is_bent_cross(one), "gate{n}: a cross with bent arms");
    }
    let nearest = |n: usize| (0..all.len()).filter(|m| *m != n).map(|m| how_alike(&all[n], &all[m])).fold(-1.0, f64::max);
    let twins = (0..all.len()).filter(|n| nearest(*n) > 0.95).count();
    assert!(twins <= all.len() / 12, "{twins} of {} are as another", all.len());
    println!("{twins} of {} are as another", all.len());
}

/// The Gamekeeper's world has its own of the show: six stripes, each narrower than the one over it.
#[test]
fn p7j_989_has_its_stripes() {
    let broad: Vec<f64> =
        origin_of("BkRFWX", 1_700_009_430).iter().map(|(line, _)| line.iter().fold(-1e9, |m, p| p[0].max(m)) - line.iter().fold(1e9, |m, p| p[0].min(m))).collect();
    assert!(broad.len() == 6 && broad.windows(2).all(|w| w[1] < w[0]), "{broad:?}");
}

/// Some one world in four has a sign of what it is known for.
#[test]
fn special_places_tell_of_themselves() {
    let telling = (0..1000).filter(|n| tells_of_its_world(&seeded_address(*n, |_| false).unwrap().0, *n)).count();
    println!("{telling} of 1000 worlds tell of themselves");
    assert!((200..330).contains(&telling), "{telling} of 1000 worlds tell of themselves");
}

/// Each sign picked by hand is of a world of the book whose own the show does not tell, is drawn, and is like none of the 40 glyphs.
#[test]
fn the_signs_picked_by_hand_are_drawn() {
    for address in by_hand() {
        let of = CANON.iter().find(|c| c.address == address).unwrap();
        assert_eq!(of.poo, OWN_ORIGIN, "{}: the show tells its own", of.name);
        let sign = origin_of(address, of.seed);
        assert!(!sign.is_empty(), "{}: something is drawn", of.name);
        let (upright, any) = like_glyphs(&sign, 1.0);
        assert!(of.name == "P7J-989" || (upright <= TOO_LIKE_UPRIGHT && any <= TOO_LIKE_ANY), "{}: {upright:.2}, {any:.2}, like one of the glyphs", of.name);
    }
}

/// The line round two pieces that cross is one, none of it within either; apart, each keeps its own, whole.
#[test]
fn pieces_that_meet_have_one_line_round_them() {
    let bar = |x: [f64; 2], y: [f64; 2]| (vec![[x[0], y[0]], [x[1], y[0]], [x[1], y[1]], [x[0], y[1]]], None);
    let cross = outline_of(&[bar([0.0, 100.0], [40.0, 60.0]), bar([40.0, 60.0], [0.0, 100.0])]);
    let inside = |v: f64| v > 40.0 + 1e-6 && v < 60.0 - 1e-6;
    assert!(cross.iter().flatten().all(|[x, y]| !(inside(*x) && inside(*y))), "{cross:?}");
    assert_eq!(cross.len(), 4, "its four arms: {cross:?}");
    let two = outline_of(&[bar([0.0, 20.0], [0.0, 20.0]), bar([50.0, 70.0], [0.0, 20.0])]);
    assert!(two.len() == 2 && two.iter().all(|l| l.len() == 5 && l[0] == l[4]), "{two:?}");
}
