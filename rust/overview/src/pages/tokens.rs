//! The tokens the sessions use, over a time picked, by what they cost at list prices: written, new to the model, read again; by the hour, by session, by model.
use egui::{Align2, Color32, Rect, Stroke, StrokeKind, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use super::issues::at_right;
use super::turns::choice;
use super::{Asked, Page, Shown, spending};
use super::past::{Curve, curve, times};
use crate::parts::{Bit, columns, dropdown, heading, laid, none, plaque, pointed, say, scrolled, sheet, under};
use crate::read::prices::Cost;
use crate::read::tokens::Spent;
use crate::view::past::OVER;
use crate::view::tokens::{Part, Stretch, Used, count, money, nice};
use crate::read::turns::Level;
use crate::view::week::{GOALS, Leads, Week};
use crate::view::{Tile, View};

/// A row, units: its cost and its bar, and under them the tokens these are of (the owner, 2026-12-24: "see the tokens counts alongside the costs").
const ROW: f32 = 3.6;
/// One of the shares, a line.
const LINE: f32 = 2.0;
/// The columns of a table, from its right edge: what each is called, how far its end is, what it says.
type Column = (&'static str, f32, fn(&Part) -> String);
const SESSIONS: [Column; 6] = [
    ("Model, effort", 0.4, |p| p.model.clone()),
    ("A merged piece", 13.4, |p| p.piece.map_or("\u{2013}".into(), money)),
    ("Conversation", 21.6, |p| count(p.spent.held())),
    ("An answer", 28.8, each),
    ("Answers", 35.0, |p| p.spent.answers.to_string()),
    ("Cost, tokens", 40.6, |p| money(p.cost.all())),
];
const MODELS: [Column; 3] = [("An answer", 0.4, each), ("Answers", 6.8, |p| p.spent.answers.to_string()), ("Cost, tokens", 12.2, |p| money(p.cost.all()))];
/// The sheet has this room, units, and takes what it needs of it.
const HIGH: f32 = 4000.0;
/// The page's two, side by side, and what each tells.
const VIEWS: [(&str, &str); 2] = [("Summary", "What was used in that time, and by what."), ("Trends", "What changed against as long a time before, and what moved it.")];
/// The room of the names, units.
const NAME: f32 = 14.4;
/// What a cost went to, in the order it is always told, and the tone of each in the bars.
type Tokens = fn(&Spent) -> i64;
const KINDS: [(&str, fn(&Cost) -> f64, Tokens, Color32); 3] = [
    ("Written", |c| c.written, |s| s.written, look::CYAN),
    ("New to the model", |c| c.new, |s| s.fresh(), look::LINE),
    ("Read again", |c| c.again, |s| s.again, Color32::from_rgb(0x14, 0x62, 0x80)),
];

/// The same in the least room: "17.59 B".
fn short(n: i64) -> String {
    count(n).replace(" billion", " B")
}
fn each(p: &Part) -> String {
    money(p.cost.all() / p.spent.answers.max(1) as f64)
}
/// What a tone stands for in one's bar.
fn told(name: &str, one: &Part, cost: f64, tokens: i64) -> String {
    format!("{name}: {}, {} tokens, {} of it", money(cost), count(tokens), share(cost, one.cost.all().max(1e-9)))
}
/// "12 %", nothing for none.
fn share(part: f64, of: f64) -> String {
    if part <= 0.0 { "\u{2013}".into() } else { format!("{:.0} %", 100.0 * part / of) }
}

/// The page, on one sheet that is scrolled: what weighs the most first, by category and by what was done, then when, then each session.
pub fn draw(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    // (As high as it needs: held to the window's height, all that is past its foot was laid on its last line.)
    sheet(ui, r, if shown.trends { "tokens' trends" } else { "tokens" }, None, |ui, r| page(ui, Rect::from_min_size(r.min, vec2(r.width(), HIGH * UNIT)), v, shown));
}
fn page(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let read = v.spent.as_ref().and_then(|u| u.part).map_or(String::new(), |p| format!("; the records read so far, {p} %"));
    let rest = heading(ui, r, &format!("Tokens, every session of the project, at list prices{read}"));
    times(ui, pos2(r.right() - 18.0 * UNIT, r.top() - 0.3 * UNIT), "tokens over", v, &OVER, &mut shown.used);
    let beside = Rect::from_min_size(pos2(r.right() - 34.0 * UNIT, r.top() - 0.2 * UNIT), vec2(15.0, 1.8) * UNIT);
    at_right(ui, beside, |ui| {
        ui.spacing_mut().item_spacing.x = 0.25 * UNIT;
        for (k, (name, tells)) in VIEWS.into_iter().enumerate().rev() {
            if choice(ui, name, shown.trends == (k == 1), tells) {
                shown.trends = k == 1;
            }
        }
    });
    if shown.trends {
        let rest = under(rest, 0.9).1;
        if v.spent.is_some() {
            let low = spending::draw(ui, rest, v.spending.as_ref());
            ui.allocate_rect(Rect::from_min_max(rest.min, pos2(rest.right(), low)), egui::Sense::hover());
        }
        return;
    }
    let rest = under(rest, 0.9).1;
    let rest = match &v.week {
        Some(w) => {
            let (place, rest) = under(rest, 7.4);
            plan(ui, place, w, shown);
            under(rest, 1.2).1
        }
        None => rest,
    };
    let Some(u) = &v.spent else { return };
    let (place, rest) = under(rest, 7.0);
    for (t, r) in tiles(u).iter().zip(columns(place, [1.0; 4], 1.2)) {
        plaque(ui.painter(), r, t, false);
    }
    // (As high as the longer of the two; whatever there is under them is further down the sheet.)
    let long = |rows: usize, row: f32| 4.6 + rows.max(2) as f32 * row;
    let (place, rest) = under(under(rest, 1.6).1, long(u.categories.len().max(u.acts.len()), LINE));
    let [left, right] = columns(place, [1.0; 2], 3.0);
    ranked(ui, left, "By category", &u.categories);
    ranked(ui, right, "By what was done", &u.acts);
    tones(ui, left);
    // (All four on one scale: the three are parts of the first.)
    let (place, rest) = under(under(rest, 1.4).1, 13.6);
    let most = nice(u.stretches.iter().map(|s| s.cost.all()).fold(0.0, f64::max));
    let curves = std::iter::once(("All of it", Cost::all as fn(&Cost) -> f64)).chain(KINDS.iter().map(|k| (k.0, k.1)));
    for ((name, of), r) in curves.zip(columns(place, [1.6, 1.0, 1.0, 1.0], 1.3)) {
        let part = |s: &Stretch| Some((of(&s.cost) / most) as f32);
        if !u.stretches.is_empty() {
            curve(ui, r, &Curve { name, marks: [money(most), money(most / 2.0)], of: &part, hot: 2.0, says: |s| [s.when.clone(), s.tip.clone()] }, &u.stretches);
        }
    }
    let (place, _) = under(under(rest, 1.6).1, long(u.sessions.len().max(u.models.len()), ROW));
    let [left, right] = columns(place, [2.25, 1.0], 3.0);
    table(ui, left, "By session", &u.sessions, &SESSIONS);
    table(ui, right, "By model", &u.models, &MODELS);
    tones(ui, left);
    // (What the sheet holds, so that it is scrolled to its end.)
    ui.allocate_rect(place, egui::Sense::hover());
}
/// What the bars' tones are, over the right end of a table.
fn tones(ui: &Ui, r: Rect) {
    let mut x = r.right() - 0.6 * UNIT;
    for (name, _, _, colour) in KINDS.iter().rev() {
        let words = ui.painter().text(pos2(x, r.top() + 0.1 * UNIT), Align2::RIGHT_TOP, name, look::read(0.95), look::SECOND);
        ui.painter().rect_filled(Rect::from_min_size(pos2(words.left() - 1.1 * UNIT, words.center().y - 0.3 * UNIT), vec2(0.6, 0.6) * UNIT), 0.0, *colour);
        x = words.left() - 2.1 * UNIT;
    }
}
/// How a cost stands to the one before it: "+20 %"; a dash, where either is too little to tell.
fn change(p: &Part) -> String {
    match p.was {
        Some(was) if was >= 1.0 && p.cost.all() >= 1.0 => format!("{:+.0} %", 100.0 * (p.cost.all() / was - 1.0)),
        _ => "\u{2013}".into(),
    }
}
/// Parts of the whole, the largest first: a line each, its bar, its share and its cost, and how it stands to as long a time before.
fn ranked(ui: &mut Ui, r: Rect, name: &str, all: &[Part]) {
    let place = heading(ui, r, name);
    let sum: f64 = all.iter().map(|p| p.cost.all()).sum();
    let most = all.first().map_or(1.0, |p| p.cost.all().max(1e-9));
    let ends: [(&str, f32); 3] = [("Than before", 0.4), ("Cost", 7.6), ("Share", 12.6)];
    let p = ui.painter();
    for (word, far) in ends {
        p.text(pos2(place.right() - far * UNIT, place.top()), Align2::RIGHT_TOP, word, look::read(0.9), look::SECOND);
    }
    let top = place.top() + 1.7 * UNIT;
    for (k, one) in all.iter().enumerate() {
        let r = Rect::from_min_size(pos2(place.left(), top + k as f32 * LINE * UNIT), vec2(place.width(), LINE * UNIT));
        let seen = ui.interact(r, ui.scope_id().with((name, k)), egui::Sense::hover());
        let (p, y) = (ui.painter(), r.center().y);
        if seen.hovered() {
            p.rect_filled(r, 0.0, look::faded(look::LINE, 0.08));
        }
        p.hline(r.x_range(), r.top(), Stroke::new(1.0, look::faded(look::LINE, 0.25)));
        p.text(pos2(r.left(), y), Align2::LEFT_CENTER, &one.name, look::strong(1.0), look::TEXT);
        let mut x = r.left() + NAME * UNIT;
        let room = (r.right() - 15.6 * UNIT - x).max(0.0);
        let mut bits: Vec<Bit> = Vec::new();
        for (name, of, tokens, colour) in &KINDS {
            let wide = room * (of(&one.cost) / most) as f32;
            let part = Rect::from_min_size(pos2(x, y - 0.35 * UNIT), vec2(wide, 0.7 * UNIT));
            p.rect_filled(part, 0.0, *colour);
            bits.push((part, told(name, one, of(&one.cost), tokens(&one.spent))));
            x += wide;
        }
        for ((_, far), (words, colour)) in ends.iter().zip([(change(one), look::SECOND), (money(one.cost.all()), look::TEXT), (share(one.cost.all(), sum.max(1e-9)), look::WHITE)]) {
            p.text(pos2(r.right() - far * UNIT, y), Align2::RIGHT_CENTER, words, look::read(1.0), colour);
        }
        pointed(ui, seen, &bits, &one.tip);
    }
}

/// The week of the Claude plan: how much is used, where it leads, the goal; its bar, with where an even pace would stand.
fn plan(ui: &mut Ui, r: Rect, w: &Week, shown: &mut Shown) {
    let colour = match w.leads {
        Leads::Out => look::AMBER,
        Leads::Right => look::GREEN,
        Leads::Spare => look::LIME,
    };
    let p = ui.painter();
    p.rect_filled(r, 0.0, look::faded(look::DEEP, 0.6));
    p.rect_stroke(r, 0.0, Stroke::new(1.0, if w.leads == Leads::Out { look::AMBER } else { look::faded(look::LINE, 0.5) }), StrokeKind::Inside);
    let inside = r.shrink2(vec2(1.4, 0.9) * UNIT);
    let line = inside.top() + 0.85 * UNIT;
    let used = p.text(pos2(inside.left(), line), Align2::LEFT_CENTER, format!("{:.1} %", w.used), look::strong(1.75), look::WHITE);
    let name = p.text(pos2(used.right() + 0.8 * UNIT, line), Align2::LEFT_CENTER, format!("of your plan used; it starts again {}", w.resets), look::read(1.0), look::SECOND);
    p.text(pos2(name.right() + 2.4 * UNIT, line), Align2::LEFT_CENTER, &w.says, look::strong(1.1), colour);
    let bar = Rect::from_min_size(pos2(inside.left(), line + 1.7 * UNIT), vec2(inside.width(), 0.9 * UNIT));
    let to = |percent: f64| bar.left() + bar.width() * (percent / 100.0).clamp(0.0, 1.0) as f32;
    let part = |from: f64, upto: f64| Rect::from_min_max(pos2(to(from), bar.top()), pos2(to(upto), bar.bottom()));
    p.rect_filled(bar, 0.0, look::DEEP);
    p.rect_filled(part(w.used, w.ends.max(w.used)), 0.0, look::faded(colour, 0.3));
    p.rect_filled(part(0.0, w.used), 0.0, look::CYAN);
    // (The marks first: they stand over the rest.)
    let mut bits: Vec<Bit> = Vec::new();
    for (at, colour, says) in [(w.even, look::WHITE, format!("An even pace would be at {:.0} % now", w.even)), (w.goal as f64, look::GREEN, format!("Your goal: {} %", w.goal))] {
        let mark = Rect::from_center_size(pos2(to(at), bar.center().y), vec2(0.16, 1.5) * UNIT);
        p.rect_filled(mark, 0.0, colour);
        bits.push((mark, says));
    }
    let ends = w.ends.clamp(w.used, 100.0);
    bits.push((part(0.0, w.used), format!("Used: {:.1} %", w.used)));
    bits.push((part(w.used, ends), format!("Where the pace of now leads by then: {:.0} %", w.ends)));
    bits.push((part(ends, 100.0), format!("Lost at that pace: {:.0} %", 100.0 - ends)));
    let low = bar.bottom() + 1.25 * UNIT;
    let days = p.text(pos2(inside.left(), low), Align2::LEFT_CENTER, &w.days, look::read(1.0), look::TEXT);
    if let Some(pace) = &w.pace {
        let (words, tone) = match pace.level {
            _ if pace.waits.as_ref().is_some_and(|w| !w.is_empty()) => ("Sessions: the first of your order go on".to_string(), look::AMBER),
            Level::More => ("Sessions: the next piece may begin".to_string(), look::LIME),
            Level::Usual => ("Sessions: as usual".to_string(), look::GREEN),
            Level::Land => ("Sessions: told to land".to_string(), look::AMBER),
            // (By tens: it is no finer than that.)
            Level::Save | Level::Tight => (format!("Sessions: told to use {} % less", ((100 - pace.times + 5) / 10 * 10).max(10)), look::AMBER),
        };
        let words = p.text(pos2(days.right() + 2.4 * UNIT, low), Align2::LEFT_CENTER, words, look::strong(1.0), tone);
        let seen = ui.interact(words, ui.scope_id().with("to their order"), egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        if seen.on_hover_ui(|ui| crate::parts::tip(ui, "Opens your order of them")).clicked() {
            (shown.page, shown.ordered) = (Page::Sessions, true);
        }
    }
    let p = ui.painter();
    p.text(pos2(inside.right(), low), Align2::RIGHT_CENTER, &w.others, look::read(0.95), look::SECOND);
    pointed(ui, ui.interact(bar.expand2(vec2(0.0, 0.3 * UNIT)), ui.scope_id().with("plan's bar"), egui::Sense::hover()), &bits, "");
    let names = GOALS.map(|g| format!("Goal: {g} %"));
    let was = GOALS.iter().position(|g| *g == w.goal).unwrap_or(0);
    let mut k = was;
    dropdown(ui, Rect::from_min_size(pos2(inside.right() - 9.5 * UNIT, inside.top() - 0.15 * UNIT), vec2(10.0, 2.0) * UNIT), "goal", &names, &mut k);
    if k != was {
        shown.asked.push(Asked::Goal(GOALS[k]));
    }
}

fn tiles(u: &Used) -> [Tile; 4] {
    let all = u.cost.all();
    let tile = |name, cost: f64, under: String| Tile { name, figure: money(cost), under, marked: false };
    let left = if u.unpriced > 0 { format!("; {} with no price known", u.unpriced) } else { String::new() };
    let of = |cost: f64, n: i64| format!("{}, {} tokens", share(cost, all), count(n));
    [
        tile("All of it", all, format!("{} tokens, {} answers, {} each{left}", count(u.all.all()), u.all.answers, money(all / (u.all.answers - u.unpriced).max(1) as f64))),
        tile("Written", u.cost.written, of(u.cost.written, u.all.written)),
        tile("New to the model", u.cost.new, of(u.cost.new, u.all.fresh())),
        tile("Read again", u.cost.again, of(u.cost.again, u.all.again)),
    ]
}

fn table(ui: &mut Ui, r: Rect, name: &str, all: &[Part], ends: &[Column]) {
    let place = heading(ui, r, name);
    let p = ui.painter();
    for (word, far, _) in ends {
        p.text(pos2(place.right() - (far + 0.6) * UNIT, place.top()), Align2::RIGHT_TOP, word, look::read(0.9), look::SECOND);
    }
    let most = all.first().map_or(1.0, |s| s.cost.all().max(1e-9));
    let last = ends.len() - 1;
    // (As wide as the longest there is: "18.09 billion" ran into the number before it.)
    let widest = |of: &dyn Fn(&Part) -> String, size: f32| all.iter().map(|one| laid(p, &of(one), look::read(size), look::TEXT, f32::INFINITY, 1).size().x).fold(0.0, f32::max);
    let sums = widest(&|one| money(one.cost.all()), 1.0).max(widest(&|one| short(one.spent.all()), 0.9));
    let counts = KINDS.map(|(_, _, tokens, _)| 0.7 * UNIT + widest(&|one| short(tokens(&one.spent)), 0.9));
    scrolled(ui, under(place, 1.7).1, name, |ui| {
        if all.is_empty() {
            none(ui, "None in that time.");
        }
        for one in all {
            let (r, seen) = ui.allocate_exact_size(vec2(ui.available_width() - 0.6 * UNIT, ROW * UNIT), egui::Sense::hover());
            let (p, y) = (ui.painter(), r.center().y);
            if seen.hovered() {
                p.rect_filled(r, 0.0, look::faded(look::LINE, 0.08));
            }
            p.hline(r.x_range(), r.top(), Stroke::new(1.0, look::faded(look::LINE, 0.25)));
            let named = NAME.min(r.width() / UNIT * 0.4);
            let name = laid(p, &one.name, look::strong(1.0), look::TEXT, (named - 0.8) * UNIT, 1);
            say(p, pos2(r.left(), y - name.size().y / 2.0), name);
            let bars = [r.left() + named * UNIT, r.right() - ends[last].1 * UNIT - sums - UNIT];
            let mut x = bars[0];
            let (over, below) = (y - 0.65 * UNIT, y + 0.7 * UNIT);
            let room = (bars[1] - bars[0]).max(0.0);
            let gap = (room - counts.iter().sum::<f32>()) / 3.0;
            let (mut left, mut bits) = (bars[0], Vec::<Bit>::new());
            for (k, (name, of, tokens, colour)) in KINDS.iter().enumerate() {
                let wide = room * (of(&one.cost) / most) as f32;
                let part = Rect::from_min_size(pos2(x, over - 0.3 * UNIT), vec2(wide.max(0.0), 0.6 * UNIT));
                p.rect_filled(part, 0.0, *colour);
                bits.push((part, told(name, one, of(&one.cost), tokens(&one.spent))));
                x += wide;
                if gap >= 0.5 * UNIT {
                    p.rect_filled(Rect::from_center_size(pos2(left + 0.2 * UNIT, below), vec2(0.4, 0.4) * UNIT), 0.0, *colour);
                    p.text(pos2(left + 0.7 * UNIT, below), Align2::LEFT_CENTER, short(tokens(&one.spent)), look::read(0.9), look::SECOND);
                    left += counts[k] + gap;
                }
            }
            for (k, (_, far, says)) in ends.iter().enumerate() {
                let x = r.right() - far * UNIT;
                if k == last {
                    p.text(pos2(x, over), Align2::RIGHT_CENTER, says(one), look::read(1.0), look::WHITE);
                    p.text(pos2(x, below), Align2::RIGHT_CENTER, short(one.spent.all()), look::read(0.9), look::SECOND);
                } else {
                    p.text(pos2(x, y), Align2::RIGHT_CENTER, says(one), look::read(1.0), look::TEXT);
                }
            }
            pointed(ui, seen, &bits, &one.tip);
        }
    });
}
