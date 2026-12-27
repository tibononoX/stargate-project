//! What an order's goal names: each part of the jumper one uses, the DHD, the gate; where each is, from where the use key acts on it, what of it is
//! looked at then. All of it asked of the game's own rules (`sim::aboard::used`, `dhd::place::at_dhd`), so that a place is right when F acts there.
use std::sync::Arc;

use forms::dhd::layout::{DhdKey, HEAD, KEY_HEIGHT, around, dial_height};
use forms::dhd::place::{DhdPlace, at_dhd, to_world};
use forms::jumper::solid::ShipSolid;
use forms::jumper::solid::plate::Now;
use forms::jumper::told::{Parked, into_ship, out_of_ship};
use forms::teltak::solid::{HullSolid, used};
use sim::aboard::used::looked_within;
use sim::aboard::{REACH, ShipPart, Spot, in_its_way, used_by};
use sim::dhd_use::{Spot as Dial, part_on};
use sim::seated::places;
use sim::teltak::{Doors, Part, Stands, looked};

use super::round::named;
use crate::boarding::parked_of;
use crate::flown::Flown;
use crate::walking::EYES;

/// What one goes to, uses, sits in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Thing {
    Part(ShipPart),
    /// The Tel'tak's hatch, or its hold's door.
    Hull(Part),
    Dhd,
    /// A symbol of the DHD, by its place in the layout, or its dome: what `dial` presses.
    Dial(Dial),
    Gate,
}
/// Before the gate one stands so far off its ring, on its chart, m; near enough to there.
pub(super) const BEFORE: [f64; 2] = [0.0, 3.0];
const NEAR: f64 = 0.4;
/// Within so far of the DHD's foot, m, less than the game lets one: a step more or less leaves it in reach.
const BY_DHD: f64 = 1.5;
/// One is before its dial within so far round from its front, the cosine of it (80 degrees).
const FACES: f64 = 0.17;

/// All there is here, by its name.
fn all(f: &Flown) -> Vec<(String, Thing)> {
    let mut out = Vec::new();
    if f.boarding.is_some() && f.ship.is_some() {
        let parts = [ShipPart::Ramp, ShipPart::Door].into_iter().chain((0..places().len()).map(ShipPart::Place));
        out.extend(parts.map(|p| (named(p), Thing::Part(p))));
        out.push(("the jumper".into(), Thing::Part(ShipPart::Ramp)));
    }
    if f.landed_here().is_some() {
        out.extend([Part::Hatch, Part::Door].map(|p| (named_hull(p).into(), Thing::Hull(p))));
        out.push((TELTAK.into(), Thing::Hull(Part::Hatch)));
    }
    let here = super::by_gate::stands(f);
    out.extend(here.iter().filter_map(|(name, _)| Some((name.to_string(), if *name == "the gate" { Thing::Gate } else if *name == "its DHD" { Thing::Dhd } else { return None }))));
    out
}
/// The Tel'tak's own names.
pub(super) const TELTAK: &str = "the Tel'tak";
pub fn named_hull(part: Part) -> &'static str {
    if part == Part::Hatch { "the Tel'tak's hatch" } else { "the Tel'tak's hold door" }
}
/// The one so named: the name whole, else the one that begins with it, else the one that has it.
pub fn named_thing(f: &Flown, what: &str) -> Result<Thing, String> {
    pick(&all(f), what)
}
/// The middle of one so named, on the chart: to look at.
pub fn middle(f: &Flown, what: &str) -> Result<[f64; 3], String> {
    let thing = named_thing(f, what)?;
    Acts::of(f, thing).middle().ok_or(format!("\"{what}\" is not here"))
}
pub(super) fn pick(all: &[(String, Thing)], what: &str) -> Result<Thing, String> {
    let bare = |s: &str| {
        let s = s.trim().to_lowercase();
        s.strip_prefix("the ").or(s.strip_prefix("its ")).unwrap_or(&s).to_string()
    };
    let want = bare(what);
    let of = |is: &dyn Fn(&str) -> bool| all.iter().filter(|(n, _)| is(&bare(n))).collect::<Vec<_>>();
    let found = [of(&|n| n == want), of(&|n| n.starts_with(&want)), of(&|n| n.contains(&want))].into_iter().find(|v| !v.is_empty()).unwrap_or_default();
    let names = |v: &[&(String, Thing)]| v.iter().map(|(n, _)| format!("\"{n}\"")).collect::<Vec<_>>().join(", ");
    match found[..] {
        [(_, thing)] => Ok(*thing),
        [] if all.is_empty() => Err(format!("no \"{what}\" here: neither the gate nor the jumper is near")),
        [] => Err(format!("no \"{what}\" here: {}", names(&all.iter().collect::<Vec<_>>()))),
        _ => Err(format!("\"{what}\" is several: {}", names(&found))),
    }
}

/// From where the use key acts on a thing, as all is now: kept apart from the world, whose ground is asked meanwhile.
pub enum Acts {
    Part { part: ShipPart, spot: Spot, ship: Box<(ShipSolid, Now, Parked)>, by: Vec<[f64; 3]> },
    Hull { part: Part, spot: Spot, ship: Box<(Arc<HullSolid>, Doors, Stands)>, by: Vec<[f64; 3]> },
    /// A symbol of the DHD, or its dome: the part, and where of it is looked at, on the chart, its middle first.
    Dial { place: DhdPlace, keys: Vec<DhdKey>, part: Dial, by: Vec<[f64; 3]> },
    Gate,
    None,
}
impl Acts {
    pub fn of(f: &Flown, thing: Thing) -> Acts {
        match thing {
            Thing::Gate => Acts::Gate,
            // (Used by its dome: that opens its book, or presses it.)
            Thing::Dhd | Thing::Dial(_) => {
                let part = if let Thing::Dial(part) = thing { part } else { Dial::Dome };
                let Some((dhd, high)) = f.gated.as_ref().and_then(|g| Some((g.dhd.as_ref()?, g.dhd_high?))) else { return Acts::None };
                Acts::dial(forms::dhd::told::place_at(high), &dhd.keys, part)
            }
            Thing::Hull(part) => f.landed_here().map_or(Acts::None, |(solid, doors, stands)| Acts::hull(part, (solid.clone(), *doors, *stands))),
            Thing::Part(part) => {
                let (Some(b), Some(s)) = (&f.boarding, &f.ship) else { return Acts::None };
                let Some((_, spot)) = used_by(&b.solid).into_iter().find(|u| u.0 == part) else { return Acts::None };
                Acts::Part { part, spot, ship: Box::new((b.solid.clone(), b.now.clone(), parked_of(&s.flying.ship))), by: from_its_middle() }
            }
        }
    }
    fn hull(part: Part, ship: (Arc<HullSolid>, Doors, Stands)) -> Acts {
        let [lo, hi] = used(ship.1.open()[0])[usize::from(part == Part::Door)];
        Acts::Hull { part, spot: Spot { lo, hi }, ship: Box::new(ship), by: from_its_middle() }
    }
    fn dial(place: DhdPlace, keys: &[DhdKey], part: Dial) -> Acts {
        let by = on_dial(keys, part).into_iter().map(|p| to_world(&place, p)).collect();
        Acts::Dial { place, keys: keys.to_vec(), part, by }
    }
    fn middle(&self) -> Option<[f64; 3]> {
        match self {
            Acts::Part { spot, ship, .. } => Some(out_of_ship(&ship.2, at(spot, [0.5; 3]))),
            Acts::Hull { spot, ship, .. } => Some(ship.2.out(at(spot, [0.5; 3]))),
            Acts::Dial { by, .. } => by.first().copied(),
            Acts::Gate => Some([0.0, forms::gate::told::centre_for(forms::gate::told::Footing::Buried), 0.0]),
            Acts::None => None,
        }
    }
    /// Its middle on the chart, and how far from it one may stand to use it, m.
    pub fn place(&self) -> Option<([f64; 2], f64)> {
        match self {
            Acts::Part { spot, .. } | Acts::Hull { spot, .. } => {
                let [x, _, z] = self.middle()?;
                Some(([x, z], REACH + 0.5 * (spot.hi[0] - spot.lo[0]).hypot(spot.hi[2] - spot.lo[2])))
            }
            Acts::Dial { place: p, .. } => Some(([p.x, p.z], BY_DHD)),
            Acts::Gate => Some((BEFORE, NEAR)),
            Acts::None => None,
        }
    }
    /// What of it is looked at from there (`eye`, on the chart) for the key to act on it, the most in its middle first; none: not from there.
    pub fn aims(&self, eye: [f64; 3]) -> impl Iterator<Item = [f64; 3]> + '_ {
        let parts = if let Acts::Part { part, spot, ship, by } = self { Some((*part, spot, ship, by)) } else { None };
        let of_part = parts.into_iter().flat_map(move |(part, spot, ship, by)| {
            by.iter().map(|k| out_of_ship(&ship.2, at(spot, *k))).filter(move |to| {
                let d: [f64; 3] = std::array::from_fn(|k| to[k] - eye[k]);
                let n = d[0].hypot(d[1]).hypot(d[2]).max(1e-9);
                looked_within(&ship.0, &ship.1, &ship.2, (eye, d.map(|v| v / n), eye), REACH - 0.05).is_some_and(|(p, _)| p == part)
            })
        });
        let hull = if let Acts::Hull { part, spot, ship, by } = self { Some((*part, spot, ship, by)) } else { None };
        let of_hull = hull.into_iter().flat_map(move |(part, spot, ship, by)| {
            by.iter().map(|k| ship.2.out(at(spot, *k))).filter(move |to| {
                let d: [f64; 3] = std::array::from_fn(|k| to[k] - eye[k]);
                let n = d[0].hypot(d[1]).hypot(d[2]).max(1e-9);
                looked(&ship.0, &ship.1, &ship.2, (eye, d.map(|v| v / n)), REACH - 0.05).is_some_and(|(p, _)| p == part)
            })
        });
        let dial = if let Acts::Dial { place, keys, part, by } = self { Some((place, keys, *part, by)) } else { None };
        // (A way to a place of it comes to that very part first: the dome hides none of those told.)
        let of_dial = dial.into_iter().flat_map(move |(place, keys, part, by)| {
            by.iter().copied().filter(move |to| part_on(eye, std::array::from_fn(|k| to[k] - eye[k]), place, keys) == Some(part))
        });
        of_part.chain(of_hull).chain(of_dial).chain(self.middle().filter(|_| parts.is_none() && hull.is_none() && dial.is_none()))
    }
    /// Whether one whose feet are there may use it: within reach of something of it, and not where it would close on him.
    pub fn from(&self, feet: [f64; 3]) -> bool {
        let eye = [feet[0], feet[1] + EYES, feet[2]];
        match self {
            Acts::Part { part, spot, ship, .. } => {
                // (Out of reach of its box, or where it would close on him: no need to look.)
                let e = into_ship(&ship.2, eye, false);
                let off: [f64; 3] = std::array::from_fn(|k| (spot.lo[k] - e[k]).max(e[k] - spot.hi[k]).max(0.0));
                off[0].hypot(off[1]).hypot(off[2]) < REACH && !in_its_way(*part, &ship.0, &ship.2, [feet[0], feet[2]]) && self.aims(eye).next().is_some()
            }
            Acts::Hull { spot, ship, .. } => {
                let e = ship.2.own(eye);
                let off: [f64; 3] = std::array::from_fn(|k| (spot.lo[k] - e[k]).max(e[k] - spot.hi[k]).max(0.0));
                off[0].hypot(off[1]).hypot(off[2]) < REACH && self.aims(eye).next().is_some()
            }
            // (A symbol from before the dial: from behind it the dome hides some ten of them. And seen from there: from ground lower than the DHD's own a
            // symbol may hide another, or the dome.)
            Acts::Dial { place: p, part, .. } => {
                let [x, z] = [feet[0] - p.x, feet[2] - p.z];
                let before = x * p.turn.sin() + z * p.turn.cos() > FACES * x.hypot(z);
                by_dhd(p, feet) && (before || *part == Dial::Dome) && self.aims(eye).next().is_some()
            }
            Acts::Gate => (feet[0] - BEFORE[0]).hypot(feet[2] - BEFORE[1]) < NEAR,
            Acts::None => false,
        }
    }
}
fn by_dhd(p: &DhdPlace, feet: [f64; 3]) -> bool {
    at_dhd(p, [feet[0], feet[1] - p.y, feet[2]]) && (feet[0] - p.x).hypot(feet[2] - p.z) < 1.2
}
/// Places of a part of the DHD, in its head's own frame, its middle first.
fn on_dial(keys: &[DhdKey], part: Dial) -> Vec<[f64; 3]> {
    const SHARES: [[f64; 2]; 7] = [[0.5, 0.0], [0.5, -0.5], [0.5, 0.5], [0.8, 0.0], [0.2, 0.0], [0.8, -0.6], [0.8, 0.6]];
    match part {
        Dial::Dome => [0.02, 0.03, 0.01].into_iter().map(|up| [0.0, HEAD.inner.y0 + up, 0.0]).collect(),
        Dial::Key(k) => keys.get(k).map_or(Vec::new(), |key| {
            let ring = HEAD.of(key.ring);
            let on = |[out, round]: [f64; 2]| {
                let r = ring.r0 + (ring.r1 - ring.r0) * out;
                let [x, z] = around(r, key.angle + key.half * round);
                [x, dial_height(key.ring, r) + KEY_HEIGHT, z]
            };
            SHARES.into_iter().map(on).collect()
        }),
    }
}
/// A place of a box, by its shares.
fn at(s: &Spot, k: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| s.lo[i] + (s.hi[i] - s.lo[i]) * k[i])
}
/// Places of a box by their shares of it, its middle first.
fn from_its_middle() -> Vec<[f64; 3]> {
    const ACROSS: [f64; 5] = [0.1, 0.3, 0.5, 0.7, 0.9];
    let mut all: Vec<[f64; 3]> = ACROSS.iter().flat_map(|a| ACROSS.iter().flat_map(move |b| ACROSS.iter().map(move |c| [*a, *b, *c]))).collect();
    let off = |k: &[f64; 3]| k.iter().map(|v| (v - 0.5).powi(2)).sum::<f64>();
    all.sort_by(|a, b| off(a).total_cmp(&off(b)));
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    fn here() -> Vec<(String, Thing)> {
        let parts = [ShipPart::Ramp, ShipPart::Door].into_iter().chain((0..places().len()).map(ShipPart::Place));
        parts.map(|p| (named(p), Thing::Part(p))).chain([("its DHD".into(), Thing::Dhd), ("the gate".into(), Thing::Gate)]).collect()
    }

    /// On ground level with the DHD's or higher, every symbol and the dome is pressed from wherever one stands before the dial; from ground lower, as on a
    /// slope, there is a place to press them all from. The dome from behind it too, on the level.
    #[test]
    fn every_symbol_is_pressed_from_level_ground_and_from_a_slope() {
        let keys = forms::dhd::layout::dhd_keys(&forms::dhd::layout::dhd_glyphs(forms::dhd::layout::OWN_ORIGIN, None));
        let place = forms::dhd::told::place_at(0.0);
        let parts: Vec<Acts> = (0..keys.len()).map(Dial::Key).chain([Dial::Dome]).map(|part| Acts::dial(place, &keys, part)).collect();
        for high in [-0.4, -0.25, 0.0, 0.25, 0.5] {
            // (Of the places he may stand at round it, how many parts are pressed from each.)
            let from = |k: u8, off: f64| {
                let round = f64::from(k) * std::f64::consts::TAU / 24.0;
                let feet = [place.x + off * round.cos(), high, place.z + off * round.sin()];
                parts.iter().filter(|p| p.from(feet)).count()
            };
            let all: Vec<usize> = (0..24).flat_map(|k| [0.75, 0.95, 1.15].map(|off| from(k, off))).collect();
            let whole = all.iter().filter(|n| **n == parts.len()).count();
            assert!(whole >= if high < 0.0 { 12 } else { 20 }, "{high} m: all of them from {whole} of 72 places: {all:?}");
            assert!(high < 0.0 || all.iter().all(|n| [0, 1, parts.len()].contains(n)), "{high} m: {all:?}");
        }
    }

    #[test]
    fn a_thing_is_found_by_its_name_or_its_beginning_and_several_are_told() {
        let all = here();
        let pilot = Ok(Thing::Part(ShipPart::Place(sim::seated::pilot())));
        assert_eq!(pick(&all, "the pilot's seat"), pilot);
        assert_eq!(pick(&all, "Pilot"), pilot, "never the co-pilot's");
        assert_eq!((pick(&all, "dhd"), pick(&all, "ramp")), (Ok(Thing::Dhd), Ok(Thing::Part(ShipPart::Ramp))));
        assert!(pick(&all, "rear seat").is_err_and(|e| e.contains("several") && e.contains("the left rear seat") && e.contains("the right rear seat")));
        assert!(pick(&all, "moon").is_err_and(|e| e.contains("no \"moon\" here") && e.contains("the door")));
        assert!(pick(&[], "ramp").is_err_and(|e| e.contains("neither")));
    }
}
