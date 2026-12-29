//! What of a ship's model its inside seen from above is drawn of (`draw::cutaway`): its hull as it flies, its rooms, the door between them and its hatch where they are now. By its model alone:
//! whatever ship it is, its leaves, its ramp and what of it moves (`forms::teltak::moves`) say themselves what they are.
use draw::cutaway::What;
use forms::jumper::hull::{Jumper, leaf_at};
use forms::jumper::ramp::ramp_at;
use forms::jumper::told::placed::{matrix, moved};
use forms::jumper::told::{Look, Part};
use forms::teltak::moves::{Moves, place_of};

/// Each part of it, what it is and where.
pub fn parts(ship: &Jumper, look: &Look, each: &mut dyn FnMut(Part, What, [f32; 16])) {
    let here = moved([0.0; 3]);
    each(Part::Outside, What::Hull, here);
    for (part, mesh) in [(Part::Fore, &ship.fore), (Part::Aft, &ship.aft)] {
        if !mesh.is_empty() {
            each(part, What::Rooms, here);
        }
    }
    for (k, leaf) in ship.leaves.iter().enumerate() {
        each(Part::Leaf(k), What::Door, moved(leaf_at(leaf.side, look.door)));
    }
    if !ship.ramp.is_empty() {
        each(Part::Ramp, What::Hatch, turned(look.turn));
    }
    for (k, m) in ship.moved.iter().enumerate() {
        let what = match m.what {
            // (Its wings out, as it is known by, landed or not.)
            Moves::Wing(_) | Moves::WingFore(_) | Moves::Panel(_) => {
                each(Part::Moved(k), What::Hull, matrix(&place_of(m.what, [1.0, 0.0, 0.0, 0.0, 0.0])));
                continue;
            }
            Moves::Door(_) => What::Door,
            Moves::Hood => What::Rooms,
            Moves::Frame | Moves::Sleeve | Moves::Leaf(_) => What::Hatch,
            Moves::Tongue(_) | Moves::Skid(_) | Moves::Keel => continue,
        };
        each(Part::Moved(k), what, matrix(&place_of(m.what, [look.pods, look.gear, look.door, look.weapons, look.hood])));
    }
}
/// The ramp turned so far down about its hinge.
fn turned(turn: f64) -> [f32; 16] {
    let from = ramp_at([0.0; 3], turn);
    let way = |v: [f64; 3]| {
        let to = ramp_at(v, turn);
        [0, 1, 2].map(|k| (to[k] - from[k]) as f32)
    };
    let ([a, b, c], at) = ([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(way), from.map(|v| v as f32));
    [a[0], a[1], a[2], 0.0, b[0], b[1], b[2], 0.0, c[0], c[1], c[2], 0.0, at[0], at[1], at[2], 1.0]
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::craft::ALL;

    /// Each ship has a hull, rooms, a door between them and a hatch, no more parts than the card is told; its door and its hatch are elsewhere once open.
    #[test]
    fn each_ship_has_its_rooms_its_door_and_its_hatch() {
        for craft in ALL {
            let ship = (craft.spec().model)(3);
            let look = Look { lift: 0.0, power: [0.0; 2], panels: None, dials: None, groups: None, drive: 0.0, turn: 0.0, pods: 1.0, door: 0.0, head: 0.0, weapons: 0.0, gear: 1.0, hood: 0.0, low: 0.0 };
            let all = |look: &Look| {
                let mut list = Vec::new();
                parts(&ship, look, &mut |part, what, at| list.push((part, what, at)));
                list
            };
            let (shut, open) = (all(&look), all(&Look { turn: 0.4, door: 1.0, weapons: 1.0, ..look }));
            assert!(shut.len() <= draw::cutaway::PARTS_MOST, "{craft:?}: {}", shut.len());
            for what in [What::Hull, What::Rooms, What::Door, What::Hatch] {
                assert!(shut.iter().any(|p| p.1 == what), "{craft:?} has no {what:?}");
                let moves = shut.iter().zip(&open).filter(|(a, _)| a.1 == what).any(|(a, b)| a.2 != b.2);
                assert_eq!(moves, matches!(what, What::Door | What::Hatch), "{craft:?}: its {what:?}");
            }
        }
    }
}
