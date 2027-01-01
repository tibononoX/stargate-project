//! The gate, its DHD, the jumper and the person shown as a viewer asks, not as play has them (the Ascended Editor's Model Viewer): the jumper's
//! look, its headlight, its level of detail; the gate's ring and chevrons; the DHD lit; the man stood at a spot, flying free. Drawn by the game's own
//! passes where the game stands them. The game never asks it (`Flown::posed`: none).
use forms::dhd::look::{DhdButton, DomeLight};
use forms::gate::told::{Footing, centre_for};
use forms::jumper::told::Look;
use sim::aboard::groups::{Lit, times};
use sim::aboard::lamps::lamps_dimmed;
use sim::foot::{Ground, Mover};
use sim::ship::Body;

use crate::boarding::Boarding;
use crate::dhded::Dhded;
use crate::dialled::Dialled;
use crate::flown::Flown;
use crate::gated::Doing;
use crate::personed::Personed;
use crate::piloting::Piloting;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Posed {
    /// The jumper's look, its floor's height over its foot in it (`lift`); its drive lit, it is in flight mode.
    pub ship: Option<Look>,
    /// Which ship stands where the jumper does.
    pub craft: sim::craft::Craft,
    /// What it bears of a place.
    pub worn: world::moment::gate_worn::Lain,
    /// The marks it keeps for good.
    pub aged: world::moment::ship_aged::Aged,
    /// The level the jumper is drawn at, 0 its finest, 3 its coarsest; none: by its size on the screen.
    pub level: Option<usize>,
    pub gate: Option<Doing>,
    /// The gate's whole ring shown, on a floor; else buried, as the game has it.
    pub whole: bool,
    /// The DHD: lit (a key in six and its dome) or dark.
    pub dhd: Option<bool>,
    /// The man's feet on the chart, m, and which way he faces, radians.
    pub man: Option<([f64; 3], f64)>,
}

impl Posed {
    pub(crate) fn footing(&self) -> Footing {
        if self.whole { Footing::Floor } else { Footing::Buried }
    }
    /// How high the middle of its gate is over its ground, m.
    pub fn gate_high(&self) -> f64 {
        centre_for(self.footing())
    }
}

impl Flown {
    /// A ship as it is shown: as asked, else as its ramp, its door and its lamps are.
    pub(crate) fn ship_look(&self, b: &Body, boarding: Option<&Boarding>) -> Option<Look> {
        self.posed.and_then(|p| p.ship).or_else(|| boarding.map(|g| g.look(b)))
    }
    /// How lit each group of its lights is as its player has them and as the light outside has them dimmed: now, and as they are about to be. (Asked for lit by a look: that.)
    pub(crate) fn ship_lit(&self, p: &Piloting, boarding: &Boarding) -> [Lit; 2] {
        let (outside, flown, plan) = (self.outside(), self.ship_flown(Some(boarding)), &boarding.craft().spec().plan);
        if let Some(l) = self.posed.and_then(|p| p.ship) {
            return [plan.of(lamps_dimmed(l.power, l.panels, l.dials, outside, flown)); 2];
        }
        let ([now, soon], set) = (boarding.lamps(), &p.switches);
        [times(now, set.lit()), times(soon, set.soon())].map(|l| plan.dimmed(l, outside, flown))
    }
    /// How far it is flown, for its lamps: 1 off the ground.
    pub(crate) fn ship_flown(&self, boarding: Option<&Boarding>) -> f64 {
        self.posed.and_then(|p| p.ship).map_or(boarding.map_or(0.0, |g| g.flown), |l| l.drive)
    }
    /// The jumper's level of detail drawn now, once it is drawn.
    pub fn ship_level(&self) -> Option<usize> {
        self.shipped.iter().find(|s| s.who.is_some()).map(crate::shipped::Shipped::level)
    }
    /// How high the land is under the DHD, m over the gate's ground, once read.
    pub fn dhd_foot(&self) -> Option<f64> {
        self.gated.as_ref().and_then(|g| g.dhd_high)
    }
}

/// The man stood where he is asked to be, `s` seconds on: whether he is.
pub(crate) fn man_posed(posed: Option<Posed>, person: Option<&mut Personed>, s: f64) -> bool {
    let (Some((at, facing)), Some(p)) = (posed.and_then(|p| p.man), person) else { return false };
    let level = |_: f64, _: f64| at[1];
    p.walk(&Mover::standing(at, facing), &Ground { earth: &level, solids: &[], blocks: &[] }, s);
    true
}

impl Flown {
    /// What the gate and its DHD show, as asked, over what their machine has them show.
    pub(crate) fn gate_posed(&self, (shown, dhd): (&mut Doing, Option<&mut Dhded>), dialled: &mut Dialled, now: f64) {
        if self.wading.is_some() {
            crate::wading_water::open(shown, dialled, now);
        }
        let Some(p) = self.posed else { return };
        if let Some(doing) = p.gate {
            *shown = doing;
        }
        if let (Some(lit), Some(dhd)) = (p.dhd, dhd) {
            for (k, key) in dhd.look.keys.iter_mut().enumerate() {
                *key = if lit && k % 6 == 0 { DhdButton::Active } else { DhdButton::Idle };
            }
            (dhd.look.dome, dhd.look.dome_next) = (if lit { DomeLight::Lit } else { DomeLight::Dark }, false);
        }
    }
}
