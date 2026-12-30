//! What is known of a model shown: how big it is, of how many triangles; a ship's four levels counted on the pool, the once; a rock's or a
//! plant's middle and reach.
use base::jobs::{Asked, Need, Pool, State};
use sim::craft::Craft;
use forms::jumper::hull::Jumper;
use forms::jumper::mesh::STRIDE;
use forms::jumper::shape::size;

use super::Model;
use crate::view::View;

/// A ship's triangles at each level, once counted, and how big it is.
#[derive(Default)]
pub struct Counted {
    of: Craft,
    asked: Option<Asked<([usize; 4], [f64; 3], [[f64; 3]; 2])>>,
    pub levels: Option<[usize; 4]>,
    size: [f64; 3],
    /// The box of its hull as it is made, in its own frame: its least corner and its greatest.
    pub holds: Option<[[f64; 3]; 2]>,
}

fn triangles(j: &Jumper) -> usize {
    let parts = [&j.outside, &j.fore, &j.aft, &j.ramp].into_iter().chain(j.pods.iter().map(|p| &p.data));
    let parts = parts.chain(j.weapons.iter().map(|w| &w.data)).chain(j.leaves.iter().map(|l| &l.data)).chain(j.moved.iter().map(|m| &m.data));
    parts.map(Vec::len).sum::<usize>() / STRIDE / 3
}
impl Counted {
    /// How long, wide and high it is as it is made, once counted (a ship with wings: out).
    pub fn flying(&self) -> Option<[f64; 3]> {
        self.levels.map(|_| self.size)
    }
    pub fn beat(&mut self, of: Craft, pool: &Pool) {
        if self.of != of {
            *self = Counted { of, ..Counted::default() };
        }
        if self.levels.is_some() {
            return;
        }
        let asked = self.asked.get_or_insert_with(|| pool.ask(Need::Ahead, move |_| {
            let all: [Jumper; 4] = core::array::from_fn(|k| (of.spec().model)(k));
            (all.each_ref().map(triangles), forms::teltak::size(&all[0]), [all[0].lo, all[0].hi])
        }));
        if let State::Done((levels, size, holds)) = asked.take() {
            (self.levels, self.size, self.holds, self.asked) = (Some(levels), size, Some(holds), None);
        }
    }
}

/// A rock or a small plant as it is shown: its world's own, at the middle of its sizes there. Its size; its middle from its foot and how far it reaches
/// round that, m. None: its world has none of that number, or it is not made yet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thing {
    pub size: f64,
    pub middle: [f64; 3],
    pub radius: f64,
}
impl Thing {
    pub fn of(view: &View, kind: usize) -> Option<Thing> {
        let lying = view.flown.forest().things();
        let ball = lying.ball(kind).filter(|b| b.radius > 0.0)?;
        let [least, more] = lying.sized(kind);
        // (A stone's are by its world's law, not by its kind's: a metre, its ball's own.)
        let size = if least + more > 0.0 { least + more / 2.0 } else { 1.0 };
        // (Seen alone, a stone shows what its ground hides too, about as much as what is over it: its middle is at that ground, not its ball's over it.)
        let middle = if forms::things::stone_of(kind).is_some() { [0.0; 3] } else { ball.centre.map(|c| c * size) };
        Some(Thing { size, middle, radius: ball.radius * size })
    }
}

/// So many in threes: 51,776.
pub fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (k, c) in digits.chars().enumerate() {
        if k > 0 && (digits.len() - k).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// A model's facts, each its name and its words.
pub fn of(model: Model, view: &View, (counted, kind): (&Counted, usize)) -> Vec<(&'static str, String)> {
    let count = |n: Option<usize>| n.map_or("not made yet".to_string(), |n| format!("{} triangles", thousands(n)));
    match model {
        Model::Gate => vec![("Size", "6.7 m across".into()), ("Made of", count(view.flown.gated.as_ref().map(desk::gated::Gated::triangles)))],
        Model::Dhd => vec![("Made of", count(view.flown.gated.as_ref().and_then(|g| g.dhd.as_ref()).map(desk::dhded::Dhded::triangles)))],
        Model::Man | Model::Woman => vec![("Made of", count(view.flown.walking.person.as_ref().map(desk::personed::Personed::triangles)))],
        Model::Jumper | Model::Teltak => {
            let mut all = Vec::new();
            if model == Model::Jumper {
                let [long, wide, tall, _] = size();
                all.push(("Size, its pods in", format!("{long} m long, {wide} m wide, {tall} m tall")));
            } else if counted.levels.is_some() {
                let [long, wide, tall] = counted.size;
                all.push(("Size, its wings out", format!("{long} m long, {wide} m wide, {tall} m tall")));
            }
            match counted.levels {
                Some(l) => all.push(("Triangles by level", l.map(thousands).join(" · "))),
                None => all.push(("Triangles by level", "counting…".into())),
            }
            if let Some(k) = view.flown.ship_level() {
                all.push(("Drawn at", format!("level {k}")));
            }
            all
        }
        Model::Thing => {
            let [least, more] = view.flown.forest().things().sized(kind);
            vec![("Size in the game", if least + more > 0.0 { format!("{least:.2} to {:.2} m", least + more) } else { "by its world's law of stones".into() })]
        }
    }
}
