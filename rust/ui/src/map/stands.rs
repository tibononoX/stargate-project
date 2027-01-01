//! What stands on a world, as the star map shows it at a glance (docs/rust-plan/31-the-maps/03-one-zoom.md; the owner, 2026-12-29: "objects like Gate and ships need to be highlighted so
//! the user can know where those are just by looking"): the gate and the ships, bright, always as large on the screen, named, in a row where they stand together, dimmed with an arrow where
//! they are out of sight; the sights, smaller and quieter, an icon a kind (`sights.rs`); the card of the one picked; each kind put out or shown by its icon over their list.
use std::sync::Arc;

use egui::{Align2, Color32, Pos2, Rect, Sense, Shape, Stroke, Ui, UiBuilder, Vec2, pos2, vec2};
use sim::craft::{Craft, ShipId};
use sim::places::{Place, System};
use sim::way::{self, To};

use super::going;
use super::marked::{self, Marked, Own};
use super::sights::{self, Sight};
use super::{Map, along, ground, latitude_longitude, metres};
use crate::look::{self, AMBER, CYAN, SECOND, TEXT, UNIT, WHITE};

/// A ship as the map is told it: its name; the system it is in, by its gate's seed, and the body it stands on, as a place names it; where on it, latitude and longitude, degrees (none: not
/// known yet); standing, or in the air; ever moved from its place by its gate.
#[derive(Clone, Debug, PartialEq)]
pub struct Ship {
    pub id: ShipId,
    pub name: String,
    pub seed: u32,
    pub body: String,
    pub at: Option<[f64; 2]>,
    pub stands: bool,
    pub moved: bool,
}
/// All the map is told of what stands on the worlds: the ships, the one one sits in left out (it is where one is); the sights of the world one is on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stands {
    pub ships: Vec<Ship>,
    pub sights: Arc<Vec<Sight>>,
}
impl Stands {
    /// The ships on a body.
    pub(super) fn on<'a>(&'a self, seed: u32, body: &'a str) -> impl Iterator<Item = &'a Ship> {
        self.ships.iter().filter(move |s| s.seed == seed && s.body == body)
    }
    pub(super) fn ship(&self, id: ShipId) -> Option<&Ship> {
        self.ships.iter().find(|s| s.id == id)
    }
}
/// One of what stands there: the gate, a ship, a sight by its place in the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum What {
    Gate,
    Ship(ShipId),
    Sight(usize),
}
/// The kinds that are put out or shown together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    Gate,
    Ships,
    Sights,
    Marks,
}
impl Sort {
    pub const ALL: [Sort; 4] = [Sort::Gate, Sort::Ships, Sort::Sights, Sort::Marks];
    fn name(self) -> &'static str {
        ["The Stargate", "Ships", "Sights", "Your marks"][self as usize]
    }
    fn draws(self, p: &egui::Painter, at: Pos2, size: f32, c: Color32, alpha: f32) {
        match self {
            Sort::Gate => ground::icon(p, at, size, false, alpha),
            Sort::Ships => ship(p, at, size, Craft::Jumper, look::faded(WHITE, alpha)),
            Sort::Sights => sights::icon(p, at, size, sights::Kind::Peak, look::faded(c, alpha)),
            Sort::Marks => marked::icon(p, at, size, sim::places::store::Icon::Pin, look::faded(c, alpha)),
        }
    }
}
/// What the map keeps of them while the game runs: the kinds put out; the one picked, and the one its ball is to turn to.
#[derive(Clone, Debug, Default)]
pub struct Stood {
    pub off: [bool; 4],
    pub picked: Option<What>,
    pub to: Option<What>,
}
impl Stood {
    pub fn shows(&self, k: Sort) -> bool {
        !self.off[k as usize]
    }
}

/// How large the gate and the ships are on a map, points; how far apart in a row.
const SIZE: f32 = 23.0;
const STEP: f32 = 29.0;
/// The ships' own outlines from above, from the nose (-1, up) to the tail (1): how far along, how far out, in half lengths. Held to their models by `the_ships_outlines_are_their_models`.
const JUMPER: &[[f32; 2]] = &[[-1.0, 0.37], [-0.9, 0.394], [0.7, 0.385], [0.82, 0.36], [0.93, 0.3], [1.0, 0.24]];
#[allow(clippy::approx_constant, reason = "0.318 is a place, not one over pi")]
const TELTAK: &[[f32; 2]] = &[
    [-1.0, 0.04],
    [-0.95, 0.1],
    [-0.73, 0.18],
    [-0.485, 0.255],
    [-0.39, 0.318],
    [-0.262, 0.411],
    [-0.22, 0.51],
    [-0.2, 0.65],
    [0.25, 0.656],
    [0.47, 0.641],
    [0.64, 0.603],
    [0.81, 0.551],
    [0.88, 0.485],
    [0.94, 0.4],
    [1.0, 0.2],
];
/// A line inside each, drawn on either side: the jumper's windshield and its roof's edge; the Tel'tak's hull between its wings.
fn within(craft: Craft) -> &'static [[f32; 2]] {
    match craft {
        Craft::Jumper => &[[-0.96, 0.33], [-0.21, 0.24], [-0.21, 0.0], [-0.21, 0.24], [0.8, 0.24]],
        Craft::Teltak => &[[-0.2, 0.27], [0.0, 0.29], [0.2, 0.46]],
    }
}
pub fn outline(craft: Craft) -> &'static [[f32; 2]] {
    match craft {
        Craft::Jumper => JUMPER,
        Craft::Teltak => TELTAK,
    }
}
/// A ship by its own outline, its nose up, `size` points long: filled faintly, its edge bright.
pub fn ship(p: &egui::Painter, at: Pos2, size: f32, craft: Craft, colour: Color32) {
    let (k, half) = (size * 0.5, outline(craft));
    let on = |[y, x]: [f32; 2], side: f32| at + vec2(x * side, y) * k;
    for two in half.windows(2) {
        let quad = vec![on(two[0], -1.0), on(two[0], 1.0), on(two[1], 1.0), on(two[1], -1.0)];
        p.add(Shape::convex_polygon(quad, look::faded(colour, 0.3), Stroke::NONE));
    }
    for side in [-1.0, 1.0] {
        p.add(Shape::line(within(craft).iter().map(|h| on(*h, side)).collect(), Stroke::new((size / 24.0).max(0.8), look::faded(colour, 0.7))));
    }
    let round = half.iter().map(|h| on(*h, 1.0)).chain(half.iter().rev().map(|h| on(*h, -1.0))).collect();
    p.add(Shape::closed_line(round, Stroke::new((size / 15.0).max(1.1), colour)));
}

/// One of those never lost, as it is on a map: what it is, its name, where; out of sight, the way it lies; the side a row and its names go to from it.
pub(super) struct Bright<'a> {
    pub what: What,
    pub name: &'a str,
    pub at: Pos2,
    pub off: Option<Vec2>,
    pub side: f32,
}
/// What a map says of them besides: what is said of one as it is pointed at; what their names keep clear of.
#[derive(Default)]
pub(super) struct Said {
    pub clear: Vec<Rect>,
    pub tip: Option<(What, String)>,
}
/// Those standing together in a row: each row's, and where each is drawn.
fn rows(all: &[Bright]) -> Vec<Vec<(usize, Pos2)>> {
    let mut rows: Vec<Vec<(usize, Pos2)>> = Vec::new();
    for (k, b) in all.iter().enumerate() {
        let by = |r: &&mut Vec<(usize, Pos2)>| r.iter().any(|(i, at)| all[*i].off.is_some() == b.off.is_some() && (*at - b.at).length() < STEP);
        match rows.iter_mut().find(by) {
            Some(r) => {
                let (first, at) = r[0];
                r.push((k, at + vec2(STEP * r.len() as f32 * all[first].side, 0.0)));
            }
            None => rows.push(vec![(k, b.at)]),
        }
    }
    rows
}
/// Where a row's names go, so large, clear of all else on the map: past its end, else before its beginning, under it, over it; past its end where there is no room.
fn names_at(first: Pos2, last: Pos2, side: f32, past: f32, size: Vec2, taken: &[Rect]) -> Rect {
    let h = 0.5 * size.y;
    let by = |end: Pos2, side: f32| pos2(if side > 0.0 { end.x + past } else { end.x - past - size.x }, end.y - h);
    let mid = 0.5 * (first.x + last.x - size.x);
    let all = [by(last, side), by(first, -side), pos2(mid, first.y + SIZE * 0.75), pos2(mid, first.y - SIZE * 0.75 - size.y)].map(|at| Rect::from_min_size(at, size));
    all.into_iter().find(|r| !taken.iter().any(|t| t.intersects(r.expand2(vec2(4.0, 1.0))))).unwrap_or(all[0])
}
/// The gate and the ships on a map. The one clicked.
pub(super) fn brights(ui: &Ui, all: &[Bright], said: &Said, marked: &mut Marked) -> Option<What> {
    let mut clicked = None;
    let rows = rows(all);
    let mut taken = said.clear.clone();
    taken.extend(rows.iter().flatten().map(|(_, at)| Rect::from_center_size(*at, vec2(SIZE, SIZE))));
    for row in rows {
        let (first, last) = (&all[row[0].0], row[row.len() - 1].1);
        let alpha = if first.off.is_some() { 0.6 } else { 1.0 };
        if let Some(way) = first.off {
            // (Its arrow past the end of the row that lies that way.)
            let from = if way.x * first.side > 0.6 { last } else { row[0].1 };
            let tip = from + way * (SIZE * 0.5 + 12.0);
            p_arrow(ui.painter(), tip, way, look::faded(AMBER, 0.9));
        }
        for (k, at) in &row {
            let b = &all[*k];
            let mut hit = ui.interact(Rect::from_center_size(*at, vec2(SIZE + 4.0, SIZE + 4.0)), egui::Id::NULL.with(("stands", b.what)), Sense::click());
            hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, b.name));
            let p = ui.painter();
            if b.off.is_none() {
                for ring in 0..10 {
                    p.circle_filled(*at, SIZE * (0.62 + 0.07 * ring as f32), look::faded(CYAN, 0.035));
                }
            }
            p.circle_filled(*at, SIZE * 0.6, look::faded(Color32::BLACK, 0.45 * alpha));
            match b.what {
                What::Ship(id) => ship(p, *at, SIZE, id.craft, look::faded(WHITE, alpha)),
                _ => ground::icon(p, *at, SIZE, false, alpha),
            }
            let ring = if [marked.stood.picked, marked.goes.0].contains(&Some(b.what)) { Some(AMBER) } else { hit.hovered().then_some(CYAN) };
            if let Some(c) = ring {
                p.circle_stroke(*at, SIZE * 0.62, Stroke::new(1.8, c));
            }
            if let Some((_, tip)) = said.tip.as_ref().filter(|t| t.0 == b.what) {
                hit = hit.on_hover_text(tip);
            }
            if hit.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                marked.over = true;
            }
            if hit.clicked() {
                clicked = Some(b.what);
            }
        }
        // (Their names, in the row's order, past its end.)
        let names = row.iter().map(|(k, _)| all[*k].name).collect::<Vec<_>>().join(", ");
        let p = ui.painter();
        let galley = p.layout_no_wrap(names, look::strong(0.9), look::faded(WHITE, alpha));
        let (w, h) = (galley.size().x, galley.size().y);
        let past = SIZE * 0.5 + 9.0 + if first.off.is_some_and(|way| way.x * first.side > 0.6) { 12.0 } else { 0.0 };
        let r = names_at(row[0].1, last, first.side, past, vec2(w, h), &taken);
        taken.push(r);
        p.rect_filled(r.expand2(vec2(4.0, 1.0)), 0.0, look::faded(Color32::BLACK, 0.45 * alpha));
        p.galley(r.min, galley, WHITE);
    }
    clicked
}
fn p_arrow(p: &egui::Painter, tip: Pos2, way: Vec2, c: Color32) {
    p.add(Shape::convex_polygon(vec![tip, tip - way * 9.0 + way.rot90() * 5.0, tip - way * 9.0 - way.rot90() * 5.0], c, Stroke::NONE));
}
/// Small beside a body's or a system's name, their left edge there: the gate, then each craft that is there, and how many of it. Where they end.
pub(super) fn worn<'a>(p: &egui::Painter, left: Pos2, gate: bool, ships: impl Iterator<Item = &'a Ship>) -> Pos2 {
    let mut at = left;
    if gate {
        ground::icon(p, at + vec2(7.0, 0.0), 13.0, false, 1.0);
        at.x += 18.0;
    }
    let mut many = [0usize; sim::craft::ALL.len()];
    ships.for_each(|s| many[s.id.craft.number()] += 1);
    for (craft, n) in sim::craft::ALL.into_iter().map(|c| (c, many[c.number()])).filter(|m| m.1 > 0) {
        ship(p, at + vec2(7.0, 0.0), 14.0, craft, WHITE);
        at.x += 17.0;
        if n > 1 {
            at.x = p.text(at, Align2::LEFT_CENTER, n.to_string(), look::read(0.75), WHITE).right() + 4.0;
        }
    }
    at
}
/// The nearest first; one whose place is not known, last.
fn nearest(mut rows: Vec<Row>) -> Vec<Row> {
    rows.sort_by(|a, b| a.2.unwrap_or(f64::INFINITY).total_cmp(&b.2.unwrap_or(f64::INFINITY)));
    rows
}

/// So many caves in it at the most.
const CAVES: usize = 3;
/// A row of their list: which, its name, how far it is (none: not told), m.
pub(super) type Row<'a> = (What, &'a str, Option<f64>);
/// The gate, the ships and so many of the sights, as they are listed: the sights the nearest first. `gate`: where it is, there is one; `here`: where one is on that ball, its radius in m.
pub(super) fn listed<'a>(stands: &'a Stands, ships: impl Iterator<Item = &'a Ship>, (gate, sights): (Option<Option<[f64; 2]>>, usize), here: Option<([f64; 2], f64)>, stood: &Stood) -> Vec<Row<'a>> {
    let far = |at: Option<[f64; 2]>| here.zip(at).map(|((h, r), at)| along(h, at, r));
    let mut out: Vec<Row> = Vec::new();
    if let Some(at) = gate.filter(|_| stood.shows(Sort::Gate)) {
        out.push((What::Gate, "The Stargate", far(at)));
    }
    if stood.shows(Sort::Ships) {
        out.extend(nearest(ships.map(|s| (What::Ship(s.id), &*s.name, far(s.at))).collect()));
    }
    if stood.shows(Sort::Sights) && sights > 0 {
        let mut near = nearest(stands.sights.iter().enumerate().map(|(k, s)| (What::Sight(k), s.what, far(Some(s.at)))).collect());
        // (Some land is full of caves: the nearest few alone, or they would hide all else.)
        let mut caves = 0;
        near.retain(|r| {
            let cave = matches!(r.0, What::Sight(k) if stands.sights[k].kind == sights::Kind::Cave);
            caves += usize::from(cave);
            !cave || caves <= CAVES
        });
        near.truncate(sights);
        out.extend(near);
    }
    out
}
/// These as rows, each its icon, its name, how far. The one clicked.
pub(super) fn shown(ui: &mut Ui, rows: &[Row], stands: &Stands, lit: impl Fn(What) -> bool, tip: Option<&(What, String)>) -> Option<What> {
    let mut clicked = None;
    for (what, name, far) in rows {
        let draws = |p: &egui::Painter, at: Pos2| match what {
            What::Gate => ground::icon(p, at, 14.0, false, 1.0),
            What::Ship(id) => ship(p, at, 15.0, id.craft, WHITE),
            What::Sight(k) => sights::icon(p, at, 13.0, stands.sights.get(*k).map_or(sights::Kind::Peak, |s| s.kind), SECOND),
        };
        let mut hit = marked::rowed(ui, &draws, name, &far.map_or_else(String::new, metres), lit(*what));
        if let Some((_, tip)) = tip.filter(|t| t.0 == *what) {
            hit = hit.on_hover_text(tip);
        }
        if hit.clicked() {
            clicked = Some(*what);
        }
    }
    clicked
}
/// Each kind there is here by its icon, over their list: pressed, it is put out of the map, or shown again.
pub(super) fn kinds(ui: &mut Ui, there: [bool; 4], stood: &mut Stood) {
    ui.horizontal(|ui| {
        for k in Sort::ALL.into_iter().filter(|k| there[*k as usize]) {
            let shows = stood.shows(k);
            let (r, hit) = ui.allocate_exact_size(vec2(1.9 * UNIT, 1.7 * UNIT), Sense::click());
            hit.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, shows, k.name()));
            let p = ui.painter();
            if hit.hovered() {
                p.rect_filled(r, 0.0, look::DEEP);
            }
            k.draws(p, r.center(), 16.0, CYAN, if shows { 1.0 } else { 0.35 });
            if !shows {
                p.line_segment([r.center() + vec2(-9.0, 9.0), r.center() + vec2(9.0, -9.0)], Stroke::new(1.6, SECOND));
            }
            if hit.on_hover_text(format!("{}: {}", k.name(), if shows { "shown" } else { "put out" })).clicked() {
                stood.off[k as usize] = shows;
            }
        }
    });
}

/// What is said of the one picked on its card: its name, and a row each for what is known of it.
pub(super) struct About {
    pub to: To,
    pub name: String,
    pub rows: Vec<(&'static str, String)>,
}
/// Of one of them: the world it is on, by name and as a place has it, where on it, how far from one, m.
pub(super) fn about(what: What, stands: &Stands, (world, place): (&str, Place), at: Option<[f64; 2]>, far: Option<f64>) -> Option<About> {
    let mut rows = Vec::new();
    let name = match what {
        What::Gate => "The Stargate".to_string(),
        What::Ship(id) => {
            let s = stands.ship(id)?;
            if !s.stands {
                rows.push(("Now", "In the air".to_string()));
            }
            s.name.clone()
        }
        What::Sight(k) => {
            let s = stands.sights.get(k)?;
            rows.push(("There", s.fact.clone()));
            s.what.to_string()
        }
    };
    rows.insert(0, ("On", world.to_string()));
    if let Some(at) = at {
        rows.push(("Place", latitude_longitude(at)));
    }
    if let Some(far) = far {
        rows.push(("From you", metres(far)));
    }
    let what = match what {
        What::Gate => way::What::Gate,
        What::Ship(id) => way::What::Ship(id),
        What::Sight(k) => way::What::Sight(stands.sights.get(k)?.kind as u8),
    };
    let place = match at {
        Some([lat, lon]) => place.on(lat, lon, 0.0),
        None => place,
    };
    Some(About { to: To::new(place, what, &name), name, rows })
}
/// Its card, from the top right corner of its place down.
pub(super) fn card(ui: &mut Ui, top: Pos2, a: &About, (own, marked): (&mut Own, &mut Marked)) -> Rect {
    let room = Rect::from_min_size(pos2(top.x - 20.0 * UNIT, top.y), vec2(20.0 * UNIT, 12.0 * UNIT));
    let behind = ui.painter().add(Shape::Noop);
    let mut shut = false;
    let held = ui.scope_builder(UiBuilder::new().max_rect(room.shrink(UNIT)), |ui| {
        ui.spacing_mut().item_spacing.y = 0.35 * UNIT;
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(&a.name).font(look::strong(1.1)).color(TEXT));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| shut = look::button(ui, "×", true, false).on_hover_text("Shut").clicked());
        });
        for (name, v) in &a.rows {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(*name).font(look::read(0.85)).color(SECOND));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(egui::RichText::new(v).font(look::read(0.85)).color(TEXT)));
            });
        }
        going::on_card(ui, own, a.to.clone());
    });
    let around = Rect::from_min_max(room.min, pos2(room.right(), held.response.rect.bottom() + UNIT));
    ui.painter().set(behind, Shape::Vec(look::framed(around, 1.0, look::glassed(ui))));
    if shut {
        marked.pick(None);
    }
    around
}
/// A body as a place has it: by its system's gate's seed, and its name there.
pub(super) fn body_of(seed: u32, body: &str) -> Place {
    Place { body: Some(body.into()), ..Place::system(System::Gate(seed)) }
}
/// The same, of what stands on the world one is on, as the ground's map tells it.
pub(super) fn about_here(what: What, m: &Map) -> Option<About> {
    let c = m.chart.as_ref()?;
    let at = match what {
        What::Gate => c.gate,
        What::Ship(id) => m.stands.ship(id).filter(|s| s.seed == m.seed && s.body == m.body)?.at,
        What::Sight(k) => m.stands.sights.get(k).map(|s| s.at),
    };
    let far = c.here.zip(at).map(|(h, at)| along(h, at, c.radius * 1000.0));
    about(what, &m.stands, (&m.called, body_of(m.seed, &m.body)), at, far)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bright(k: u32, at: [f32; 2], off: Option<Vec2>) -> Bright<'static> {
        Bright { what: What::Ship(ShipId::own(k, Craft::Jumper)), name: "a ship", at: pos2(at[0], at[1]), off, side: 1.0 }
    }
    /// The gate and the ships by it stand in a row, none over another, none left out; one out of sight is in no row of those that are seen.
    #[test]
    fn those_that_stand_together_are_in_a_row() {
        let all = [bright(1, [100.0, 100.0], None), bright(2, [101.0, 99.0], None), bright(3, [100.0, 100.0], None), bright(4, [400.0, 100.0], None), bright(5, [100.0, 100.0], Some(vec2(1.0, 0.0)))];
        let rows = rows(&all);
        assert_eq!(rows.iter().map(Vec::len).collect::<Vec<_>>(), [3, 1, 1]);
        let mut at: Vec<Pos2> = rows[0].iter().map(|r| r.1).collect();
        assert_eq!(at[0], pos2(100.0, 100.0), "the first where it is");
        at.dedup_by(|a, b| (*a - *b).length() < SIZE);
        assert_eq!(at.len(), 3);
    }
    /// A row's names go where nothing else is, and past its end where there is no such place.
    #[test]
    fn names_keep_clear_of_all_else() {
        let (first, last, size) = (pos2(100.0, 100.0), pos2(129.0, 100.0), vec2(80.0, 14.0));
        let at = |taken: &[Rect]| names_at(first, last, 1.0, 20.0, size, taken);
        let free = at(&[]);
        assert!(free.left() > last.x);
        let mut taken = vec![free];
        for _ in 0..3 {
            let r = at(&taken);
            assert!(taken.iter().all(|t| !t.intersects(r)), "{r:?} over {taken:?}");
            taken.push(r);
        }
        assert_eq!(at(&taken), free);
    }
    /// Each ship's outline is its model's own from above, its nose at the top: at every tenth of its length, as wide to a twelfth of its half length.
    #[test]
    fn the_ships_outlines_are_their_models() {
        for craft in sim::craft::ALL {
            let model = (craft.spec().model)(3);
            let mut points: Vec<[f64; 2]> = Vec::new();
            for tri in [&model.outside].into_iter().chain(model.moved.iter().map(|m| &m.data)).flat_map(|d| d.chunks_exact(48)) {
                let p = [0, 16, 32].map(|k| [f64::from(tri[k]), f64::from(tri[k + 2])]);
                for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                    points.extend((0..40).map(|s| f64::from(s) / 40.0).map(|k| [0, 1].map(|c| p[a][c] + (p[b][c] - p[a][c]) * k)));
                }
            }
            let [lo, hi] = points.iter().fold([f64::MAX, f64::MIN], |[lo, hi], p| [lo.min(p[1]), hi.max(p[1])]);
            let (mid, half) = (0.5 * (lo + hi), 0.5 * (hi - lo));
            let line = outline(craft);
            assert_eq!((line[0][0], line[line.len() - 1][0]), (-1.0, 1.0), "{craft:?}: from its nose to its tail");
            for k in -9..=9 {
                let y = f64::from(k) / 10.0;
                let wide = points.iter().filter(|p| ((mid - p[1]) / half - y).abs() < 0.03).fold(0.0, |w: f64, p| w.max(p[0].abs() / half));
                let two = line.windows(2).find(|w| f64::from(w[1][0]) >= y).expect("along it");
                let [a, b] = [two[0], two[1]].map(|v| v.map(f64::from));
                let drawn = if b[0] > a[0] { a[1] + (b[1] - a[1]) * (y - a[0]) / (b[0] - a[0]) } else { b[1] };
                assert!((drawn - wide).abs() < 0.085, "{craft:?} at {y}: {drawn:.3} drawn, {wide:.3} its own");
            }
        }
    }
    /// The nearest sight is listed first; what is put out is in no list.
    #[test]
    fn the_nearest_first_and_none_put_out() {
        let sight = |lat: f64| Sight { kind: sights::Kind::Lake, what: "Lake", fact: "10 km²".into(), at: [lat, 0.0] };
        let ship = |craft, at| Ship { id: ShipId::own(3000, craft), name: "One".into(), seed: 3000, body: String::new(), at, stands: true, moved: true };
        let stands = Stands { ships: vec![ship(Craft::Teltak, Some([50.0, 1.0])), ship(Craft::Jumper, Some([0.0, 1.0]))], sights: Arc::new(vec![sight(40.0), sight(3.0), sight(-20.0)]) };
        let mut stood = Stood::default();
        let of = |stood: &Stood| listed(&stands, stands.on(3000, ""), (Some(None), 2), Some(([0.0, 0.0], 6.0e6)), stood).iter().map(|r| r.0).collect::<Vec<_>>();
        assert_eq!(of(&stood), [What::Gate, What::Ship(stands.ships[1].id), What::Ship(stands.ships[0].id), What::Sight(1), What::Sight(2)]);
        stood.off = [false, true, true, false];
        assert_eq!(of(&stood), [What::Gate]);
    }
    /// Of a land full of caves the nearest few are listed, and what lies past them.
    #[test]
    fn caves_hide_nothing_in_the_list() {
        let sight = |kind, lat: f64| Sight { kind, what: "", fact: String::new(), at: [lat, 0.0] };
        let sights = (1..9).map(|k| sight(sights::Kind::Cave, f64::from(k))).chain([sight(sights::Kind::Lake, 40.0)]).collect();
        let stands = Stands { ships: Vec::new(), sights: Arc::new(sights) };
        let rows = listed(&stands, stands.on(3000, ""), (None, 5), Some(([0.0, 0.0], 6.0e6)), &Stood::default());
        assert_eq!(rows.iter().map(|r| r.0).collect::<Vec<_>>(), [0, 1, 2, 8].map(What::Sight));
    }
}
