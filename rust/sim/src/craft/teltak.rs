//! The Tel'tak's own (`craft::Spec`). It goes as the jumper does, heavier (the owner, 2026-12-27: "you can just copy the behavior of the jumper, just make it "heavier" both in feel and actual
//! weight"), and slower (2026-12-28: "a bit slower than the jumper, it needs to accellerate slower as well"): four fifths of its speeds, coming to them as gently as it hovers at first and harder as it goes (`Flight::builds`); half its turning, come to and left later; its path trails its nose twice as long; a drift undone later; twelve times as much of it.
use std::sync::LazyLock;

use forms::jumper::V3;
use forms::teltak::bulkhead::{AT, DOOR_HIGH, LEAVES};
use forms::teltak::hatch::doorway;
use forms::teltak::moves::{COME, DOOR, GEAR, HATCH, HOOD, WINGS, goes};
use forms::teltak::room::{AFT, BEHIND, FLOOR, UP};
use forms::teltak::shape::{GROUND, SCALE, pane_in, placed};
use forms::teltak::solid::{floor_in, mouth, room_at, sill, solid_of, used};
use forms::teltak::{hood, lit, panel};

use super::plan::{Group, Lamp, Mark, Tint, Way};
use super::{Door, FromOutside, Hud, Little, Numbers, Plan, Rooms, Shape, Spec, Start, eight};
use crate::aboard::Spot;
use crate::aboard::groups::{Lit, Night};
use crate::airs::{Airs, Hole, Room};
use crate::aboard::in_view::{Gaze, NO_WAY, Shell, Way as Through, in_view};
use crate::aboard::lamps::{CABIN, InCabin};
use crate::seated::{Arms, Place};
use crate::ship::{FLIGHT, Flight, Limits, STANDS};
use crate::space::WELL_TIME;

/// So much of its skids is in the ground, m: heavy, and its sill, 22 cm over what it stands on, a step from the ground by it, that climbs some 10 cm along it.
pub const SINKS: f64 = 0.124;
/// The middle of its hull, over the frame it is made in, m; the ground there once it stands on its skids (`forms::teltak::low`): under its keel as it flies, that it draws up to land.
const MIDDLE: f64 = 3.83;
const FOOT: f64 = SCALE * (GROUND + 3.3) + SINKS;
const LOW: f64 = FOOT - MIDDLE;
/// Where its two seats are, half of the way between them and how far fore; the eye settled with the owner ("That's the viewpoint we'll have in the game", 2026-12-27); in the model's unit.
const SEAT: [f64; 2] = [0.47, 5.84];
const EYE: V3 = [0.34, -0.53, 5.78];
/// How high its seat is over its floor, m.
const CUSHION: f64 = 0.46;

pub static SPEC: Spec = Spec {
    name: "the Tel'tak",
    // (The sheet the owner sent, 2026-12-29: tag `Tel'tak`, "teltak specifications".)
    known: &[
        ("Hyperdrive", "Goa'uld, between the stars"),
        ("Power", "Naquadah generator"),
        ("Shields", "Goa'uld shields"),
        ("Sensors", "Goa'uld sensors"),
        ("Hides by", "Cloaking device"),
        ("Weapons", "None; staff cannons once added"),
        ("Passengers", "25 at the most"),
        ("Cargo", "35 t"),
        ("Other", "Transport rings, escape pods, self-destruct"),
    ],
    key: "teltak",
    hud: Hud::Tablet,
    sign: "THE TEL'TAK",
    tall: 9.6,
    numbers: Numbers {
        flight: Flight {
            mass: 120_000.0,
            closed: Limits { up: 2.5, down: 1.8, forward: 10.0, back: 3.2, side: 2.5, yaw: 17.0, pitch: 11.0, roll: 18.0 },
            high: [12.0, 20.0, 6.0],
            open: Limits { up: 10.0, down: 10.0, forward: 400.0, back: 0.0, side: 10.0, yaw: 30.0, pitch: 24.0, roll: 42.0 },
            // (The owner, 2026-12-28: "flight mode also shouldn't have a minimum speed": its throttle at nothing, it stands still.)
            least: 0.0,
            open_reach: 11.0,
            open_ease: 1.3,
            settles: 3.0,
            well: [10.0, 2_000.0],
            grip: 0.9,
            reach: 3.6,
            ease: 0.9,
            turn_reach: 1.7,
            power_up: 2.6,
            bear: 8.0,
            nears: 1.25 * WELL_TIME,
            grows: 1.55,
            // ("The jump in speed is too high between hover and flight mode, it should be much much smoothed out": from rest nearly as gently as it hovers. Then: "a tiny bit too slow now, just bring it up a little bit", "Bring it up a sixth again and that'll be it".)
            builds: [4.7, 7.7, 21.0, 16.0],
            // ("Turn ground avoidance off by default because it shot it right up as soon as it entered flight mode".)
            avoids: false,
            trails: 0.3,
            shifts: 22.0,
            ..FLIGHT
        },
        shape: Shape {
            stands: -LOW,
            over: MIDDLE,
            size: [8.8, 5.7, 23.1],
            feet: [[-5.05, LOW, -1.36], [5.05, LOW, -1.36], [-5.6, LOW, -4.8], [5.6, LOW, -4.8], [-5.9, LOW, -8.2], [5.9, LOW, -8.2]],
            heavy: [0.0, 0.0, -4.8],
            lies: [-5.7, 5.7, -8.8, 0.5],
            // (Its nose hangs: those the most fore as much lower as its middle is there.)
            balls: hung(eight([1.9, 0.0], [-7.7, -2.75, 2.15, 7.3]), -0.3),
            ball: 2.7,
            hull: 10.7,
            pods: WINGS,
        },
        // (On the gate's left, its nose along -z as the jumper's, so that its hatch, to starboard, opens on the gate's side.)
        // (Its wings' whole reach with it, so that they have room to come out.)
        room: [15.2, 9.6, 23.1],
        spot: ([-18.0, 2.0], core::f64::consts::PI),
        eyes: {
            let [x, y, z] = EYE;
            [-SCALE * x, SCALE * (y + 3.3) + STANDS, SCALE * (z + 1.15)]
        },
        reach: 19.0,
        // (From a little under it, in the window's middle: its keel, its lip and its wings' ends seen under its back; the owner's picture of 2026-12-28.)
        outside: FromOutside { far: 2.3, low: -0.15, down: -0.12 },
        small: [0.36, 0.7],
    },
    // (Its belly, then its nose, which narrows; its two skids, which open out aft: each as two.)
    marks: &[
        [0.0, 0.96, 2.9, 7.44], [0.0, 9.5, 1.8, 1.6],
        [-5.28, -3.1, 0.26, 1.8], [5.28, -3.1, 0.26, 1.8], [-5.74, -6.5, 0.26, 1.8], [5.74, -6.5, 0.26, 1.8],
    ],
    outline: &[
        [-4.3, -10.7], [4.3, -10.7], [6.2, -9.1], [6.7, -7.1], [5.0, -0.6], [3.0, 1.8], [2.9, 6.5], [0.85, 12.0],
        [-0.85, 12.0], [-2.9, 6.5], [-3.0, 1.8], [-5.0, -0.6], [-6.7, -7.1], [-6.2, -9.1],
    ],
    orbits_open: true,
    shows_ground: 120.0,
    // (Its pilot to starboard, its copilot to port: the owner, 2026-12-27.)
    seats: LazyLock::new(|| vec![seat("Sit in the pilot\u{2019}s seat", -1.0), seat("Sit in the co-pilot\u{2019}s seat", 1.0)]),
    openings: LazyLock::new(openings),
    own_eyes: false,
    model: forms::teltak::make_teltak,
    nooks: Some(forms::teltak::nooks::nooks),
    little: Little {
        lit: lit::lit,
        posed: || {
            Box::new(|ways, to| {
                to[..lit::PARTS].copy_from_slice(&lit::posed(ways));
                lit::PARTS
            })
        },
        of: |k| match k {
            0 | 1 => k,
            lit::HATCH => 2,
            k if lit::WINGS.contains(&k) => 3,
            _ => 0,
        },
        corners: |_| [[1.4, 3.3, -0.9], [0.7, 1.6, 2.4], [0.5, 0.15, 4.3], [1.6, 0.1, -3.4], [2.7, 0.0, -3.3], [2.7, 0.1, 1.2], [1.0, 2.7, -1.6]],
    },
    // (Under its nose, a little down.)
    headlight: || [[0.0, 2.0, 12.0], [0.0, -0.0996, 0.995]],
    plan: PLAN,
    rooms: Some(Rooms {
        solid: solid_of,
        floor: floor_in,
        room: room_at,
        sill,
        used,
        mouth,
        seat: &SEAT_SIDE,
        panels: panel::spots,
        seen,
        doors: [Door { name: "hatch", time: HATCH, says: ["Open the hatch", "Shut the hatch"] }, Door { name: "hold door", time: DOOR, says: ["Open the door", "Shut the door"] }],
        gear: (GEAR, goes),
        lamps: 1.0,
        // (The owner, 2026-12-28: "power up will be possible by opening it and clicking it".)
        start: Some(Start { hood: Door { name: "hood", time: HOOD, says: ["Open the hood", "Shut the hood"] }, name: "green ball", says: ["Power up", "Power down"], used: hood::used }),
    }),
};
/// Its floor's height; a place along its model, in m (`forms::teltak::shape::placed`).
const DECK: f64 = SCALE * (FLOOR + 3.3);
const fn along(z: f64) -> f64 {
    SCALE * (z + 1.15)
}
/// A lamp of its rooms, where `draw/shaders/teltak_room.wgsl` has it (`LAMPS_`), for the map: as bright as lets that be read (its rooms are dimmer), so wide.
const fn lamp(x: f64, y: f64, z: f64, bright: f64, soft: f64) -> Lamp {
    Lamp { at: [x, y - DECK, z], bright: 0.42 * bright, soft, falls: 1.0 }
}
const PODS: [f64; 4] = [-2.217, -1.1, 1.1, 2.217];
const PLAN: Plan = Plan {
    groups: &[
        Group {
            name: "Cockpit",
            says: "Overhead, behind the seats and over the console.",
            mark: Mark::Overhead,
            night: Night::Goes,
            white: 0.0,
            tint: Tint::Plain,
            lamps: &[lamp(0.0, 4.39, 7.13, 8.7, 0.5), lamp(0.0, 4.92, 5.19, 2.0, 0.3)],
            glows: &[[0.0, 7.13, 0.42, 0.22], [0.0, 5.19, 0.12, 0.12]],
        },
        Group {
            name: "Console",
            says: "The balls, the strip under the glass, the walls\u{2019} glow.",
            mark: Mark::Desk,
            night: Night::Lowers,
            white: 0.5,
            tint: Tint::Red,
            lamps: &[lamp(0.0, 2.63, 8.9, 1.6, 0.5), lamp(0.4, 3.135, 9.885, 0.6, 0.2), lamp(-0.4, 3.135, 9.885, 0.6, 0.2)],
            glows: &[[0.0, 9.885, 0.85, 0.05], [0.61, along(6.32), 0.1, 0.1], [-0.61, along(6.32), 0.1, 0.1]],
        },
        Group {
            name: "Pod room",
            says: "Overhead, from the pods to the hatch.",
            mark: Mark::Overhead,
            night: Night::Stays,
            white: 0.0,
            tint: Tint::Plain,
            lamps: &[lamp(0.0, 4.2, 1.207, 3.44, 0.5), lamp(0.0, 4.95, 3.236, 5.67, 0.5)],
            glows: &[[0.55, 1.207, 0.25, 0.1], [-0.55, 1.207, 0.25, 0.1], [0.55, 3.24, 0.2, 0.2], [-0.55, 3.24, 0.2, 0.2]],
        },
        Group {
            name: "Pods",
            says: "The light in the four pods.",
            mark: Mark::Pod,
            night: Night::Stays,
            white: 1.0,
            tint: Tint::Cool,
            lamps: &[lamp(PODS[0], 3.9, 0.641, 0.9, 0.3), lamp(PODS[1], 3.9, 0.641, 0.9, 0.3), lamp(PODS[2], 3.9, 0.641, 0.9, 0.3), lamp(PODS[3], 3.9, 0.641, 0.9, 0.3)],
            glows: &[[PODS[0], 0.75, 0.16, 0.16], [PODS[1], 0.75, 0.16, 0.16], [PODS[2], 0.75, 0.16, 0.16], [PODS[3], 0.75, 0.16, 0.16]],
        },
        Group {
            name: "Hatchway",
            says: "In the passage to the hatch.",
            mark: Mark::Overhead,
            night: Night::Stays,
            white: 0.0,
            tint: Tint::Plain,
            lamps: &[lamp(-2.566, 3.836, 2.89, 0.96, 0.3)],
            glows: &[[-2.7, 2.89, 0.12, 0.26]],
        },
        Group {
            name: "Hold",
            says: "The barrels on its walls, the lamps at its ends.",
            mark: Mark::Side,
            night: Night::Stays,
            white: 0.0,
            tint: Tint::Plain,
            lamps: &[lamp(1.475, 4.424, -2.261, 6.95, 0.5), lamp(-1.475, 4.424, -2.261, 6.95, 0.5)],
            glows: &[[2.3, -2.3, 0.14, 1.2], [-2.3, -2.3, 0.14, 1.2], [0.912, -0.05, 0.07, 0.07], [-0.912, -0.05, 0.07, 0.07], [1.359, -4.2, 0.07, 0.07], [-1.359, -4.2, 0.07, 0.07]],
        },
    ],
    doors: [
        Way {
            name: "Hatch",
            says: "To starboard. In flight its wings keep it shut.",
            mark: Mark::Hatch,
            shut: ([-3.0, 1.0, along(1.08)], [0.4, 1.05]),
            open: ([-3.0, 1.0, along(1.08)], [0.4, 1.05]),
        },
        Way { name: "Hold door", says: "Between the pod room and the hold.", mark: Mark::Door, shut: ([0.0, 1.0, along(LEAVES)], [0.6, 0.18]), open: ([0.0, 1.0, along(LEAVES)], [0.6, 0.18]) },
    ],
    floor: DECK,
    cut: 1.72,
    wide: 9.0,
    wall: [along(AT), 0.46],
    head: ([0.0, 0.06, 11.72], 0.22),
    head_says: "Under the nose.",
    spans: [[-3.7, -5.6], [2.9, 13.2]],
    airs: Airs {
        rooms: &[Room { name: "Pod room", holds: 100.0 }, Room { name: "Hold", holds: 66.0 }],
        // (Its hatch's housing comes out before its leaves open.)
        holes: &[Hole { of: 0, to: None, wide: 3.7, by: [forms::teltak::moves::COME, 1.0] }, Hole { of: 0, to: Some(1), wide: 1.9, by: [0.0, 1.0] }],
    },
    air_at: &[[1.45, 2.6], [0.0, -2.3]],
    aft: f64::NEG_INFINITY,
    // (Its rooms' lamps go by the groups themselves: `u_groups`.)
    named: [0, 5, 1, 1],
};
/// Its balls, the two foremost so much higher.
const fn hung(mut balls: [V3; 8], by: f64) -> [V3; 8] {
    (balls[6][1], balls[7][1]) = (by, by);
    balls
}
/// A pilot's seat from its side (`forms::teltak::cockpit`), its back leaning aft, m.
const SEAT_SIDE: [[f64; 2]; 9] = [[-0.30, 0.07], [0.30, 0.07], [0.37, 0.42], [0.37, 0.62], [-0.21, 0.62], [-0.36, 1.61], [-0.62, 1.61], [-0.43, 0.42], [-0.30, 0.42]];
fn seat(name: &'static str, side: f64) -> Place {
    let [x, fl, z] = placed([side * SEAT[0], UP, SEAT[1]]);
    Place {
        name,
        hips: [x, fl + CUSHION + 0.11, z],
        way: [0.0, 1.0],
        feet: 0.4,
        arms: Arms::Desk,
        // (Its back with it: taken from behind the console, which nobody gets round.)
        spot: Spot { lo: [x - 0.36, fl, z - 0.72], hi: [x + 0.36, fl + 1.35, z + 0.5] },
        // (Behind it, by the console's end on its side, fore of the step up to its deck.)
        up: placed([side * 0.617, UP, 4.90]),
        floor: fl,
    }
}
/// Its windshield's two panes, about; its hatch's way out, at its housing's end once that is out; its hold's door.
fn openings() -> [[V3; 6]; 4] {
    let ring = |c: [V3; 4]| [c[0], c[1], c[2], c[3], c[3], c[3]];
    let pane = |side: f64| ring(pane_in(BEHIND).map(|[x, y, z]| placed([side * x, y, z])));
    let ([l, r], out) = (forms::teltak::bulkhead::DOOR, sill(1.0).x0);
    let hatch = doorway().map(|[z, y]| {
        let [_, y, z] = placed([0.0, y, z]);
        [out, y, z]
    });
    [pane(1.0), pane(-1.0), hatch, ring([[l, FLOOR], [r, FLOOR], [r, DOOR_HIGH], [l, DOOR_HIGH]].map(|[x, y]| placed([x, y, LEAVES])))]
}
/// How bright its rooms are to an eye in them (in its own frame), by what of them and of the outside it has on screen: the most of the day in its cockpit, by its windshield; by its hatch as that is open;
/// in its hold least.
fn seen([hatch, door]: [f64; 2], lit: &Lit, eye: &Gaze) -> Option<InCabin> {
    let ([x, y, z], fl, aft) = (eye.at, DECK, along(AFT));
    let s = |a: f64, b: f64, v: f64| ((v - a) / (b - a)).clamp(0.0, 1.0);
    // (As high and as wide as they are there; out by the hatch's way in as far as that goes.)
    let ([top, wide], by) = (room_at(z), x < 0.0 && x.abs() > room_at(z)[1] && floor_in([x, z]).is_some() && x > sill(hatch).x0);
    let across = if by { s(3.5, 2.36, -x) } else { s(wide + 0.3, wide, x.abs()) };
    let share = across * s(fl - 0.3, fl + 0.2, y) * s(top + 0.3, top, y) * s(aft, aft + 0.4, z) * s(10.0, 9.5, z);
    if share <= 0.0 {
        return None;
    }
    // (Its openings are small: with the jumper's shares its rooms were seen near black by day.)
    let (out, wall) = (0.02 + 0.04 * hatch, along(LEAVES));
    // (Its console's light, where its cockpit's lamps are out: a third of theirs.)
    let fore = lit[0].max(0.3 * lit[1]);
    let there = |room: usize, [_, _, z]: V3| {
        if room == 1 {
            return [CABIN.lux * lit[5], 0.012 + 0.3 * door * out];
        }
        let lamps = if by { lit[4] } else { lit[2] + (fore - lit[2]) * s(4.1, 4.5, z) };
        // (The day falls on its desk and on what is by it: from its rooms' other end the console and the seats hide those, and its cockpit's walls are as dark as the rest. Read off pictures, 2026-12-29.)
        [CABIN.lux * lamps, out.max(0.02 + 0.06 * s(7.5, 9.5, z) * s(4.5, 7.0, eye.at[2]))]
    };
    let [port, starboard, way, between] = *SPEC.openings;
    let shell = Shell {
        holds: [[-wide, fl, aft], [wide, top, 9.8]],
        wall,
        door: Through { ring: between, open: door },
        // (Its leaves part once its housing is out.)
        outs: [[Through { ring: port, open: 1.0 }, Through { ring: starboard, open: 1.0 }, Through { ring: way, open: s(COME, 1.0, hatch) }], [NO_WAY; 3]],
    };
    Some(InCabin::seen(share, in_view(eye, &shell, there), 0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Its foot is where its skids' ends are, and its eye where it was settled, as it is made.
    #[test]
    fn it_is_told_as_it_is_made() {
        assert!((forms::teltak::moves::stands_lower() + SINKS - FOOT).abs() < 1e-9 && (SPEC.numbers.shape.stands + FOOT - MIDDLE).abs() < 1e-9);
        let [x, y, z] = placed([-EYE[0], EYE[1], EYE[2]]);
        // (All of its lamps' light where its pilot's eye is, close to its windshield.)
        assert!(seen([0.0; 2], &[1.0; 6], &Gaze { at: [x, y, z], axes: [[-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]], half: [0.77, 0.43] }).is_some_and(|c| c.share > 0.99 && c.opens < 0.25), "its pilot is in its light, and used to the day outside");
        assert!(base::sums::length([x - SPEC.numbers.eyes[0], y + STANDS - SPEC.numbers.eyes[1], z - SPEC.numbers.eyes[2]]) < 1e-9);
    }
}
