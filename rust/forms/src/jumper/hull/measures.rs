//! The hull's measures and where it ends (today's `ships/jumper.ts`): its nose's face set back from the nose's plane, the brow over it and a cheek
//! either side standing forward of it; its tail, the roof and the plates beside it running on past the ramp's plane; what lies at a place of its
//! side. What today's works out once as the file loads (the heights its plates run out at) is `Hull`, made once a ship.
use super::super::mesh::unit;
use super::super::pods::SIDE_DEEP;
use super::super::pods::bay_steps;
use super::super::relief::{Surface, least, most};
use super::super::shape::{CHIN, Ends, MEET, Round, SHAPE, SKIRT, Shape, ends, height_on, section};
use super::super::weapons::opening;
use super::super::{P2, V3};
use super::plates::{SidePlate, side_plates};
use crate::jumper::trig::cos;
use base::sums::length;
use std::f64::consts::PI;

/// How far the face is set back from the plane.
pub const SUNK: f64 = 0.115;
/// How far forward of the face the brow and the cheeks stand, straight along the hull (m).
pub const FORWARD: f64 = 0.4251;
/// The cheeks' tip is so high up: under it they slope back to the floor at the face's foot. How far from the middle their inner edge is there.
pub const TIP: f64 = 0.18;
pub const CHEEK_TIP: f64 = 1.33;
/// Under the windshield one pocket sunk so deep in the face; along its foot a slot, as wide (either side of the middle), from so far up the plane
/// to the pocket, its floor sloping in to so deep.
pub const POCKET_DEEP: f64 = 0.075;
pub struct Slot {
    pub x: f64,
    pub from: f64,
    pub to: f64,
    pub deep: f64,
}
pub const SLOT: Slot = Slot { x: 0.8, from: 0.505, to: 0.735, deep: 0.26 };
/// Its tail: past the ramp's plane run on the roof, from so far round (m), and either side the plates under its shoulder, from so far round to so
/// far, to an end sloping forward so far for each metre down.
pub const ROOF_FROM: f64 = 4.47;
pub const WING: [f64; 3] = [3.17, 4.36, 1.192];

/// The brow is the roof's own plates run on over the face, and the hood at the rear the same past the ramp: their inside lies so deep under the
/// hull's surface (m; `r` m round its side).
pub fn shell_deep(r: f64) -> f64 {
    let t = least([1.0, (5.1 - r) / 0.8]).max(0.0);
    0.085 + 0.03 * t * t * (3.0 - 2.0 * t)
}
/// The face's plane: across, up it from its foot, off it (out of it).
pub fn face_surface(s: &Shape) -> Surface<'static> {
    let (e, up) = (ends(s), unit([0.0, s.tall - s.lip, -s.nose_run]));
    let (out, lip, front) = (e.face_out, s.lip, e.front);
    Surface::new(move |x, v, h| [x + out[0] * h, lip + up[1] * v + out[1] * h, front + up[2] * v + out[2] * h], move |_, _| out, Vec::new())
}
/// The headlight in the nose's slot (today's `HEADLIGHT`): a strip of light on its back wall, so wide either side of the middle, from so deep in to
/// so deep (m, off the face); where its middle is; the way its beam goes; the cosines of how far off that way it is full and where it dies out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Headlight {
    pub half: f64,
    pub deep: f64,
    pub shallow: f64,
    pub at: V3,
    pub way: V3,
    pub cone: P2,
}
pub fn headlight() -> Headlight {
    let (deep, shallow) = (-SLOT.deep + 0.012, -SUNK - POCKET_DEEP - 0.012);
    let deg = PI / 180.0;
    Headlight {
        half: 0.62,
        deep,
        shallow,
        at: face_surface(&SHAPE).at(0.0, SLOT.to - 0.004, (deep + shallow) / 2.0),
        way: unit([0.0, -0.22, 1.0]),
        cone: [cos(30.0 * deg), cos(14.0 * deg)],
    }
}

/// Which part of the nose a stretch of the hull's section ends in; which part of its rear a stretch of its side does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoseZone {
    Brow,
    Cheek,
    Face,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TailZone {
    Roof,
    Wing,
    Ramp,
}
pub fn tail_zone(r: f64) -> TailZone {
    if r > ROOF_FROM {
        TailZone::Roof
    } else if r > WING[0] && r < WING[1] {
        TailZone::Wing
    } else {
        TailZone::Ramp
    }
}
/// Whether a place is in a polygon.
fn within(poly: &[P2], [x, y]: P2) -> bool {
    let mut odd = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[j]);
        if (a[1] > y) != (b[1] > y) && x < ((b[0] - a[0]) * (y - a[1])) / (b[1] - a[1]) + a[0] {
            odd = !odd;
        }
        j = i;
    }
    odd
}

/// A hull being made: its shape and its ends; how high the brow begins at the hull's edge, how high the cheeks stand to, how high the wings' top
/// is; its sides' plates.
pub struct Hull {
    pub s: Shape,
    pub e: Ends,
    pub brow_from: f64,
    pub cheek_to: f64,
    pub wing_top: f64,
    pub plates: Vec<SidePlate>,
    /// How high the sides' plates begin and end where they run out at the hull's ends, and the corners of the pods' and weapon bays.
    pub side_steps: Vec<f64>,
}
impl Hull {
    pub fn new(s: &Shape) -> Hull {
        let fine = section(&SHAPE, 0.01, &[], &[]);
        let high = |r: f64| height_on(&fine, r);
        let plates = side_plates();
        let o = opening();
        let rounds = plates.iter().flat_map(|pl| pl.poly.iter().filter(|p| p[0] > SHAPE.long || p[0] < 0.0).map(|p| p[1]));
        let side_steps = rounds.chain(bay_steps()).chain([o.low, o.high]).filter(|&r| r > SHAPE.keel + 1e-6 && r < 5.4).map(high).collect();
        Hull { s: *s, e: ends(s), brow_from: high(4.06), cheek_to: high(3.12), wing_top: high(WING[1]), plates, side_steps }
    }
    /// The heights the hull's section has a corner at.
    pub fn stops(&self) -> Vec<f64> {
        [&[self.s.lip, TIP, self.cheek_to, self.brow_from][..], &self.side_steps].concat()
    }
    pub fn nose_zone(&self, a: P2, b: P2) -> NoseZone {
        if least([a[1], b[1]]) >= self.brow_from - 1e-6 {
            NoseZone::Brow
        } else if most([a[1], b[1]]) <= self.cheek_to + 1e-6 && least([a[0].abs(), b[0].abs()]) >= CHEEK_TIP - 1e-6 {
            NoseZone::Cheek
        } else {
            NoseZone::Face
        }
    }
    /// Where the hull ends at the nose so high up (z): at the face, set back from the nose's plane; at the brow's front and the cheeks', straight
    /// forward of it; under the cheeks' tip on the slope back to the floor at the face's foot.
    pub fn nose_end(&self, y: f64, zone: NoseZone) -> f64 {
        let e = &self.e;
        let face = |at: f64| e.front - (SUNK + (at - self.s.lip) * e.face_out[1]) / e.face_out[2];
        if zone == NoseZone::Face {
            return face(y);
        }
        if zone == NoseZone::Brow || y >= TIP {
            return face(y) + FORWARD;
        }
        let (foot, tip) = (face(0.0), face(TIP) + FORWARD);
        foot + ((tip - foot) * y) / TIP
    }
    /// Where the hull ends at its rear so high up (z).
    pub fn tail_end(&self, y: f64, zone: TailZone) -> f64 {
        let e = &self.e;
        least([
            e.rear_at(y),
            match zone {
                TailZone::Ramp => f64::INFINITY,
                TailZone::Roof => e.rear,
                TailZone::Wing => e.rear + (self.wing_top - y) * WING[2],
            },
        ])
    }
    /// Where its sides' lower part, under its floor, ends at the nose so high up (z; `y` under 0): sloping back from the floor to its foot.
    pub fn skirt_end(&self, y: f64) -> f64 {
        self.e.rear_at(0.0) + MEET + CHIN.top + ((CHIN.top - CHIN.foot) / SKIRT) * y
    }
    /// Where the chin stands (z), an upright plate under the face's foot, between the cheeks.
    pub fn chin_at(&self) -> f64 {
        self.skirt_end(-SKIRT)
    }
    /// How far off the hull's surface what lies there is (so far along from the roof's rear end, so far round): a plate, or the channels' floor.
    pub fn level_at(&self, at: P2) -> f64 {
        self.plates.iter().fold(-SIDE_DEEP, |m, pl| if pl.level > m && within(&pl.poly, at) { pl.level } else { m })
    }
    /// The hull's edge at its nose or at the ramp's plane, its port side, between two heights: the corners of its side there (`flank`, from its
    /// foot up), each stretch as far off the hull's surface as what runs out at it.
    pub fn side_edge(&self, flank: &[Round], nose: bool, lo: f64, hi: f64) -> Vec<P2> {
        let mut out: Vec<P2> = Vec::new();
        for pair in flank.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if a.p[1] < lo - 1e-9 || b.p[1] > hi + 1e-9 {
                continue;
            }
            let (y, r) = ((a.p[1] + b.p[1]) / 2.0, (a.s + b.s) / 2.0);
            let end = if nose { self.nose_end(y, self.nose_zone(a.p, b.p)) - 0.01 } else { self.e.rear_at(y) + 0.01 };
            let level = self.level_at([end - self.e.rear, r]);
            for c in [a, b] {
                let h = if !nose && tail_zone(r) != TailZone::Ramp { -shell_deep(c.s) } else { level };
                let q = [c.p[0] + c.n[0] * h, c.p[1] + c.n[1] * h];
                if out.last().is_none_or(|last| length([q[0] - last[0], q[1] - last[1]]) > 1e-9) {
                    out.push(q);
                }
            }
        }
        out
    }
}
