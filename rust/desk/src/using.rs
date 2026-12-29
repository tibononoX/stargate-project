//! What there is to use round one on foot, gathered each time it is asked: the ship at hand's part one looks at, the DHD (`sim::used`: the list, and which one a press is for). Its hint is
//! told by `hinted.rs`; a thin line goes round it in the view (`draw::outlined`), if the player has it so; the press is acted on at once by who made the entry: the ship's in `aboarding.rs`,
//! the DHD's in `dhd_hand.rs`.
use draw::outlined::{Block, Seen};
use draw::scene::Scene;
use forms::dhd::place::{to_head, to_world};
use forms::dhd::told::place_at;
use forms::jumper::ramp::{on_rear, ramp_at};
use forms::jumper::told::into_ship;
use sim::dhd_use::{Eye, How, Size, Spot, Using, What, dhd_hint, idle, outline_of, part_on, way_at};
use sim::ship::STANDS;
use sim::used::{Entry, Event, Outlined, chosen};

use crate::boarding::{Lined, parked_of};
use crate::card::Card;
use crate::flown::Flown;

type V3 = [f64; 3];
/// How long the line round a thing takes to come as it is looked at, and to go, s.
const COMES: f64 = 0.12;
const GOES: f64 = 0.2;

/// What is outlined, and how much of its line is there, 0 to 1.
pub struct Used {
    lined: Option<(Outlined, f64)>,
    /// Whether the player has it outlined.
    pub(crate) outlines: bool,
}
impl Default for Used {
    fn default() -> Used {
        Used { lined: None, outlines: true }
    }
}
impl Used {
    /// `dt` s on, `now` looked at: the line round one goes before another's comes.
    fn beat(&mut self, now: Option<Outlined>, dt: f64) {
        self.lined = match (self.lined, now.filter(|_| self.outlines)) {
            (Some((was, much)), Some(b)) if was.same(&b) => Some((b, (much + dt / COMES).min(1.0))),
            (Some((was, much)), _) if much > dt / GOES => Some((was, much - dt / GOES)),
            (_, now) => now.map(|b| (b, 0.0)),
        };
    }
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn length(v: V3) -> f64 {
    dot(v, v).sqrt()
}
fn less(a: V3, b: V3) -> V3 {
    [0, 1, 2].map(|k| a[k] - b[k])
}
/// An outline as an eye sees it on the plane by its first two corners and its last (what of it leans off that, as the head of the Tel'tak's hatch does, put where it is seen on it): along
/// it, out of it and up it; its corners there.
fn flattened(ring: &[V3; 6], eye: V3) -> ([V3; 3], [[f64; 2]; 6]) {
    let unit = |v: V3| v.map(|c| c / length(v));
    let across = |a: V3, b: V3| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let x = unit(less(ring[1], ring[0]));
    let out = unit(across(less(ring[5], ring[0]), x));
    let z = across(x, out);
    let flat = ring.map(|p| {
        let (by, way) = (less(p, ring[0]), less(p, eye));
        let far = dot(out, way);
        let t = if far.abs() > 1e-6 { -dot(out, by) / far } else { 0.0 };
        [x, z].map(|w| dot(w, [0, 1, 2].map(|k| by[k] + way[k] * t)))
    });
    ([x, out, z], flat)
}

impl Flown {
    /// What the use key is for now. None: not on foot, or nothing there.
    pub fn to_use(&self) -> Option<Entry> {
        if !self.walks || self.seated {
            return None;
        }
        chosen(self.ship_to_use().into_iter().chain(self.dhd_to_use()))
    }
    /// What the key's hint says of it.
    pub fn use_says(&self) -> Option<&'static str> {
        self.to_use()?.says
    }
    /// A beat of what is outlined.
    pub(crate) fn outlined(&mut self, dt: f64) {
        let now = self.to_use().and_then(|e| e.lined);
        self.used.beat(now, dt);
    }
    /// Its line this frame, from the frame's own eye, told the scene. (Its place on the card made as one is first on foot, not as something is first looked at.)
    pub(crate) fn outline_laid(&mut self, card: &Card, scene: &mut Scene) -> Result<(), String> {
        if self.walks && !scene.outlined_has() {
            scene.outlined_put(&card.device)?;
        }
        let block = self.outline_now(scene.size()).unwrap_or_default();
        scene.outlined_told(&card.queue, &block);
        Ok(())
    }
    fn outline_now(&self, size: [u32; 2]) -> Option<Block> {
        let (what, much) = self.used.lined?;
        let lens = self.lens(size);
        // (The eye, then its right, its up and ahead, in the thing's own frame.)
        let seen = |place: &dyn Fn(V3) -> V3, way: &dyn Fn(V3) -> V3| {
            let [right, up, back] = lens.axes;
            [place(lens.eye), way(right), way(up), way(back.map(|v| -v))]
        };
        let told = |s: &Seen| Block::of(size, lens.focal, much * much * (3.0 - 2.0 * much), s);
        match what {
            Outlined::Ship(part, spot) => {
                let parked = parked_of(&self.ship.as_ref()?.flying.ship);
                let lined = self.boarding.as_ref()?.lined(part, spot);
                // (Its frame turned to how the thing is told: across, up, along.)
                let mut flat = [[0.0; 2]; 6];
                let (axes, from) = match &lined {
                    Lined::Through(ring) => {
                        let axes;
                        (axes, flat) = flattened(ring, into_ship(&parked, [lens.eye[0], lens.eye[1] - STANDS, lens.eye[2]], false));
                        (axes, ring[0])
                    }
                    Lined::Side(_, [z, y], ..) => ([[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], [0.0, *y, *z]),
                    _ => ([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], [0.0; 3]),
                };
                let turned = |p: V3| {
                    let p = if let Lined::Ramp(_, _, down) = lined { on_rear(ramp_at(p, -down)) } else { p };
                    axes.map(|w| dot(w, [0, 1, 2].map(|k| p[k] - from[k])))
                };
                let place = |[x, y, z]: V3| turned(into_ship(&parked, [x, y - STANDS, z], false));
                let still = turned([0.0; 3]);
                let way = |w: V3| {
                    let to = turned(into_ship(&parked, w, true));
                    [0, 1, 2].map(|k| to[k] - still[k])
                };
                let ends = |of: &[[f64; 2]], k: usize| of.iter().fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], p| [a.min(p[k]), b.max(p[k])]);
                let (up, line): ([f64; 2], &[[f64; 2]]) = match &lined {
                    Lined::Within(s) => return Some(told(&Seen { eye: seen(&place, &way), lo: s.lo, hi: s.hi, slope: 0.0, round: false, flat: false, narrows: [0.0; 2], line: &[] })),
                    Lined::Side(s, _, line, _) => ([s.lo[0], s.hi[0]], line),
                    Lined::Ramp(s, line, _) => ([s.lo[1], s.hi[1]], line),
                    Lined::Through(_) => ([0.0; 2], &flat),
                };
                let ([x0, x1], [z0, z1]) = (ends(line, 0), ends(line, 1));
                let narrows = if let Lined::Side(.., by) = lined { by } else { [0.0; 2] };
                Some(told(&Seen { eye: seen(&place, &way), lo: [x0, up[0], z0], hi: [x1, up[1], z1], slope: 0.0, round: false, flat: matches!(lined, Lined::Through(_)), narrows, line }))
            }
            Outlined::Dhd(part) => {
                let g = self.gated.as_ref()?;
                let ([lo, hi], slope, middle) = outline_of(part, &g.dhd.as_ref()?.keys)?;
                let at = place_at(g.dhd_high?);
                let o = to_world(&at, [0.0; 3]);
                // (Turned round its middle till the key's is straight ahead.)
                let (s, c) = middle.sin_cos();
                let round = |[x, y, z]: V3| [x * c + z * s, y, z * c - x * s];
                let way = |w: V3| round(to_head(at.turn, w));
                let place = |p: V3| way([0, 1, 2].map(|k| p[k] - o[k]));
                Some(told(&Seen { eye: seen(&place, &way), lo, hi, slope, round: true, flat: false, narrows: [0.0; 2], line: &[] }))
            }
        }
    }
    /// The DHD, within reach: what a press does there, as its hint says it. (The camera over its dial, or its key held, the next press is its own, whatever else is there.)
    fn dhd_to_use(&self) -> Option<Entry> {
        let g = self.gated.as_ref()?;
        // (The mouse freed: what it is on.)
        let bare = Entry { lined: g.hand.on.map(Outlined::Dhd), ..Entry::of(Event::Dhd(None)) };
        match g.hand.using() {
            Using::No => {}
            Using::Dial => return Some(Entry { says: Some("Step back"), off: Some(0.0), ..bare }),
            Using::Held => return Some(Entry { off: Some(0.0), ..bare }),
        }
        let (part, eyes) = (self.dhd_aimed()?, !self.walking.behind());
        // (From behind him it is not what is looked at that is pressed: the camera goes over its dial.)
        let aimed = part.filter(|_| eyes);
        let place = place_at(g.dhd_high?);
        let off = aimed.map(|_| {
            let ([ex, ey, ez], [x, y, z]) = (self.looks().0, to_world(&place, [0.0, 0.06, 0.0]));
            length([x - ex, y - ey, z - ez])
        });
        let rests = g.dialled.as_ref().is_none_or(|d| idle(d.machine.gate(d.here).as_ref()));
        let hint = dhd_hint(eyes, rests, part);
        let says = match hint.what {
            What::UseDhd => "Use the DHD",
            What::AddressBook => "Open the address book",
            What::RedButton => "Press the red button",
            What::Symbol => "Press the symbol",
            What::Mouse => "Free the mouse",
        };
        Some(Entry { event: Event::Dhd(part), says: Some(says), held: hint.how == How::Hold, off, lined: aimed.map(Outlined::Dhd) })
    }
    /// What of the DHD is in the middle of his view, one within its reach (none of it: none); none: he is not.
    pub(crate) fn dhd_aimed(&self) -> Option<Option<Spot>> {
        let g = self.gated.as_ref().filter(|_| self.over.under.chart.at_gate)?;
        let (dhd, high, [x, y, z]) = (g.dhd.as_ref()?, g.dhd_high?, self.walking.feet()?);
        let place = place_at(high);
        if !forms::dhd::place::at_dhd(&place, [x, y - high, z]) {
            return None;
        }
        // (As it is read: the middle of the view it is drawn from.)
        let at = self.eye_on_foot().unwrap_or(self.at);
        let [ex, ez] = self.over.under.chart.flat(at.up, self.over.radius());
        let eye = Eye { x: ex, y: at.y, z: ez, pitch: at.pitch, yaw: at.yaw, level: 0.5, roll: at.roll };
        Some(part_on([eye.x, eye.y, eye.z], way_at(&eye, 1.0, Size { w: 2.0, h: 2.0 }, 1.0, 1.0), &place, &dhd.keys))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The line comes as a thing is looked at, and goes before another's comes; none with the player's setting off.
    #[test]
    fn a_line_comes_round_what_is_looked_at_and_goes_before_another() {
        let of = |k| Some(Outlined::Dhd(Spot::Key(k)));
        let (mut u, dt) = (Used::default(), 0.02);
        let now = |u: &Used| u.lined.map(|(what, much)| (Some(what), much));
        (0..20).for_each(|_| u.beat(of(1), dt));
        assert_eq!(now(&u), Some((of(1), 1.0)));
        u.beat(of(2), dt);
        assert!(now(&u).is_some_and(|(what, much)| what == of(1) && much < 1.0), "the first goes");
        (0..30).for_each(|_| u.beat(of(2), dt));
        assert_eq!(now(&u), Some((of(2), 1.0)));
        u.outlines = false;
        (0..30).for_each(|_| u.beat(of(2), dt));
        assert_eq!(now(&u), None);
    }
}
