//! The game's telemetry, from what its runs leave in their own logs: those of the time picked, all of them together (together.rs), a list of them; of the
//! one opened, its frames, its card, its processor and its memory all along it; what a frame is made of; its late frames. Beside them, the figures
//! measured, against what is aimed at.
use egui::text::{LayoutJob, TextFormat};
use egui::{Align2, Color32, Painter, Rect, Response, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use super::{Shown, figures, jobs, together, trends};
use crate::parts::{Shape, bar, clicked, columns, dropdown, heading, laid, lit, none, row, say, scrolled, tip, under};
use crate::read::kept::MARKS;
use crate::read::paces::STEPS;
use crate::read::runs::{MOST, Point, Run};
use crate::view::runs::{Ran, SPANS, by, named};
use crate::view::{Job, View};

/// What stands among the runs by these names.
const MEASURED: &str = "Measured, and what is aimed at";
pub const TRENDS: &str = "Trends";
const JOBS: &str = "What a job at the computer takes";
/// A frame's time at 60 a second, ms.
const FRAME: f32 = 1000.0 / 60.0;
/// A rate under 30 a second (the owner, 2026-12-23: "red below 30").
pub const RED: Color32 = Color32::from_rgb(0xff, 0x4d, 0x3d);

pub fn draw(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let [left, right] = columns(r, [38.0, 108.0], 3.2);
    ui.painter().vline(right.left() - 1.6 * UNIT, r.y_range(), Stroke::new(1.0, look::faded(look::LINE, 0.4)));
    let beside = shown.run.as_deref().filter(|n| [TRENDS, MEASURED, JOBS].contains(n)).map(String::from);
    let names = SPANS.map(|s| s.1.to_string());
    let mut span = SPANS.iter().position(|s| s.0 == shown.span).unwrap_or(0);
    dropdown(ui, Rect::from_min_size(left.min, vec2(18.0, 2.0) * UNIT), "span", &names, &mut span);
    shown.span = SPANS[span].0;
    let left = left.with_min_y(left.top() + 2.9 * UNIT);
    let (list, foot) = under(left, left.height() / UNIT - 7.4);
    // (Not read yet: nothing is said of them, for a moment.)
    let runs = v.runs.as_ref().filter(|r| r.span == shown.span);
    let each = runs.map_or(&[][..], |r| &r.each);
    let opened = shown.run.as_ref().and_then(|n| each.iter().position(|r| r.run.path.to_string_lossy() == *n));
    scrolled(ui, list, "runs", |ui| {
        if let Some(r) = runs.filter(|r| !r.each.is_empty())
            && line(ui, "All of them together", None, r.all.rates(), &counted(each.len()), &r.long, beside.is_none() && opened.is_none()).clicked()
        {
            shown.run = None;
        }
        if let Some(r) = runs.filter(|r| !r.each.is_empty())
            && trends::line(ui, &r.trend, beside.as_deref() == Some(TRENDS))
        {
            shown.run = Some(TRENDS.into());
        }
        let mut part = None;
        for (k, r) in each.iter().enumerate() {
            if part != Some(r.going) {
                ui.add_space(1.0 * UNIT);
                look::heading(ui, if r.going { "Running now" } else { "One by one" });
                part = Some(r.going);
            }
            if line(ui, &r.place, Some(r.job), r.run.rates(), &r.who, &format!("{}, {}", r.when, r.long), opened == Some(k)).clicked() {
                shown.run = Some(r.run.path.to_string_lossy().into_owned());
            }
        }
        if runs.is_some() && each.is_empty() {
            none(ui, "No run of the game in that time.");
        }
    });
    let foot = heading(ui, Rect::from_min_max(foot.min + vec2(0.0, 0.9 * UNIT), foot.max), "Beside them");
    scrolled(ui, foot, "beside", |ui| {
        for (name, many) in [(MEASURED, v.figures.len()), (JOBS, v.jobs.len())] {
            let (r, seen) = clicked(ui, 2.3, beside.as_deref() == Some(name));
            ui.painter().text(r.min, Align2::LEFT_TOP, name, look::strong(1.0), look::TEXT);
            ui.painter().text(r.right_top(), Align2::RIGHT_TOP, many, look::strong(1.0), look::SECOND);
            if seen.clicked() {
                shown.run = Some(name.into());
            }
        }
    });
    match beside.as_deref() {
        Some(TRENDS) => return if let Some(r) = runs { trends::draw(ui, right, &r.trend, shown) },
        Some(MEASURED) => return figures::draw(ui, right, v),
        Some(_) => return took(ui, right, v),
        None => {}
    }
    match (opened.and_then(|k| each.get(k)), runs) {
        (Some(one), _) => run(ui, right, one),
        (None, Some(all)) if !each.is_empty() => together::draw(ui, right, all),
        _ => {}
    }
}
pub fn counted(runs: usize) -> String {
    if runs == 1 { "1 run".into() } else { format!("{runs} runs") }
}

fn took(ui: &mut Ui, r: Rect, v: &View) {
    let place = heading(ui, r.with_max_x(r.left() + 52.0 * UNIT), JOBS);
    scrolled(ui, place, "jobs", |ui| {
        if v.jobs.is_empty() {
            none(ui, "None done yet.");
        }
        for j in &v.jobs {
            row(ui, j, Shape { when: 3.6, end: 5.6, rows: 2, pad: 0.0 }, false);
        }
    });
}

/// A line of the list: a run, or all of them: its name, its frames a second, whose, when and how long; one played by the owner stands out (the owner,
/// 2026-12-23: "flag it as such and highlight it visually too to differentiate from a session player by human, test etc").
fn line(ui: &mut Ui, name: &str, job: Option<Job>, of: [Option<f32>; 3], who: &str, when: &str, on: bool) -> Response {
    let (r, seen) = clicked(ui, 3.7, on);
    // (Up to a thousand of them: those out of the list's view are not written.)
    if !ui.is_rect_visible(r) {
        return seen;
    }
    let (p, yours, mut r) = (ui.painter(), job == Some(Job::Yours), r);
    if yours {
        p.rect_filled(seen.rect, 0.0, look::faded(look::AMBER, 0.1));
        p.rect_filled(seen.rect.with_max_x(seen.rect.left() + 0.25 * UNIT), 0.0, look::AMBER);
    }
    if let Some(job) = job {
        jobs::before(p, job, r.min, 2.7 * UNIT, false);
        r.min.x += jobs::ROOM * UNIT;
    }
    let count = rates(p, r.right_top(), Align2::RIGHT_TOP, of, 0.95);
    say(p, r.min, laid(p, name, look::strong(1.1), look::WHITE, count.left() - r.left() - UNIT, 1));
    let y = r.top() + 1.45 * UNIT;
    let when = p.text(pos2(r.right(), y), Align2::RIGHT_TOP, when, look::read(0.9), look::SECOND);
    say(p, pos2(r.left(), y), laid(p, who, look::read(0.9), if yours { look::AMBER } else { look::CYAN }, when.left() - r.left() - UNIT, 1));
    match job {
        Some(job) => seen.on_hover_ui(|ui| tip(ui, by(job))),
        None => seen,
    }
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
    let run = &*one.run;
    let p = ui.painter();
    let count = p.text(r.right_top(), Align2::RIGHT_TOP, if one.going { "Running now" } else { one.end }, look::strong(1.0), if one.going { look::GREEN } else { look::AMBER });
    let below = r.top() + say(p, r.min, laid(p, &one.place, look::titled(1.3), look::WHITE, count.left() - r.left() - UNIT, 1)) + 0.4 * UNIT;
    let mut told = vec![by(one.job).to_string()];
    if one.job != Job::Yours {
        told.push(one.who.clone());
    }
    told.push(format!("{}, {} counted", one.when, one.long));
    if run.size[0] > 0 {
        told.push(format!("{} x {}", run.size[0], run.size[1]));
    }
    told.extend(run.first.map(|s| format!("first picture after {s:.1} s")));
    let below = below + say(p, pos2(r.left(), below), laid(p, &told.join(" \u{b7} "), look::read(1.0), look::TEXT, r.width(), 1)) + 1.0 * UNIT;
    let rest = Rect::from_min_max(pos2(r.left(), below), r.max);
    let slow = run.points.iter().map(|p| p.rate).fold(f32::MAX, f32::min);
    let rest = curves(ui.painter(), rest, run, format!("{slow:.0} at the slowest"));
    if run.old {
        let place = heading(ui, rest, "What its report says");
        return facts(ui, place, run);
    }
    let [card, cpu, lates] = columns(rest, [1.0; 3], 2.4);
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
            let line = crate::view::Row { when: clock(l.t), text: capital(named(l.cause())), end: ms(l.took), whole: of.join("\n"), ..Default::default() };
            row(ui, &line, Shape { when: 3.6, end: 5.0, rows: 1, pad: 0.0 }, false);
        }
        ui.add_space(1.0 * UNIT);
        look::heading(ui, "What it ran with");
        for (name, is) in &run.facts {
            said(ui, name, is);
        }
        for (t, words) in &run.said {
            said(ui, &clock(*t), words);
        }
    });
}
/// The six of a run, or of many: what each is, all along it. Gives what is left under them.
pub fn curves(p: &Painter, rest: Rect, run: &Run, more: String) -> Rect {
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
            said(ui, &clock(*t), words);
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
fn clock(t: f32) -> String {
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
    bar(p, Rect::from_min_max(pos2(r.left(), r.bottom() - 0.65 * UNIT), pos2(r.right(), r.bottom() - 0.3 * UNIT)), lit, colour);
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
