//! Where the player goes, as the screens show it (docs/rust-plan/31-the-maps/04-one-destination.md): "Go there" on every card of the star map, and on the card of what is gone to the way
//! there, a column of icons, the leg in hand lit, one figure each; the leg in hand in the corner for some seconds as it begins; the sign of a place, for the compass. What the way is,
//! the game says (`sim::way`).
use egui::{Align2, Color32, Pos2, Sense, Shape, Stroke, Ui, pos2, vec2};
use sim::craft::{Craft, ShipId};
use sim::places::store::Icon;
use sim::way::{Goal, Leg, No, To, Way};

use super::marked::{self, Lines, Own, Places, Placing};
use super::{ground, metres, sights, stands};
use crate::look::{self, AMBER, CYAN, SECOND, TEXT, UNIT, WHITE};

/// The leg in hand is told in the corner for so long as it begins, s.
pub(super) const TOLD: f64 = 8.0;
/// Farther than this on foot, m, one's own ship on that world is named with it.
const LONG: f64 = 20_000.0;

/// What the game tells of the way there: how far the leg in hand goes along the ground, m, and how soon one is there on foot, s; the hour there, where it is on the world one is on; how long
/// that leg has been the one in hand, s; the nearest ship on this world, and how far; whether one is on foot.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Going {
    pub way: Way,
    pub far: Option<f64>,
    pub soon: Option<f64>,
    pub hour: Option<f64>,
    pub since: f64,
    pub ship: Option<(ShipId, f64)>,
    pub foot: bool,
    /// The address to dial, by the gate.
    pub symbols: Option<Symbols>,
}
/// An address being dialled: its symbols, a letter each, the point of origin the last; how many of them are dialled; the address of the gate one is at, which its own point of origin is drawn from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Symbols {
    pub letters: [char; 7],
    pub done: usize,
    pub here: [char; 6],
    /// The seed of the world they are dialled from.
    pub world: u32,
}
/// What a place is shown by, wherever it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sign {
    Gate,
    Ship(Craft),
    Mark(Icon),
    Sight(sights::Kind),
    Spot,
}
impl Sign {
    pub fn draws(self, p: &egui::Painter, at: Pos2, size: f32, alpha: f32) {
        let c = look::faded(WHITE, alpha);
        match self {
            Sign::Gate => ground::icon(p, at, size, false, alpha),
            Sign::Ship(craft) => stands::ship(p, at, size * 1.15, craft, c),
            Sign::Mark(i) => marked::icon(p, at, size, i, look::faded(CYAN, alpha)),
            Sign::Sight(k) => sights::icon(p, at, size, k, c),
            Sign::Spot => marked::icon(p, at, size, Icon::Pin, c),
        }
    }
}

const WALK: Lines = (&[&[[0.05, -0.45], [0.0, 0.15], [0.45, 0.5], [0.5, 0.95]], &[[0.0, 0.15], [-0.25, 0.55], [-0.6, 0.9]], &[[-0.5, 0.05], [-0.3, -0.3], [0.05, -0.4], [0.35, -0.05], [0.65, -0.05]]], &[[0.12, -0.76, 0.18]]);
const DIAL: Lines = (&[&[[0.0, -0.95], [0.0, -0.35]], &[[0.82, -0.47], [0.3, -0.17]], &[[0.82, 0.47], [0.3, 0.17]], &[[0.0, 0.95], [0.0, 0.35]], &[[-0.82, 0.47], [-0.3, 0.17]], &[[-0.82, -0.47], [-0.3, -0.17]]], &[[0.0, 0.0, 0.95], [0.0, 0.0, 0.35]]);
const FLY: Lines = (&[&[[-0.95, 0.25], [0.95, -0.7], [0.25, 0.85], [-0.05, 0.2], [-0.95, 0.25]], &[[-0.05, 0.2], [0.95, -0.7]]], &[]);
const JUMP: Lines = (&[&[[-0.8, -0.7], [-0.1, 0.0], [-0.8, 0.7]], &[[0.1, -0.7], [0.8, 0.0], [0.1, 0.7]]], &[]);

/// A leg by its icon.
fn icon(p: &egui::Painter, at: Pos2, size: f32, leg: Leg, c: Color32, alpha: f32) {
    match leg {
        Leg::Walk(_) => marked::lined(p, at, size, WALK, c),
        Leg::Board(id) => stands::ship(p, at, size * 1.15, id.map_or(Craft::Jumper, |id| id.craft), c),
        Leg::Fly(_) => marked::lined(p, at, size, FLY, c),
        Leg::Dial => marked::lined(p, at, size, DIAL, c),
        Leg::Through => ground::icon(p, at, size, false, alpha),
        Leg::Jump => marked::lined(p, at, size, JUMP, c),
    }
}
/// What it is, as it is pointed at.
fn said(leg: Leg, foot: bool) -> &'static str {
    match leg {
        Leg::Walk(Goal::Gate) => "Walk to the Stargate",
        Leg::Walk(_) => "Walk there",
        Leg::Board(Some(_)) => "Take this ship",
        Leg::Board(None) => "Take a ship from there on",
        Leg::Fly(Goal::Gate) => "Fly to the Stargate",
        Leg::Fly(_) => "Fly there",
        Leg::Dial => "Dial it: its symbols are lit on the DHD",
        Leg::Through if foot => "Step through",
        Leg::Through => "Fly through",
        Leg::Jump => "Jump there",
    }
}
/// Why there is no way.
pub fn why(no: No) -> &'static str {
    match no {
        No::Foot => "No way there on foot",
        No::Route => "No route: your point of origin is in its address",
        No::Gone => "Its gate is gone",
        No::Address => "Its address is not known",
        No::TooBig => "This ship is too big for the gate",
    }
}
/// The system a destination is in, by name.
fn system(to: &To) -> String {
    match &to.place.system {
        sim::places::System::Gate(seed) => rules::names::gate_world(*seed),
        sim::places::System::Star(_) => to.name.to_string(),
    }
}
fn minutes(s: f64) -> String {
    let m = (s / 60.0).round();
    if m < 1.0 {
        "under a minute".into()
    } else if m < 90.0 {
        format!("{m:.0} min")
    } else {
        format!("{:.0} h", m / 60.0)
    }
}
/// Its one figure: how far, for the leg in hand; the world dialled; the ship to take.
fn figure(leg: Leg, first: bool, to: &To, g: &Going) -> String {
    let far = || g.far.filter(|_| first).map(metres);
    match leg {
        Leg::Walk(Goal::Gate) | Leg::Fly(Goal::Gate) => far().unwrap_or_else(|| "The Stargate".into()),
        Leg::Walk(_) | Leg::Fly(_) => far().unwrap_or_else(|| to.name.to_string()),
        Leg::Board(Some(id)) => {
            let name = id.craft.spec().name;
            let name = name.strip_prefix("the ").unwrap_or(name);
            far().map_or_else(|| name.to_string(), |far| format!("{name}, {far}"))
        }
        Leg::Board(None) => "A ship there".into(),
        Leg::Dial => system(to),
        Leg::Through => if g.way.one_way { "No way back" } else { "The Stargate" }.into(),
        Leg::Jump => system(to),
    }
}

impl Going {
    /// Whether its address is begun: it stays in the corner till the gate has it all.
    fn dials(&self) -> bool {
        self.way.first() == Some(Leg::Dial) && self.symbols.is_some_and(|s| s.done > 0)
    }
}
impl Places {
    /// Where one goes, and whether that is it.
    pub fn to(&self) -> Option<&To> {
        self.marks.as_ref()?.to.as_ref()
    }
    fn goes(&self, to: &To) -> bool {
        self.to().is_some_and(|t| t.same(to))
    }
    /// Whether the way there goes by this world's gate now.
    pub(super) fn by_gate(&self) -> bool {
        self.going.is_some_and(|g| g.way.goal() == Some(Goal::Gate))
    }
}

/// On a card: the button that sets it as where one goes, or lets it go; under it, once it is, the way there.
pub(super) fn on_card(ui: &mut Ui, own: &mut Own, to: To) {
    if own.told.marks.is_none() {
        return;
    }
    let on = own.told.goes(&to);
    let tip = if on { "Where you go: press to go there no more" } else { "The compass, your ship's glass and the DHD lead you there. One place at a time" };
    if look::button(ui, if on { "Going there" } else { "Go there" }, true, on).on_hover_text(tip).clicked() {
        own.asks.push(Placing::Go((!on).then_some(to)));
    }
    if on {
        way(ui, own.told);
    }
}
/// The way to where one goes, a row a leg, the one in hand lit; why there is none; the hour there.
pub(super) fn way(ui: &mut Ui, told: &Places) {
    let (Some(to), Some(g)) = (told.to(), &told.going) else { return };
    let row = |ui: &mut Ui, tip: &str, draws: &dyn Fn(&egui::Painter, Pos2), (words, c): (&str, Color32)| {
        let (r, hit) = ui.allocate_exact_size(vec2(ui.available_width(), 1.6 * UNIT), Sense::hover());
        hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, format!("{tip}: {words}")));
        draws(ui.painter(), pos2(r.left() + UNIT, r.center().y));
        ui.painter().text(pos2(r.left() + 2.3 * UNIT, r.center().y), Align2::LEFT_CENTER, words, look::read(0.85), c);
        hit.on_hover_text(tip);
    };
    ui.add_space(0.2 * UNIT);
    for (k, leg) in g.way.legs().enumerate() {
        let first = k == 0;
        let (c, alpha) = if first { (WHITE, 1.0) } else { (SECOND, 0.55) };
        let mut words = figure(leg, first, to, g);
        if let Some(s) = g.soon.filter(|_| first) {
            words += &format!(", {}", minutes(s));
        }
        let ink = if leg == Leg::Through && g.way.one_way { AMBER } else if first { TEXT } else { SECOND };
        row(ui, said(leg, g.foot), &|p, at| icon(p, at, 15.0, leg, c, alpha), (words.as_str(), ink));
    }
    if let Some(no) = g.way.no {
        row(ui, "No way", &|p, at| marked::icon(p, at, 14.0, Icon::Danger, AMBER), (why(no), AMBER));
    }
    if let Some(h) = g.hour {
        let sun: Lines = (&[&[[0.0, -0.45], [0.0, 0.0], [0.4, 0.2]]], &[[0.0, 0.0, 0.9]]);
        row(ui, "The hour there", &|p, at| marked::lined(p, at, 13.0, sun, SECOND), (format!("{:02}:{:02}", h as u32 % 24, (h.fract() * 60.0) as u32).as_str(), SECOND));
    }
}

/// Whether the corner has something of it to say now.
pub fn speaks(told: &Places) -> bool {
    told.to().is_some() && told.going.is_some_and(|g| (g.since < TOLD && (g.way.no.is_some() || (g.foot && g.way.first().is_some()))) || (g.foot && g.dials()))
}
/// The leg in hand, in the corner over the hints, as it begins: its icon and its figure; on a long walk, one's ship on that world. `right`: its right end. Where the next line goes.
pub fn in_corner(p: &egui::Painter, right: Pos2, told: &Places) -> f32 {
    let (Some(to), Some(g)) = (told.to(), &told.going) else { return right.y };
    if !speaks(told) {
        return right.y;
    }
    // (It fades as it goes.)
    let alpha = if g.dials() { 1.0 } else { (TOLD - g.since).clamp(0.0, 1.0) as f32 };
    let mut y = right.y;
    let line = |y: &mut f32, words: &str, c: Color32, draws: &dyn Fn(Pos2)| {
        let r = p.text(pos2(right.x, *y), Align2::RIGHT_CENTER, words, look::read(1.0), look::faded(c, alpha));
        draws(pos2(r.left() - 1.1 * UNIT, *y));
        *y -= 2.0 * UNIT;
    };
    if let Some(no) = g.way.no {
        line(&mut y, why(no), AMBER, &|at| marked::icon(p, at, 16.0, Icon::Danger, look::faded(AMBER, alpha)));
    } else if let Some(leg) = g.way.first() {
        if let (Leg::Dial, Some(s)) = (leg, &g.symbols) {
            ticked_off(p, pos2(right.x, y), s, alpha);
            y -= 2.4 * UNIT;
        }
        line(&mut y, &figure(leg, true, to, g), TEXT, &|at| icon(p, at, 17.0, leg, look::faded(WHITE, alpha), alpha));
        if let (Leg::Walk(_), Some((id, far)), true) = (leg, g.ship, g.far.is_some_and(|far| far > LONG)) {
            line(&mut y, &metres(far), SECOND, &|at| stands::ship(p, at, 18.0, id.craft, look::faded(SECOND, alpha)));
        }
    }
    y
}

/// An address's symbols in a row, `right` its right end: those dialled ticked and dim, the next one lit as its key is.
fn ticked_off(p: &egui::Painter, right: Pos2, s: &Symbols, alpha: f32) {
    let (size, step) = (1.5 * UNIT, 1.95 * UNIT);
    let here: String = s.here.iter().collect();
    for (k, letter) in s.letters.iter().enumerate() {
        let at = pos2(right.x - 0.5 * size - (s.letters.len() - 1 - k) as f32 * step, right.y);
        let c = match k.cmp(&s.done) {
            std::cmp::Ordering::Less => look::faded(SECOND, 0.5 * alpha),
            std::cmp::Ordering::Equal => look::faded(CYAN, alpha),
            std::cmp::Ordering::Greater => look::faded(TEXT, 0.8 * alpha),
        };
        crate::book::sign(p, egui::Rect::from_center_size(at, vec2(size, size)), *letter, (&here, s.world), c);
        if k < s.done {
            let tick = [[-0.28, 0.0], [-0.06, 0.22], [0.34, -0.26]].map(|[x, y]: [f32; 2]| at + vec2(x, y) * size);
            p.add(Shape::line(tick.to_vec(), Stroke::new(2.0, look::faded(CYAN, 0.9 * alpha))));
        }
    }
}

/// The way from oneself to the world one goes to, on its system's map: a faint arc.
pub(super) fn arc(p: &egui::Painter, a: Pos2, b: Pos2) {
    let d = b - a;
    if d.length() < 24.0 {
        return;
    }
    let over = a + d * 0.5 + vec2(d.y, -d.x) * if d.x < 0.0 { -0.16 } else { 0.16 };
    let at = |t: f32| a + (over - a) * (2.0 * t * (1.0 - t)) + d * (t * t);
    let line: Vec<Pos2> = (0..=40).map(|k| at(k as f32 / 40.0)).collect();
    p.extend(Shape::dashed_line(&line, Stroke::new(1.4, look::faded(AMBER, 0.45)), 7.0, 5.0));
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::places::Place;
    use sim::way::{By, From, Route, What, way};

    /// Each leg says one thing in the corner and on the card; the first alone how far.
    #[test]
    fn a_leg_has_one_figure() {
        let to = To::new(Place::world("41").expect("a world").on(1.0, 2.0, 0.0), What::Mark(1), "Lake 3");
        let from = From { seed: 3000, body: "", by: By::Foot, space: false, by_gate: false, open: false, ship: None, route: Route::OneWay };
        let g = Going { way: way(&from, &to), far: Some(2400.0), foot: true, ..Going::default() };
        let all: Vec<String> = g.way.legs().enumerate().map(|(k, l)| figure(l, k == 0, &to, &g)).collect();
        assert_eq!(all, ["2.4 km".to_string(), rules::names::gate_world(41), "No way back".into(), "Lake 3".into()]);
        assert_eq!([20.0, 600.0, 7200.0].map(minutes), ["under a minute", "10 min", "2 h"]);
    }
    /// An address begun stays in the corner, however long it takes; one not begun is told as it comes in hand, then no more.
    #[test]
    fn an_address_begun_stays_in_the_corner() {
        let to = To::new(Place::world("41").expect("a world"), What::Spot, "");
        let from = From { seed: 3000, body: "", by: By::Foot, space: false, by_gate: true, open: false, ship: None, route: Route::Known };
        let symbols = |done| Some(Symbols { letters: ['a', 'b', 'c', 'd', 'e', 'f', 'o'], done, here: ['g', 'h', 'i', 'j', 'k', 'l'], world: 3000 });
        let told = |since: f64, done: usize| {
            let mut marks = sim::places::store::Marks::default();
            marks.to = Some(to.clone());
            Places { marks: Some(marks.into()), going: Some(Going { way: way(&from, &to), foot: true, since, symbols: symbols(done), ..Going::default() }), ..Places::default() }
        };
        assert_eq!([(1.0, 0), (60.0, 0), (60.0, 1), (60.0, 7)].map(|(since, done)| speaks(&told(since, done))), [true, false, true, true]);
    }
    /// The lines of the legs' icons keep inside their box.
    #[test]
    fn the_icons_keep_in_their_box() {
        for (open, rings) in [WALK, DIAL, FLY, JUMP] {
            assert!(open.iter().flat_map(|l| l.iter()).flatten().all(|v| v.abs() <= 1.0) && rings.iter().all(|[x, y, r]| x.abs().max(y.abs()) + r <= 1.0));
        }
    }
}
