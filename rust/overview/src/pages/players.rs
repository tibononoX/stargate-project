//! The telemetry's part of the friends' runs (the owner, 2026-12-30: "have Tool - Overview app build a dedicated section in the telemetry tab"): at the left their runs by day, at the
//! right how the game goes for them, what went wrong first; one opened, the page a run of ours has, with what was done in it. All they send is drawn as words: none of it is a link.
use egui::{Align2, Response, Sense, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use super::telemetry::{Paged, capital, counted, moment, paged, part_of, rates, shares};
use super::Shown;
use crate::parts::{clicked, columns, heading, laid, none, plaque, say, scrolled, tip, under};
use crate::view::players::{Fault, One, Players};
use crate::view::runs::named;
use crate::view::{Tile, View};

/// What stands in a run's place while they are looked at; one of theirs opened, its code and its file after it.
pub const PLAYERS: &str = "Players";

/// Whether they are looked at.
pub fn on(run: Option<&str>) -> bool {
    run.is_some_and(|r| r.strip_prefix(PLAYERS).is_some_and(|rest| rest.is_empty() || rest.starts_with('/')))
}
fn key(r: &One) -> String {
    let own = |of: Option<&std::ffi::OsStr>| of.map_or(String::new(), |n| n.to_string_lossy().into_owned());
    format!("{PLAYERS}/{}/{}", own(r.run.path.parent().and_then(|p| p.file_name())), own(r.run.path.file_stem()))
}
fn opened<'a>(p: &'a Players, shown: &Shown) -> Option<&'a One> {
    p.each.iter().find(|r| shown.run.as_ref() == Some(&key(r)))
}
fn of<'a>(v: &'a View, shown: &Shown) -> Option<&'a Players> {
    v.runs.as_ref().filter(|r| r.span == shown.span)?.players.as_ref()
}

/// Their runs, by day.
pub fn list(ui: &mut Ui, v: &View, shown: &mut Shown) {
    let Some(p) = of(v, shown) else { return };
    let mut day = "";
    for r in &p.each {
        if day != r.day {
            ui.add_space(if day.is_empty() { 0.0 } else { 1.0 * UNIT });
            look::heading(ui, &format!("{}: {}", r.day, counted(p.each.iter().filter(|o| o.day == r.day).count())));
            day = &r.day;
        }
        let key = key(r);
        if line(ui, r, shown.run.as_ref() == Some(&key)).clicked() {
            shown.run = Some(key);
        }
    }
    if p.each.is_empty() {
        none(ui, "No friend's run in that time.");
    }
}
/// A run: whose, its frames a second; what went wrong, else the card; when and how long.
fn line(ui: &mut Ui, one: &One, on: bool) -> Response {
    let (r, seen) = clicked(ui, 3.7, on);
    if !ui.is_rect_visible(r) {
        return seen;
    }
    let p = ui.painter();
    let count = rates(p, r.right_top(), Align2::RIGHT_TOP, one.run.rates(), 0.95);
    let name = laid(p, &one.who, look::strong(1.1), look::WHITE, count.left() - r.left() - UNIT, 1);
    let end = r.left() + name.size().x + 0.7 * UNIT;
    say(p, r.min, name);
    if count.left() - end > 5.0 * UNIT {
        p.text(pos2(end, r.top() + 0.18 * UNIT), Align2::LEFT_TOP, &one.code, look::read(0.88), look::SECOND);
    }
    let y = r.top() + 1.45 * UNIT;
    let when = p.text(pos2(r.right(), y), Align2::RIGHT_TOP, format!("{}, {}", one.hour, one.long), look::read(0.9), look::SECOND);
    let (words, colour) = match &one.wrong[..] {
        [] => (one.card.clone(), look::CYAN),
        [w] => (w.name.clone(), look::AMBER),
        [w, more @ ..] => (format!("{}, {} more", w.name, more.len()), look::AMBER),
    };
    say(p, pos2(r.left(), y), laid(p, &words, look::read(0.9), colour, when.left() - r.left() - UNIT, 1));
    let wrong: String = one.wrong.iter().map(|w| format!("\n{}  {}", moment(w.t), w.name)).collect();
    seen.on_hover_ui(|ui| tip(ui, &format!("{}, {}, release {}{wrong}", one.place, one.card, one.more.version)))
}

/// All of them together, or the one opened.
pub fn draw(ui: &mut Ui, r: egui::Rect, v: &View, shown: &mut Shown) {
    let Some(p) = of(v, shown) else { return };
    match opened(p, shown) {
        Some(one) => run(ui, r, one),
        None => together(ui, r, p, shown),
    }
}
fn run(ui: &mut Ui, r: egui::Rect, one: &One) {
    let end = match one.wrong.last() {
        Some(w) => (w.name.clone(), look::AMBER),
        None => (capital(&one.more.how), look::SECOND),
    };
    let mut told = vec![one.who.clone()];
    if !one.code.is_empty() {
        told.push(one.code.clone());
    }
    told.push(format!("release {}", one.more.version));
    told.push(format!("{} {}, {}", one.day, one.hour, one.long));
    let did = |ui: &mut Ui, r: egui::Rect| {
        let place = heading(ui, r, if one.wrong.is_empty() { "What was done" } else { "What went wrong" });
        scrolled(ui, place, "did", |ui| {
            for w in &one.wrong {
                at(ui, w.t, &w.name, look::AMBER).on_hover_ui(|ui| tip(ui, &w.whole));
            }
            if !one.wrong.is_empty() {
                ui.add_space(1.0 * UNIT);
                look::heading(ui, "What was done");
            }
            let mut all: Vec<(f32, String)> = one.more.did.clone();
            all.extend(one.more.loads.iter().enumerate().map(|(k, l)| {
                let by = if l.gate { "through the gate, " } else { "" };
                (l.t, format!("{by}World {} {} after {:.0} s", l.world, if k == 0 { "seen" } else { "there" }, l.took))
            }));
            all.sort_by(|a, b| a.0.total_cmp(&b.0));
            if all.is_empty() {
                none(ui, "It tells nothing.");
            }
            for (t, words) in &all {
                at(ui, *t, &capital(words), look::TEXT);
            }
        });
    };
    paged(ui, r, &Paged { title: &one.place, end, told, run: &one.run }, Some(&did));
}
/// Something at its moment of the run.
fn at(ui: &mut Ui, t: f32, words: &str, colour: egui::Color32) -> Response {
    let width = ui.available_width() - 0.6 * UNIT;
    let words = laid(ui.painter(), words, look::read(0.98), colour, width - 3.6 * UNIT, 3);
    let (r, seen) = ui.allocate_exact_size(vec2(width, words.size().y + 0.5 * UNIT), Sense::hover());
    ui.painter().text(r.min + vec2(0.0, 0.25 * UNIT), Align2::LEFT_TOP, moment(t), look::read(0.98), look::LIME);
    say(ui.painter(), r.min + vec2(3.6, 0.25) * UNIT, words);
    seen
}

fn together(ui: &mut Ui, r: egui::Rect, of: &Players, shown: &mut Shown) {
    let p = ui.painter();
    let below = r.top() + say(p, r.min, laid(p, "How it runs for your friends", look::titled(1.3), look::WHITE, r.width(), 1)) + 0.3 * UNIT;
    let mut told = vec![format!("{} of {}", counted(of.each.len()), if of.players == 1 { "1 player".into() } else { format!("{} players", of.players) }), format!("{} played", of.long)];
    if of.each.is_empty() {
        told.clear();
    }
    told.push(of.asked.clone());
    let told = capital(&told.join(" \u{b7} "));
    let below = below + say(p, pos2(r.left(), below), laid(p, &told, look::read(1.0), look::TEXT, r.width(), 1)) + 0.9 * UNIT;
    let rest = egui::Rect::from_min_max(pos2(r.left(), below), r.max);
    if of.each.is_empty() {
        return;
    }
    let (top, rest) = under(rest, 6.8);
    let faults: usize = of.faults.iter().map(|f| f.times).sum();
    let bad = of.each.iter().filter(|r| !r.wrong.is_empty()).count();
    let opens = |k: usize| of.opens[k].map(|s| format!("{s:.0} s"));
    let tiles = [
        Tile { name: "Frames a second", figure: String::new(), under: "average / 1% low / 0.1% low".into(), marked: false },
        Tile { name: "Went wrong", figure: if faults == 0 { "Nothing".into() } else { counted_times(faults) }, under: if bad == 0 { "in all of these runs".into() } else { format!("in {bad} of {} runs", of.each.len()) }, marked: bad > 0 },
        Tile {
            name: "Until the world is seen",
            figure: opens(1).or(opens(0)).unwrap_or("\u{2013}".into()),
            under: match (opens(0), opens(1)) {
                (Some(first), Some(_)) => format!("{first} at a release's first start"),
                (Some(_), None) => "a release's first start".into(),
                _ => "half take less".into(),
            },
            marked: false,
        },
        Tile { name: "The most memory held", figure: format!("{:.1} GB", of.memory[0]), under: format!("{:.1} GB in the middle run", of.memory[1]), marked: false },
    ];
    for (k, (place, tile)) in columns(top, [1.25, 1.0, 1.0, 1.0], 1.2).into_iter().zip(&tiles).enumerate() {
        plaque(ui.painter(), place, tile, false);
        if k == 0 {
            rates(ui.painter(), place.min + vec2(1.4, 2.4) * UNIT, Align2::LEFT_TOP, of.all.rates(), 1.55);
        }
    }
    let [wrong, computers, late] = columns(under(rest, 1.4).1, [1.25, 1.0, 1.0], 2.4);
    let place = heading(ui, wrong, "What went wrong, alike put together");
    scrolled(ui, place, "wrong", |ui| {
        if of.faults.is_empty() {
            none(ui, "Nothing, in that time.");
        }
        for f in &of.faults {
            if fault(ui, f).clicked() {
                shown.run = of.each.get(f.run).map(key);
            }
        }
    });
    let place = heading(ui, computers, "By computer, the slowest first");
    scrolled(ui, place, "computers", |ui| {
        for c in &of.computers {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width() - 0.6 * UNIT, 2.9 * UNIT), Sense::hover());
            let (p, at) = (ui.painter(), r.shrink2(vec2(0.0, 0.3 * UNIT)));
            let count = rates(p, at.right_top(), Align2::RIGHT_TOP, c.rates, 0.95);
            say(p, at.min, laid(p, &c.name, look::strong(0.98), look::TEXT, count.left() - at.left() - UNIT, 1));
            say(p, at.min + vec2(0.0, 1.15 * UNIT), laid(p, &c.under, look::read(0.88), look::SECOND, at.width(), 1));
            p.hline(r.x_range(), r.bottom(), egui::Stroke::new(1.0, look::faded(look::LINE, 0.25)));
        }
        if of.computers.is_empty() {
            none(ui, "None of these runs tells its frames.");
        }
    });
    let place = heading(ui, late, "What made frames late");
    scrolled(ui, place, "late", |ui| {
        if of.all.causes.is_empty() {
            none(ui, "None over 100 ms.");
        }
        let most = of.all.causes.first().map_or(1, |c| c.1) as f32;
        for (name, n) in of.all.causes.iter().take(12) {
            part_of(ui, &capital(named(name)), &n.to_string(), *n as f32 / most, look::AMBER);
        }
        ui.add_space(1.0 * UNIT);
        look::heading(ui, "How long the frames took");
        shares(ui, &of.all);
    });
}
fn counted_times(n: usize) -> String {
    if n == 1 { "Once".into() } else { format!("{n} times") }
}
/// A fault: its words, how often, how many it met, since which release; a click opens the last run that had it.
fn fault(ui: &mut Ui, f: &Fault) -> Response {
    let wide = ui.available_width() - 2.1 * UNIT;
    let words = laid(ui.painter(), &f.name, look::strong(1.05), look::WHITE, wide, 2);
    let (r, seen) = clicked(ui, words.size().y / UNIT + 2.4, false);
    let y = r.top() + say(ui.painter(), r.min, words) + 0.15 * UNIT;
    let mut told = vec![if f.players == 1 { "1 player".into() } else { format!("{} players", f.players) }];
    if !f.since.is_empty() {
        told.push(format!("since {}", f.since));
    }
    told.push(format!("last {}", f.last));
    let p = ui.painter();
    let times = p.text(pos2(r.left(), y), Align2::LEFT_TOP, counted_times(f.times), look::strong(0.92), look::AMBER);
    say(p, pos2(times.right() + 0.8 * UNIT, y), laid(p, &told.join(" \u{b7} "), look::read(0.92), look::SECOND, r.right() - times.right() - 0.8 * UNIT, 1));
    // (A report is long: what is pointed at tells how it begins, the run's own page the rest.)
    let whole: String = f.whole.lines().take(24).collect::<Vec<_>>().join("\n");
    seen.on_hover_ui(|ui| tip(ui, &whole))
}
