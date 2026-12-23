//! What is known of a model shown: how big it is, of how many triangles; the jumper's four levels counted on the pool, the once; a rock's or a
//! plant's middle and reach.
use base::jobs::{Asked, Need, Pool, State};
use forms::jumper::hull::{Jumper, make_jumper};
use forms::jumper::mesh::STRIDE;
use forms::jumper::shape::{SHAPE, size};

use super::Model;
use crate::view::View;

/// The jumper's triangles at each level, once counted.
#[derive(Default)]
pub struct Counted {
    asked: Option<Asked<[usize; 4]>>,
    pub levels: Option<[usize; 4]>,
}

fn triangles(j: &Jumper) -> usize {
    let parts = [&j.outside, &j.fore, &j.aft, &j.ramp].into_iter().chain(j.pods.iter().map(|p| &p.data));
    let parts = parts.chain(j.weapons.iter().map(|w| &w.data)).chain(j.leaves.iter().map(|l| &l.data));
    parts.map(Vec::len).sum::<usize>() / STRIDE / 3
}
impl Counted {
    pub fn beat(&mut self, pool: &Pool) {
        if self.levels.is_some() {
            return;
        }
        let asked = self.asked.get_or_insert_with(|| pool.ask(Need::Ahead, |_| core::array::from_fn(|k| triangles(&make_jumper(&SHAPE, k)))));
        if let State::Done(levels) = asked.take() {
            (self.levels, self.asked) = (Some(levels), None);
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
        Some(Thing { size, middle: ball.centre.map(|c| c * size), radius: ball.radius * size })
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
        Model::Man => vec![("Made of", count(view.flown.walking.person.as_ref().map(desk::personed::Personed::triangles)))],
        Model::Jumper => {
            let [long, wide, tall, _] = size();
            let mut all = vec![("Size, its pods in", format!("{long} m long, {wide} m wide, {tall} m tall"))];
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
