//! The Planet Viewer's land from afar (rust-plan/13, step 2: "the pages (which are made, their sizes, …, their colours, the woods' cover)"; the owner,
//! 2026-12-22: "Make sure the planet viewer will be updated to visualize those new changes"): the pages the world's view holds on the card
//! (`world::pieces::afar`, `draw::afar`), read back as they are when one of its steps is shown: how fine the page of each place is, what lies there, what
//! stands there, how much of the ground its woods hide.
use std::sync::Arc;

use desk::card::Card;
use draw::scene::Scene;
use world::map::ways::V3;
use world::pieces::afar::{ACROSS, Afar, LEVELS, SIDE, there};

use super::near::{Asked, Made, ways_of};
use super::{HIGH, Step, WIDE, mix, scaled, way_at};

/// The half size its pages are read back at, 32 points a side: some 6 MB, a pixel of the whole planet's picture still wider than a finest page's.
const SIZE: u32 = 2;
const SHORT: usize = (SIDE >> SIZE) as usize;
/// Where no page is made.
pub(crate) const NONE: [u8; 3] = [45, 48, 55];
/// How fine a place's page is, from the coarsest; none made.
pub(crate) const FINE: [([u8; 3], &str); LEVELS + 1] = [
    ([95, 70, 120], "6 along a face, the coarsest"),
    ([60, 110, 170], "24 along a face"),
    ([80, 170, 120], "48 along a face"),
    ([240, 200, 80], "96 along a face"),
    ([235, 130, 60], "192 along a face"),
    ([225, 90, 120], "384 along a face, the finest"),
    (NONE, "none made: not seen from afar yet"),
];
/// How much of the ground its woods' crowns hide.
pub(crate) const HIDDEN: [(f64, [u8; 3]); 3] = [(0.0, [225, 215, 185]), (0.5, [110, 160, 80]), (1.0, [20, 75, 35])];

/// A world's pages read back: its table (each place's page), then what lies there, what stands there, its woods' numbers (farPages.wgsl `Page_`).
pub struct Pages {
    table: Vec<u32>,
    pictures: [Vec<u8>; 3],
}
/// What a page has of a place: its level; its ground's colour as shown; its woods' crowns', how much of it they hide, how thick they stand, how much of
/// them firs, how much of its open ground is a wood's floor; how much of it is water.
#[derive(Clone, Copy, Debug)]
pub struct There {
    pub level: u8,
    pub lies: [u8; 3],
    pub stands: [u8; 3],
    pub hidden: f64,
    pub thick: f64,
    pub firs: f64,
    pub floor: f64,
    pub water: f64,
}

/// A colour's channel as it is kept (sRGB's curve), as light; and back.
fn light(v: u8) -> f64 {
    let v = f64::from(v) / 255.0;
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}
fn shown(v: f64) -> u8 {
    let v = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
    (v * 255.0).round().clamp(0.0, 255.0) as u8
}

impl Pages {
    pub fn new(table: Vec<u32>, pictures: [Vec<u8>; 3]) -> Pages {
        Pages { table, pictures }
    }
    /// What its finest page has there, the point of it nearest.
    pub fn at(&self, d: V3) -> Option<There> {
        let (leaf, page, on) = there(&self.table, d)?;
        let [x, y] = on.map(|v| ((v * SHORT as f64) as usize).min(SHORT - 1));
        let from = ((page * SHORT + y) * SHORT + x) * 4;
        let [lies, stands, woods] = self.pictures.each_ref().map(|p| p.get(from..from + 4).map_or([0; 4], |v| [v[0], v[1], v[2], v[3]]));
        let part = |v: u8| f64::from(v) / 255.0;
        let hidden = part(stands[3]);
        // (Each kept by as much of it as is seen: told as it is where it is.)
        let whole = |c: [u8; 4], much: f64| [c[0], c[1], c[2]].map(|v| shown(light(v) / much.max(1e-3)));
        let of = |v: u8, much: f64| if much < 0.01 { 0.0 } else { (part(v) / much).min(1.0) };
        Some(There {
            level: leaf.level,
            lies: whole(lies, 1.0 - hidden),
            stands: whole(stands, hidden),
            hidden,
            thick: of(woods[0], hidden),
            firs: of(woods[1], hidden),
            floor: of(woods[2], 1.0 - hidden),
            water: part(lies[3]),
        })
    }
    /// How many of its places have a page, by level from the coarsest.
    pub fn many(&self) -> [usize; LEVELS] {
        let mut from = 0;
        ACROSS.map(|n| {
            let to = from + 6 * (n * n) as usize;
            let many = self.table[from..to].iter().filter(|p| **p > 0).count();
            from = to;
            many
        })
    }
}

/// The world's view's: its pages read back when they are wanted.
#[derive(Default)]
pub struct Paged {
    wanted: bool,
    pub got: Option<Arc<Pages>>,
}
impl Paged {
    /// Its pages wanted: read back before the view's next frame, unless they are as they were read.
    pub fn want(&mut self, afar: &Afar) {
        let places = 0..world::pieces::afar::fades().start;
        self.wanted = self.got.as_ref().is_none_or(|g| g.table[places.clone()] != afar.table[places]);
    }
    /// Read back, waited for, if they are wanted (a few ms): none before the world's land has one baked.
    pub fn beat(&mut self, card: &Card, scene: &Scene, afar: &Afar) {
        if std::mem::take(&mut self.wanted) {
            let pictures = scene.afar_read(&card.device, &card.queue, SIZE).unwrap_or_default();
            self.got = Some(Arc::new(Pages::new(afar.table.clone(), pictures)));
        }
    }
}

/// A step's colour there.
pub fn coloured(step: Step, pages: &Pages, d: V3) -> [u8; 3] {
    let none = NONE;
    let Some(t) = pages.at(d) else { return none };
    match step {
        Step::Fine => FINE[usize::from(t.level).min(LEVELS - 1)].0,
        Step::Lies if t.hidden > 0.98 => mix(none, t.stands, 0.25),
        Step::Lies => t.lies,
        Step::Stands if t.hidden < 0.02 => none,
        Step::Stands => mix(none, t.stands, 0.3 + 0.7 * t.hidden),
        _ => scaled(&HIDDEN, t.hidden),
    }
}
/// A step's picture of the whole planet: four bytes a pixel, rows from its north pole.
pub fn painted(step: Step, seed: u32, pages: &Pages) -> Vec<u8> {
    (0..WIDE * HIGH).flat_map(|p| rgba(coloured(step, pages, way_at(seed, [p % WIDE, p / WIDE])))).collect()
}
/// The same of what is in view, a pixel at a time.
pub fn near(asked: Asked, seed: u32, pages: &Pages) -> Made {
    let (size, ways) = ways_of(&asked, seed);
    let rgba = ways.iter().flat_map(|d| d.map_or([0; 4], |d| rgba(coloured(asked.step, pages, d)))).collect();
    Made { asked, size, rgba, tiles: Vec::new(), shares: Vec::new() }
}
fn rgba([r, g, b]: [u8; 3]) -> [u8; 4] {
    [r, g, b, 255]
}

/// What is told of a place's page: its own lines first.
pub fn told(pages: &Pages, d: V3, radius_km: f64) -> Vec<(String, String)> {
    let Some(t) = pages.at(d) else { return vec![("Its page".into(), "none made".into())] };
    let km = radius_km * 2.0 / f64::from(ACROSS[usize::from(t.level)] * SIDE);
    let hex = |c: [u8; 3]| format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
    let mut lines = vec![
        ("Its page".to_string(), format!("{}, its points {km:.1} km", FINE[usize::from(t.level).min(LEVELS - 1)].1)),
        ("What lies there".into(), format!("{} · {:.0} % of it water", hex(t.lies), 100.0 * t.water)),
    ];
    if t.hidden > 0.01 {
        lines.push(("What stands there".into(), format!("{} · hides {:.0} % of the ground", hex(t.stands), 100.0 * t.hidden)));
        lines.push(("Its woods".into(), format!("{:.0} % thick · {:.0} % firs", 100.0 * t.thick, 100.0 * t.firs)));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::map::ways::face_way;

    /// What a page keeps is told back as it was before it was kept by as much of it as is seen; where there is no page, none.
    #[test]
    fn a_page_is_told_back_as_it_was_kept() {
        let mut table = vec![0; world::pieces::afar::TABLE];
        // (The coarsest level's first place of the first face: the second page.)
        table[0] = 2;
        let (ground, crowns, hidden) = ([200u8, 150, 100], [40u8, 80, 50], 0.6);
        let mut pictures = [0, 1, 2].map(|_| vec![0u8; 2 * SHORT * SHORT * 4]);
        for p in pictures[0][SHORT * SHORT * 4..].chunks_exact_mut(4) {
            p.copy_from_slice(&[shown(light(ground[0]) * 0.4), shown(light(ground[1]) * 0.4), shown(light(ground[2]) * 0.4), 51]);
        }
        for p in pictures[1][SHORT * SHORT * 4..].chunks_exact_mut(4) {
            p.copy_from_slice(&[shown(light(crowns[0]) * hidden), shown(light(crowns[1]) * hidden), shown(light(crowns[2]) * hidden), (hidden * 255.0) as u8]);
        }
        for p in pictures[2][SHORT * SHORT * 4..].chunks_exact_mut(4) {
            p.copy_from_slice(&[(0.3 * 255.0) as u8, (0.15 * 255.0) as u8, 0, 0]);
        }
        let pages = Pages::new(table, pictures);
        let t = pages.at(face_way(0, 0.05, 0.05)).expect("its page");
        let close = |a: [u8; 3], b: [u8; 3]| (0..3).all(|k| a[k].abs_diff(b[k]) <= 3);
        assert!(t.level == 0 && close(t.lies, ground) && close(t.stands, crowns), "{t:?}");
        assert!((t.hidden - 0.6).abs() < 0.01 && (t.thick - 0.5).abs() < 0.02 && (t.firs - 0.25).abs() < 0.02 && (t.water - 0.2).abs() < 0.01, "{t:?}");
        assert!(pages.at(face_way(0, 0.5, 0.5)).is_none() && pages.at(face_way(3, 0.05, 0.05)).is_none());
        assert_eq!(pages.many(), [1, 0, 0, 0, 0, 0]);
        assert_eq!(coloured(Step::Fine, &pages, face_way(0, 0.05, 0.05)), FINE[0].0);
        assert_eq!(coloured(Step::Lies, &pages, face_way(3, 0.5, 0.5)), NONE);
    }
}
