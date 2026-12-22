//! The Nature Viewer's low cacti (docs/ascended-editor-plan/04-the-phases.md, A6): the plant maker's four low forms (`forms::flora::cacti`), the
//! world's own where it has the form, else made on its column's place from its seed; sown on the card past the world's own kinds and stood at the
//! page's spot by the game's own door (`Flown::sow_shown`, `Flown::show_things`), drawn by its own programs as it draws the world's.
use std::f64::consts::PI;

use base::jobs::{Asked, Need, Pool, State};
use desk::lying::ShownThing;
use egui::Ui;
use forms::flora::cacti::{LOW_FORMS, LowCactus};
use ui::look;
use world::moment::gate_foot::GateFoot;

use crate::families::cacti::Read;
use crate::families::rows::fact;
use crate::orbit::Aim;

/// What is shown of a low form: one, twelve of it at the sizes it stands at, the four forms side by side.
pub const SHOWN: [&str; 3] = ["One cactus", "Twelve of its form", "Its four forms"];
/// How it is looked at: round it, how far down, radians.
const ROUND: f64 = 0.7;
const LIFT: f64 = -0.3;

/// The four low forms on a world, in `LOW_FORMS`' order: its own where it has that form (`tree` 0), else made there from its seed and `tree`.
pub fn lows_of(r: &Read, tree: u32) -> Vec<LowCactus> {
    let seed = r.seed.wrapping_add(tree.wrapping_mul(7919));
    LOW_FORMS
        .iter()
        .map(|(_, form)| match r.low.iter().find(|k| k.form == *form).filter(|_| tree == 0) {
            Some(own) => own.clone(),
            None => LowCactus::of_in(*form, seed, &r.place, &r.world, &r.lows[*form as usize]),
        })
        .collect()
}

/// Where each stands, m from the spot: which of `kinds`, its offset east and south, its height (m: its model is a metre high) and its turn.
/// One: the chosen at its own height; twelve of it in two rows of six, from its least to its most as it stands; its four forms in a row.
pub fn laid_out(kinds: &[LowCactus], chosen: usize, shown: usize) -> Vec<(usize, [f64; 2], f64, f64)> {
    let k = &kinds[chosen];
    let golden = PI * (3.0 - 5f64.sqrt());
    let spread = |n: usize, room: f64, i: usize| (i as f64 - (n as f64 - 1.0) / 2.0) * room;
    match shown {
        1 => {
            let sizes: Vec<f64> = (0..12).map(|i| k.sized[0] + k.sized[1] * ((7 * i) % 12) as f64 / 11.0).collect();
            let room = 1.3 * k.wide * (k.sized[0] + k.sized[1]) / k.tall.max(0.01) + 0.3;
            sizes.iter().enumerate().map(|(i, s)| (chosen, [spread(6, room, i % 6), (i / 6) as f64 * room], *s, i as f64 * golden)).collect()
        }
        2 => {
            let room = kinds.iter().map(|k| k.wide).fold(0.0, f64::max) * 1.3 + 0.3;
            (0..kinds.len()).map(|i| (i, [spread(kinds.len(), room, i), 0.0], kinds[i].tall, 0.0)).collect()
        }
        _ => vec![(chosen, [0.0, 0.0], k.tall, 0.0)],
    }
}

/// The low cacti asked, sown and stood; where they wait for the card and the ground.
#[derive(Default)]
pub struct Low {
    asking: Option<Asked<Vec<LowCactus>>>,
    pub kinds: Vec<LowCactus>,
    /// Waiting to be stood (their kinds on the card, their ground read), and how: which is chosen, what is shown; whether the eye is framed on
    /// them then.
    standing: Option<((usize, usize), bool)>,
    reader: Option<GateFoot>,
}
impl Low {
    /// The four forms made on the pool, sown once made.
    pub fn ask(&mut self, pool: &Pool, r: &Read, tree: u32) {
        let r = r.clone();
        self.asking = Some(pool.ask(Need::UnderTheFeet, move |_| lows_of(&r, tree)));
    }
    /// Shown otherwise (which is chosen, what is shown): stood again once their kinds and their ground are there, the eye framed on them again
    /// or left as it was turned (tried).
    pub fn stand(&mut self, how: (usize, usize), frame: bool) {
        self.standing = Some((how, frame || self.standing.is_some_and(|s| s.1)));
    }
    /// None shown: they leave the view.
    pub fn gone(&mut self, view: &mut crate::view::View) {
        view.flown.show_things(&[]);
        self.standing = None;
    }
    pub fn waits(&self) -> bool {
        self.asking.is_some() || self.standing.is_some()
    }
    /// Each frame: those made sown; once their kinds are on the card and the ground is read where they stand, stood there and looked at.
    pub fn beat(&mut self, view: &mut crate::view::View, spot: [f64; 2]) {
        if let Some(a) = &mut self.asking
            && let State::Done(kinds) = a.take()
        {
            view.flown.sow_shown(kinds.clone());
            (self.kinds, self.asking) = (kinds, None);
        }
        let (Some(((chosen, shown), frame)), None) = (self.standing, &self.asking) else { return };
        // (The eye sent far off before: back first, or their ground is never there to stand them on.)
        if let Some(o) = view.orbit.as_mut().filter(|o| o.away()) {
            o.home(Aim { at: spot, high: 1.0, round: ROUND, lift: LIFT, far: 8.0 });
        }
        let at = view.flown.shown_kinds().start;
        if view.flown.shown_kinds().len() < self.kinds.len() || self.kinds.is_empty() {
            return;
        }
        let reader = self.reader.get_or_insert_with(|| GateFoot::new(view.flown.over.place()));
        let mut things = Vec::new();
        let (mut reach, mut tallest) = (0f64, 0f64);
        for (k, [x, z], size, turn) in laid_out(&self.kinds, chosen.min(self.kinds.len() - 1), shown) {
            let place = [spot[0] + x, spot[1] + z];
            // (The land's height where it stands; none till its squares are there: asked again next frame.)
            let Some(foot) = crate::stood::land_at(&view.flown, reader, place) else { return };
            things.push(ShownThing { kind: at + k, at: place, foot, size, turn });
            (reach, tallest) = (reach.max(x.hypot(z) + 0.5 * self.kinds[k].wide * size / self.kinds[k].tall.max(0.01)), tallest.max(size));
        }
        view.flown.show_things(&things);
        let middle = things.iter().fold([0.0; 2], |m, t| [m[0] + t.at[0] / things.len() as f64, m[1] + t.at[1] / things.len() as f64]);
        if let Some(o) = view.orbit.as_mut().filter(|_| frame) {
            o.home(Aim { at: middle, high: 0.5 * tallest, round: ROUND, lift: LIFT, far: (1.1 * reach + 1.2 * tallest).max(2.5) });
        }
        self.standing = None;
    }
    /// The chosen form's facts.
    pub fn facts(&self, ui: &mut Ui, chosen: usize, own: bool) {
        look::heading(ui, "Measured");
        let Some(k) = self.kinds.get(chosen) else {
            fact(ui, "Growing", "…", look::SECOND);
            return;
        };
        fact(ui, "Of", if own { "this world's own" } else { "made on this world" }, look::TEXT);
        fact(ui, "Height", &format!("{:.2} m alone; {:.2} to {:.2} m as it stands", k.tall, k.sized[0], k.sized[0] + k.sized[1]), look::TEXT);
        fact(ui, "Across", &format!("{:.2} m", k.wide), look::TEXT);
        let parts = if k.parts == 1 { "1".to_string() } else { format!("{}", k.parts) };
        let ribs = if k.ribs == 0 { "no ribs".to_string() } else { format!("{} ribs", k.ribs) };
        fact(ui, "Parts", &format!("{parts}; {ribs}"), look::TEXT);
        fact(ui, "Spines", &format!("{:.0} % of it", 100.0 * k.spines), look::TEXT);
        fact(ui, "Lives through", &format!("{:.0} °C at the coldest", k.cold), look::TEXT);
    }
}
