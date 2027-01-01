//! What the pages are made of (docs/UI_STYLE.md): lines of text that end where their place does, a square that tells a state, a bar in segments,
//! a tile, a list's row.
use std::sync::Arc;

use egui::text::{LayoutJob, TextWrapping};
use egui::{Align2, Color32, Context, FontId, Galley, Id, Painter, Pos2, Rect, Response, ScrollArea, Sense, Stroke, StrokeKind, Ui, UiBuilder, pos2, vec2};
use ui::look::{self, UNIT};

use crate::clock::{left as left_till, now, since};
use crate::pages::jobs;
pub use crate::pages::tips::{over, tip};
use crate::paint::{FADES, Fade};
use crate::read::record::At;
use crate::view::{Row, SEGMENTS, Tile};

/// A place's inside: a rectangle in units from its corner.
pub fn within(r: Rect, x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(r.min + vec2(x, y) * UNIT, vec2(w, h) * UNIT)
}
/// A place cut in two at `at` units from its top, `gap` between.
pub fn under(r: Rect, at: f32) -> (Rect, Rect) {
    let y = (r.top() + at * UNIT).min(r.bottom());
    (Rect::from_min_max(r.min, pos2(r.right(), y)), Rect::from_min_max(pos2(r.left(), y), r.max))
}
/// Columns side by side, by their shares.
pub fn columns<const N: usize>(r: Rect, shares: [f32; N], gap: f32) -> [Rect; N] {
    let all: f32 = shares.iter().sum();
    let room = r.width() - gap * UNIT * (N - 1) as f32;
    let mut x = r.left();
    shares.map(|s| {
        let c = Rect::from_min_size(pos2(x, r.top()), vec2(room * s / all, r.height()));
        x = c.right() + gap * UNIT;
        c
    })
}

/// Text laid in a width, so many rows at most, its end told by three dots.
pub fn laid(p: &Painter, text: &str, font: FontId, colour: Color32, width: f32, rows: usize) -> Arc<Galley> {
    let mut job = LayoutJob::simple(text.to_string(), font, colour, width);
    job.wrap = TextWrapping { max_width: width, max_rows: rows, break_anywhere: false, overflow_character: Some('\u{2026}') };
    p.layout_job(job)
}
/// How wide a column of times is, units: an hour's width, or a day's where one of them is another day's (the owner, 2026-12-26, of days written over the icons).
pub fn whens<'a>(p: &Painter, all: impl Iterator<Item = &'a str>) -> f32 {
    all.map(|w| p.layout_no_wrap(w.to_string(), look::read(0.95), look::LIME).size().x / UNIT + 0.8).fold(3.6, f32::max)
}
/// The same, drawn from `at`; gives how high it is.
pub fn say(p: &Painter, at: egui::Pos2, laid: Arc<Galley>) -> f32 {
    let high = laid.size().y;
    p.galley(at, laid, look::TEXT);
    high
}
pub fn heading(ui: &mut Ui, r: Rect, text: &str) -> Rect {
    let (top, rest) = under(r, 1.9);
    ui.scope_builder(UiBuilder::new().max_rect(top), |ui| look::heading(ui, text));
    rest
}
/// The amber mark of what is new to the owner, its words dark in it, its middle at `c`: the same by a page's name and on the page.
pub fn badge(p: &Painter, c: Pos2, words: &str) -> Rect {
    let words = laid(p, words, look::strong(0.8), look::GROUND, 8.0 * UNIT, 1);
    let mark = Rect::from_center_size(c, vec2(words.size().x + 0.5 * UNIT, 1.05 * UNIT));
    p.rect_filled(mark, 0.0, look::AMBER);
    say(p, mark.center() - words.size() / 2.0, words);
    mark
}
/// A whole page scrolled, its bar in the margin beside what it holds: from `down` it, if told, units; how far down it is.
pub fn sheet(ui: &mut Ui, r: Rect, name: &str, down: Option<f32>, page: impl FnOnce(&mut Ui, Rect)) -> f32 {
    // (From a little higher, or the menu of its first line would be cut.)
    let up = vec2(0.0, 0.5 * UNIT);
    let sheet = Rect::from_min_max(r.min - up, pos2(r.right() + 1.6 * UNIT, r.bottom()));
    let drawn = ui.scope_builder(UiBuilder::new().max_rect(sheet), |ui| {
        ui.set_clip_rect(sheet.expand2(vec2(UNIT, 1.0)));
        let mut area = ScrollArea::vertical().id_salt(name).auto_shrink([false, false]);
        if let Some(down) = down {
            area = area.vertical_scroll_offset(down * UNIT);
        }
        fading(ui, area, |ui| page(ui, Rect::from_min_size(ui.max_rect().min + up, r.size()))) / UNIT
    });
    drawn.inner
}
/// The rest of a place under a heading, scrolled when it holds more.
pub fn scrolled(ui: &mut Ui, r: Rect, name: &str, inside: impl FnOnce(&mut Ui)) {
    ui.scope_builder(UiBuilder::new().max_rect(r), |ui| {
        // (Within what is seen of the sheet it stands on, if that is scrolled too.)
        ui.set_clip_rect(r.expand(1.0).intersect(ui.clip_rect()));
        fading(ui, ScrollArea::vertical().id_salt(name).auto_shrink([false, false]), |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            inside(ui);
        });
    });
}
/// What is scrolled, its ends fading where there is more past them, never cut; how far down it is, points.
pub fn fading(ui: &mut Ui, area: ScrollArea, inside: impl FnOnce(&mut Ui)) -> f32 {
    let out = area.show(ui, |ui| {
        inside(ui);
        ui.clip_rect()
    });
    let (clip, down) = (out.inner, out.state.clamped_offset().y);
    let top = out.inner_rect.top() - down;
    let past = [clip.top() - top, top + out.content_size.y - clip.bottom()];
    faded(ui, clip, past, false);
    down
}
/// The same scrolled sideways, by the wheel too; how far on it is, points.
pub fn along(ui: &mut Ui, area: ScrollArea, inside: impl FnOnce(&mut Ui)) -> f32 {
    ui.style_mut().always_scroll_the_only_direction = true;
    let out = area.show(ui, |ui| {
        inside(ui);
        ui.clip_rect()
    });
    let (clip, on) = (out.inner, out.state.clamped_offset().x);
    let left = out.inner_rect.left() - on;
    faded(ui, clip, [clip.left() - left, left + out.content_size.x - clip.right()], true);
    on
}
/// So much goes on past each end: it fades there, little by little as it is scrolled.
fn faded(ui: &Ui, clip: Rect, past: [f32; 2], across: bool) {
    let fade = Fade { clip, ends: past.map(|p| (p / (FADES * UNIT)).clamp(0.0, 1.0)), across };
    if fade.ends != [0.0; 2] {
        ui.data_mut(|d| d.get_temp_mut_or_default::<Vec<Fade>>(Id::unique(FADING)).push(fade));
    }
}
const FADING: &str = "fading";
/// The lists that fade, of the page being laid out: none yet, as it begins; all of them, once it is.
pub fn fades_anew(ctx: &Context) {
    ctx.data_mut(|d| d.remove::<Vec<Fade>>(Id::unique(FADING)));
}
pub fn fades(ctx: &Context) -> Vec<Fade> {
    ctx.data(|d| d.get_temp(Id::unique(FADING))).unwrap_or_default()
}

pub fn tone(at: At) -> Color32 {
    match at {
        At::Done => look::GREEN,
        At::Now => look::AMBER,
        At::Ahead => look::SECOND,
    }
}
/// The small square that tells a state: full once done or in hand, empty ahead.
pub fn square(p: &Painter, middle: egui::Pos2, at: At) {
    let r = Rect::from_center_size(middle, vec2(0.55, 0.55) * UNIT);
    match at {
        At::Ahead => p.rect_stroke(r, 0.0, Stroke::new(1.0, look::faded(look::LINE, 0.7)), StrokeKind::Inside),
        _ => p.rect_filled(r, 0.0, tone(at)),
    };
}
/// A step: its square, its words; gives how high it is.
pub fn step(ui: &mut Ui, width: f32, text: &str, at: At, rows: usize, size: f32) -> Response {
    let colour = if at == At::Now {
        look::WHITE
    } else if at == At::Done {
        look::TEXT
    } else {
        look::SECOND
    };
    let font = if at == At::Now { look::strong(size) } else { look::read(size) };
    let words = laid(ui.painter(), text, font, colour, width - 1.1 * UNIT, rows);
    let (r, seen) = ui.allocate_exact_size(vec2(width, words.size().y + 0.3 * UNIT), Sense::hover());
    let cut = words.elided;
    square(ui.painter(), pos2(r.left() + 0.35 * UNIT, r.top() + 0.68 * size * UNIT), at);
    say(ui.painter(), pos2(r.left() + 1.1 * UNIT, r.top()), words);
    if cut { seen.on_hover_ui(|ui| tip(ui, text)) } else { seen }
}

/// A figure in its frame: its name, itself, a word under it.
pub fn plaque(p: &Painter, r: Rect, t: &Tile, over: bool) {
    p.rect_filled(r, 0.0, look::faded(look::DEEP, if over { 1.0 } else { 0.6 }));
    let edge = if t.marked { look::AMBER } else { look::faded(look::LINE, if over { 1.0 } else { 0.5 }) };
    p.rect_stroke(r, 0.0, Stroke::new(1.0, edge), StrokeKind::Inside);
    let inside = r.shrink2(vec2(1.4, 0.95) * UNIT);
    p.text(inside.min, Align2::LEFT_TOP, t.name, look::read(1.0), look::SECOND);
    p.text(pos2(inside.left(), inside.top() + 1.35 * UNIT), Align2::LEFT_TOP, &t.figure, look::strong(1.75), look::WHITE);
    let words = laid(p, &t.under, look::read(1.0), if t.marked { look::AMBER } else { look::TEXT }, inside.width(), 1);
    say(p, pos2(inside.left(), inside.bottom() - words.size().y), words);
}

/// A bar cut in segments, `lit` of them.
pub fn bar(p: &Painter, r: Rect, lit: usize, colour: Color32) {
    let each = r.width() / SEGMENTS as f32;
    for k in 0..SEGMENTS {
        let one = Rect::from_min_size(pos2(r.left() + k as f32 * each, r.top()), vec2(each * 0.72, r.height()));
        p.rect_filled(one, 0.0, if k < lit { colour } else { look::DEEP });
    }
}
/// A bar of steps, a piece a step, those done lit.
pub fn steps(p: &Painter, r: Rect, done: usize, of: usize) {
    (0..of).for_each(|k| _ = p.rect_filled(piece(r, k, of), 0.0, if k < done { look::GREEN } else { look::DEEP }));
}
fn piece(r: Rect, k: usize, of: usize) -> Rect {
    let each = r.width() / of.max(1) as f32;
    // (As far apart as the segments of the other bars, closer where there are many.)
    let gap = (0.28 * r.width() / SEGMENTS as f32).min(0.3 * each);
    Rect::from_min_size(pos2(r.left() + k as f32 * each, r.top()), vec2(each - gap, r.height()))
}
/// A part of a bar, and what it stands for in a few words.
pub type Bit = (Rect, String);
/// Those of a bar of steps. (The bar lights as many as are done, the first of them: so are they told.)
pub fn step_bits<'a>(r: Rect, all: impl Iterator<Item = (&'a str, At)>) -> Vec<Bit> {
    let mut all: Vec<(&str, At)> = all.collect();
    all.sort_by_key(|s| s.1 != At::Done);
    all.iter().enumerate().map(|(k, (name, at))| (piece(r, k, all.len()), format!("{name}: {}", stands(*at)))).collect()
}
pub fn stands(at: At) -> &'static str {
    match at {
        At::Done => "done",
        At::Now => "in hand",
        At::Ahead => "still ahead",
    }
}
/// Tells the part of a bar pointed at, and edges it (the owner, 2026-12-25: "when such bars exists, hovering your mouse about a part of it should show you what
/// the part is representing concisely"); beside them all, `whole`.
pub fn pointed(ui: &Ui, seen: Response, bits: &[Bit], whole: &str) -> Response {
    match bit(ui, &seen, bits).unwrap_or(whole) {
        "" => seen,
        words => seen.on_hover_ui_at_pointer(|ui| tip(ui, words)),
    }
}
/// What the part of a bar pointed at says, edged.
pub fn bit<'a>(ui: &Ui, seen: &Response, bits: &'a [Bit]) -> Option<&'a str> {
    // (The nearest: one of a point's width is met too, and one drawn over others is told first.)
    let near = |m: Pos2| bits.iter().filter(|b| b.0.is_positive() && b.0.expand2(vec2(2.0, 0.35 * UNIT)).contains(m)).min_by(|a, b| a.0.distance_to_pos(m).total_cmp(&b.0.distance_to_pos(m)));
    let on = seen.hover_pos().and_then(near);
    if let Some((r, _)) = on {
        ui.painter().rect_stroke(*r, 0.0, Stroke::new(1.0, look::WHITE), StrokeKind::Outside);
    }
    on.map(|b| b.1.as_str())
}
pub fn lit(part: f32) -> usize {
    (part.clamp(0.0, 1.0) * SEGMENTS as f32).round() as usize
}
/// The same of what goes on: all of it lit only once it is over.
pub fn filled(part: f32) -> usize {
    (part.clamp(0.0, 1.0) * SEGMENTS as f32) as usize
}

/// A row one clicks: lit where pointed at, marked once chosen; where its words begin.
pub fn clicked(ui: &mut Ui, high: f32, on: bool) -> (Rect, Response) {
    let (r, seen) = ui.allocate_exact_size(vec2(ui.available_width() - 0.6 * UNIT, high * UNIT), Sense::click());
    let seen = seen.on_hover_cursor(egui::CursorIcon::PointingHand);
    let p = ui.painter();
    if on || seen.hovered() {
        p.rect_filled(r, 0.0, look::faded(look::LINE, if on { 0.2 } else { 0.08 }));
    }
    if on {
        p.rect_filled(Rect::from_min_size(r.min, vec2(0.25 * UNIT, r.height())), 0.0, look::CYAN);
    }
    p.hline(r.x_range(), r.bottom(), Stroke::new(1.0, look::faded(look::LINE, 0.25)));
    (Rect::from_min_max(r.min + vec2(0.9, 0.55) * UNIT, r.max - vec2(0.6, 0.55) * UNIT), seen)
}
/// How a list's rows are laid: the width of when and of the end, units; how many rows of words; whether whose it is is said.
#[derive(Clone, Copy)]
pub struct Shape {
    pub when: f32,
    pub end: f32,
    pub rows: usize,
    /// The room left at both ends, units; over and under, half as much more than there always is.
    pub pad: f32,
}
/// A time that counts, its right end at `at`: each figure keeps the same room, so that nothing moves as it counts. Gives its left end.
pub fn counting(p: &Painter, at: Pos2, text: &str, font: FontId, colour: Color32) -> f32 {
    let wide = |c: char| p.layout_no_wrap(c.to_string(), font.clone(), colour).size().x;
    let figure = ('0'..='9').map(wide).fold(0.0, f32::max);
    let mut x = at.x;
    for c in text.chars().rev() {
        let room = if c.is_ascii_digit() { figure } else { wide(c) };
        p.text(pos2(x - room / 2.0, at.y), Align2::CENTER_TOP, c, font.clone(), colour);
        x -= room;
    }
    x
}
/// What is said beside a timing's session.
pub const ALL: &str = "Timing, takes all turns";
/// The same, beside the owner's own game.
pub const YOURS: &str = "Your game, keeps all turns";
pub const OPEN: &str = "Its copy of the game or the editor is open: the turn is kept until it is closed";
/// A row: when, whose over what, the last word at its right and what goes under it; a faint line under it. All of it shows as it is pointed at.
pub fn row(ui: &mut Ui, row: &Row, shape: Shape, chosen: bool) -> Response {
    let width = ui.available_width() - 0.6 * UNIT;
    let icon = if row.job.is_some() { jobs::ROOM * UNIT } else { 0.0 };
    let words = width - (shape.when + shape.end + 0.6 + 2.0 * shape.pad) * UNIT - icon;
    let p = ui.painter();
    let who = (!row.who.is_empty()).then(|| laid(p, &row.who, look::strong(0.95), look::CYAN, words, 1));
    let text = (!row.text.is_empty()).then(|| laid(p, &row.text, look::read(0.95), look::TEXT, words, shape.rows));
    let high = |g: &Option<Arc<Galley>>| g.as_ref().map_or(0.0, |g| g.size().y);
    let tall = high(&who) + high(&text);
    let (r, seen) = ui.allocate_exact_size(vec2(width, tall + (0.7 + shape.pad) * UNIT), Sense::click());
    let p = ui.painter();
    if chosen || seen.hovered() {
        p.rect_filled(r, 0.0, look::faded(look::LINE, if chosen { 0.2 } else { 0.08 }));
    }
    let top = r.top() + (0.3 + 0.5 * shape.pad) * UNIT;
    let left = r.left() + shape.pad * UNIT;
    if row.timing {
        p.rect_filled(r, 0.0, look::faded(look::AMBER, 0.1));
        p.rect_filled(Rect::from_min_max(r.min, pos2(r.left() + 0.25 * UNIT, r.bottom())), 0.0, look::AMBER);
        let name = who.as_ref().map_or(0.0, |g| g.size().x);
        p.text(pos2(left + shape.when * UNIT + icon + name + 0.8 * UNIT, top), Align2::LEFT_TOP, if row.play { YOURS } else { ALL }, look::read(0.95), look::AMBER);
    }
    p.text(pos2(left, top), Align2::LEFT_TOP, &row.when, look::read(0.95), if row.timing { look::AMBER } else { look::LIME });
    let right = pos2(r.right() - (0.2 + shape.pad) * UNIT, top);
    match row.since {
        Some(at) => {
            counting(p, right, &since(at, now()), look::read(0.95), look::TEXT);
        }
        None => {
            p.text(right, Align2::RIGHT_TOP, &row.end, look::read(0.95), if row.good { look::SECOND } else { look::AMBER });
        }
    }
    if let Some(at) = row.starts {
        p.text(right + vec2(0.0, who.as_ref().map_or(1.4 * UNIT, |g| g.size().y)), Align2::RIGHT_TOP, left_till(at - now()), look::read(0.95), look::SECOND);
    }
    let x = left + shape.when * UNIT + icon;
    if let Some(job) = row.job {
        // (Over, once it has no time that counts.)
        jobs::before(p, job, pos2(x - icon, top), tall, row.since.is_none());
    }
    let mut y = top;
    for g in [who, text].into_iter().flatten() {
        y += say(p, pos2(x, y), g);
    }
    p.hline(r.x_range(), r.bottom(), Stroke::new(1.0, look::faded(look::LINE, 0.25)));
    if row.tip.job.is_some() {
        return seen.on_hover_ui(|ui| over(ui, &row.tip));
    }
    if row.whole.is_empty() || row.whole == row.text { seen } else { seen.on_hover_ui(|ui| tip(ui, &row.whole)) }
}
/// What stands where a list is empty.
pub fn none(ui: &mut Ui, text: &str) {
    ui.label(egui::RichText::new(text).font(look::read(1.0)).color(look::SECOND));
}

/// One of a few, picked from a menu that drops down.
pub fn dropdown(ui: &mut Ui, r: Rect, name: &str, names: &[String], picked: &mut usize) {
    ui.scope_builder(UiBuilder::new().max_rect(r), |ui| {
        egui::ComboBox::from_id_salt(name).width(r.width() - 0.5 * UNIT).selected_text(names.get(*picked).map_or("", String::as_str)).show_ui(ui, |ui| {
            for (k, n) in names.iter().enumerate() {
                ui.selectable_value(picked, k, n);
            }
        });
    });
}
