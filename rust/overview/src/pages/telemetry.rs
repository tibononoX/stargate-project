//! The game's telemetry, from what its runs leave in their own logs: of the time picked, how it all went (together.rs), what changed (trends.rs), what is
//! aimed at (figures.rs), and a list of the runs; of the one opened, its frames, its card, its processor and its memory all along it; what a frame is
//! made of; its late frames.
use egui::text::{LayoutJob, TextFormat};
use egui::{Align2, Color32, Painter, Rect, Response, Sense, Stroke, StrokeKind, Ui, UiBuilder, pos2, vec2};
use ui::look::{self, UNIT};

use super::past::times;
use super::turns::choice;
use super::players::{self, PLAYERS};
use super::{Shown, figures, jobs, together, trends};
use crate::parts::{Shape, clicked, columns, heading, laid, lit, none, row, say, scrolled, tip, under};
use crate::read::kept::MARKS;
use crate::read::paces::STEPS;
use crate::read::runs::{MOST, Point, Run};
use crate::view::runs::{Ran, SPANS, by, named};
use crate::view::{Job, View};

/// What stands in a run's place by these names.
const TARGETS: &str = "Targets";
pub const TRENDS: &str = "Trends";
/// The page's four, side by side, and what each tells; the first, with no run opened.
const VIEWS: [(&str, &str); 4] = [
    ("Summary", "How the game ran in that time: yours beside the sessions', run by run, and what slows it."),
    (TRENDS, "What changed: each place's later runs against its earlier ones."),
    (TARGETS, "The figures measured, before and now, beside what is aimed at."),
    (PLAYERS, "How it runs for the friends who play it: their runs, what went wrong, their computers."),
];
/// A frame's time at 60 a second, ms.
const FRAME: f32 = 1000.0 / 60.0;
/// A rate under 30 a second (the owner, 2026-12-23: "red below 30").
pub const RED: Color32 = Color32::from_rgb(0xff, 0x4d, 0x3d);

pub fn draw(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let [left, right] = columns(r, [33.0, 78.0], 3.2);
    ui.painter().vline(right.left() - 1.6 * UNIT, r.y_range(), Stroke::new(1.0, look::faded(look::LINE, 0.4)));
    let mut span = SPANS.iter().position(|s| s.0 == shown.span).unwrap_or(0);
    times(ui, left.min, "span", v, &SPANS, &mut span);
    shown.span = SPANS[span].0;
    // (Not read yet: nothing is said of them, for a moment.)
    let runs = v.runs.as_ref().filter(|r| r.span == shown.span);
    let each = runs.map_or(&[][..], |r| &r.each);
    let opened = shown.run.as_ref().and_then(|n| each.iter().position(|r| r.run.path.to_string_lossy() == *n));
    let beside = shown.run.as_deref().filter(|n| [TRENDS, TARGETS].contains(n)).map(String::from);
    let friends = players::on(shown.run.as_deref());
    let (bar, rest) = under(under(left, 2.7).1, 2.6);
    ui.scope_builder(UiBuilder::new().max_rect(bar).layout(egui::Layout::left_to_right(egui::Align::Min)), |ui| {
        ui.spacing_mut().item_spacing.x = 0.25 * UNIT;
        for (k, (name, tells)) in VIEWS.into_iter().enumerate() {
            let on = if name == PLAYERS { friends } else if k == 0 { beside.is_none() && opened.is_none() && !friends } else { beside.as_deref() == Some(name) };
            if choice(ui, name, on, tells) {
                shown.run = (k > 0).then(|| name.into());
            }
        }
    });
    if friends {
        scrolled(ui, rest, "players", |ui| players::list(ui, v, shown));
        return players::draw(ui, right, v, shown);
    }
    scrolled(ui, rest, "runs", |ui| {
        let mut part = None;
        for (k, r) in each.iter().enumerate() {
            if part != Some(r.going) {
                ui.add_space(if part.is_none() { 0.0 } else { 1.0 * UNIT });
                look::heading(ui, &if r.going { "Running now".to_string() } else { format!("Run by run: {}", each.len() - k) });
                part = Some(r.going);
            }
            if line(ui, r, opened == Some(k)).clicked() {
                shown.run = Some(r.run.path.to_string_lossy().into_owned());
            }
        }
        if runs.is_some() && each.is_empty() {
            none(ui, "No run of the game in that time.");
        }
    });
    match (beside.as_deref(), opened.and_then(|k| each.get(k)), runs) {
        (Some(TARGETS), ..) => figures::draw(ui, right, v),
        (Some(_), _, Some(all)) => trends::draw(ui, right, &all.trend, shown),
        (None, Some(one), _) => run(ui, right, one),
        (None, None, Some(all)) if !each.is_empty() => together::draw(ui, right, all, shown),
        _ => {}
    }
}
pub fn counted(runs: usize) -> String {
    if runs == 1 { "1 run".into() } else { format!("{runs} runs") }
}

/// A run in the list: where, its frames a second, whose, when and how long; one played by the owner stands out (the owner, 2026-12-23: "flag it as such and
/// highlight it visually too to differentiate from a session player by human, test etc").
fn line(ui: &mut Ui, one: &Ran, on: bool) -> Response {
    let (r, seen) = clicked(ui, 3.7, on);
    // (Up to a thousand of them: those out of the list's view are not written.)
    if !ui.is_rect_visible(r) {
        return seen;
    }
    let (p, yours, mut r) = (ui.painter(), one.job == Job::Yours, r);
    if yours {
        p.rect_filled(seen.rect, 0.0, look::faded(look::AMBER, 0.1));
        p.rect_filled(seen.rect.with_max_x(seen.rect.left() + 0.25 * UNIT), 0.0, look::AMBER);
    }
    jobs::before(p, one.job, r.min, 2.7 * UNIT, false);
    r.min.x += jobs::ROOM * UNIT;
    let count = rates(p, r.right_top(), Align2::RIGHT_TOP, one.run.rates(), 0.95);
    say(p, r.min, laid(p, &one.place, look::strong(1.1), look::WHITE, count.left() - r.left() - UNIT, 1));
    let y = r.top() + 1.45 * UNIT;
    let when = p.text(pos2(r.right(), y), Align2::RIGHT_TOP, format!("{}, {}", one.when, one.long), look::read(0.9), look::SECOND);
    say(p, pos2(r.left(), y), laid(p, &one.who, look::read(0.9), if yours { look::AMBER } else { look::CYAN }, when.left() - r.left() - UNIT, 1));
    seen.on_hover_ui(|ui| tip(ui, by(one.job)))
}

/// The frames a second, "56fps/23fps/4fps": the average, the slowest hundredth, the slowest thousandth (the owner, 2026-12-23: "a quick view of
/// stutters"), each in its own colour, laid at `at` as `side` says; where they are.
pub fn rates(p: &Painter, at: egui::Pos2, side: Align2, of: [Option<f32>; 3], size: f32) -> Rect {
    let mut job = LayoutJob::default();
    for (k, rate) in of.iter().enumerate() {
        if k > 0 {
            job.append("/", 0.0, TextFormat::simple(look::read(size), look::SECOND));
        }
        let (words, colour) = rate.map_or(("\u{2013}".into(), look::SECOND), |v| (fps(v), hue(v)));
        job.append(&words, 0.0, TextFormat::simple(look::strong(size), colour));
    }
    let laid = p.layout_job(job);
    let r = side.anchor_size(at, laid.size());
    p.galley(r.min, laid, look::TEXT);
    r
}
fn fps(v: f32) -> String {
    if v < 0.95 { format!("{v:.1}fps") } else { format!("{v:.0}fps") }
}
/// A rate's colour, by the figure as it is read: 60 is green, whatever comes after the point.
pub fn hue(rate: f32) -> Color32 {
    match rate.round() as u32 {
        60.. => look::GREEN,
        45..60 => look::LIME,
        30..45 => look::AMBER,
        _ => RED,
    }
}
/// A frame's time, by the rate it would make.
pub fn toned(ms: f32) -> Color32 {
    hue(1000.0 / ms.max(0.1))
}

/// One of a run's six: its name, its figure, a word more, its curve; a line at what is aimed at.
struct Curve<'a> {
    name: &'a str,
    figure: Figure,
    more: String,
    of: fn(&Point) -> f32,
    aim: Option<f32>,
    /// Of several points under one mark, the greatest is shown; else their mean.
    most: bool,
}
enum Figure {
    Rates([Option<f32>; 3]),
    Is(String, Color32),
}

fn run(ui: &mut Ui, r: Rect, one: &Ran) {
    let mut told = vec![by(one.job).to_string()];
    if one.job != Job::Yours {
        told.push(one.who.clone());
    }
    told.push(format!("{}, {} counted", one.when, one.long));
    let end = if one.going { ("Running now".into(), look::GREEN) } else { (one.end.into(), look::AMBER) };
    paged(ui, r, &Paged { title: &one.place, end, told, run: &one.run }, None);
}
/// A run's page: over it where, how it ended, what is told of it in a line.
pub struct Paged<'a> {
    pub title: &'a str,
    pub end: (String, Color32),
    pub told: Vec<String>,
    pub run: &'a Run,
}
/// Draws it; `first`, what stands before a frame's parts, where there is more to tell.
pub fn paged(ui: &mut Ui, r: Rect, of: &Paged, first: Option<&dyn Fn(&mut Ui, Rect)>) {
    let (run, mut told, p) = (of.run, of.told.clone(), ui.painter());
    let end = laid(p, &of.end.0, look::strong(1.0), of.end.1, 0.5 * r.width(), 1);
    let right = r.right() - end.size().x;
    say(p, pos2(right, r.top()), end);
    let below = r.top() + say(p, r.min, laid(p, of.title, look::titled(1.3), look::WHITE, right - r.left() - UNIT, 1)) + 0.4 * UNIT;
    if run.size[0] > 0 {
        told.push(format!("{} x {}", run.size[0], run.size[1]));
    }
    told.extend(run.first.map(|s| format!("first picture after {s:.1} s")));
    let below = below + say(p, pos2(r.left(), below), laid(p, &told.join(" \u{b7} "), look::read(1.0), look::TEXT, r.width(), 1)) + 1.0 * UNIT;
    let rest = Rect::from_min_max(pos2(r.left(), below), r.max);
    let slow = run.points.iter().map(|p| p.rate).fold(f32::MAX, f32::min);
    let slow = if run.points.is_empty() { "no frame counted".into() } else { format!("{slow:.0} at the slowest") };
    let mut rest = curves(ui.painter(), rest, run, slow);
    if run.old {
        let place = heading(ui, rest, "What its report says");
        return facts(ui, place, run);
    }
    // (The last one's heading is the longest: four of them side by side, it needs more room than the others.)
    let mut wide = [1.0; 3];
    if let Some(first) = first {
        let [before, after] = columns(rest, [1.0, 3.2], 2.4);
        first(ui, before);
        (rest, wide) = (after, [0.92, 0.92, 1.2]);
    }
    let [card, cpu, lates] = columns(rest, wide, 2.4);
    parts(ui, card, "On the graphics card", &run.card);
    parts(ui, cpu, "On the processor", &run.cpu);
    let first = if run.times.frames() > 0 { "How long its frames took" } else { "Its late frames" };
    let place = heading(ui, lates, first);
    scrolled(ui, place, "late", |ui| {
        if run.times.frames() > 0 {
            shares(ui, run);
            ui.add_space(1.0 * UNIT);
            look::heading(ui, "Its late frames");
        }
        if run.late.is_empty() {
            none(ui, "None over 100 ms.");
        }
        for l in run.late.iter().rev() {
            let of: Vec<String> = l.of.iter().map(|(n, ms)| format!("{ms:.1} ms  {}", named(n))).collect();
            let line = crate::view::Row { when: moment(l.t), text: capital(named(l.cause())), end: ms(l.took), whole: of.join("\n"), ..Default::default() };
            row(ui, &line, Shape { when: 3.6, end: 5.0, rows: 1, pad: 0.0 }, false);
        }
        ui.add_space(1.0 * UNIT);
        look::heading(ui, "What it ran with");
        for (name, is) in &run.facts {
            said(ui, name, is);
        }
        for (t, words) in &run.said {
            said(ui, &moment(*t), words);
        }
    });
}
/// The six of a run: what each is, all along it. Gives what is left under them.
fn curves(p: &Painter, rest: Rect, run: &Run, more: String) -> Rect {
    let took = |v: f32| Figure::Is(ms(v), if v > 0.0 { toned(v) } else { look::SECOND });
    let held = |of: fn(&Point) -> f32| Figure::Is(format!("{:.1} GB", run.most(of)), look::WHITE);
    let all = [
        Curve { name: "Average / 1% low / 0.1% low", figure: Figure::Rates(run.rates()), more, of: |p| p.rate, aim: Some(60.0), most: false },
        Curve { name: "The longest frame", figure: Figure::Is(longest(run.longest), if run.longest > 0.0 { toned(run.longest) } else { look::SECOND }), more: late(run), of: |p| p.longest, aim: Some(FRAME), most: true },
        Curve {
            name: if run.old { "The graphics card, for the land" } else { "The graphics card, a frame" },
            figure: took(run.mean(|p| p.card)),
            more: format!("{} at most", ms(run.most(|p| p.card))),
            of: |p| p.card,
            aim: Some(FRAME),
            most: false,
        },
        Curve {
            name: "The processor, a frame",
            figure: took(run.mean(|p| p.work)),
            more: format!("{} waiting", ms(run.mean(|p| p.wait))),
            of: |p| p.work,
            aim: Some(FRAME),
            most: false,
        },
        Curve { name: "Memory", figure: held(|p| p.ram), more: "at most".into(), of: |p| p.ram, aim: None, most: true },
        Curve { name: "Its memory on the card", figure: held(|p| p.vram), more: "at most".into(), of: |p| p.vram, aim: None, most: true },
    ];
    // (A report's log tells of the frames and of the land alone.)
    let told: Vec<&Curve> = all.iter().enumerate().filter(|(k, _)| !run.old || [0, 2].contains(k)).map(|c| c.1).collect();
    let (high, across) = (10.4, if run.old { 2 } else { 3 });
    for (k, c) in told.iter().enumerate() {
        let place = Rect::from_min_max(pos2(rest.left(), rest.top() + (k / across) as f32 * (high + 1.0) * UNIT), rest.max);
        let place = if run.old { columns(place, [1.0; 2], 1.2)[k] } else { columns(place, [1.0; 3], 1.2)[k % 3] };
        curve(p, under(place, high).0, c, run);
    }
    let below = rest.top() + told.len().div_ceil(across) as f32 * (high + 1.0) * UNIT + 0.6 * UNIT;
    Rect::from_min_max(pos2(rest.left(), below), rest.max)
}
/// Its frames by how long they took: the share of them in each step.
pub fn shares(ui: &mut Ui, run: &Run) {
    for (k, part) in run.times.shares().into_iter().enumerate() {
        let least = STEPS[k].0;
        let name = match (k, least) {
            (0, _) => format!("{least}fps and over"),
            (_, 0) => format!("Under {}fps: a stutter", STEPS[k - 1].0),
            _ => format!("{least} to {}fps", STEPS[k - 1].0),
        };
        let share = if part > 0.0 && part < 0.001 { format!("{:.2} %", part * 100.0) } else { format!("{:.1} %", part * 100.0) };
        part_of(ui, &name, &share, part, hue(least as f32));
    }
}
fn late(run: &Run) -> String {
    match run.lates() {
        0 => "none over 100 ms".into(),
        n => format!("{n} over 100 ms"),
    }
}

fn facts(ui: &mut Ui, r: Rect, run: &Run) {
    scrolled(ui, r.with_max_x(r.left() + 60.0 * UNIT), "facts", |ui| {
        for (name, is) in &run.facts {
            said(ui, name, is);
        }
        for (t, words) in run.said.iter().rev().take(60) {
            said(ui, &moment(*t), words);
        }
    });
}
fn said(ui: &mut Ui, name: &str, is: &str) {
    let width = ui.available_width() - 0.6 * UNIT;
    let words = laid(ui.painter(), is, look::read(0.98), look::TEXT, width - 5.6 * UNIT, 3);
    let (r, _) = ui.allocate_exact_size(vec2(width, words.size().y + 0.7 * UNIT), Sense::hover());
    ui.painter().text(r.min + vec2(0.0, 0.3 * UNIT), Align2::LEFT_TOP, name, look::read(0.98), look::SECOND);
    say(ui.painter(), r.min + vec2(5.6, 0.3) * UNIT, words);
}
/// The longest frame. (The game tells all those over two seconds as two: "2000 ms" was read as a measure.)
pub fn longest(ms: f32) -> String {
    if (ms - MOST).abs() < 0.5 { "over 2 s".into() } else { self::ms(ms) }
}
fn ms(v: f32) -> String {
    if v >= 100.0 { format!("{v:.0} ms") } else { format!("{v:.1} ms") }
}
/// A moment of a run: "2:05".
pub fn moment(t: f32) -> String {
    format!("{}:{:02}", t as u32 / 60, t as u32 % 60)
}
pub fn capital(text: &str) -> String {
    let mut c = text.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// What a frame is made of, each part's mean, the greatest first.
pub fn parts(ui: &mut Ui, r: Rect, name: &str, of: &[(String, f32)]) {
    let place = heading(ui, r, name);
    scrolled(ui, place, name, |ui| {
        if of.is_empty() {
            none(ui, "It tells no time.");
        }
        let most = of.first().map_or(1.0, |p| p.1).max(0.001);
        for (name, ms) in of.iter().filter(|p| p.1 >= 0.005) {
            part_of(ui, &capital(named(name)), &format!("{ms:.2} ms"), ms / most, look::CYAN);
        }
    });
}
/// A part of a whole: its name, its figure, a bar under them.
pub fn part_of(ui: &mut Ui, name: &str, figure: &str, part: f32, colour: Color32) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width() - 0.6 * UNIT, 2.3 * UNIT), Sense::hover());
    let p = ui.painter();
    let end = p.text(r.right_top() + vec2(0.0, 0.25 * UNIT), Align2::RIGHT_TOP, figure, look::strong(0.98), look::WHITE);
    say(p, r.min + vec2(0.0, 0.25 * UNIT), laid(p, name, look::read(0.98), look::TEXT, end.left() - r.left() - UNIT, 1));
    // (What there is of it is never shown as none.)
    let lit = if part > 0.0 { lit(part).max(1) } else { 0 };
    crate::parts::bar(p, Rect::from_min_max(pos2(r.left(), r.bottom() - 0.65 * UNIT), pos2(r.right(), r.bottom() - 0.3 * UNIT)), lit, colour);
}

fn curve(p: &Painter, r: Rect, c: &Curve, run: &Run) {
    p.rect_filled(r, 0.0, look::faded(look::DEEP, 0.4));
    p.rect_stroke(r, 0.0, Stroke::new(1.0, look::faded(look::LINE, 0.45)), StrokeKind::Inside);
    let inside = r.shrink2(vec2(1.0, 0.75) * UNIT);
    p.text(inside.min, Align2::LEFT_TOP, c.name, look::read(1.0), look::SECOND);
    let at = inside.min + vec2(0.0, 1.25 * UNIT);
    let foot = match &c.figure {
        Figure::Is(words, colour) => p.text(at, Align2::LEFT_TOP, words, look::strong(1.7), *colour).bottom(),
        Figure::Rates(of) => rates(p, at, Align2::LEFT_TOP, *of, 1.7).bottom(),
    };
    p.text(pos2(inside.right(), foot - 0.35 * UNIT), Align2::RIGHT_BOTTOM, &c.more, look::read(0.95), look::TEXT);
    let g = Rect::from_min_max(pos2(inside.left(), inside.top() + 3.9 * UNIT), inside.max);
    let each = run.points.len().div_ceil(MARKS).max(1);
    let marks: Vec<f32> = run.points.chunks(each).map(|k| if c.most { k.iter().map(c.of).fold(0.0, f32::max) } else { k.iter().map(c.of).sum::<f32>() / k.len() as f32 }).collect();
    // (Never drawn so high that one spike hides the rest: what goes over the top is cut, in amber.)
    let mut by = marks.clone();
    by.sort_by(f32::total_cmp);
    let usual = by.get(by.len() * 95 / 100).copied().unwrap_or(0.0);
    let top = (usual * 1.25).max(c.aim.unwrap_or(0.0) * 1.25).max(0.001);
    for k in 0..=2 {
        p.hline(g.x_range(), g.top() + g.height() * k as f32 / 2.0, Stroke::new(1.0, look::faded(look::LINE, 0.18)));
    }
    let wide = g.width() / marks.len().max(1) as f32;
    // (Nothing where it was not told: a mark at the foot would say it was none.)
    for (k, v) in marks.iter().enumerate().filter(|m| *m.1 > 0.0) {
        let (from, to) = (g.left() + k as f32 * wide, g.left() + (k + 1) as f32 * wide);
        let y = g.bottom() - (v / top).clamp(0.0, 1.0) * g.height();
        let colour = if *v > top { look::AMBER } else { look::CYAN };
        p.rect_filled(Rect::from_min_max(pos2(from, y), pos2(to, g.bottom())), 0.0, look::faded(colour, 0.22));
        p.rect_filled(Rect::from_min_max(pos2(from, y - 1.0), pos2(to, y + 1.0)), 0.0, colour);
    }
    if let Some(aim) = c.aim {
        p.hline(g.x_range(), g.bottom() - aim / top * g.height(), Stroke::new(1.5, look::faded(look::GREEN, 0.7)));
    }
}
