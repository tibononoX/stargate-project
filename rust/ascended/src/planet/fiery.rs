//! A planet's volcanoes and craters as the Planet Viewer draws them over its map (the web's planet viewer drew them over its relief; the owner,
//! 2026-12-22: "Wait, we don't simulate volcanoes anymore??"): its big volcanoes (`MapPlan::volcanoes`: over its hot spots, chains carried off along
//! its plates, the youngest over the plume; along its arcs and rifts; shields and paterae on one crust), ringed by their state, each chain joined; the
//! live ones (`GlobeMap::fires`) filled; its big craters (`MapPlan::craters`), young pale, old deep blue; and what is under the pointer.
use egui::{Color32, Painter, Rect, Stroke};
use world::map::volcanoes::{Kind, State, Volcano};
use world::map::ways::V3;
use world::worlds::Mapped;

use super::drawn::{Look, drawn_at, flat, globe};

/// The colours of their states, of the live ones, of chains, of young and old craters.
pub const ACTIVE: [u8; 3] = [255, 70, 40];
pub const DORMANT: [u8; 3] = [255, 170, 60];
pub const EXTINCT: [u8; 3] = [200, 200, 200];
pub const CHAIN: [u8; 3] = [255, 120, 60];
pub const YOUNG: [u8; 3] = [235, 225, 200];
pub const OLD: [u8; 3] = [60, 90, 200];

/// The cells that may hold small volcanoes: an arc's or a rift's vents; seamounts on the deep floor.
pub const VENTS: [u8; 3] = [230, 110, 60];
pub const SEAMOUNTS: [u8; 3] = [160, 100, 210];
/// Its key.
pub const KEY: [([u8; 3], &str); 9] = [
    (ACTIVE, "ringed: active"),
    (DORMANT, "dormant"),
    (EXTINCT, "extinct"),
    (ACTIVE, "filled: alight in the game"),
    (CHAIN, "a hot spot's chain, dashed"),
    (YOUNG, "a young crater"),
    (OLD, "an old crater"),
    (VENTS, "may hold small vents"),
    (SEAMOUNTS, "may hold seamounts"),
];

/// A cell's ground under them: its height dimmed, tinted where it may hold small volcanoes.
pub fn ground(plan: &world::map::MapPlan, c: usize, height: [u8; 3]) -> [u8; 3] {
    let dim = super::mix(height, [70, 70, 70], 0.55);
    let v = plan.volcanic.get(c).copied().unwrap_or(0);
    if v & world::map::VENTS != 0 {
        super::mix(dim, VENTS, 0.6)
    } else if v & world::map::DEEP != 0 {
        super::mix(dim, SEAMOUNTS, 0.2)
    } else {
        dim
    }
}

fn colour([r, g, b]: [u8; 3], alpha: f32) -> Color32 {
    Color32::from_rgb(r, g, b).gamma_multiply(alpha)
}

/// How wide so many radians of the planet are drawn, px.
fn pixels(look: Look, r: Rect, radians: f64) -> f32 {
    if look.globe { radians as f32 * globe(r, look.near).1 } else { radians as f32 * flat(r, look.near).width() / std::f32::consts::TAU }
}

/// Its volcanoes and craters drawn over its map: craters first, under its volcanoes.
pub fn drawn(p: &Painter, mapped: &Mapped, look: Look, r: Rect) {
    let seed = mapped.facts.seed;
    let at = |w: V3| drawn_at(seed, look, r, w);
    for c in &mapped.plan.craters {
        let Some(x) = at(c.at) else { continue };
        let tone = if c.age == 0.0 { YOUNG } else { OLD };
        p.circle_stroke(x, pixels(look, r, c.crater).max(2.0), Stroke::new(1.2, colour(tone, 0.9)));
    }
    let big = &mapped.plan.volcanoes;
    let wide = if look.globe { f32::INFINITY } else { flat(r, look.near).width() / 4.0 };
    for (k, v) in big.iter().enumerate() {
        let next = big.get(k + 1).filter(|n| n.chain >= 0 && n.chain == v.chain);
        if let (Some(n), Some(a)) = (next, at(v.at))
            && let Some(b) = at(n.at).filter(|b| (b.x - a.x).abs() < wide)
        {
            p.add(egui::Shape::dashed_line(&[a, b], Stroke::new(1.2, colour(CHAIN, 0.6)), 3.0, 3.0));
        }
        let Some(x) = at(v.at) else { continue };
        let tone = match v.state {
            State::Active => ACTIVE,
            State::Dormant => DORMANT,
            State::Extinct => EXTINCT,
        };
        p.circle_stroke(x, pixels(look, r, v.wide).max(2.0), Stroke::new(1.5, colour(tone, if v.state == State::Extinct { 0.45 } else { 0.95 })));
    }
    for f in &mapped.map.fires {
        if let Some(x) = at(f.at) {
            p.circle_filled(x, 3.5, colour(if f.active { ACTIVE } else { DORMANT }, 0.95));
        }
    }
}

/// A volcano's kind in words.
pub fn kind_of(k: Kind) -> &'static str {
    match k {
        Kind::Shield => "a shield volcano",
        Kind::Giant => "a giant shield",
        Kind::Swell => "a hot spot's swell",
        Kind::Strato => "a stratovolcano",
        Kind::Caldera => "a caldera",
        Kind::Patera => "a patera",
        Kind::Seamount => "a seamount",
        Kind::Impact => "an impact crater",
        Kind::Basin => "an impact basin",
    }
}

/// The nearest of its big volcanoes or craters whose foot the way is in, and how it is told.
pub fn under(mapped: &Mapped, d: V3) -> Option<String> {
    let off = |v: &Volcano| (d[0] * v.at[0] + d[1] * v.at[1] + d[2] * v.at[2]).clamp(-1.0, 1.0).acos();
    // (Its great craters as its rivers filled them.)
    let bowls = &mapped.planes.bowls;
    let v = bowls.volcanoes.iter().chain(&bowls.craters).filter(|v| off(v) <= v.wide.max(v.crater)).min_by(|a, b| off(a).total_cmp(&off(b)))?;
    let km = mapped.map.radius_km;
    let state = match (v.kind, v.state) {
        (Kind::Impact | Kind::Basin, _) => {
            if v.age == 0.0 {
                "young"
            } else {
                "old"
            }
        }
        (_, State::Active) => "active",
        (_, State::Dormant) => "dormant",
        (_, State::Extinct) => "extinct",
    };
    let crater = if v.crater > 0.0 { format!(", its crater {:.1} km across, {:.0} m deep", 2.0 * v.crater * km, v.deep) } else { String::new() };
    let live = mapped.map.fires.iter().any(|f| (f.at[0] * v.at[0] + f.at[1] * v.at[1] + f.at[2] * v.at[2]) > (0.5 * v.wide).cos());
    Some(format!("{}, {state}{} · {:.0} km across, {:.0} m high{crater}", kind_of(v.kind), if live { ", alight" } else { "" }, v.wide * km, v.high))
}
