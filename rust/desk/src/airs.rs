//! The air of the rooms of the ships there are (`sim::airs`): what is outside them, which of them the ear is in, what of it all is heard (docs/rust-plan/16-flying-better/09-the-air-in-a-ship.md).
use forms::jumper::told::into_ship;
use sim::aboard::groups::Held;
use sim::air::{Air, air_of, air_over};
use sim::airs::{Gas, HOLES, ROOMS, VOID};
use sim::craft::plan::Plan;
use sound::events::Leaks;

use crate::boarding::{Boarding, Who, parked_of};
use crate::flown::Flown;

/// The world's air as it thins with height; its ground's warmth, °C.
fn worlds(f: &Flown) -> (Option<Air>, f64) {
    let place = f.over.place();
    let env = &place.gate.env;
    let warm = rules::environment::surface_temperature(env);
    (air_of(&env.atmosphere, warm, place.mapped.facts.body.scale_height), warm)
}
/// How much of the air at its sea there is so high over that, m, 0 to 1.
pub(crate) fn thins(f: &Flown, over: f64) -> f64 {
    air_over(worlds(f).0.as_ref(), over)
}
/// What a ship's ear is told: the air of its room; how open the way out of there is; what rushes by an opening.
pub(crate) struct Aboard {
    pub air: Gas,
    pub open: f64,
    pub leaks: Option<Leaks>,
    /// How shut the way is to its hatch.
    pub behind: f64,
}
impl Flown {
    /// The air there is so high on the chart (none: under its sea); of the void, nothing.
    pub(crate) fn air_there(&self, y: f64) -> Option<Gas> {
        let sea = self.over.under.sea();
        if sea.is_some_and(|s| y < s) {
            return None;
        }
        let (air, warm) = worlds(self);
        let atmosphere = &self.over.place().gate.env.atmosphere;
        Some(air.map_or(VOID, |a| Gas::at(atmosphere, a.hpa * air_over(Some(&a), y - sea.unwrap_or(0.0)), warm)))
    }
    /// The ear aboard the ship at hand, sat or on foot, in one of its rooms; none: outside, on its ramp, or as one follows it.
    pub(crate) fn ear_aboard(&self) -> Option<Aboard> {
        let (ship, boarding) = self.ship.as_ref().zip(self.boarding.as_ref())?;
        if self.seated && self.chased.is_some() || !(self.seated || self.walking.is_aboard()) {
            return None;
        }
        let b = &ship.flying.ship;
        let [ex, ez] = self.over.under.chart.flat(self.at.up, self.over.radius());
        let ear = into_ship(&parked_of(b), [ex, self.at.y, ez], false);
        boarding.heard_in(&b.craft.spec().plan, ear)
    }
}
impl Boarding {
    /// How far its hatch and its door are on their way.
    fn opens(&self) -> [f64; 2] {
        self.inside.goes().map(|g| g[0])
    }
    /// Its rooms' air, `dt` s on.
    pub(crate) fn airs_on(&mut self, who: &Who, dt: f64) {
        let (plan, open) = (&self.inside.craft().spec().plan, self.opens());
        self.out = who.out;
        self.airs.beat(&plan.airs, &open, who.out.as_ref(), who.set.power != Held::Off, dt);
    }
    /// Which of its rooms its hatch (0) or its door (1) would leave without air.
    pub(crate) fn empties(&self, k: usize) -> [bool; ROOMS] {
        self.airs.empties(&self.inside.craft().spec().plan.airs, &self.opens(), k, self.out.as_ref())
    }
    fn heard_in(&self, plan: &Plan, ear: [f64; 3]) -> Option<Aboard> {
        let (room, open) = (plan.room_of(ear[2])?, self.opens());
        let holes = plan.airs.holes;
        // (Of what rushes, what is most.)
        let most = (0..holes.len().min(HOLES)).max_by(|&a, &b| self.airs.goes[a].abs().total_cmp(&self.airs.goes[b].abs()))?;
        let shut = |of: usize| 1.0 - plan.airs.ways(&open, Some(of))[room];
        let at = plan.doors[most].open.0;
        let leaks = Leaks {
            kg: self.airs.goes[most].abs() as f32,
            wide: holes[most].open(open[most]) as f32,
            off: std::array::from_fn(|k| at[k] + if k == 1 { plan.floor } else { 0.0 } - ear[k]),
            behind: if holes[most].to == Some(room) { 0.0 } else { shut(holes[most].of) as f32 },
        };
        Some(Aboard { air: self.airs.rooms[room], open: plan.airs.ways(&open, None)[room], leaks: (leaks.kg > 0.0).then_some(leaks), behind: shut(holes[0].of) })
    }
    /// Its rooms' air in words, for a copy given orders.
    pub(crate) fn airs_said(&self) -> String {
        let rooms = self.inside.craft().spec().plan.airs.rooms;
        rooms.iter().zip(self.airs.rooms).map(|(r, g)| format!("{} at {:.0} hPa", r.name.to_lowercase(), g.hpa())).collect::<Vec<_>>().join(", ")
    }
}
/// A room's air as the ear is told it.
pub(crate) fn told(g: &Gas) -> sound::place::Air {
    let celsius = (g.kelvin - 273.15) as f32;
    sound::place::Air { density: g.density() as f32, speed: if g.all() > 0.0 { g.sound() as f32 } else { 343.0 }, celsius, damp: 0.5, under_water: false }
}
