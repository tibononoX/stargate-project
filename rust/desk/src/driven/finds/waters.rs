//! A world's waters sought (`finds`): the sea, its shore, a lake's, a river as wide as asked; the ground itself read, from a dry place to a wet one by halves.
use world::map::ways::{angle, face_way, unit};
use world::numbers::covers::covers_of;
use world::tiles::courses::{Of, courses};
use world::tiles::sights::Kind;
use world::worlds::{Here, River};

use super::cells::{across, aside, cells, next_to, none, over, size, told};
use super::said::Water;
use super::{Found, Looks, Sought, V3};
use crate::hud_sights;

/// A shore is found to so many m; one stands so far from the water.
const EDGE: f64 = 2.0;
const DRY: f64 = 6.0;

/// The shore between a dry place and one in the water, and which way inland is by the compass: by the map's heights first, then by the ground itself on both sides of
/// that, farther and farther out, then between them.
pub(super) fn shore(l: &mut Looks, land: V3, sea: V3, wet: impl Fn(&Here) -> bool) -> Option<(V3, f64)> {
    let (radius, place) = (l.place.globe.radius, l.place);
    let between = |a: V3, b: V3, k: f64| unit(core::array::from_fn(|i| a[i] + (b[i] - a[i]) * k));
    let (mut a, mut b) = (0.0, 1.0);
    if place.high(land) > 0.0 && place.high(sea) <= 0.0 {
        for _ in 0..12 {
            let m = 0.5 * (a + b);
            *(if place.high(between(land, sea, m)) > 0.0 { &mut a } else { &mut b }) = m;
        }
    }
    let mut is = |k: f64| l.reads.here(place, between(land, sea, k)).map(|h| wet(&h));
    // (The two sides of it: a kilometre off, then two, four...)
    let (mid, step) = (0.5 * (a + b), 1_000.0 / (angle(land, sea) * radius).max(1.0));
    let first = is(mid)?;
    // (...then the end itself.)
    let (way, end) = if first { (-1.0, 0.0) } else { (1.0, 1.0) };
    let outs = (0..6).map(|k| mid + way * step * f64::from(1 << k)).take_while(|k| (0.0..=1.0).contains(k)).chain([end]);
    let other = outs.into_iter().find(|k| is(*k) == Some(!first))?;
    let (mut dry, mut under) = if first { (other, mid) } else { (mid, other) };
    while (under - dry).abs() * angle(land, sea) * radius > EDGE {
        let m = 0.5 * (dry + under);
        *(if is(m)? { &mut under } else { &mut dry }) = m;
    }
    let (edge, water) = (between(land, sea, dry), between(land, sea, under));
    Some((edge, super::to_there(l.place, water, edge).1))
}

/// A river near a place, if its ground knows of one: the middle of its water, a dry place on its bank, how wide it runs there, m. Of several the widest, or the nearest
/// to as wide as asked.
pub(super) fn river(l: &mut Looks, d: V3, wide: Option<f64>) -> Option<(V3, V3, f64)> {
    // (Its ground tells how far off it is, some 2 km at the most: from the place that knows the best, down to it by smaller and smaller steps.)
    let half = 0.45 * across(l);
    let knows = |l: &mut Looks, there: V3| l.reads.here(l.place, there)?.river.map(|r| (there, r));
    let suits = |r: &River| wide.map_or(-f64::from(r.half), |w| (2.0 * f64::from(r.half) / w).ln().abs());
    let all: Vec<(V3, River)> = match knows(l, d) {
        Some(at) if at.1.off < 3.0 * at.1.half => vec![at],
        at => at.into_iter().chain((1..9).filter_map(|k| knows(l, aside(l, d, over(k, 9, half))))).collect(),
    };
    let (mut at, mut off) = all.into_iter().min_by(|a, b| suits(&a.1).total_cmp(&suits(&b.1))).map(|(at, r)| (at, f64::from(r.off)))?;
    let mut step = off.max(20.0);
    while step > 0.5 && off > 0.3 {
        let next = (0..8).filter_map(|k| {
            let (s, c) = (f64::from(k) * core::f64::consts::FRAC_PI_4).sin_cos();
            let there = aside(l, at, [step * c, step * s]);
            Some((there, f64::from(l.reads.here(l.place, there)?.river?.off)))
        });
        match next.min_by(|a, b| a.1.total_cmp(&b.1)).filter(|b| b.1 < off) {
            Some(better) => {
                (at, off) = better;
                step = step.min(off.max(1.0));
            }
            None => step *= 0.5,
        }
    }
    let h = l.reads.here(l.place, at)?;
    let wide = 2.0 * f64::from(h.river?.half);
    if h.water <= 0.0 || h.sea || off > 0.5 * wide {
        return None;
    }
    // (Its banks: the first dry place, all round.)
    let mut bank = None;
    'far: for r in 1..=40 {
        for k in 0..8 {
            let (s, c) = (f64::from(k) * core::f64::consts::FRAC_PI_4).sin_cos();
            let r = f64::from(r) * (0.1 * wide).max(0.5);
            let there = aside(l, at, [r * c, r * s]);
            // (No bar in it: dry a way back too.)
            if [0.0, 0.5 * DRY, DRY, 15.0, 30.0].iter().all(|back| l.reads.here(l.place, aside(l, at, [(r + back) * c, (r + back) * s])).is_some_and(|h| h.water < -0.05)) {
                bank = Some(there);
                break 'far;
            }
        }
    }
    Some((at, bank?, wide))
}

/// A water: its shore, its bank, or far out over it.
pub(super) fn water(l: &mut Looks, w: Water, s: &Sought) -> Result<Found, String> {
    let (map, on) = (&l.place.mapped.map, covers_of(&l.place.mapped.map));
    if map.kit.no_water > 0.5 {
        return Err(format!("no \"{}\": this world has no water", s.name));
    }
    let n = map.size;
    let mut left = s.nth;
    let mut takes = || {
        left -= 1;
        left == 0
    };
    match w {
        Water::Sea => {
            for (d, _) in cells(l, s.nearest, |k| on[k].is_none().then(|| -f64::from(map.cells[4 * k]))) {
                if let Some(h) = l.reads.here(l.place, d).filter(|h| h.sea && h.water > 0.0)
                    && takes()
                {
                    let says = format!("the sea, {} deep, {}", size(h.water), told(l.place, d));
                    return Ok(Found { at: d, high: h.bed + h.water, size: 0.0, stand: Some(d), far: 0.0, up: 12.0, back: (180.0, 0.0), says });
                }
            }
        }
        Water::Shore => {
            for (d, k) in cells(l, s.nearest, |k| (on[k].is_some() && next_to(k, n).iter().any(|b| on[*b].is_none())).then_some(0.0)) {
                for b in next_to(k, n).into_iter().filter(|b| on[*b].is_none()) {
                    if !l.goes_on(false) {
                        return Err(none(s, s.nth - left.max(1)));
                    }
                    let mid = |k: usize| (k as f64 + 0.5) / n as f64;
                    let sea = l.place.globe.from_map(face_way(b / n / n, mid(b % n), mid(b / n % n)));
                    if let Some(f) = shore(l, d, sea, |h| h.sea && h.water > 0.0).map(|e| by_water(l, e, "the sea's shore"))
                        && takes()
                    {
                        return Ok(f);
                    }
                }
            }
        }
        Water::LakeShore => {
            let kinds = [Kind::Lake, Kind::SaltLake, Kind::FrozenLake];
            for p in hud_sights::found(l.place).into_iter().filter(|p| kinds.contains(&p.kind)) {
                // (Out from its middle by the way that leaves its water first.)
                let wide = 1000.0 * p.size;
                let out = (1..=30).flat_map(|r| (0..8).map(move |k| (0.05 * f64::from(r) * wide, 45.0 * f64::from(k))));
                let dry = out.map(|(far, way)| super::from_there(l.place, p.way, far, way)).collect::<Vec<_>>();
                let dry = dry.into_iter().find(|d| l.goes_on(false) && l.reads.here(l.place, *d).is_some_and(|h| h.water < 0.0));
                if let Some(f) = dry.and_then(|d| shore(l, d, p.way, |h| h.water > 0.0)).map(|e| by_water(l, e, "a lake's shore"))
                    && takes()
                {
                    return Ok(f);
                }
            }
        }
        Water::River => {
            // (The widest first, or those as wide as asked: by what flows through the map's cells.)
            let how = |k: usize| {
                let flow = f64::from(map.water[4 * k + 2]);
                let runs = (on[k].is_some() && flow > 0.0).then(|| world::map::valleys::width_of(flow))?;
                Some(s.wide.map_or(runs.min(400.0), |w| -10.0 * (runs / w).ln().abs()))
            };
            let mut best: Option<(f64, Found)> = None;
            // (The greatest as they are drawn, half their way up; then any.)
            let m = &l.place.mapped;
            let great = if s.wide.is_none() && !s.nearest { courses(&m.plan, &m.map, &m.planes) } else { Vec::new() };
            let great = great.into_iter().filter(|c| c.of == Of::River).map(|c| l.place.globe.from_map(c.along[c.along.len() / 2]));
            for d in great.collect::<Vec<_>>().into_iter().chain(cells(l, s.nearest, how).into_iter().map(|c| c.0)) {
                if !l.goes_on(best.is_some()) {
                    break;
                }
                let Some((mid, bank, wide)) = river(l, d, s.wide) else { continue };
                let Some(h) = l.reads.here(l.place, mid) else { continue };
                let off = s.wide.map_or(0.0, |w| (wide / w).ln().abs());
                let far = angle(mid, bank) * l.place.globe.radius + DRY;
                let way = super::to_there(l.place, mid, bank).1;
                let stand = super::from_there(l.place, mid, far, way);
                // (Broken water, or a bar in it: another.)
                if (1..=20).any(|k| l.reads.here(l.place, super::from_there(l.place, stand, 2.0 * f64::from(k), way)).is_none_or(|h| h.water > 0.0)) {
                    continue;
                }
                let says = format!("a river {wide:.0} m wide, {:.1} m deep, {}", h.water, told(l.place, stand));
                let f = Found { at: mid, high: h.bed + h.water, size: 0.0, stand: Some(stand), far, up: 0.0, back: (180.0, 0.0), says };
                // (Within a fifth of the width asked.)
                if off < 0.2 && takes() {
                    return Ok(f);
                }
                if off >= 0.2 && best.as_ref().is_none_or(|b| off < b.0) {
                    best = Some((off, f));
                }
            }
            if let Some((_, mut f)) = best {
                f.says = format!("none so wide found, the nearest to it: {}", f.says);
                return Ok(f);
            }
        }
    }
    Err(none(s, s.nth - left))
}
/// By a water's edge, a few steps from it, looking over it.
fn by_water(l: &mut Looks, (edge, inland): (V3, f64), what: &str) -> Found {
    let (at, stand) = (super::from_there(l.place, edge, 40.0, inland + 180.0), super::from_there(l.place, edge, DRY, inland));
    let h = l.reads.here(l.place, at);
    let cover = l.reads.here(l.place, stand).map_or(String::new(), |h| format!(", {}", world::tried::ground(h.cover)));
    Found {
        at,
        high: h.map_or(0.0, |h| h.bed + h.water.max(0.0)),
        size: 0.0,
        stand: Some(stand),
        far: 46.0,
        up: 0.0,
        back: (180.0, 0.0),
        says: format!("{what}{cover}, {}", told(l.place, stand)),
    }
}
