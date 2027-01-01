//! What the launcher shows, in the gate room's look (docs/UI_STYLE.md): the gate in its middle, a chevron locked for each ninth of what comes, open once the
//! game can be played; what is new beside it.
use egui::epaint::{Mesh, PathShape, PathStroke};
use egui::text::{LayoutJob, TextWrapping};
use egui::{Align2, Color32, CursorIcon, FontId, Id, Painter, Pos2, Rect, ScrollArea, Sense, Shape, Stroke, Ui, UiBuilder, Vec2, pos2, vec2};
use std::path::PathBuf;

mod runs;
pub use runs::Runs;

use painted::gate;
use ui::look::{self, UNIT};

use crate::folders::Which;
use crate::list::{Branch, Kind, New};
use crate::work::{At, Do, Offer, Said, State};

/// The window, units: a unit is `PIXELS` of the screen's own.
pub const SIZE: [f32; 2] = [72.0, 43.0];
pub const PIXELS: f32 = 15.0;
const MIDDLE: [f32; 2] = [20.5, 21.6];
const RADIUS: f32 = 14.6;
const SEGMENTS: usize = 40;
/// What is pressed, and the menu of the two games under it, from the gate's middle: the two together are in its middle. Where the menu is in the window.
const PRESSED: [f32; 2] = [-1.85, 3.6];
const UNDER: [f32; 2] = [2.45, 2.7];
/// Under both, once another version is out.
const UPDATE: [f32; 2] = [5.9, 2.3];
pub const BRANCH: [f32; 2] = [MIDDLE[0], MIDDLE[1] + UNDER[0]];

/// What the window itself is asked.
#[derive(Clone, Debug, PartialEq)]
pub enum Asked {
    Drag,
    PutAway,
    Close,
    Work(Do),
    /// A folder shown in Windows' own window; another picked in its place.
    Open(Which),
    Choose(Which),
    Remove,
    /// The save of the branch shown.
    Erase,
    /// Whether the player's runs are sent, as they answered it; the nickname changed; what the site has of them deleted; the files shown; the site's page of it.
    Answer { yes: bool, name: String },
    Name(String),
    Forget,
    Sent,
    Privacy,
}
/// What is the page's own, from one frame to the next.
#[derive(Clone, Debug)]
pub struct Shown {
    pub settings: bool,
    pub desktop: bool,
    /// The game picked, and those that can be.
    pub branch: Branch,
    pub offered: Vec<Offer>,
    /// Whether it is installed, so that there is something to set.
    pub installed: bool,
    /// Of the game, of the player's own files; what is free where each is, bytes.
    pub places: [PathBuf; 2],
    pub free: [Option<u64>; 2],
    /// Windows' own window is open for one of them.
    pub choosing: bool,
    /// Why the one picked can't be taken.
    pub word: Option<String>,
    pub runs: Runs,
    /// Whether that branch has a save; whether to erase it is being asked.
    pub save: bool,
    pub erasing: bool,
    /// Play starts from a seed, not from the save: that one, as it is written.
    pub custom: bool,
    pub seed: String,
    pub asked: Vec<Asked>,
}
impl Default for Shown {
    fn default() -> Shown {
        Shown { settings: false, desktop: true, branch: Branch::Live, offered: Vec::new(), installed: true, places: Default::default(), free: [None; 2], choosing: false, word: None, runs: Runs::default(), save: false, erasing: false, custom: false, seed: String::new(), asked: Vec::new() }
    }
}

fn at(r: Rect, x: f32, y: f32) -> Pos2 {
    r.min + vec2(x, y) * UNIT
}
fn laid(p: &Painter, text: &str, font: FontId, colour: Color32, width: f32, rows: usize) -> std::sync::Arc<egui::Galley> {
    let mut job = LayoutJob::simple(text.to_string(), font, colour, width);
    job.wrap = TextWrapping { max_width: width, max_rows: rows, break_anywhere: false, overflow_character: Some('\u{2026}') };
    p.layout_job(job)
}
fn mb(bytes: u64) -> u64 {
    bytes.div_ceil(1_000_000)
}
/// A day as it is said, of ms since 1970.
pub fn day(ms: i64) -> String {
    const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    // (Howard Hinnant's sums: years begun in March, by eras of 400.)
    let z = ms.div_euclid(86_400_000) + 719_468;
    let (era, doe) = (z.div_euclid(146_097), z.rem_euclid(146_097));
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 2 } else { mp - 10 };
    format!("{} {} {}", doy - (153 * mp + 2) / 5 + 1, MONTHS[m as usize], yoe + era * 400 + i64::from(m < 2))
}

/// `way`: how much came, of how much, bytes. `now`: seconds, for what breathes.
pub fn draw(ui: &mut Ui, s: &State, way: [u64; 2], shown: &mut Shown) {
    let all = ui.max_rect();
    let p = ui.painter().clone();
    edge(&p, all);
    // (Held anywhere at its top, it is carried.)
    let top = Rect::from_min_size(all.min, vec2(all.width(), 4.0 * UNIT));
    if ui.interact(top, Id::unique("top"), Sense::drag()).drag_started() {
        shown.asked.push(Asked::Drag);
    }
    p.text(at(all, 2.6, 2.6), Align2::LEFT_CENTER, "STARGATE GALAXY", look::titled(1.55), look::CYAN);
    p.hline(at(all, 2.6, 0.0).x..=at(all, SIZE[0] - 3.0, 0.0).x, at(all, 0.0, 4.8).y, Stroke::new(1.0, look::faded(look::LINE, 0.5)));
    corner(ui, all, shown);

    let share = if way[1] == 0 { 0.0 } else { way[0] as f32 / way[1] as f32 };
    let open = matches!(s.at, At::Ready | At::Playing);
    // (Nothing to tell beside it yet: it stands alone.)
    let beside = shown.settings || shown.runs.ask || told(s).is_some_and(|r| r.2.iter().any(|v| !v.news.is_empty())) || s.at == At::New;
    let middle = at(all, if beside { MIDDLE[0] } else { SIZE[0] / 2.0 }, MIDDLE[1]);
    lit(&p, middle, open);
    if open {
        horizon(&p, middle, 0.785 * RADIUS * UNIT);
    }
    let locked = match s.at {
        At::Coming | At::Moving => (share * 9.0) as usize,
        At::Ready | At::Playing => 9,
        _ => 0,
    };
    gate::draw(&p, middle, RADIUS * UNIT, locked);
    within(ui, middle, s, way, share, shown);

    let side = Rect::from_min_max(at(all, 40.5, 6.4), at(all, 69.0, 36.8));
    if beside {
        p.vline(side.left() - 1.5 * UNIT, side.y_range(), Stroke::new(1.0, look::faded(look::LINE, 0.5)));
        if shown.runs.ask {
            runs::question(ui, side, shown);
        } else if shown.settings {
            settings(ui, side, s, shown);
        } else if s.at == At::New {
            chosen(ui, side, shown);
        } else {
            news(ui, side, s);
        }
    }
    foot(ui, all, (s, shown), way, share);
}

/// The frame round it all, and what is cut of its corners.
fn edge(p: &Painter, all: Rect) {
    let r = all.shrink(1.0);
    let mut line = look::cut(r, 1.2 * UNIT);
    line.push(line[0]);
    p.add(PathShape::line(line, Stroke::new(2.0, look::FRAME)));
    for k in [0.3, 0.7] {
        let x = r.left() + r.width() * k;
        for y in [r.top() + 3.0, r.bottom() - 3.0] {
            p.hline(x - UNIT..=x + UNIT, y, Stroke::new(3.0, look::LINE));
        }
    }
}

/// A ring of light, from one radius to another, from one colour to another.
fn ring(p: &Painter, c: Pos2, far: [f32; 2], colours: [Color32; 2]) {
    const ROUND: u32 = 96;
    let mut m = Mesh::default();
    for k in 0..ROUND {
        let (s, x) = (k as f32 / ROUND as f32 * std::f32::consts::TAU).sin_cos();
        for (r, colour) in far.iter().zip(colours) {
            m.colored_vertex(c + vec2(x, s) * *r, colour);
        }
        let (a, b) = (2 * k, 2 * ((k + 1) % ROUND));
        m.add_triangle(a, a + 1, b);
        m.add_triangle(b, a + 1, b + 1);
    }
    p.add(Shape::mesh(m));
}
/// What the gate throws round it, more once it is open; the dark in it while it is not.
fn lit(p: &Painter, c: Pos2, open: bool) {
    let r = RADIUS * UNIT;
    let blue = Color32::from_rgb(0x2f, 0x9b, 0xe0);
    ring(p, c, [0.97 * r, 1.22 * r], [look::faded(blue, if open { 0.34 } else { 0.16 }), Color32::TRANSPARENT]);
    if !open {
        ring(p, c, [0.0, 0.785 * r], [look::faded(look::GROUND, 0.35), look::faded(look::GROUND, 0.85)]);
    }
}
/// The gate's water, lit from its middle: no ring in it, nothing that moves.
fn horizon(p: &Painter, c: Pos2, radius: f32) {
    const ROUND: u32 = 96;
    let (lit, deep) = (Color32::from_rgb(0x2f, 0x9b, 0xe0), Color32::from_rgb(0x0a, 0x3b, 0x70));
    let mut m = Mesh::default();
    m.colored_vertex(c, lit);
    for k in 0..ROUND {
        let (s, x) = (k as f32 / ROUND as f32 * std::f32::consts::TAU).sin_cos();
        m.colored_vertex(c + vec2(x, s) * radius, deep);
        m.add_triangle(0, k + 1, (k + 1) % ROUND + 1);
    }
    p.add(Shape::mesh(m));
}

/// The release whose changelog is told: the one that is out, else the one here.
fn told(s: &State) -> Option<&Said> {
    s.next.as_ref().or(s.release.as_ref())
}

/// A button as large as its place: the one thing to press, a thin line round it.
fn great(ui: &mut Ui, r: Rect, text: &str) -> bool {
    let seen = ui.interact(r, Id::unique(text), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    let lit = seen.hovered() || seen.has_focus();
    seen.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, text));
    let p = ui.painter();
    p.add(PathShape::convex_polygon(look::cut_two(r, 0.7 * UNIT), if lit { look::WHITE } else { look::CYAN }, PathStroke::NONE));
    p.add(PathShape::closed_line(look::cut_two(r.expand(0.3 * UNIT), 0.85 * UNIT), Stroke::new(1.0, look::faded(look::CYAN, if lit { 1.0 } else { 0.55 }))));
    p.text(r.center(), Align2::CENTER_CENTER, text, look::titled(1.35), look::ON_CYAN);
    seen.clicked()
}
/// A small one that is to be seen: lit as what is live, and throwing some of it round itself.
fn bright(ui: &mut Ui, r: Rect, text: &str) -> bool {
    let seen = ui.interact(r, Id::unique(text), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    let lit = seen.hovered() || seen.has_focus();
    seen.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, text));
    let p = ui.painter();
    for k in (1..=8).rev() {
        let far = k as f32 * 0.11 * UNIT;
        p.add(PathShape::convex_polygon(look::cut_two(r.expand(far), 0.5 * UNIT + 0.6 * far), look::faded(look::LIME, if lit { 0.07 } else { 0.045 }), PathStroke::NONE));
    }
    p.add(PathShape::convex_polygon(look::cut_two(r, 0.5 * UNIT), if lit { look::WHITE } else { look::LIME }, PathStroke::NONE));
    p.text(r.center(), Align2::CENTER_CENTER, text, look::titled(0.95), look::ON_CYAN);
    seen.clicked()
}
/// A lesser one: its line alone, filled as it is pointed at.
fn lesser(ui: &mut Ui, r: Rect, text: &str, able: bool) -> bool {
    let seen = ui.interact(r, Id::unique(text), if able { Sense::click() } else { Sense::hover() });
    seen.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, able, text));
    let lit = able && (seen.hovered() || seen.has_focus());
    let dim = if able { 1.0 } else { 0.35 };
    let p = ui.painter();
    let round = look::cut_two(r, 0.45 * UNIT);
    p.add(PathShape::convex_polygon(round.clone(), if lit { look::CYAN } else { look::faded(look::DEEP, 0.6 * dim) }, PathStroke::NONE));
    p.add(PathShape::closed_line(round, Stroke::new(1.0, look::faded(look::LINE, dim))));
    p.text(r.center(), Align2::CENTER_CENTER, text, look::strong(1.05), if lit { look::ON_CYAN } else { look::faded(look::TEXT, dim) });
    if able { seen.on_hover_cursor(CursorIcon::PointingHand).clicked() } else { false }
}
/// What is in the gate's middle: what to press, or how far it is.
fn within(ui: &mut Ui, c: Pos2, s: &State, way: [u64; 2], share: f32, shown: &mut Shown) {
    let place = |[down, high]: [f32; 2]| Rect::from_center_size(c + vec2(0.0, down * UNIT), vec2(12.0, high) * UNIT);
    let button = place(PRESSED);
    let p = ui.painter().clone();
    match &s.at {
        At::Ready if shown.runs.ask => {
            p.text(c, Align2::CENTER_CENTER, "One question first", look::read(1.1), look::TEXT);
            return;
        }
        At::Ready => {
            // (Another is out: the player's to choose.)
            if s.next.is_some() && bright(ui, Rect::from_center_size(place(UPDATE).center(), vec2(8.4, UPDATE[1]) * UNIT), "Update") {
                shown.asked.push(Asked::Work(Do::Update));
            }
            if great(ui, button, "Play") {
                let seed = shown.seed.parse().ok().filter(|_| shown.custom);
                if shown.custom && seed.is_none() {
                    (shown.settings, shown.word) = (true, Some("Write the seed to start from, or choose your save".into()));
                } else {
                    shown.asked.push(Asked::Work(Do::Play(seed)));
                }
            }
        }
        At::New => {
            if great(ui, button, "Install") {
                shown.asked.push(Asked::Work(Do::Install { desktop: shown.desktop, branch: shown.branch, places: shown.places.clone() }));
            }
        }
        At::Stuck(why) => {
            let (text, does) = if s.next.is_some() { ("Update", Do::Update) } else { ("Try again", Do::Look) };
            if why != crate::work::UNABLE && great(ui, button, text) {
                shown.asked.push(Asked::Work(does));
            }
        }
        At::Coming | At::Moving if way[1] > 0 => {
            p.text(c, Align2::CENTER_CENTER, format!("{} %", (share * 100.0) as u32), look::titled(2.6), look::WHITE);
        }
        At::Coming | At::Looking | At::Moving => {
            p.text(c, Align2::CENTER_CENTER, if s.at == At::Moving { "Moving" } else { "Looking for updates" }, look::read(1.1), look::SECOND);
        }
        At::Playing => {
            p.text(c, Align2::CENTER_CENTER, "Playing", look::titled(1.25), look::WHITE);
        }
    }
    if matches!(s.at, At::New | At::Ready | At::Stuck(_)) {
        branches(ui, place(UNDER), shown);
    }
}
/// Under what is to be pressed: which of the two games it is, and the menu of them.
fn branches(ui: &mut Ui, r: Rect, shown: &mut Shown) {
    let seen = ui.interact(r, Id::unique("branch"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    seen.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, shown.branch.name()));
    let open = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&seen));
    let line = if open || seen.hovered() || seen.has_focus() { look::CYAN } else { look::LINE };
    let p = ui.painter();
    p.add(PathShape::convex_polygon(look::cut_two(r, 0.6 * UNIT), look::faded(look::GROUND, 0.8), PathStroke::NONE));
    p.add(PathShape::closed_line(look::cut_two(r, 0.6 * UNIT), Stroke::new(1.0, line)));
    p.text(r.center(), Align2::CENTER_CENTER, shown.branch.name(), look::titled(0.95), look::WHITE);
    // (Down; up while its menu is open.)
    let (c, tip) = (pos2(r.right() - 1.3 * UNIT, r.center().y), if open { -0.22 } else { 0.22 } * UNIT);
    p.add(PathShape::line(vec![c + vec2(-0.42 * UNIT, -tip), c + vec2(0.0, tip), c + vec2(0.42 * UNIT, -tip)], Stroke::new(1.5, line)));
    let was = shown.branch;
    egui::Popup::menu(&seen).frame(egui::Frame::NONE).gap(0.4 * UNIT).width(r.width()).show(|ui| {
        let each = 2.5 * UNIT;
        let of = |b: &Branch| *b == was || shown.offered.iter().any(|o| o.branch == *b);
        let all: Vec<Branch> = Branch::ALL.into_iter().filter(of).collect();
        let (menu, _) = ui.allocate_exact_size(vec2(r.width(), each * all.len() as f32), Sense::hover());
        let round = look::cut_two(menu, 0.6 * UNIT);
        ui.painter().add(PathShape::convex_polygon(round.clone(), look::GLASS[0], PathStroke::NONE));
        for (k, b) in all.into_iter().enumerate() {
            let row = Rect::from_min_size(menu.min + vec2(0.0, k as f32 * each), vec2(menu.width(), each));
            let seen = ui.interact(row, Id::unique(("branch", b.name())), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            seen.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, b == was, b.name()));
            let on = seen.hovered() || seen.has_focus();
            let p = ui.painter();
            if on {
                p.add(PathShape::convex_polygon(look::cut_two(row.shrink(0.25 * UNIT), 0.4 * UNIT), look::CYAN, PathStroke::NONE));
            }
            p.text(row.center(), Align2::CENTER_CENTER, b.name(), look::titled(0.95), if on { look::ON_CYAN } else { look::TEXT });
            if b == was {
                p.rect_filled(Rect::from_center_size(pos2(row.left() + 1.3 * UNIT, row.center().y), Vec2::splat(0.45 * UNIT)), 0.0, if on { look::ON_CYAN } else { look::LIME });
            }
            if seen.on_hover_ui(|ui| tip_of(ui, b)).clicked() {
                shown.branch = b;
            }
        }
        ui.painter().add(PathShape::closed_line(round, Stroke::new(1.0, look::LINE)));
    });
    if shown.branch != was && shown.installed {
        shown.asked.push(Asked::Work(Do::Turn(shown.branch)));
    }
}
fn tip_of(ui: &mut Ui, b: Branch) {
    tip(ui, ["The game as it is given out", "The game being made: newer, with faults still"][b as usize]);
}
/// A choice: its square full, or empty.
fn tick(ui: &mut Ui, r: Rect, text: &str, on: &mut bool) {
    let seen = ui.interact(r, Id::unique(text), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    if seen.clicked() {
        *on = !*on;
    }
    let colour = if seen.hovered() { look::CYAN } else { look::TEXT };
    let p = ui.painter();
    let words = p.layout_no_wrap(text.into(), look::read(1.0), colour);
    let left = r.left();
    let square = Rect::from_center_size(pos2(left + 0.45 * UNIT, r.center().y), Vec2::splat(0.9 * UNIT));
    p.rect_stroke(square, 0.0, Stroke::new(1.0, colour), egui::StrokeKind::Inside);
    if *on {
        p.rect_filled(square.shrink(0.2 * UNIT), 0.0, look::CYAN);
    }
    p.galley(pos2(left + 1.5 * UNIT, r.center().y - words.size().y / 2.0), words, colour);
}

/// Its settings, put away, closed: bare signs in thin lines, their names as they are pointed at.
fn corner(ui: &mut Ui, all: Rect, shown: &mut Shown) {
    let one = |k: f32, name: &str, on: bool, sign: &dyn Fn(&Painter, Pos2, Stroke)| {
        let c = at(all, SIZE[0] - 2.9 - 2.6 * k, 2.6);
        let seen = ui.interact(Rect::from_center_size(c, Vec2::splat(2.2 * UNIT)), Id::unique(name), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        seen.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
        let colour = if seen.hovered() || on { look::CYAN } else { look::SECOND };
        sign(ui.painter(), c, Stroke::new(1.5, colour));
        let seen = seen.on_hover_ui(|ui| tip(ui, name));
        seen.clicked()
    };
    let far = 0.5 * UNIT;
    if one(0.0, "Close", false, &|p, c, s| {
        for d in [vec2(far, far), vec2(far, -far)] {
            p.line_segment([c - d, c + d], s);
        }
    }) {
        shown.asked.push(Asked::Close);
    }
    if one(1.0, "Put away", false, &|p, c, s| _ = p.line_segment([c + vec2(-far, far), c + vec2(far, far)], s)) {
        shown.asked.push(Asked::PutAway);
    }
    if shown.installed
        && !shown.runs.ask
        && one(2.0, if shown.settings { "Back to what is new" } else { "Settings" }, shown.settings, &|p, c, s| {
            look::gear(p, c, 0.66 * UNIT, s.color);
        })
    {
        (shown.settings, shown.erasing) = (!shown.settings, false);
    }
}
fn tip(ui: &mut Ui, text: &str) {
    ui.set_max_width(24.0 * UNIT);
    ui.label(egui::RichText::new(text).font(look::read(0.95)).color(look::TEXT));
}

fn column(ui: &mut Ui, r: Rect, inside: impl FnOnce(&mut Ui)) {
    ui.scope_builder(UiBuilder::new().max_rect(r), |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        inside(ui);
    });
}
/// The changelog: each version, the newest first, what it brought by its kind; which is the one here, while another is out.
fn news(ui: &mut Ui, r: Rect, s: &State) {
    column(ui, r, |ui| {
        look::heading(ui, "Changelog");
        ui.add_space(0.8 * UNIT);
        let Some((_, _, log)) = told(s) else { return };
        let here = s.release.as_ref().filter(|_| s.next.is_some()).and_then(|r| log.iter().position(|v| v.version == r.0));
        look::list(ui, ScrollArea::vertical().id_salt("news").auto_shrink([false, false]), |ui| {
            let wide = ui.available_width() - 1.2 * UNIT;
            for (k, v) in log.iter().enumerate() {
                let (r, _) = ui.allocate_exact_size(vec2(wide, 2.0 * UNIT), Sense::hover());
                let p = ui.painter();
                let y = r.top() + 0.7 * UNIT;
                let name = p.text(pos2(r.left(), y), Align2::LEFT_CENTER, &v.version, look::titled(1.15), look::CYAN);
                let tag = match here {
                    Some(h) if k < h => Some(("Available", look::LIME)),
                    Some(h) if k == h => Some(("Installed", look::GREEN)),
                    _ => None,
                };
                if let Some((text, colour)) = tag {
                    p.text(pos2(name.right() + 1.0 * UNIT, y), Align2::LEFT_CENTER, text, look::strong(0.9), colour);
                }
                p.text(pos2(r.right(), y), Align2::RIGHT_CENTER, day(v.at), look::read(0.95), look::SECOND);
                p.hline(r.x_range(), r.bottom() - 0.5 * UNIT, Stroke::new(1.0, look::faded(look::LINE, 0.45)));
                if v.news.is_empty() {
                    entry(ui, wide, &New { kind: Kind::Fixed, name: String::new(), says: "Small repairs".into() });
                }
                for (kind, title) in [(Kind::New, "New"), (Kind::Smoother, "Smoother"), (Kind::Fixed, "Fixed")] {
                    let of: Vec<&New> = v.news.iter().filter(|n| n.kind == kind).collect();
                    if of.is_empty() {
                        continue;
                    }
                    let (r, _) = ui.allocate_exact_size(vec2(wide, 1.6 * UNIT), Sense::hover());
                    ui.painter().text(r.left_center(), Align2::LEFT_CENTER, title, look::strong(1.0), look::HEADING);
                    of.into_iter().for_each(|n| entry(ui, wide, n));
                    ui.add_space(0.3 * UNIT);
                }
                ui.add_space(0.9 * UNIT);
            }
        });
    });
}
/// One thing of a version: a small square, its name, what it changes for who plays.
fn entry(ui: &mut Ui, wide: f32, n: &New) {
    let (left, wide_in) = (1.0 * UNIT, wide - 1.0 * UNIT);
    let says = laid(ui.painter(), &n.says, look::read(0.95), look::TEXT, wide_in, 8);
    let name = (!n.name.is_empty()).then(|| laid(ui.painter(), &n.name, look::strong(1.0), look::WHITE, wide_in, 3));
    let under = name.as_ref().map_or(0.0, |g| g.size().y + 0.1 * UNIT);
    let first = name.as_ref().unwrap_or(&says).rows.first().map_or(UNIT, |r| r.height());
    let high = under + if n.says.is_empty() { 0.0 } else { says.size().y };
    let (r, _) = ui.allocate_exact_size(vec2(wide, high + 0.55 * UNIT), Sense::hover());
    let p = ui.painter();
    p.rect_filled(Rect::from_center_size(r.min + vec2(0.3 * UNIT, 0.5 * first), Vec2::splat(0.3 * UNIT)), 0.0, look::LINE);
    if let Some(name) = name {
        p.galley(r.min + vec2(left, 0.0), name, look::WHITE);
    }
    p.galley(r.min + vec2(left, under), says, look::TEXT);
}
/// A line of the settings: its name, what it is behind a "?", the width of both.
fn named(ui: &mut Ui, at: Pos2, name: &str, does: &str) -> f32 {
    let words = ui.painter().layout_no_wrap(name.into(), look::read(1.05), look::TEXT);
    let wide = words.size().x;
    ui.painter().galley(pos2(at.x, at.y - words.size().y / 2.0), words, look::TEXT);
    let help = Rect::from_center_size(pos2(at.x + wide + 1.3 * UNIT, at.y), Vec2::splat(1.2 * UNIT));
    look::help(&mut ui.new_child(UiBuilder::new().max_rect(help)), does);
    wide + 2.4 * UNIT
}
fn under(ui: &Ui, r: Rect) {
    ui.painter().hline(r.x_range(), r.bottom(), Stroke::new(1.0, look::faded(look::LINE, 0.25)));
}
/// A path no wider than that: its middle left out, for its disk and its last folder say the most.
fn short(p: &Painter, path: &str, font: &FontId, width: f32) -> String {
    let wide = |s: &str| p.layout_no_wrap(s.into(), font.clone(), look::TEXT).size().x;
    let all: Vec<char> = path.chars().collect();
    let kept = |n: usize| -> String { all[..n / 3].iter().chain(&['\u{2026}']).chain(&all[all.len() - (n - n / 3)..]).collect() };
    if wide(path) <= width { path.into() } else { (1..all.len()).rev().map(kept).find(|s| wide(s) <= width).unwrap_or_default() }
}
/// A bare sign in a line: whether it was pressed. A folder; or the arrow of what opens elsewhere.
fn sign(ui: &mut Ui, c: Pos2, (which, name): (Which, &str), folder: bool) -> bool {
    let place = Rect::from_center_size(c, Vec2::splat(2.0 * UNIT));
    let seen = ui.interact(place, Id::unique((which as usize, name)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    seen.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    let line = Stroke::new(1.5, if seen.hovered() { look::CYAN } else { look::SECOND });
    let at = |x: f32, y: f32| c + vec2(x, y) * UNIT;
    let p = ui.painter();
    if folder {
        let round = [(-0.7, 0.55), (-0.7, -0.5), (-0.2, -0.5), (0.0, -0.25), (0.7, -0.25), (0.7, 0.55), (-0.7, 0.55), (-0.7, -0.5)];
        p.add(PathShape::line(round.map(|(x, y)| at(x, y)).to_vec(), line));
    } else {
        p.add(PathShape::line([(-0.05, -0.4), (-0.6, -0.4), (-0.6, 0.6), (0.4, 0.6), (0.4, 0.05)].map(|(x, y)| at(x, y)).to_vec(), line));
        p.line_segment([at(-0.15, 0.15), at(0.6, -0.6)], line);
        p.add(PathShape::line([(0.15, -0.6), (0.6, -0.6), (0.6, -0.15)].map(|(x, y)| at(x, y)).to_vec(), line));
    }
    seen.on_hover_ui(|ui| tip(ui, name)).clicked()
}
/// One of the two folders: where it is, and what may be done with it.
fn folder(ui: &mut Ui, which: Which, does: &str, shown: &mut Shown, idle: bool) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 4.0 * UNIT), Sense::hover());
    let k = which as usize;
    named(ui, r.min + vec2(0.0, 1.2 * UNIT), ["The game's folder", "Your own files"][k], does);
    let mut right = r.right();
    if idle && !shown.choosing {
        let y = r.center().y;
        if sign(ui, pos2(right - UNIT, y), (which, if shown.installed { "Move to another folder" } else { "Pick another folder" }), true) {
            shown.asked.push(Asked::Choose(which));
        }
        right -= 2.4 * UNIT;
        if shown.installed {
            if sign(ui, pos2(right - UNIT, y), (which, "Open"), false) {
                shown.asked.push(Asked::Open(which));
            }
            right -= 2.4 * UNIT;
        }
    }
    let p = ui.painter();
    if let Some(free) = shown.free[k].filter(|_| !shown.installed) {
        p.text(pos2(right - 0.4 * UNIT, r.top() + 1.2 * UNIT), Align2::RIGHT_CENTER, format!("{} GB free", free / 1_000_000_000), look::read(0.95), look::SECOND);
    }
    let font = look::read(0.95);
    let path = short(p, &shown.places[k].display().to_string(), &font, right - r.left() - 0.6 * UNIT);
    p.text(pos2(r.left(), r.top() + 2.75 * UNIT), Align2::LEFT_CENTER, path, font, look::SECOND);
    under(ui, r);
}
const GAME: &str = "The game and this launcher, and what the game keeps to load faster: a folder for Live, a folder for Dev. Each takes some hundreds of MB.";
const SAVED: &str = "Your settings, your save and the game's reports, those of Live and of Dev each in their own folder. They stay when the game is removed.";
/// Before it is installed: where it will go.
fn chosen(ui: &mut Ui, r: Rect, shown: &mut Shown) {
    // (Beside the gate's middle: there is no more to tell than this.)
    column(ui, r.with_min_y(r.center().y - 7.6 * UNIT), |ui| {
        look::heading(ui, "Where it goes");
        ui.add_space(0.8 * UNIT);
        folder(ui, Which::Game, GAME, shown, true);
        folder(ui, Which::Saved, SAVED, shown, true);
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 3.4 * UNIT), Sense::hover());
        tick(ui, r, "Desktop shortcut", &mut shown.desktop);
    });
}
/// How high a line of the settings is, so that all of them have room.
const LINE: f32 = 2.95;
/// The save of the branch shown, and to begin again: asked twice, for there is no way back.
fn save(ui: &mut Ui, shown: &mut Shown, idle: bool) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), LINE * UNIT), Sense::hover());
    let button = |k: f32| Rect::from_center_size(pos2(r.right() - (3.4 + 7.4 * k) * UNIT, r.center().y), vec2(6.8, 2.1) * UNIT);
    let at = pos2(r.left(), r.center().y);
    if shown.erasing {
        let words = format!("Erase it, in {}?", shown.branch.name());
        ui.painter().text(at, Align2::LEFT_CENTER, words, look::read(1.05), look::AMBER);
        // (To keep it lies where the first press was: pressed twice by mistake, nothing is lost.)
        if lesser(ui, button(0.0), "Keep", idle) {
            shown.erasing = false;
        }
        if lesser(ui, button(1.0), "Erase it", idle) {
            shown.erasing = false;
            shown.asked.push(Asked::Erase);
        }
    } else {
        named(ui, at, "Your save", "Where you are, your ships, your places and your tracks, for Live and for Dev each. Erase it and the next start is a new game, on another world. Your settings stay.");
        shown.erasing = lesser(ui, button(0.0), "Erase", idle);
    }
    under(ui, r);
}
const FROM: &str = "Custom Seed starts at that world's gate, as a new game: your save is neither read nor changed. It is back on your save the next time the launcher opens.";
/// The longest seed that is written: all of that many figures are worlds.
const FIGURES: usize = 9;
/// What Play starts from: the save, or a seed, written beside it.
fn starts(ui: &mut Ui, shown: &mut Shown, idle: bool) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), LINE * UNIT), Sense::hover());
    named(ui, pos2(r.left(), r.center().y), "Start from", FROM);
    let mut right = r.right();
    if shown.custom {
        let field = Rect::from_min_max(pos2(right - 6.8 * UNIT, r.center().y - 1.05 * UNIT), pos2(right, r.center().y + 1.05 * UNIT));
        written(ui, field, &mut shown.seed);
        right = field.left() - 0.6 * UNIT;
    }
    for (text, wide, custom) in [("Custom Seed", 7.6, true), ("Save", 4.2, false)] {
        let place = Rect::from_min_max(pos2(right - wide * UNIT, r.center().y - 1.05 * UNIT), pos2(right, r.center().y + 1.05 * UNIT));
        if half(ui, place, text, shown.custom == custom, idle) {
            (shown.custom, shown.word) = (custom, None);
        }
        right = place.left();
    }
    under(ui, r);
}
/// One of two choices side by side: the one that holds is filled.
fn half(ui: &mut Ui, r: Rect, text: &str, on: bool, able: bool) -> bool {
    let seen = ui.interact(r, Id::unique(text), if able { Sense::click() } else { Sense::hover() }).on_hover_cursor(CursorIcon::PointingHand);
    seen.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, able, on, text));
    let p = ui.painter();
    p.rect_filled(r, 0.0, if on { look::faded(look::CYAN, 0.3) } else { look::faded(look::GROUND, 0.8) });
    p.rect_stroke(r, 0.0, Stroke::new(1.0, if on || seen.hovered() { look::CYAN } else { look::LINE }), egui::StrokeKind::Inside);
    p.text(r.center(), Align2::CENTER_CENTER, text, look::read(1.0), if on { look::WHITE } else { look::SECOND });
    seen.clicked()
}
fn written(ui: &mut Ui, r: Rect, seed: &mut String) {
    let round = look::cut_two(r, 0.45 * UNIT);
    ui.painter().add(PathShape::convex_polygon(round.clone(), look::faded(look::GROUND, 0.8), PathStroke::NONE));
    let hint = egui::RichText::new("643809").color(look::faded(look::SECOND, 0.5));
    let edit = egui::TextEdit::singleline(seed).id_salt("seed").font(look::read(1.0)).hint_text(hint).char_limit(FIGURES).frame(egui::Frame::NONE);
    let within = Rect::from_center_size(r.center(), vec2(r.width() - 1.6 * UNIT, 1.4 * UNIT));
    let seen = ui.new_child(UiBuilder::new().max_rect(within)).put(within, edit.desired_width(within.width()));
    seed.retain(|c| c.is_ascii_digit());
    ui.painter().add(PathShape::closed_line(round, Stroke::new(1.0, if seen.has_focus() || seen.hovered() { look::CYAN } else { look::LINE })));
}
fn settings(ui: &mut Ui, r: Rect, s: &State, shown: &mut Shown) {
    let idle = matches!(s.at, At::Ready | At::Stuck(_));
    column(ui, r, |ui| {
        look::heading(ui, "Settings");
        ui.add_space(0.8 * UNIT);
        folder(ui, Which::Game, GAME, shown, idle);
        folder(ui, Which::Saved, SAVED, shown, idle);
        if shown.save {
            save(ui, shown, idle);
        }
        starts(ui, shown, idle);
        let line = |ui: &mut Ui, name: &str, does: &str, button: &str, asks: Asked, shown: &mut Shown| {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), LINE * UNIT), Sense::hover());
            named(ui, pos2(r.left(), r.center().y), name, does);
            if lesser(ui, Rect::from_center_size(pos2(r.right() - 3.4 * UNIT, r.center().y), vec2(6.8, 2.1) * UNIT), button, idle) {
                shown.asked.push(asks);
            }
            under(ui, r);
        };
        line(ui, "The game's files", "Looks at every file of the game, and brings again any that is damaged or missing.", "Check", Asked::Work(Do::Mend), shown);
        runs::settings(ui, shown);
        line(ui, "Uninstall", "Takes the game and this launcher off this computer. Your own files stay where they are.", "Remove", Asked::Remove, shown);
    });
}

/// Along its foot: which version, and what is to be said of it; how far what comes is.
fn foot(ui: &mut Ui, all: Rect, (s, shown): (&State, &Shown), way: [u64; 2], share: f32) {
    let p = ui.painter();
    let line = Rect::from_min_max(at(all, 2.6, 38.2), at(all, SIZE[0] - 3.0, 41.4));
    p.hline(line.x_range(), line.top(), Stroke::new(1.0, look::faded(look::LINE, 0.5)));
    let y = line.top() + 1.75 * UNIT;
    let mut right = line.right();
    let from = (shown.custom && s.at == At::Ready && !shown.seed.is_empty()).then(|| format!("Play starts from seed {}, not from your save", shown.seed));
    let picked = shown.word.as_deref().or(from.as_deref());
    let there = shown.offered.iter().find(|o| s.at == At::New && o.branch == shown.branch).map(|o| (&o.version, &o.made));
    if let Some((version, made)) = there.or(s.release.as_ref().map(|r| (&r.0, &r.1))) {
        let said = p.text(pos2(right, y), Align2::RIGHT_CENTER, format!("Version {version}, {}", day(*made)), look::read(1.0), look::SECOND);
        right = said.left() - 1.5 * UNIT;
    }
    if matches!(s.at, At::Coming | At::Moving) && way[1] > 0 {
        let told = p.text(pos2(right, y), Align2::RIGHT_CENTER, format!("{} of {} MB", mb(way[0]), mb(way[1])), look::strong(1.0), look::AMBER);
        let bar = Rect::from_min_max(pos2(line.left(), y - 0.45 * UNIT), pos2(told.left() - 1.5 * UNIT, y + 0.45 * UNIT));
        let each = bar.width() / SEGMENTS as f32;
        for k in 0..SEGMENTS {
            let one = Rect::from_min_size(pos2(bar.left() + k as f32 * each, bar.top()), vec2(each * 0.72, bar.height()));
            p.rect_filled(one, 0.0, if k < (share * SEGMENTS as f32) as usize { look::AMBER } else { look::DEEP });
        }
        return;
    }
    let out = s.next.as_ref().map(|n| format!("Version {} is available", n.0));
    let (colour, words) = match (&s.at, &s.word) {
        _ if picked.is_some() => (look::AMBER, picked.unwrap_or_default()),
        (At::Stuck(why), _) => (look::AMBER, why.as_str()),
        (_, Some(w)) => (look::AMBER, w.as_str()),
        (At::Ready, None) if out.is_some() => (look::LIME, out.as_deref().unwrap_or_default()),
        (At::Ready | At::Playing, None) => (look::GREEN, "Up to date"),
        (At::New, None) => (look::LINE, "Not installed yet"),
        _ => return,
    };
    p.rect_filled(Rect::from_center_size(pos2(line.left() + 0.3 * UNIT, y), Vec2::splat(0.55 * UNIT)), 0.0, colour);
    let words = laid(p, words, look::read(1.0), look::TEXT, right - line.left() - 1.2 * UNIT, 2);
    p.galley(pos2(line.left() + 1.2 * UNIT, y - words.size().y / 2.0), words, look::TEXT);
}

/// What is in the gate on the launcher's own icon: the horizon, and the sign of play.
pub fn icon(p: &Painter, c: Pos2, radius: f32) {
    horizon(p, c, radius);
    let far = 0.5 * radius;
    p.add(PathShape::convex_polygon(vec![c + vec2(-0.62 * far, -far), c + vec2(1.05 * far, 0.0), c + vec2(-0.62 * far, far)], look::WHITE, PathStroke::NONE));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_is_said() {
        assert_eq!([day(0), day(951_782_400_000), day(1_798_675_200_000), day(1_767_225_599_999)], ["1 January 1970", "29 February 2000", "31 December 2026", "31 December 2025"].map(String::from));
    }
}
