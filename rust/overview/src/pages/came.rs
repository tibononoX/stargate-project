//! What came into the game as a line of time (the owner, 2026-12-26: "Maybe make more of a "timeline" interface, with horizontal scroll or something?"): the days from left to
//! right, now at the right, a line where they last played; a card for each merge, with its picture where its session made one, what it brings and what it changes.
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use egui::{Align2, CursorIcon, Galley, Painter, Rect, ScrollArea, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, pos2, vec2};
use ui::look::{self, UNIT};

use super::Shown;
use super::large::Large;
use crate::parts::{along, laid, none, say, scrolled, tip};
use crate::read::git::Kind;
use crate::view::came::Picture;
use crate::view::{Knot, Tree};

/// How wide a card is, units; what stands between two of them, and within its edge; how high the days' names and the line under them are.
const WIDE: f32 = 21.5;
const GAP: f32 = 1.1;
const PAD: f32 = 0.9;
const TOP: f32 = 4.0;
/// How high its picture is, at least and at most; how many of its names are told.
const TALL: [f32; 2] = [5.0, 12.5];
const NAMES: usize = 5;

/// Where the line of time is to be taken.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Go {
    /// Now, as it is opened.
    #[default]
    Now,
    /// Where the owner last played.
    Played,
    /// Where the release the friends have ends.
    Live,
    /// So many points from the line's beginning, as it was in the window this one takes the place of.
    At(u32),
    /// Left where it is.
    Stay,
}
/// Where each card stands, points from the line's beginning; the days and how many came in each, from where to where; where the owner last played, and
/// where what the friends have ends; where each release before it does.
#[derive(Clone, Debug, Default)]
pub struct Laid {
    of: u64,
    /// By its place among what came in, and by its commit.
    cards: Vec<(usize, String, Rect)>,
    days: Vec<(String, usize, [f32; 2])>,
    played: Option<f32>,
    live: Option<f32>,
    before: Vec<(String, f32)>,
    wide: f32,
}

/// Which of what came in is shown: what the first view has, or all; of one of its areas, or any.
pub fn seen(k: &Knot, all: bool, area: Option<usize>) -> bool {
    (all || k.front) && area.is_none_or(|a| k.area == Some(a))
}

fn tall(p: Option<&Picture>) -> f32 {
    p.map_or(0.0, |p| (WIDE * p.size[1] as f32 / p.size[0].max(1) as f32).clamp(TALL[0], TALL[1]) * UNIT)
}
/// What it brings, a name each: none for one told by its sentence alone, which names nothing and whose first words its name would be.
fn names(k: &Knot) -> &[String] {
    let twice = k.features.first().is_some_and(|f| k.says.to_lowercase().starts_with(&f.to_lowercase()));
    if k.named || !twice { &k.features } else { &[] }
}
/// A card's words, each with the room over it: what it brings, a name a line; then what it changes.
fn words(p: &Painter, k: &Knot) -> Vec<(Arc<Galley>, f32)> {
    let wide = (WIDE - 2.0 * PAD) * UNIT;
    let names = names(k);
    let mut out: Vec<_> = names.iter().take(NAMES).map(|f| (laid(p, f, look::strong(1.08), look::WHITE, wide, 2), 0.0)).collect();
    if names.len() > NAMES {
        out.push((laid(p, &format!("and {} more", names.len() - NAMES), look::read(0.92), look::SECOND, wide, 1), 0.0));
    }
    let (font, over) = if names.is_empty() { (look::strong(1.0), 0.0) } else { (look::read(0.95), 0.35 * UNIT) };
    out.push((laid(p, &k.says, font, look::TEXT, wide, 5), over));
    out
}
fn high(p: &Painter, k: &Knot) -> f32 {
    let words: f32 = words(p, k).iter().map(|(w, over)| w.size().y + over).sum();
    tall(k.pictures.first()) + words + (0.6 + 1.5 + 1.5 + 0.35) * UNIT
}

/// The cards one under the other, column by column, from the oldest: a day begins a column, and so does what came in since the owner last
/// played, and what each release has first, and what is in none yet, if any is known (`out_yet`).
fn lay(p: &Painter, all: &[(usize, &Knot)], out_yet: bool, room: f32, of: u64) -> Laid {
    let mut out = Laid { of, ..Laid::default() };
    let (mut x, mut y) = (0.0, 0.0);
    let mut last: Option<&Knot> = None;
    for (k, knot) in all.iter().rev() {
        let high = high(p, knot).min(room);
        let day = last.is_none_or(|l| l.row.day != knot.row.day);
        let played = knot.fresh && last.is_none_or(|l| !l.fresh);
        let to_come = out_yet && !knot.live && last.is_none_or(|l| l.live);
        let older = last.filter(|l| knot.live && l.version != knot.version).map(|l| &l.version);
        if last.is_some() && (day || played || to_come || older.is_some() || y + high > room) {
            x += (WIDE + if day { 2.0 * GAP } else { GAP }) * UNIT;
            y = 0.0;
        }
        for (is, line) in [(to_come, &mut out.live), (played, &mut out.played)] {
            if is {
                // (Room for its line; before the day's name, if it is a new day's first.)
                x += 1.2 * UNIT;
                *line = Some(x - 0.6 * UNIT - if last.is_some() { 0.5 * GAP * UNIT } else { 0.0 });
            }
        }
        if let Some(version) = older {
            x += 1.2 * UNIT;
            out.before.push((version.clone(), x - (0.6 + 0.5 * GAP) * UNIT));
        }
        if day {
            out.days.push((knot.row.day.clone(), 0, [x, x]));
        }
        out.cards.push((*k, knot.id.clone(), Rect::from_min_size(pos2(x, y), vec2(WIDE * UNIT, high))));
        if let Some(d) = out.days.last_mut() {
            (d.1, d.2[1]) = (d.1 + 1, x + WIDE * UNIT);
        }
        y += high + GAP * UNIT;
        last = Some(knot);
    }
    out.wide = x + WIDE * UNIT;
    if out_yet && last.is_some_and(|l| l.live) {
        // (All of it is live: the line is after it.)
        out.live = Some(out.wide + 0.6 * UNIT);
        out.wide += 1.2 * UNIT;
    }
    out
}
/// Where the line is to stand once its cards were laid anew (one came in, the oldest went), `at` where it stood: the first of those in sight stays where it was.
fn still(old: &Laid, new: &Laid, at: f32) -> Option<f32> {
    let mut seen = old.cards.iter().filter(|c| c.2.right() > at);
    seen.find_map(|c| new.cards.iter().find(|n| n.1 == c.1).map(|n| (at + n.2.left() - c.2.left()).max(0.0)))
}
/// What the places of the cards hang on.
fn mark(all: &[(usize, &Knot)], out_yet: bool, room: Vec2, ppp: f32) -> u64 {
    let mut h = DefaultHasher::new();
    (out_yet, room.x.to_bits(), room.y.to_bits(), ppp.to_bits()).hash(&mut h);
    for (k, knot) in all {
        (k, &knot.id, &knot.row.day, knot.fresh, knot.live, &knot.version, knot.named, &knot.features, &knot.says).hash(&mut h);
        knot.pictures.first().map(|p| p.size).hash(&mut h);
    }
    h.finish()
}

pub fn draw(ui: &mut Ui, r: Rect, t: &Tree, today: &str, shown: &mut Shown) {
    let (every, area) = (shown.game.which == super::game::Which::All, shown.game.area);
    let all: Vec<(usize, &Knot)> = t.knots.iter().enumerate().filter(|(_, k)| seen(k, every, area)).collect();
    if all.is_empty() {
        ui.scope_builder(UiBuilder::new().max_rect(r), |ui| none(ui, if area.is_some() { "Nothing of it came in lately." } else { "Nothing came in yet." }));
        return;
    }
    let room = vec2(r.width(), r.height() - (TOP + 1.0) * UNIT);
    let out_yet = t.live.is_some();
    let of = mark(&all, out_yet, room, ui.ctx().pixels_per_point());
    let old = shown.game.line.take();
    let line = old.clone().filter(|l| l.of == of).unwrap_or_else(|| Arc::new(lay(ui.painter(), &all, out_yet, room.y, of)));
    let end = (line.wide - r.width()).max(0.0);
    let to = match std::mem::replace(&mut shown.game.go, Go::Stay) {
        Go::Now => Some(end),
        // (The words on its line whole, and a little of what came before.)
        Go::Played => line.played.map(|x| (x - 9.0 * UNIT).max(0.0)).or(Some(end)),
        Go::Live => line.live.map(|x| (x - 0.5 * r.width()).max(0.0)).or(Some(end)),
        Go::At(x) => Some(x as f32),
        Go::Stay => shown.game.at.zip(old.filter(|l| l.of != of)).and_then(|(at, old)| still(&old, &line, at)),
    }
    .map(|x| x.min(end));
    // (Held at now while it is there; taken elsewhere, it would be pulled back.)
    let mut bar = ScrollArea::horizontal().id_salt(("came", every, area)).auto_shrink([false, false]).stick_to_right(to.is_none_or(|x| x >= end));
    if let Some(x) = to {
        bar = bar.horizontal_scroll_offset(x);
    }
    let stands = ui.scope_builder(UiBuilder::new().max_rect(r), |ui| {
        ui.set_clip_rect(r.expand2(vec2(1.0, 1.0)).intersect(ui.clip_rect()));
        along(ui, bar, |ui| {
            let (whole, _) = ui.allocate_exact_size(vec2(line.wide.max(r.width()), r.height() - UNIT), Sense::hover());
            time(ui, whole, &line, t, today);
            let from = whole.min + vec2(0.0, TOP * UNIT);
            for (k, _, at) in &line.cards {
                let at = at.translate(from.to_vec2());
                if let Some(k) = t.knots.get(*k).filter(|_| ui.is_rect_visible(at)) {
                    card(ui, at, k, t, shown);
                }
            }
        })
    });
    shown.game.at = Some(stands.inner).filter(|x| *x < end - 1.0);
    shown.game.line = Some(line);
}

/// The days' names over their line, each in sight as long as any of its day is; where the owner last played; now, at its end.
fn time(ui: &Ui, r: Rect, line: &Laid, t: &Tree, today: &str) {
    let (p, clip) = (ui.painter(), ui.clip_rect());
    let y = r.top() + 2.6 * UNIT;
    for (day, many, [from, to]) in &line.days {
        let (from, to) = (r.left() + from, r.left() + to);
        if to < clip.left() || from > clip.right() {
            continue;
        }
        p.hline(from..=to, y, Stroke::new(2.0, look::faded(look::LINE, 0.8)));
        p.rect_filled(Rect::from_center_size(pos2(from + 0.25 * UNIT, y), Vec2::splat(0.55 * UNIT)), 0.0, look::LIME);
        let name = laid(p, if day == today { "Today" } else { day }, look::strong(1.15), look::WHITE, to - from, 1);
        let came = laid(p, &format!("{many} came in"), look::read(0.95), look::SECOND, to - from, 1);
        let wide = name.size().x + 0.8 * UNIT + came.size().x;
        let x = from.max(clip.left() + 0.3 * UNIT).min((to - wide).max(from));
        let after = x + name.size().x + 0.8 * UNIT;
        say(p, pos2(x, r.top() + 0.4 * UNIT), name);
        say(p, pos2(after, r.top() + 0.6 * UNIT), came);
    }
    // (A release before ends there: a thin line, its number alone, when it went out under the mouse.)
    for (version, x) in &line.before {
        let x = r.left() + x;
        p.vline(x, y..=r.bottom(), Stroke::new(1.0, look::faded(look::GREEN, 0.55)));
        let words = laid(p, version, look::strong(0.95), look::GREEN, 8.0 * UNIT, 1);
        let at = Rect::from_center_size(pos2(x, y), words.size() + vec2(1.0, 0.3) * UNIT);
        p.rect_filled(at, 0.0, look::GROUND);
        p.rect_stroke(at, 0.0, Stroke::new(1.0, look::faded(look::GREEN, 0.55)), StrokeKind::Inside);
        say(p, at.min + vec2(0.5, 0.15) * UNIT, words);
        if let Some((_, told)) = t.live.iter().flat_map(|l| &l.all).find(|(o, _)| o.version == *version) {
            ui.interact(at, ui.scope_id().with(("release", version)), Sense::hover()).on_hover_ui(|ui| tip(ui, &format!("What came out in {told}, ends here")));
        }
    }
    // (What is live ends there, so its words stand before its line; those of the other after its own, where the two are near one another.)
    let live = line.live.zip(t.live.as_ref()).map(|(x, l)| (x, format!("Live: {}", l.when), look::GREEN, 0.5));
    let near = line.live.zip(line.played).is_some_and(|(a, b)| (a - b).abs() < 20.0 * UNIT);
    let played = line.played.map(|x| (x, format!("You last played, {}", t.played), look::LIME, if near { -0.5 } else { 0.0 }));
    for (x, words, tone, before) in live.into_iter().chain(played) {
        let x = r.left() + x;
        p.vline(x, y..=r.bottom(), Stroke::new(2.0, tone));
        let words = laid(p, &words, look::strong(0.95), look::ON_CYAN, 30.0 * UNIT, 1);
        let size = words.size() + vec2(1.0, 0.3) * UNIT;
        let at = Rect::from_center_size(pos2(x - before * size.x, y), size);
        let at = at.translate(vec2((r.left() - at.left()).max(0.0) - (at.right() - r.right()).max(0.0), 0.0));
        p.rect_filled(at, 0.0, tone);
        say(p, at.min + vec2(0.5, 0.15) * UNIT, words);
    }
    p.text(pos2(r.left() + line.wide, r.top() + 0.5 * UNIT), Align2::RIGHT_TOP, "now", look::strong(0.95), look::LIME);
}

/// A picture that fills its place, its middle across, its top down, as many as there are told in its corner; not read yet, its place alone.
fn picture(ui: &Ui, r: Rect, of: &Picture, more: usize, shown: &mut Shown) {
    let ppp = ui.ctx().pixels_per_point();
    let at = Rect::from_min_size(((r.min.to_vec2() * ppp).round() / ppp).to_pos2(), r.size());
    let size = [(r.width() * ppp).round() as u32, (r.height() * ppp).round() as u32];
    let p = ui.painter();
    p.rect_filled(at, 0.0, look::GLASS[0]);
    if let Some(t) = shown.pictures.filled(&of.file, size) {
        // (All of it, once it is the size asked for; as much as this place shows of it before, the window being made larger.)
        let (all, of) = (vec2(size[0] as f32, size[1] as f32), t.resolution_vec2());
        let part = all / of / (all.x / of.x).max(all.y / of.y);
        let of = Rect::from_min_max(pos2(0.5 - 0.5 * part.x, 0.0), pos2(0.5 + 0.5 * part.x, part.y));
        p.image(t.id(), Rect::from_min_size(at.min, all / ppp), of, egui::Color32::WHITE);
    }
    if more > 0 {
        let words = laid(p, &format!("+{more}"), look::strong(0.9), look::WHITE, 4.0 * UNIT, 1);
        let at = Rect::from_min_size(at.max - words.size() - vec2(0.8, 0.2) * UNIT, words.size() + vec2(0.8, 0.2) * UNIT);
        p.rect_filled(at, 0.0, look::faded(look::GROUND, 0.8));
        say(p, at.min + vec2(0.4, 0.1) * UNIT, words);
    }
}
/// Its pictures as large as there is room for, the `k`th first.
fn opened(k: &Knot, at: usize) -> Large {
    Large { all: k.pictures.iter().map(|p| p.file.clone()).collect(), at, words: k.pictures.iter().map(|p| p.words.clone()).collect() }
}
/// What it is of: its area, else what it changes.
fn of(k: &Knot, t: &Tree) -> String {
    let kind = match k.kind {
        Kind::Game => "The game",
        Kind::Tool => "Tools",
        Kind::Docs => "Docs",
    };
    k.area.and_then(|a| t.areas.get(a)).map_or_else(|| kind.into(), |a| a.name.clone())
}

/// Whether the friends can play it already: said of what changes the game, once it is known.
fn stands(k: &Knot, t: &Tree) -> Option<(&'static str, egui::Color32)> {
    (t.live.is_some() && k.front).then_some(if k.live { ("Live", look::GREEN) } else { ("To come", look::AMBER) })
}

/// One that came in. Its picture opens large, the rest of it opens it whole.
fn card(ui: &mut Ui, r: Rect, k: &Knot, t: &Tree, shown: &mut Shown) {
    let seen = ui.interact(r, ui.scope_id().with(("came", &k.id)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    let over = seen.hovered();
    ui.painter().rect_filled(r, 0.0, look::faded(look::DEEP, if over { 0.85 } else { 0.55 }));
    let mut y = r.top();
    if let Some(first) = k.pictures.first() {
        let place = Rect::from_min_size(r.min, vec2(r.width(), tall(Some(first))));
        picture(ui, place, first, k.pictures.len() - 1, shown);
        let large = ui.interact(place, ui.scope_id().with(("large", &k.id)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        if large.hovered() {
            ui.painter().rect_stroke(place, 0.0, Stroke::new(2.0, look::CYAN), StrokeKind::Inside);
        }
        let large = if first.words.is_empty() { large } else { large.on_hover_ui(|ui| tip(ui, &first.words)) };
        if large.clicked() {
            shown.large = Some(opened(k, 0));
        }
        y = place.bottom();
    }
    let p = ui.painter().with_clip_rect(ui.clip_rect());
    let inside = Rect::from_min_max(pos2(r.left() + PAD * UNIT, y + 0.6 * UNIT), r.max - vec2(PAD, 0.35) * UNIT);
    let when = p.text(inside.right_top(), Align2::RIGHT_TOP, &k.row.when, look::read(0.88), look::LIME);
    let mut end = when.left();
    if let Some((words, tone)) = stands(k, t) {
        end = p.text(pos2(end - 0.7 * UNIT, inside.top()), Align2::RIGHT_TOP, words, look::strong(0.88), tone).left();
    }
    say(&p, inside.min, laid(&p, &of(k, t), look::read(0.88), look::HEADING, end - inside.left() - 0.5 * UNIT, 1));
    let foot = inside.bottom() - 1.25 * UNIT;
    let mut y = inside.top() + 1.5 * UNIT;
    for (words, room) in words(&p, k) {
        // (Higher than its column: what has no room is told where it is opened.)
        if y + room + words.size().y > foot + 0.2 * UNIT {
            break;
        }
        y += room + say(&p, pos2(inside.left(), y + room), words);
    }
    say(&p, pos2(inside.left(), foot + 0.15 * UNIT), laid(&p, &k.row.who, look::read(0.8), look::faded(look::SECOND, 0.75), inside.width(), 1));
    let edge = if over { look::CYAN } else { look::faded(look::LINE, 0.5) };
    p.rect_stroke(r, 0.0, Stroke::new(1.0, edge), StrokeKind::Inside);
    if k.fresh {
        p.rect_filled(Rect::from_min_max(r.min, pos2(r.left() + 0.2 * UNIT, r.bottom())), 0.0, look::LIME);
    }
    if seen.clicked() {
        shown.branch = Some(k.id.clone());
    }
}

/// One opened: what it brings and all it changes at the left, its pictures at the right, the first as large as there is room for.
pub fn whole(ui: &mut Ui, r: Rect, k: &Knot, t: &Tree, shown: &mut Shown) {
    let (left, right) = if k.pictures.is_empty() {
        (r.with_max_x(r.left() + 78.0 * UNIT), None)
    } else {
        let mid = r.left() + 0.36 * r.width();
        (r.with_max_x(mid), Some(r.with_min_x(mid + 3.0 * UNIT)))
    };
    let p = ui.painter();
    let mut y = r.top();
    let day = format!("{}   {}, {}{}", of(k, t), k.row.day, k.row.when, if k.fresh { "   New since you last played" } else { "" });
    let day = laid(p, &day, look::read(1.0), if k.fresh { look::LIME } else { look::HEADING }, left.width(), 1);
    let after = left.left() + day.size().x + UNIT;
    if let Some((words, tone)) = stands(k, t) {
        let words = if k.version.is_empty() { words.into() } else { format!("{words} since {}", k.version) };
        say(p, pos2(after, y), laid(p, &words, look::strong(1.0), tone, left.right() - after, 1));
    }
    y += say(p, pos2(left.left(), y), day) + 0.5 * UNIT;
    let names = names(k);
    for f in names {
        y += say(p, pos2(left.left(), y), laid(p, f, look::strong(1.5), look::WHITE, left.width(), 2));
    }
    if names.is_empty() {
        y += say(p, pos2(left.left(), y), laid(p, &k.says, look::strong(1.3), look::WHITE, left.width(), 12));
    }
    scrolled(ui, left.with_min_y(y + 0.7 * UNIT), &k.id, |ui| {
        if !names.is_empty() {
            super::game::text(ui, &k.says, 1.1, look::TEXT, 60);
            ui.add_space(0.6 * UNIT);
        }
        super::game::text(ui, &k.row.who, 0.9, look::faded(look::SECOND, 0.8), 1);
        super::game::list(ui, "Its commits", &k.brought, 0.0);
    });
    let Some(right) = right else { return };
    pictures(ui, right, k, shown);
}
/// The first in all of the place but a row of the others at its foot; under it what was said of it.
fn pictures(ui: &mut Ui, r: Rect, k: &Knot, shown: &mut Shown) {
    const ROW: f32 = 7.0;
    let others = &k.pictures[1..];
    let foot = r.bottom() - if others.is_empty() { 0.0 } else { (ROW + GAP) * UNIT };
    let first = &k.pictures[0];
    let words = laid(ui.painter(), &first.words, look::read(0.95), look::SECOND, r.width(), 3);
    let room = Rect::from_min_max(r.min, pos2(r.right(), foot - words.size().y - 0.6 * UNIT));
    let size = vec2(first.size[0].max(1) as f32, first.size[1].max(1) as f32);
    let at = Rect::from_min_size(room.min, size * (room.width() / size.x).min(room.height() / size.y));
    say(ui.painter(), pos2(r.left(), at.bottom() + 0.4 * UNIT), words);
    let wide = ((r.width() - GAP * UNIT * (others.len().max(1) as f32 - 1.0)) / others.len().max(1) as f32).min(ROW * 16.0 / 9.0 * UNIT);
    let row = (0..others.len()).map(|n| Rect::from_min_size(pos2(r.left() + n as f32 * (wide + GAP * UNIT), foot + GAP * UNIT), vec2(wide, ROW * UNIT)));
    for (n, at) in std::iter::once(at).chain(row).enumerate() {
        picture(ui, at, &k.pictures[n], 0, shown);
        let seen = ui.interact(at, ui.scope_id().with(("of", &k.id, n)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        ui.painter().rect_stroke(at, 0.0, Stroke::new(1.0, if seen.hovered() { look::CYAN } else { look::faded(look::LINE, 0.5) }), StrokeKind::Inside);
        if seen.clicked() {
            shown.large = Some(opened(k, n));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::Row;

    /// A day begins a column, and so does what came since the owner last played, its line before it; none stands on another, and the days say how many came.
    #[test]
    fn the_cards_stand_by_day_and_none_on_another() {
        let of = |id: usize, day: &str, fresh: bool, tall: Option<u32>| Knot {
            id: id.to_string(),
            features: vec![format!("Feature {id}")],
            says: "It changes this and that, in a sentence that is long enough for a second line of the card.".into(),
            row: Row { day: day.into(), when: "10:00".into(), who: "World - Suns".into(), ..Row::default() },
            named: true,
            front: true,
            kind: Kind::Game,
            fresh,
            pictures: tall.map(|h| Picture { size: [1600, h], ..Picture::default() }).into_iter().collect(),
            ..Knot::default()
        };
        // (The newest first, as they are read.)
        let all = [
            of(5, "Friday", true, Some(900)),
            of(4, "Friday", true, None),
            of(3, "Friday", false, Some(4000)),
            of(2, "Thursday", false, None),
            of(1, "Thursday", false, Some(100)),
        ];
        let ctx = egui::Context::default();
        look::set(&ctx);
        let mut line = Laid::default();
        let _ = ctx.run_ui(egui::RawInput::default(), |ui| line = lay(ui.painter(), &all.iter().enumerate().collect::<Vec<_>>(), false, 60.0 * UNIT, 7));
        assert_eq!(line.cards.iter().map(|c| c.0).collect::<Vec<_>>(), [4, 3, 2, 1, 0], "the oldest at the left");
        assert_eq!(line.days.iter().map(|d| (d.0.as_str(), d.1)).collect::<Vec<_>>(), [("Thursday", 2), ("Friday", 3)]);
        let at = |k: usize| line.cards[k].2;
        assert!(at(0).left() == at(1).left() && at(1).left() < at(2).left() && at(2).left() < at(3).left() && at(3).left() == at(4).left());
        let played = line.played.expect("a line where they last played");
        assert!(played > at(2).right() && played < at(3).left(), "before what is new since");
        for (k, a) in line.cards.iter().enumerate() {
            assert!(line.cards[k + 1..].iter().all(|b| !a.2.shrink(1.0).intersects(b.2)) && a.2.right() <= line.wide);
        }
        assert_eq!(line.live, None, "nothing known of what is live, nothing said");
        // What everybody can play ends in a column's line too: before the first that is to come, at the end if all of it is live, at the beginning if none is.
        let live = |lacks: usize| {
            let all: Vec<Knot> = all.iter().cloned().enumerate().map(|(k, one)| Knot { live: k >= lacks, ..one }).collect();
            let mut line = Laid::default();
            let _ = ctx.run_ui(egui::RawInput::default(), |ui| line = lay(ui.painter(), &all.iter().enumerate().collect::<Vec<_>>(), true, 60.0 * UNIT, 7));
            (line.live.expect("known"), line)
        };
        let (x, some) = live(4);
        assert!(x > some.cards[0].2.right() && x < some.cards[1].2.left() && some.cards[1].2.top() == 0.0, "a day cut in two by it");
        let (x, every) = live(0);
        assert!(x > every.cards[4].2.right() && x < every.wide);
        let (x, none) = live(5);
        assert!(x > 0.0 && x < none.cards[0].2.left());
        // Each release before ends in a line of its own, a day cut in two by it too; the live one's is no such line.
        let out: Vec<Knot> = all.iter().cloned().zip(["", "a0.2.0", "a0.2.0", "a0.1.1", "a0.1.0"]).map(|(one, v)| Knot { live: !v.is_empty(), version: v.into(), ..one }).collect();
        let mut cut = Laid::default();
        let _ = ctx.run_ui(egui::RawInput::default(), |ui| cut = lay(ui.painter(), &out.iter().enumerate().collect::<Vec<_>>(), true, 60.0 * UNIT, 7));
        assert_eq!(cut.before.iter().map(|b| b.0.as_str()).collect::<Vec<_>>(), ["a0.1.0", "a0.1.1"]);
        for (k, (_, x)) in cut.before.iter().enumerate() {
            assert!(*x > cut.cards[k].2.right() && *x < cut.cards[k + 1].2.left() && cut.cards[k + 1].2.top() == 0.0);
        }
        assert!(cut.live.expect("known") > cut.cards[3].2.right());
        // The oldest gone and one more come in, the first of those in sight stays where it was; and if that one is gone, the next.
        let mut later = line.clone();
        later.cards.remove(0);
        later.cards.iter_mut().for_each(|c| c.2 = c.2.translate(vec2(-100.0, 0.0)));
        assert_eq!((still(&line, &later, at(2).left() + 5.0), still(&line, &later, 200.0)), (Some(at(2).left() - 95.0), Some(100.0)));
        assert_eq!(still(&line, &Laid::default(), 5.0), None);
        assert_eq!(
            [tall(all[4].pictures.first()), tall(all[2].pictures.first()), tall(all[1].pictures.first())],
            [TALL[0] * UNIT, TALL[1] * UNIT, 0.0],
            "a strip is no line, a tower no wall"
        );
    }
}
