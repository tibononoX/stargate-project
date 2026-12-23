//! What an order's goal names: each part of the jumper one uses, the DHD, the gate; where each is, from where the use key acts on it, what of it is
//! looked at then. All of it asked of the game's own rules (`sim::aboard::used`, `dhd::place::at_dhd`), so that a place is right when F acts there.
use forms::dhd::place::{DhdPlace, at_dhd, to_world};
use forms::jumper::solid::ShipSolid;
use forms::jumper::solid::plate::Now;
use forms::jumper::told::{Parked, into_ship, out_of_ship};
use sim::aboard::used::looked_within;
use sim::aboard::{REACH, ShipPart, Spot, in_its_way, used_by};
use sim::seated::places;

use super::round::named;
use crate::boarding::parked_of;
use crate::flown::Flown;
use crate::walking::EYES;

/// What one goes to, uses, sits in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Thing {
    Part(ShipPart),
    Dhd,
    Gate,
}
/// Before the gate one stands so far off its ring, on its chart, m; near enough to there.
const BEFORE: [f64; 2] = [0.0, 3.0];
const NEAR: f64 = 0.4;
/// Within so far of the DHD's foot, m, less than the game lets one: a step more or less leaves it in reach.
const BY_DHD: f64 = 1.5;

/// All there is here, by its name.
fn all(f: &Flown) -> Vec<(String, Thing)> {
    let mut out = Vec::new();
    if f.boarding.is_some() && f.ship.is_some() {
        let parts = [ShipPart::Ramp, ShipPart::Door].into_iter().chain((0..places().len()).map(ShipPart::Place));
        out.extend(parts.map(|p| (named(p), Thing::Part(p))));
        out.push(("the jumper".into(), Thing::Part(ShipPart::Ramp)));
    }
    let here = super::by_gate::stands(f);
    out.extend(here.iter().filter_map(|(name, _)| Some((name.to_string(), if *name == "the gate" { Thing::Gate } else if *name == "its DHD" { Thing::Dhd } else { return None }))));
    out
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
fn pick(all: &[(String, Thing)], what: &str) -> Result<Thing, String> {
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
    Dhd(DhdPlace),
    Gate,
    None,
}
impl Acts {
    pub fn of(f: &Flown, thing: Thing) -> Acts {
        match thing {
            Thing::Gate => Acts::Gate,
            Thing::Dhd => f.gated.as_ref().and_then(|g| g.dhd_high).map_or(Acts::None, |high| Acts::Dhd(forms::dhd::told::place_at(high))),
            Thing::Part(part) => {
                let (Some(b), Some(s)) = (&f.boarding, &f.ship) else { return Acts::None };
                let Some((_, spot)) = used_by(&b.solid).into_iter().find(|u| u.0 == part) else { return Acts::None };
                Acts::Part { part, spot, ship: Box::new((b.solid.clone(), b.now.clone(), parked_of(&s.flying.ship))), by: from_its_middle() }
            }
        }
    }
    fn middle(&self) -> Option<[f64; 3]> {
        match self {
            Acts::Part { spot, ship, .. } => Some(out_of_ship(&ship.2, at(spot, [0.5; 3]))),
            Acts::Dhd(p) => Some(to_world(p, [0.0; 3])),
            Acts::Gate => Some([0.0, forms::gate::told::centre_for(forms::gate::told::Footing::Buried), 0.0]),
            Acts::None => None,
        }
    }
    /// Its middle on the chart, and how far from it one may stand to use it, m.
    pub fn place(&self) -> Option<([f64; 2], f64)> {
        match self {
            Acts::Part { spot, .. } => {
                let [x, _, z] = self.middle()?;
                Some(([x, z], REACH + 0.5 * (spot.hi[0] - spot.lo[0]).hypot(spot.hi[2] - spot.lo[2])))
            }
            Acts::Dhd(p) => Some(([p.x, p.z], BY_DHD)),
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
        of_part.chain(self.middle().filter(|_| parts.is_none()))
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
            Acts::Dhd(p) => at_dhd(p, [feet[0], feet[1] - p.y, feet[2]]) && (feet[0] - p.x).hypot(feet[2] - p.z) < 1.2,
            Acts::Gate => (feet[0] - BEFORE[0]).hypot(feet[2] - BEFORE[1]) < NEAR,
            Acts::None => false,
        }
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
