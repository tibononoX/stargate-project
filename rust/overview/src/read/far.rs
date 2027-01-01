//! What the laptop's processor, graphics card and memories are at, on the desktop (the owner, 2027-01-01: "Can we have live laptop stats display on the desktop"):
//! its own overview writes them as it takes them, its script sends them over the line held open (`joined`), and they are kept beside the turns for who draws them.
use std::path::Path;

use serde_json::{Value, json};

use crate::live::Live;

/// There, by its overview; here, as they came.
const THERE: &str = "overview-live.json";
const HERE: &str = "laptop-live.json";
/// So old, they are told no more, ms.
const HOLDS: i64 = 10_000;

/// Parts from 0 to 1; GB taken and in all; °C and watts, where they are told.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Dials {
    pub processor: f32,
    pub heat: Option<f32>,
    pub watts: Option<f32>,
    pub memory: [f32; 2],
    /// None, no graphics card that tells.
    pub card: Option<Card>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Card {
    pub load: f32,
    pub memory: [f32; 2],
    pub heat: f32,
    pub watts: f32,
}
/// How much of it is taken, from 0 to 1.
pub fn part([taken, all]: [f32; 2]) -> f32 {
    if all > 0.0 { (taken / all).clamp(0.0, 1.0) } else { 0.0 }
}

/// On the laptop: its last sample, for its script.
pub fn tell(dir: &Path, live: &Live) {
    let Some(p) = live.points.last() else { return };
    let card = live.card.as_ref().map(|c| json!({ "load": p.card, "memory": c.memory, "heat": c.heat, "watts": c.watts }));
    let heat = live.heat.map(|h| h.heat);
    put(dir, THERE, &json!({ "processor": p.processor, "heat": heat, "watts": live.heat.and_then(|h| h.watts), "memory": live.memory, "card": card }));
}
/// On the desktop: what came over the line, at `now`.
pub(super) fn hear(dir: &Path, told: &Value, now: i64) {
    put(dir, HERE, &json!({ "at": now, "live": told }));
}
/// Whole or not at all, for who reads it meanwhile.
fn put(dir: &Path, name: &str, what: &Value) {
    let next = dir.join(format!("{name}.next"));
    if std::fs::write(&next, what.to_string()).is_ok() {
        std::fs::rename(next, dir.join(name)).ok();
    }
}
/// What it is at; none, it has not said so for a while.
pub fn look(dir: &Path, now: i64) -> Option<Dials> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(dir.join(HERE)).ok()?).ok()?;
    ((now - v.get("at")?.as_i64()?).abs() < HOLDS).then(|| dials(v.get("live")?)).flatten()
}
fn dials(v: &Value) -> Option<Dials> {
    let one = |v: &Value, key: &str| v.get(key).and_then(Value::as_f64).map(|n| n as f32);
    let two = |v: &Value| Some([v.get("memory")?.get(0)?.as_f64()? as f32, v.get("memory")?.get(1)?.as_f64()? as f32]);
    let card = |c: &Value| Some(Card { load: one(c, "load")?, memory: two(c)?, heat: one(c, "heat")?, watts: one(c, "watts")? });
    Some(Dials { processor: one(v, "processor")?, heat: one(v, "heat"), watts: one(v, "watts"), memory: two(v)?, card: v.get("card").and_then(card) })
}
