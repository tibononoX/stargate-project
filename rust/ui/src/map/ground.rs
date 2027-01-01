//! The Ground level, as today's (MapScreen.tsx, mapLevels.ts, Compass.tsx, PoiIcon.tsx): the land round one seen from above by the game's own view,
//! the camera over the player as high as the wheel asks (150 m to 6 km, eased), dragged to look elsewhere and brought back over one; the places
//! worth going to marked on it: the gate and the ships, kept at the view's edge the way they lie, the sights that are near (`stands.rs`), one's own marks; the "Round you" panel (where one is, how high over
//! the sea, the view from how high up; the places, each with its card, the gate put on the compass or taken off it); the legend and the way back over one at the bottom
//! right. And the compass at the top of the view on foot, with the place picked on it.
use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, Ui, UiBuilder, pos2, vec2};

use sim::places::store::Mark;
use sim::places::{Key, System, way};
use sim::way::{To, What as Of};

use super::going::Sign;
use super::marked::{self, Marked, Own, Placing};
use super::sights;
use super::stands::{self, Bright, Said, Sort, What};
use super::{Map, latitude_longitude, metres};
use crate::look::{self, SECOND, TEXT, UNIT};

/// The ground's view, how high over the player (m), from so near to so far; a notch of the wheel takes it so much nearer or farther; how fast it
/// eases there (mapLevels.ts `GROUND_HIGH`, `NOTCH`, `easedHigh`).
pub const GROUND_HIGH: [f64; 2] = [150.0, 6000.0];
const NOTCH: f64 = 1.25;
/// The camera's own setting, "The map": as high as it starts (sim::rig `RIG.map_far`).
pub const FIRST_HIGH: f64 = 900.0;
/// So many of one's own marks are listed at the most, the nearest.
const LISTED: usize = 60;
/// So many of the sights are, on the ground.
const SIGHTS: usize = 5;
/// Today's orange, its marks' (the player's dot, the chevrons, the compass's middle).
const ORANGE: Color32 = Color32::from_rgb(238, 127, 79);

/// What the ground keeps while the game runs: how high its view is and is going, the places marked or not, the legend open.
#[derive(Clone, Debug)]
pub struct Ground {
    pub high: f64,
    pub to: f64,
    pub marks: bool,
    pub legend: bool,
    /// Its panel and its cards, where the last frame drew them.
    held: Vec<Rect>,
}
impl Default for Ground {
    fn default() -> Ground {
        Ground { high: FIRST_HIGH, to: FIRST_HIGH, marks: true, legend: false, held: Vec::new() }
    }
}

/// What the game tells the ground's view: where the gate is on the window (px; none, behind the eye), whether the view was moved off the player,
/// how high one is over the sea (none: no sea); the player's own marks round one, each where it is on the window, px; the ships and the sights, by their places in `Stands`, likewise.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seen {
    /// Oneself.
    pub you: Option<[f32; 2]>,
    pub gate: Option<[f32; 2]>,
    pub marks: Vec<(u64, [f32; 2])>,
    pub ships: Vec<(usize, [f32; 2])>,
    pub sights: Vec<(usize, [f32; 2])>,
    pub panned: bool,
    pub sea: Option<f64>,
}
/// What the ground asks of the game: its view so high over the player, dragged so many px, back over the player.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Asks {
    pub high: f64,
    pub drag: [f32; 2],
    pub home: bool,
}
/// Where one looks on foot (degrees from the north), and where the leg in hand of the way goes: the compass.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Compass {
    pub heading: f64,
    pub to: Option<Pointed>,
    pub beside: [Option<Beside>; KEPT],
}
/// So many at the most beside where one goes: the gate, the mark just made, then the nearest of one's marks.
pub const KEPT: usize = 10;
/// A place the compass has besides: a mark by its number, the gate by none; its way (degrees) and how far, m; what it is shown by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beside {
    pub id: Option<u64>,
    pub bearing: f64,
    pub far: f64,
    pub sign: Sign,
}
/// What it points at: its way and how far (degrees, m), how much higher than oneself, m; what it is shown by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pointed {
    pub bearing: f64,
    pub far: f64,
    pub rise: f64,
    pub sign: Sign,
}
/// Whether that is higher (1) or lower (-1) than oneself by enough to say so: by some metres, and by a twentieth of how far it is.
pub fn higher(rise: f64, far: f64) -> i8 {
    if rise.abs() < 8.0f64.max(0.05 * far) { 0 } else { rise.signum() as i8 }
}
/// What a press on the gate's mark does: `gone_to`, it is where one goes; `by`, one goes farther by it, and it is not taken for that.
fn gate_tip(gone_to: bool, by: bool) -> &'static str {
    match (gone_to, by) {
        (true, _) => "Off the compass",
        (_, true) => "On the compass while you go by it",
        _ => "On the compass",
    }
}

/// So far in words: m up to a km, km with a decimal under 10 (mapLevels.ts `farWords`).
pub fn far_words(m: f64) -> String {
    if m < 999.5 {
        format!("{} m", m.round())
    } else if m < 9950.0 {
        format!("{:.1} km", m / 1000.0)
    } else {
        format!("{} km", super::system::grouped((m / 1000.0).round()))
    }
}

/// A place's icon, or the player's (PoiIcon.tsx), `size` points across: the gate's ring and its nine chevrons; the player an orange dot.
pub fn icon(p: &egui::Painter, at: Pos2, size: f32, you: bool, alpha: f32) {
    let k = size / 16.0;
    let c = |c: Color32| look::faded(c, alpha);
    if you {
        p.circle(at, 5.5 * k, c(ORANGE), Stroke::new(2.0 * k, c(Color32::WHITE)));
        return;
    }
    p.circle(at, 6.6 * k, c(Color32::from_rgba_unmultiplied(20, 30, 50, 191)), Stroke::new(1.6 * k, c(Color32::WHITE)));
    p.circle_filled(at, 3.6 * k, c(Color32::from_rgb(110, 170, 240)));
    for i in 0..9 {
        let a = i as f32 / 9.0 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
        p.circle_filled(at + vec2(a.cos(), a.sin()) * 6.6 * k, 1.05 * k, c(ORANGE));
    }
}

/// Kept on the screen, so far in from its edges: a place off it shown at its edge, the way it lies (mapLevels.ts `keptOn`).
pub fn kept_on(at: Pos2, r: Rect, margin: f32) -> (Pos2, bool) {
    let x = at.x.clamp(r.left() + margin, r.right() - margin);
    let y = at.y.clamp(r.top() + margin, r.bottom() - margin);
    (pos2(x, y), x != at.x || y != at.y)
}

/// The ground's level: the wheel, the drag, the gate's mark and one's own, the panel, the corner. `marks`: the key that marks a place was pressed. `scale`: the window's px a point.
pub fn shown(ui: &mut Ui, (screen, inner): (Rect, Rect), m: &Map, g: &mut Ground, (own, marked, marks): (&mut Own, &mut Marked, bool), (dt, still, scale): (f64, bool, f32)) -> Asks {
    let mut asks = Asks::default();
    // (The view under it: dragged, it moves, the land held under the mouse; the wheel brings it nearer or takes it farther.)
    let response = ui.interact(screen, egui::Id::NULL.with("ground map"), Sense::drag());
    super::covered(ui, &g.held);
    let wheel = super::wheel(ui);
    if wheel != 0.0 && (response.hovered() || marked.over) && !super::over_cards(ui, &g.held) {
        g.to = (g.to * NOTCH.powf(-f64::from(wheel.signum()))).clamp(GROUND_HIGH[0], GROUND_HIGH[1]);
    }
    g.high = if still { g.to } else { g.to + (g.high - g.to) * (-dt * 6.0).exp() };
    if response.dragged_by(egui::PointerButton::Primary) {
        let by = response.drag_delta() * scale;
        asks.drag = [by.x, by.y];
    }
    asks.high = g.high;
    g.held.clear();
    marked.over = false;
    if let (true, Some(q), Some(_)) = (marks, response.hover_pos(), &own.told.marks) {
        own.asks.push(Placing::Under([q.x * scale, q.y * scale]));
    }
    let none = Seen::default();
    let seen = m.seen.as_ref().unwrap_or(&none);
    let gone_to = own.told.to().is_some_and(|to| to.what == Of::Gate && to.place.system == System::Gate(m.seed));
    let by = own.told.by_gate() && !gone_to;
    let tip = format!("The Stargate. {}", gate_tip(gone_to, by));
    let said = Said { tip: Some((What::Gate, tip)), clear: Vec::new() };
    if g.marks && marked.stood.shows(Sort::Sights) {
        let there = |(k, [x, y]): &(usize, [f32; 2])| Some((*k, m.stands.sights.get(*k)?, pos2(x / scale, y / scale), 1.0)).filter(|s| screen.contains(s.2));
        sights::on_map(ui, seen.sights.iter().filter_map(there).collect(), marked);
    }
    if let (true, Some(all)) = (g.marks && marked.stood.shows(Sort::Marks), own.told.marks.clone()) {
        let there = |(id, [x, y]): &(u64, [f32; 2])| {
            let at = pos2(x / scale, y / scale);
            // (Off the view, only the one picked and the one gone to are kept at its edge.)
            let at = if marked.picked == Some(*id) || marked.goes.1 == Some(*id) { kept_on(at, screen, 28.0).0 } else { at };
            Some((all.get(*id)?, at)).filter(|(_, at)| screen.contains(*at))
        };
        marked.on_map(ui, seen.marks.iter().filter_map(there).collect());
    }
    // (Kept at the edge of what the panel, the hour over it and the hints under it leave.)
    let clear = Rect::from_min_max(screen.min, pos2(inner.right() - 20.5 * UNIT, screen.bottom()));
    let clicked = if g.marks { on_land(ui, (clear, scale), m, (seen, &said), marked) } else { None };
    // (Oneself, over what stands where one is.)
    if let Some([x, y]) = seen.you.filter(|_| g.marks) {
        icon(ui.painter(), pos2(x / scale, y / scale), 13.0, true, 1.0);
    }
    let clicked = panel(ui, inner, m, g, (seen, &said), (&*own, &mut *marked)).or(clicked);
    // (The gate, pressed: where one goes, so on the compass, or no more; nothing while one goes farther by it. Anything else: its card.)
    match clicked {
        Some(What::Gate) if by => {}
        Some(What::Gate) => {
            let world = stands::body_of(m.seed, &m.body);
            let gate = m.chart.as_ref().and_then(|c| c.gate).map(|[lat, lon]| To::new(world.on(lat, lon, 0.0), Of::Gate, "The Stargate"));
            own.asks.push(Placing::Go(gate.filter(|_| !gone_to)));
        }
        Some(what) => marked.picks((marked.stood.picked != Some(what)).then_some(what)),
        None => {}
    }
    let top = pos2(inner.right() - 20.5 * UNIT, inner.top() + 8.0 * UNIT);
    if let Some(about) = marked.stood.picked.and_then(|w| stands::about_here(w, m)) {
        g.held.push(stands::card(ui, top, &about, (&mut *own, &mut *marked)));
    }
    if let (Some(all), Some(c)) = (own.told.marks.clone(), &m.chart) {
        // (One of another world is no longer the one picked.)
        let here = |k: &Mark| k.place.system.key() == Key::Gate(m.seed) && k.place.body.as_deref() == Some(&*m.body);
        if marked.picked.and_then(|id| all.get(id)).is_some_and(|k| !here(k)) {
            marked.pick(None);
        }
        let far = marked.picked.and_then(|id| all.get(id)).and_then(|k| marked::far(k, c.here, c.radius * 1000.0));
        g.held.extend(marked.card(ui, top, &all, (far, own.told.land), own));
    }
    asks.home = corner(ui, inner, g, seen.panned);
    asks
}

/// The gate and the ships on the land, one out of the view at its edge the way it lies. The one clicked.
fn on_land(ui: &Ui, (screen, scale): (Rect, f32), m: &Map, (seen, said): (&Seen, &Said), marked: &mut Marked) -> Option<What> {
    let gate = seen.gate.filter(|_| m.chart.is_some() && marked.stood.shows(Sort::Gate)).map(|at| (What::Gate, "The Stargate", at));
    let ships = seen.ships.iter().filter(|_| marked.stood.shows(Sort::Ships)).filter_map(|(k, at)| m.stands.ships.get(*k).map(|s| (What::Ship(s.id), &*s.name, *at)));
    let all: Vec<Bright> = gate
        .into_iter()
        .chain(ships)
        .map(|(what, name, [x, y])| {
            let there = pos2(x / scale, y / scale);
            let (at, off) = kept_on(there, screen, 34.0);
            let side = if off && at.x > screen.center().x { -1.0 } else { 1.0 };
            Bright { what, name, at, off: off.then(|| (there - at).normalized()), side }
        })
        .collect();
    stands::brights(ui, &all, said, marked)
}

/// "Round you": where one is, how high over the sea, the view from how high up; the places marked or not, by kind; the gate, the ships, the sights near, one's own marks. The one pressed.
fn panel(ui: &mut Ui, r: Rect, m: &Map, g: &mut Ground, (seen, said): (&Seen, &Said), (own, marked): (&Own, &mut Marked)) -> Option<What> {
    let mut clicked = None;
    let room = Rect::from_min_size(pos2(r.right() - 20.0 * UNIT, r.top() + 8.0 * UNIT), vec2(20.0 * UNIT, 34.0 * UNIT));
    let behind = ui.painter().add(Shape::Noop);
    let held = ui.scope_builder(UiBuilder::new().max_rect(room.shrink(UNIT)), |ui| {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("ROUND YOU").font(look::titled(1.0)).color(look::HEADING));
            look::help(
                ui,
                "The land round you from above, turned as you look. Drag it to look elsewhere (the button at the bottom right brings it back over you); the wheel brings it nearer or takes it farther. The bright icons are the gate and your ships, at the edge of the view when they are out of it; the small ones the sights of this world. A click on the gate puts it on the compass at the top of the view; on another, tells what it is, and its card takes you there. The icons over the list put a kind out, or show it again. P marks the place under the pointer as your own; click a mark to name it. The planet, its star system and the galaxy are the next levels out.",
            );
        });
        let Some(c) = &m.chart else {
            ui.label(egui::RichText::new("In space: no ground under you.").font(look::read(0.9)).color(SECOND));
            return;
        };
        let row = |ui: &mut Ui, a: &str, b: String| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(a).font(look::read(0.85)).color(SECOND));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(egui::RichText::new(b).font(look::read(0.85)).color(TEXT)));
            });
        };
        row(ui, "You", c.here.map_or("-".into(), latitude_longitude));
        if let Some(sea) = seen.sea {
            row(ui, "Over the sea", far_words(sea.max(0.0)));
        }
        row(ui, "The view from", format!("{} up", far_words(g.high)));
        ui.add_space(0.4 * UNIT);
        if look::button(ui, "Mark the places", true, g.marks).clicked() {
            g.marks = !g.marks;
        }
        ui.add_space(0.4 * UNIT);
        let ships = || m.stands.on(m.seed, &m.body);
        let marks = own.told.marks.as_ref().is_some_and(|k| k.many_on(Key::Gate(m.seed), &m.body) > 0);
        stands::kinds(ui, [c.gate.is_some(), ships().next().is_some(), !m.stands.sights.is_empty(), marks], &mut marked.stood);
        if c.gate.is_none() {
            ui.label(egui::RichText::new("No gate on this world.").font(look::read(0.85)).color(SECOND));
        }
        let rows = stands::listed(&m.stands, ships(), (c.gate.map(Some), SIGHTS), c.here.map(|h| (h, c.radius * 1000.0)), &marked.stood);
        clicked = stands::shown(ui, &rows, &m.stands, |w| [marked.stood.picked, marked.goes.0].contains(&Some(w)), said.tip.as_ref());
        // (One's own, the nearest first.)
        if let (Some(all), Some(here)) = (own.told.marks.as_ref().filter(|_| marked.stood.shows(Sort::Marks)), c.here) {
            let near = all.nearest(Key::Gate(m.seed), &m.body, way(here), LISTED);
            look::list(ui, egui::ScrollArea::vertical().id_salt("marks round you").max_height(12.0 * UNIT).auto_shrink([false, true]), |ui| {
                for k in near {
                    let far = marked::far(k, Some(here), c.radius * 1000.0).map_or_else(String::new, metres);
                    if marked::row(ui, k, &far, marked.picked == Some(k.id)).clicked() {
                        marked.pick(Some(k.id));
                    }
                }
            });
        }
    });
    let around = Rect::from_min_max(room.min, pos2(room.right(), held.response.rect.bottom() + UNIT));
    ui.painter().set(behind, Shape::Vec(look::framed(around, 1.0, look::glassed(ui))));
    g.held.push(around);
    clicked
}

/// The bottom right corner, over the hints: the legend, and over it the way back over one once the view was moved. True: asked back.
fn corner(ui: &mut Ui, r: Rect, g: &mut Ground, panned: bool) -> bool {
    let size = 2.2 * UNIT;
    let mut at = Rect::from_min_size(pos2(r.right() - size, r.bottom() - 2.0 * UNIT - size), vec2(size, size));
    let button = |ui: &mut Ui, at: Rect, id: &str, tip: &str| {
        let response = ui.interact(at, egui::Id::NULL.with(id), Sense::click()).on_hover_text(tip);
        ui.painter().rect_filled(at, 0.0, if response.hovered() { look::CHOSEN } else { look::faded(look::DEEP, 0.85) });
        response
    };
    // (The legend: what each mark is, a list opened over it.)
    if button(ui, at, "ground legend", "What the marks are").clicked() {
        g.legend = !g.legend;
    }
    icon(ui.painter(), at.center(), 18.0, false, 1.0);
    if g.legend {
        let list = Rect::from_min_size(pos2(at.right() - 11.0 * UNIT, at.top() - 8.1 * UNIT), vec2(11.0 * UNIT, 7.9 * UNIT));
        let p = ui.painter();
        p.extend(look::framed(list, 1.0, look::glassed(ui)));
        for (k, name) in ["The Stargate", "You", "Your ships", "Sights", "Your marks"].into_iter().enumerate() {
            let y = list.top() + (0.95 + 1.5 * k as f32) * UNIT;
            match k {
                2 => stands::ship(p, pos2(list.left() + UNIT, y), 16.0, sim::craft::Craft::Jumper, look::WHITE),
                3 => sights::icon(p, pos2(list.left() + UNIT, y), 13.0, sights::Kind::Peak, SECOND),
                4 => marked::icon(p, pos2(list.left() + UNIT, y), 13.0, sim::places::store::Icon::Pin, look::CYAN),
                _ => icon(p, pos2(list.left() + UNIT, y), 14.0, k == 1, 1.0),
            }
            p.text(pos2(list.left() + 1.9 * UNIT, y), Align2::LEFT_CENTER, name, look::read(0.85), TEXT);
        }
        at = at.translate(vec2(-11.5 * UNIT, 0.0));
    } else {
        at = at.translate(vec2(0.0, -size - 0.4 * UNIT));
    }
    // (Back over one: a ring, its middle orange, four ticks round it.)
    if !panned {
        return false;
    }
    let clicked = button(ui, at, "ground home", "Back over you").clicked();
    let (p, c, k) = (ui.painter(), at.center(), size / 20.0 * 0.8);
    p.circle_stroke(c, 5.5 * k, Stroke::new(1.6 * k, TEXT));
    p.circle_filled(c, 2.0 * k, ORANGE);
    for d in [vec2(0.0, 1.0), vec2(0.0, -1.0), vec2(1.0, 0.0), vec2(-1.0, 0.0)] {
        p.line_segment([c + d * 5.0 * k, c + d * 9.0 * k], Stroke::new(1.6 * k, TEXT));
    }
    clicked
}

/// The compass's band: so many points across, so many degrees (Compass.tsx `WIDE`, mapLevels.ts `BAND`).
const WIDE: f32 = 360.0;
const BAND: f64 = 120.0;

/// Where the compass's figures are, over the view.
pub fn compass_at(screen: Rect) -> Rect {
    Rect::from_min_size(pos2(screen.center().x - WIDE / 2.0 - 12.0, screen.top()), vec2(WIDE + 24.0, 50.0))
}
/// The same on a screen so many px across and high, its screens so many times larger: left, top, width, height, as shares of it.
pub fn compass_in(size: [u32; 2], larger: f32) -> [f32; 4] {
    let all = vec2(size[0].max(1) as f32, size[1].max(1) as f32) / (look::pixels_per_point(size) * larger.max(1.0));
    let r = compass_at(Rect::from_min_size(egui::Pos2::ZERO, all));
    [r.left() / all.x, r.top() / all.y, r.width() / all.x, r.height() / all.y]
}

/// A bearing from where one looks, -180 to 180 degrees, right positive (mapLevels.ts `offHeading`).
pub fn off_heading(bearing: f64, heading: f64) -> f64 {
    ((bearing - heading) % 360.0 + 540.0) % 360.0 - 180.0
}

/// How clear the figure of where one looks is, what is pointed at so many points off it.
fn figure_clear(off: f32) -> f32 {
    ((off - 28.0) / 12.0).clamp(0.0, 1.0)
}
/// The one beside that is named, and how many points off the middle: the nearest to it, but where what one goes to is as near, which has its own figure.
fn faced(c: &Compass) -> Option<(Beside, f32)> {
    let per = WIDE / BAND as f32;
    let off = |bearing: f64| (off_heading(bearing, c.heading) as f32 * per).abs();
    let to = c.to.map_or(f32::INFINITY, |to| off(to.bearing));
    let near = c.beside.iter().flatten().map(|b| (*b, off(b.bearing))).min_by(|a, b| a.1.total_cmp(&b.1))?;
    (near.1 < 40.0 && to > 60.0).then_some(near)
}
/// The compass at the top of the view on foot (Compass.tsx): the cardinal points and the degrees sliding as one turns, where one looks in the
/// middle; on it where the way to one's destination goes now, by its own sign, how far under it, an arrow if it is higher or lower; at its edge when it is behind.
/// Fainter, the others it has: how far and by what name (`named`) as one faces it, nothing of it out of the band.
pub fn compass<'a>(p: &egui::Painter, screen: Rect, c: &Compass, named: &dyn Fn(u64) -> Option<&'a str>) {
    let per = WIDE / BAND as f32;
    let left = screen.center().x - WIDE / 2.0;
    let top = screen.top() + 8.0;
    let bottom = top + 20.0;
    let shown = |a: f32| look::faded(Color32::WHITE, 0.7 * a);
    let font = |px: f32| FontId::new(px, egui::FontFamily::Proportional);
    // (A faint dark under it, fainter than the menus', for its marks to read over a bright sky or fog: the owner, 2026-12-21.)
    look::shade(p, Rect::from_center_size(pos2(screen.center().x, top + 16.0), egui::vec2(WIDE * 1.6, 100.0)), 0.24);
    // (A figure gives way to the sign of a place that lies on it.)
    let free = |x: f32| {
        let signs = c.beside.iter().flatten().map(|b| b.bearing).chain(c.to.map(|to| to.bearing));
        signs.map(|b| ((screen.center().x + off_heading(b, c.heading) as f32 * per - x).abs() - 9.0) / 8.0).fold(1.0, f32::min).max(0.0)
    };
    // (Its marks: every 5°, a figure every 15°, the four points and the four between them named; faded at its two ends.)
    for i in 0..72 {
        let deg = f64::from(i * 5);
        let off = off_heading(deg, c.heading);
        if off.abs() > BAND / 2.0 {
            continue;
        }
        let x = screen.center().x + off as f32 * per;
        let edge = ((x - left) / (0.15 * WIDE)).min((left + WIDE - x) / (0.15 * WIDE)).clamp(0.0, 1.0);
        let name = match i * 5 {
            0 => Some("N"),
            45 => Some("NE"),
            90 => Some("E"),
            135 => Some("SE"),
            180 => Some("S"),
            225 => Some("SW"),
            270 => Some("W"),
            315 => Some("NW"),
            _ => None,
        };
        let big = i % 9 == 0;
        let label = name.map(str::to_string).or_else(|| (i % 3 == 0).then(|| (i * 5).to_string()));
        let high = if big { 7.0 } else if label.is_some() { 5.0 } else { 3.0 };
        p.line_segment([pos2(x, bottom - high), pos2(x, bottom)], Stroke::new(1.0, shown(edge * if big { 0.85 } else { 0.55 })));
        if let Some(l) = label {
            let colour = if big { Color32::WHITE } else { Color32::from_rgb(220, 216, 210) };
            p.text(pos2(x, bottom - if big { 8.0 } else { 6.0 }), Align2::CENTER_BOTTOM, l, font(if big { 11.0 } else { 9.0 }), look::faded(colour, 0.7 * edge * free(x)));
        }
    }
    p.line_segment([pos2(left, bottom), pos2(left + WIDE, bottom)], Stroke::new(1.0, shown(0.3)));
    // (Where one looks: the middle.)
    let mid = screen.center().x;
    p.add(Shape::convex_polygon(vec![pos2(mid - 4.0, top + 19.0), pos2(mid + 4.0, top + 19.0), pos2(mid, top + 23.0)], look::faded(ORANGE, 0.7), Stroke::NONE));
    // (Its figure gives way to how far what is pointed at is, as that comes to the middle.)
    let faced = faced(c);
    let clear = c.to.map_or(1.0, |to| figure_clear(off_heading(to.bearing, c.heading).abs() as f32 * per)).min(faced.map_or(1.0, |f| figure_clear(f.1)));
    p.text(pos2(mid, top + 25.0), Align2::CENTER_TOP, format!("{}°", c.heading.round().rem_euclid(360.0)), font(10.0), shown(clear));
    for b in c.beside.iter().flatten() {
        let x = mid + off_heading(b.bearing, c.heading) as f32 * per;
        let edge = ((x - left) / (0.15 * WIDE)).min((left + WIDE - x) / (0.15 * WIDE)).clamp(0.0, 1.0);
        if edge > 0.0 {
            b.sign.draws(p, pos2(x, top + 9.5), 10.0, 0.5 * edge);
        }
    }
    if let Some((b, off)) = faced {
        let x = mid + off_heading(b.bearing, c.heading) as f32 * per;
        let pale = look::faded(Color32::from_rgb(200, 220, 255), 0.7 * (1.0 - figure_clear(off)));
        p.text(pos2(x, top + 28.0), Align2::CENTER_TOP, far_words(b.far), font(10.0), pale);
        if let Some(name) = b.id.and_then(named) {
            p.text(pos2(x, top + 40.0), Align2::CENTER_TOP, name, font(10.0), pale);
        }
    }
    if let Some(to) = c.to {
        let off = off_heading(to.bearing, c.heading);
        let x = mid + off.clamp(-BAND / 2.0, BAND / 2.0) as f32 * per;
        let edge = off.abs() > BAND / 2.0;
        to.sign.draws(p, pos2(x, top + 9.5), 11.0, 0.7 * if edge { 0.6 } else { 1.0 });
        let pale = look::faded(Color32::from_rgb(200, 220, 255), 0.7);
        let r = p.text(pos2(x, top + 28.0), Align2::CENTER_TOP, far_words(to.far), font(10.0), pale);
        let up = f32::from(higher(to.rise, to.far));
        if up != 0.0 {
            let at = pos2(r.right() + 6.0, r.center().y);
            p.add(Shape::convex_polygon(vec![at + vec2(0.0, -3.5 * up), at + vec2(3.5, 2.5 * up), at + vec2(-3.5, 2.5 * up)], pale, Stroke::NONE));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn far_words_as_today_s() {
        assert_eq!(far_words(850.4), "850 m");
        assert_eq!(far_words(4240.0), "4.2 km");
        assert_eq!(far_words(12_400.0), "12 km");
    }

    #[test]
    fn higher_or_lower_is_said_once_it_is_so() {
        assert_eq!([(5.0, 20.0), (12.0, 100.0), (-12.0, 100.0), (60.0, 4000.0), (400.0, 4000.0)].map(|(rise, far)| higher(rise, far)), [0, 1, -1, 0, 1]);
    }
    #[test]
    fn the_heading_gives_way_to_how_far_at_the_middle() {
        assert_eq!([0.0, 28.0, 34.0, 60.0].map(figure_clear), [0.0, 0.0, 0.5, 1.0]);
    }
    /// Of what the compass has besides, the one faced is named, and none where one goes is there.
    #[test]
    fn the_place_faced_is_named() {
        let at = |id, bearing| Some(Beside { id, bearing, far: 900.0, sign: Sign::Gate });
        let mut c = Compass { heading: 90.0, ..Compass::default() };
        (c.beside[0], c.beside[1]) = (at(None, 80.0), at(Some(4), 93.0));
        assert_eq!(faced(&c).map(|f| (f.0.id, f.1)), Some((Some(4), 9.0)));
        assert_eq!(faced(&Compass { heading: 200.0, ..c }), None);
        assert_eq!(faced(&Compass { to: Some(Pointed { bearing: 95.0, far: 10.0, rise: 0.0, sign: Sign::Spot }), ..c }), None);
    }
    #[test]
    fn a_bearing_off_where_one_looks() {
        assert_eq!(off_heading(10.0, 350.0), 20.0);
        assert_eq!(off_heading(350.0, 10.0), -20.0);
        assert_eq!(off_heading(180.0, 0.0), -180.0);
    }

    #[test]
    fn a_place_off_the_view_is_kept_at_its_edge() {
        let r = Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0));
        assert_eq!(kept_on(pos2(400.0, 300.0), r, 28.0), (pos2(400.0, 300.0), false));
        assert_eq!(kept_on(pos2(-50.0, 300.0), r, 28.0), (pos2(28.0, 300.0), true));
    }
}
