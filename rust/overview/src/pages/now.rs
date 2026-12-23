//! Now: what waits for the owner first, then what each session does, the plan as a gate, and the turns at the computer.
use egui::{Align2, Color32, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use super::{Asked, Page, Shown};
use crate::gate;
use crate::parts::{Shape, bar, columns, heading, laid, none, row, say, scrolled, step, tip, under};
use crate::read::record::At;
use crate::view::{Card, Doing, Kind, SEGMENTS, Slot, View, Wait};

/// How many that wait are shown side by side, and how high they are, units.
const BESIDE: usize = 4;
const HIGH: f32 = 8.3;

pub fn draw(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let mut rest = r;
    if !v.waits.is_empty() {
        let (band, below) = under(r, if shown.all { r.height() / UNIT } else { HIGH + 2.6 });
        waiting(ui, band, v, shown);
        rest = below;
    }
    if shown.all {
        return;
    }
    let [left, middle, right] = columns(rest, [47.0, 33.0, 32.0], 2.0);
    sessions(ui, left, v);
    dial(ui, middle, v, shown);
    computer(ui, right, v);
}

fn waiting(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let place = heading(ui, r, &format!("Waits for you: {}", v.waits.len()));
    let more = v.waits.len() > BESIDE;
    if more || shown.all {
        let words = if shown.all { "Back to now".to_string() } else { format!("Show all {}", v.waits.len()) };
        let at = Rect::from_min_size(pos2(r.right() - 9.0 * UNIT, r.top() - 0.25 * UNIT), vec2(9.0, 1.8) * UNIT);
        ui.scope_builder(egui::UiBuilder::new().max_rect(at).layout(egui::Layout::right_to_left(egui::Align::Min)), |ui| {
            if look::button(ui, &words, true, false).clicked() {
                shown.all = !shown.all;
            }
        });
    }
    let (across, gap) = (if shown.all { BESIDE } else { v.waits.len().clamp(1, BESIDE) }, 0.9 * UNIT);
    let wide = (place.width() - gap * (across - 1) as f32) / across as f32;
    for (k, w) in v.waits.iter().enumerate().take(if shown.all { usize::MAX } else { BESIDE }) {
        let at = place.min + vec2((k % across) as f32 * (wide + gap), (k / across) as f32 * (HIGH + 0.9) * UNIT);
        let one = Rect::from_min_size(at, vec2(wide, HIGH * UNIT));
        if one.bottom() <= r.bottom() + UNIT {
            wait(ui, one, w, shown);
        }
    }
}

fn wait(ui: &mut Ui, r: Rect, w: &Wait, shown: &mut Shown) {
    let id = ui.scope_id().with(&w.id);
    let seen = ui.interact(r, id, Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let (edge, tag) = match w.kind {
        Kind::Blocked => (look::AMBER, "A question: its work stops for it"),
        Kind::Question => (look::AMBER, "A question"),
        Kind::Try => (look::LINE, "To try"),
        Kind::Stopped => (look::faded(look::LINE, 0.6), "Not at work"),
    };
    let p = ui.painter();
    p.rect_filled(r, 0.0, if seen.hovered() { look::DEEP } else { look::faded(look::GLASS[1], 0.8) });
    p.rect_stroke(r, 0.0, Stroke::new(if w.kind == Kind::Blocked { 2.0 } else { 1.0 }, edge), StrokeKind::Inside);
    let inside = r.shrink2(vec2(0.9, 0.55) * UNIT);
    let colour = if w.kind <= Kind::Question { look::AMBER } else { look::CYAN };
    p.text(inside.min, Align2::LEFT_TOP, tag, look::strong(0.85), colour);
    let cross = Rect::from_center_size(pos2(inside.right() - 0.2 * UNIT, inside.top() + 0.5 * UNIT), vec2(1.4, 1.4) * UNIT);
    p.text(pos2(cross.left() - 0.3 * UNIT, inside.top()), Align2::RIGHT_TOP, &w.since, look::read(0.85), look::LIME);
    let words = laid(p, &w.text, look::strong(1.08), look::WHITE, inside.width(), if w.answers.is_empty() { 3 } else { 2 });
    say(p, inside.min + vec2(0.0, 1.35 * UNIT), words);
    let who = laid(p, &w.who, look::read(0.92), look::CYAN, inside.width(), 1);
    say(p, pos2(inside.left(), inside.bottom() - 1.2 * UNIT), who);
    if !w.answers.is_empty() {
        let offered = laid(p, &w.answers.join("  /  "), look::read(0.92), look::SECOND, inside.width(), 1);
        say(p, pos2(inside.left(), inside.bottom() - 2.5 * UNIT), offered);
    }
    let shut = ui.interact(cross, id.with("shut"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let pen = Stroke::new(1.4, if shut.hovered() { look::CYAN } else { look::SECOND });
    let x = Rect::from_center_size(cross.center(), vec2(0.55, 0.55) * UNIT);
    ui.painter().line_segment([x.left_top(), x.right_bottom()], pen);
    ui.painter().line_segment([x.right_top(), x.left_bottom()], pen);
    if shut.clicked() {
        shown.asked.push(Asked::Settle(w.id.clone()));
    } else if seen.clicked() {
        shown.asked.push(Asked::Claude);
    }
    if shut.hovered() {
        shut.on_hover_text("Take it away from here");
    } else if !w.more.is_empty() || !w.text.is_empty() {
        seen.on_hover_ui(|ui| tip(ui, &if w.more.is_empty() { w.text.clone() } else { format!("{}\n\n{}", w.text, w.more) }));
    }
}

fn sessions(ui: &mut Ui, r: Rect, v: &View) {
    let rest = heading(ui, r, "What each session does, and has ahead");
    if v.cards.is_empty() {
        ui.scope_builder(egui::UiBuilder::new().max_rect(rest), |ui| none(ui, "No session at work."));
        return;
    }
    scrolled(ui, rest, "sessions", |ui| {
        // (Two columns, each card in the shorter: no gaps.)
        let all = ui.available_rect_before_wrap();
        let wide = (all.width() - 1.6 * UNIT) / 2.0;
        let mut down = [all.top(); 2];
        for (k, c) in v.cards.iter().enumerate() {
            let side = if v.cards.len() == 1 || down[0] <= down[1] { 0 } else { 1 };
            let at = Rect::from_min_size(pos2(all.left() + side as f32 * (wide + 0.9 * UNIT), down[side]), vec2(wide, 0.0));
            let high = ui.scope_builder(egui::UiBuilder::new().max_rect(at).id_salt(k), |ui| card(ui, c, wide)).inner;
            down[side] += high + 0.9 * UNIT;
        }
        ui.allocate_rect(Rect::from_min_max(all.min, pos2(all.right(), down[0].max(down[1]))), Sense::hover());
    });
}

fn card(ui: &mut Ui, c: &Card, wide: f32) -> f32 {
    let behind = ui.painter().add(egui::Shape::Noop);
    let top = ui.max_rect().min;
    let (pad, room) = (0.8 * UNIT, wide - 1.6 * UNIT);
    let (edge, colour) = match c.doing {
        Doing::Turn | Doing::Line => (Stroke::new(if c.doing == Doing::Turn { 2.0 } else { 1.0 }, look::AMBER), look::AMBER),
        Doing::Work => (Stroke::new(1.0, look::LINE), look::CYAN),
        Doing::Quiet => (Stroke::new(1.0, look::faded(look::LINE, 0.35)), look::SECOND),
    };
    let p = ui.painter();
    let mut y = top.y + 0.6 * UNIT;
    p.text(pos2(top.x + pad, y), Align2::LEFT_TOP, &c.tag, look::strong(0.88), colour);
    if c.of > 0 {
        p.text(pos2(top.x + wide - pad, y), Align2::RIGHT_TOP, format!("{} of {} done", c.done, c.of), look::read(0.88), look::GREEN);
    }
    y += 1.35 * UNIT;
    let title = laid(p, &c.title, look::strong(1.05), look::WHITE, room, 2);
    y += say(p, pos2(top.x + pad, y), title) + 0.35 * UNIT;
    let list = Rect::from_min_size(pos2(top.x + pad, y), vec2(room, 0.0));
    let inside = ui.scope_builder(egui::UiBuilder::new().max_rect(list), |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for s in &c.now {
            step(ui, room, s, At::Now, 2, 0.98);
        }
        // (The next ones: all of them show as one points at how many more there are.)
        const NEXT: usize = 4;
        for s in c.ahead.iter().take(if c.ahead.len() == NEXT + 1 { NEXT + 1 } else { NEXT }) {
            step(ui, room, s, At::Ahead, 1, 0.92);
        }
        if c.ahead.len() > NEXT + 1 {
            let more = step(ui, room, &format!("and {} more", c.ahead.len() - NEXT), At::Ahead, 1, 0.92);
            more.on_hover_ui(|ui| tip(ui, &c.ahead[NEXT..].join("\n")));
        }
    });
    let bottom = inside.response.rect.bottom().max(y) + 0.45 * UNIT;
    let r = Rect::from_min_max(top, pos2(top.x + wide, bottom));
    let fill = look::faded(look::GLASS[1], if c.doing == Doing::Quiet { 0.35 } else { 0.75 });
    ui.painter().set(behind, egui::epaint::RectShape::new(r, 0.0, fill, edge, StrokeKind::Inside));
    r.height()
}

fn dial(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let Some(d) = v.told.dials.first() else { return };
    let side = (r.width()).min(r.height() * 0.62);
    let round = Rect::from_center_size(pos2(r.center().x, r.top() + side / 2.0), vec2(side, side));
    let seen = ui.interact(round, ui.scope_id().with("dial"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    if seen.clicked() {
        shown.page = Page::Plan;
    }
    let phases: Vec<At> = d.phases.iter().map(|p| p.at()).collect();
    gate::draw(ui.painter(), round.center(), side / 2.0, &phases, None);
    let (steps, done) = d.phases.iter().flat_map(|p| &p.steps).fold((0, 0), |(a, b), s| (a + 1, b + usize::from(s.at == At::Done)));
    let (p, c) = (ui.painter(), round.center());
    let deep = side / UNIT / 34.0;
    p.text(c - vec2(0.0, 3.0 * deep * UNIT), Align2::CENTER_CENTER, "THE PLAN", look::titled(0.85 * deep), look::HEADING);
    p.text(c, Align2::CENTER_CENTER, format!("{:.0}%", 100.0 * d.part()), look::titled(3.2 * deep), look::WHITE);
    p.text(c + vec2(0.0, 3.2 * deep * UNIT), Align2::CENTER_CENTER, format!("{done} of {steps} steps done"), look::read(1.1 * deep), look::TEXT);
    let below = Rect::from_min_max(pos2(r.left(), round.bottom() + 0.8 * UNIT), r.max);
    let hand: Vec<_> = d.phases.iter().filter(|p| p.at() == At::Now).collect();
    let next = d.phases.iter().find(|p| p.at() == At::Ahead);
    let [here, new] = columns(below, [1.0, 1.3], 1.4);
    let place = heading(ui, here, "In hand");
    scrolled(ui, place, "in hand", |ui| {
        for p in hand {
            let now = p.steps.iter().find(|s| s.at == At::Now).or_else(|| p.steps.iter().find(|s| s.at == At::Ahead));
            step(ui, place.width(), &format!("{}. {}", p.n, p.name), At::Now, 1, 1.0);
            if let Some(s) = now {
                let words = laid(ui.painter(), &s.name, look::read(0.92), look::SECOND, place.width() - 1.6 * UNIT, 2);
                let (at, _) = ui.allocate_exact_size(vec2(place.width(), words.size().y + 0.3 * UNIT), Sense::hover());
                say(ui.painter(), at.min + vec2(1.1 * UNIT, 0.0), words);
            }
        }
        if let Some(p) = next {
            step(ui, place.width(), &format!("Next: {}. {}", p.n, p.name), At::Ahead, 1, 0.98);
        }
    });
    let place = heading(ui, new, "New in the game");
    scrolled(ui, place, "new", |ui| {
        for n in v.news.iter().take(8) {
            row(ui, n, Shape { when: 4.0, end: 0.0, rows: 3 }, false);
        }
    });
}

fn slot(ui: &mut Ui, r: Rect, s: Option<&Slot>) {
    let p = ui.painter();
    let (fill, edge) = if s.is_some() { (look::DEEP, Stroke::new(2.0, look::AMBER)) } else { (Color32::TRANSPARENT, Stroke::new(1.0, look::faded(look::LINE, 0.4))) };
    p.rect_filled(r, 0.0, look::faded(fill, 0.8));
    p.rect_stroke(r, 0.0, edge, StrokeKind::Inside);
    let inside = r.shrink2(vec2(0.8, 0.45) * UNIT);
    let Some(s) = s else {
        p.text(inside.left_center(), Align2::LEFT_CENTER, "Free: the next heavy job starts at once", look::read(0.95), look::SECOND);
        return;
    };
    let time = p.text(inside.right_top(), Align2::RIGHT_TOP, &s.time, look::strong(1.1), look::WHITE);
    let doing = laid(p, &s.doing, look::strong(1.05), look::WHITE, time.left() - inside.left() - 0.6 * UNIT, 1);
    say(p, inside.min, doing);
    let mut words = s.who.clone();
    if s.timing {
        words.push_str(", a timing, alone");
    }
    if let Some((usual, gone)) = &s.usual {
        let said = p.text(pos2(inside.right(), inside.top() + 1.45 * UNIT), Align2::RIGHT_TOP, format!("usually {usual}"), look::read(0.88), look::SECOND);
        let who = laid(p, &words, look::read(0.92), look::CYAN, said.left() - inside.left() - 0.6 * UNIT, 1);
        say(p, pos2(inside.left(), inside.top() + 1.4 * UNIT), who);
        bar(p, Rect::from_min_max(pos2(inside.left(), inside.bottom() - 0.45 * UNIT), inside.max), (*gone).min(SEGMENTS), look::AMBER);
    } else {
        let who = laid(p, &words, look::read(0.92), look::CYAN, inside.width(), 1);
        say(p, pos2(inside.left(), inside.top() + 1.4 * UNIT), who);
    }
    ui.interact(r, ui.scope_id().with(("slot", &s.command)), Sense::hover()).on_hover_ui(|ui| tip(ui, &s.command));
}

fn computer(ui: &mut Ui, r: Rect, v: &View) {
    ui.painter().vline(r.left() - UNIT, r.y_range(), Stroke::new(1.0, look::faded(look::LINE, 0.6)));
    let mut rest = heading(ui, r, "At the computer");
    let slots = v.slots.iter().map(Some).chain(std::iter::repeat_n(None, v.free));
    for s in slots {
        let high = if s.is_some_and(|s| s.usual.is_some()) {
            4.1
        } else if s.is_some() {
            3.5
        } else {
            2.2
        };
        let (one, below) = under(rest, high);
        slot(ui, one, s);
        rest = Rect::from_min_max(pos2(below.left(), (below.top() + 0.6 * UNIT).min(below.bottom())), below.max);
    }
    let shape = Shape { when: 3.4, end: 5.2, rows: 2 };
    let high = 1.9 + if v.next.is_empty() { 1.8 } else { 4.3 * v.next.len().min(3) as f32 + if v.gather.is_some() { 1.6 } else { 0.0 } };
    let (next, below) = under(Rect::from_min_max(rest.min + vec2(0.0, 0.5 * UNIT), rest.max), high);
    let place = heading(ui, next, "Next in line");
    scrolled(ui, place, "next", |ui| {
        if v.next.is_empty() {
            none(ui, "Nobody waits.");
        }
        for n in &v.next {
            row(ui, n, Shape { when: 1.6, ..shape }, false);
        }
        if let Some(at) = &v.gather {
            none(ui, &format!("The timing waits for others to join it, until {at}."));
        }
    });
    let (done, quiet) = under(Rect::from_min_max(below.min + vec2(0.0, 0.5 * UNIT), below.max), (below.height() / UNIT - 0.5) * 0.64);
    let place = heading(ui, done, "Just finished");
    scrolled(ui, place, "done", |ui| {
        if v.done.is_empty() {
            none(ui, "Nothing yet.");
        }
        for d in &v.done {
            row(ui, d, shape, false);
        }
    });
    let place = heading(ui, Rect::from_min_max(quiet.min + vec2(0.0, 0.5 * UNIT), quiet.max), "Quiet");
    scrolled(ui, place, "quiet", |ui| {
        for q in &v.quiet {
            row(ui, q, Shape { when: 0.0, end: 7.0, rows: 1 }, false);
        }
    });
}
