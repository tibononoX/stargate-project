//! A gate's ring of signs and its own point of origin.
#![allow(clippy::unwrap_used)]
use std::collections::HashSet;

use rules::origin::origin_of;
use rules::glyphs::RING_SLOTS;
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
    let drawn: Vec<String> = GATES.iter().map(|(address, _)| format!("{:?}", origin_of(address))).collect();
    for (k, (address, _)) in GATES.iter().enumerate() {
        assert!(!origin_of(address).is_empty(), "{address}: something is drawn");
        assert_eq!(format!("{:?}", origin_of(address)), drawn[k], "{address}: the same again");
        assert!(drawn.iter().enumerate().all(|(i, d)| i == k || *d != drawn[k]), "{address}: as no other");
    }
}
