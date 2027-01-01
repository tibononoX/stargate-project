//! What the ground is where one of the player's own places stands (`super`), read by a job: how high it is; for a place to be marked, where a look meets the land and what is there.
use std::sync::Arc;

use base::jobs::Wanted;
use sim::places::V3;
use world::worlds::Placed;

use crate::displays::heights::Reads;
use crate::displays::point::{Ray, STEPS, STEPS_ON_FOOT, met_along};
use crate::hud_land::cover_name;

/// A place to be marked: where a look meets the ground, or a way from the planet's middle.
pub enum There {
    Met(Ray),
    /// The same on foot, something standing so far along it, m: there, or on the ground if that is nearer.
    Look(Ray, Option<f64>),
    Way(V3),
}
#[derive(Default)]
pub struct Marking {
    pub reads: Reads,
    pub ask: Option<(Arc<Placed>, There)>,
    pub got: Option<(V3, String)>,
}
/// Its job: the way to the place, and what is there.
pub fn looked(r: &mut Marking, wanted: &Wanted<'_>) {
    let Some((place, there)) = r.ask.take() else { return };
    let found = match there {
        There::Met(ray) => met_along(&mut r.reads, &place, ray, (wanted, STEPS)).map(|(_, way, g)| (way, Some(g))),
        There::Look((eye, ahead), stands) => {
            let ground = met_along(&mut r.reads, &place, (eye, ahead), (wanted, STEPS_ON_FOOT)).filter(|g| stands.is_none_or(|s| g.0 <= s));
            let at = || {
                let p: V3 = core::array::from_fn(|k| eye[k] + ahead[k] * stands.unwrap_or(0.0));
                let long = base::sums::length(p);
                p.map(|v| v / long)
            };
            ground.map(|(_, way, g)| (way, Some(g))).or_else(|| stands.map(|_| (at(), r.reads.here(&place, at()))))
        }
        There::Way(way) => Some((way, r.reads.here(&place, way))),
    };
    r.got = found.map(|(way, g)| (way, g.map_or_else(String::new, |g| if g.sea { "sea".into() } else if g.water > 0.0 { "water".into() } else { cover_name(g.cover).to_lowercase() })));
}
#[derive(Default)]
pub struct Room {
    pub reads: Reads,
    pub ask: Option<(Arc<Placed>, V3)>,
    pub high: Option<f64>,
}
/// The job: the ground under one of them.
pub fn read(r: &mut Room, _: &Wanted<'_>) {
    r.high = r.ask.take().and_then(|(place, way)| r.reads.at(&place, way)).map(|h| h.0);
}

