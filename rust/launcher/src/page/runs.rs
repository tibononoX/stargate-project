//! The player's runs in the launcher's page: the question, asked once, and what is set of it after.
use super::*;
use crate::runs::{Answer, LETTERS};

/// What the page has of it.
#[derive(Clone, Debug, Default)]
pub struct Runs {
    /// The question is there, before anything can be played.
    pub ask: bool,
    pub yes: bool,
    pub code: Option<String>,
    /// The site may have something of theirs.
    pub any: bool,
    /// The nickname as it is written now, and as it was kept.
    pub name: String,
    pub kept: String,
}
impl Runs {
    pub fn of(a: &Answer, any: bool, ask: bool) -> Runs {
        Runs { ask, yes: a.yes(), code: a.code(), any, name: a.nickname.clone(), kept: a.nickname.clone() }
    }
}

const SAID: [(&str, &str); 3] = [
    ("What is sent", "What this computer is made of, and its version of Windows. The game's settings, how fast it draws, where you are in it and what you do there. Its errors."),
    ("Never", "Your files, this computer's name, anything you type in the game."),
    ("What for", "Only to fix and improve the game, by who makes it. Deleted after 30 days."),
];
const HINT: &str = "A nickname, if you like";

/// Two answers of one size, neither chosen beforehand.
pub(super) fn question(ui: &mut Ui, r: Rect, shown: &mut Shown) {
    column(ui, r, |ui| {
        look::heading(ui, "Help fix the game?");
        ui.add_space(1.1 * UNIT);
        let wide = ui.available_width();
        for (name, says) in SAID {
            let name = laid(ui.painter(), name, look::strong(1.05), look::CYAN, wide, 1);
            let says = laid(ui.painter(), says, look::read(1.0), look::TEXT, wide, 4);
            let (r, _) = ui.allocate_exact_size(vec2(wide, name.size().y + says.size().y + 1.15 * UNIT), Sense::hover());
            let under = name.size().y + 0.15 * UNIT;
            ui.painter().galley(r.min, name, look::CYAN);
            ui.painter().galley(r.min + vec2(0.0, under), says, look::TEXT);
        }
        ui.add_space(0.3 * UNIT);
        let (r, _) = ui.allocate_exact_size(vec2(wide, 2.4 * UNIT), Sense::hover());
        nickname(ui, r, &mut shown.runs.name);
        ui.add_space(1.2 * UNIT);
        let (r, _) = ui.allocate_exact_size(vec2(wide, 2.7 * UNIT), Sense::hover());
        let half = (wide - 1.2 * UNIT) / 2.0;
        for (left, text, yes) in [(r.left(), "Yes, send it", true), (r.right() - half, "No", false)] {
            if lesser(ui, Rect::from_min_size(pos2(left, r.top()), vec2(half, r.height())), text, true) {
                shown.asked.push(Asked::Answer { yes, name: shown.runs.name.clone() });
            }
        }
        let (r, _) = ui.allocate_exact_size(vec2(wide, 2.6 * UNIT), Sense::hover());
        let y = r.center().y + 0.2 * UNIT;
        ui.painter().text(pos2(r.left(), y), Align2::LEFT_CENTER, "You can change it in the settings", look::read(0.95), look::SECOND);
        if link(ui, pos2(r.right(), y), "Privacy") {
            shown.asked.push(Asked::Privacy);
        }
    });
}
/// A few words that open a page of the site, their right end there.
fn link(ui: &mut Ui, right: Pos2, text: &str) -> bool {
    let words = ui.painter().layout_no_wrap(text.into(), look::read(0.95), look::CYAN);
    let place = Rect::from_min_size(right - vec2(words.size().x, words.size().y / 2.0), words.size());
    let seen = ui.interact(place.expand(0.3 * UNIT), Id::unique(text), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    seen.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, text));
    ui.painter().galley(place.min, words, look::CYAN);
    ui.painter().hline(place.x_range(), place.bottom(), Stroke::new(1.0, look::faded(look::CYAN, if seen.hovered() { 1.0 } else { 0.4 })));
    seen.clicked()
}
/// Where it is written; whether it was just done with.
fn nickname(ui: &mut Ui, r: Rect, name: &mut String) -> bool {
    let round = look::cut_two(r, 0.45 * UNIT);
    ui.painter().add(PathShape::convex_polygon(round.clone(), look::faded(look::GROUND, 0.8), PathStroke::NONE));
    let font = look::read(1.0);
    let edit = egui::TextEdit::singleline(name).id_salt("nickname").font(font).hint_text(HINT).char_limit(LETTERS).frame(egui::Frame::NONE).desired_width(r.width() - 1.6 * UNIT);
    let within = Rect::from_center_size(r.center(), vec2(r.width() - 1.6 * UNIT, 1.4 * UNIT));
    // (In a place of its own: the lines under it go on from this one's end, not from the words'.)
    let seen = ui.new_child(UiBuilder::new().max_rect(within)).put(within, edit);
    ui.painter().add(PathShape::closed_line(round, Stroke::new(1.0, if seen.has_focus() || seen.hovered() { look::CYAN } else { look::LINE })));
    seen.lost_focus()
}
/// On or off: the square on its side.
fn switch(ui: &mut Ui, r: Rect, name: &str, on: bool) -> bool {
    let seen = ui.interact(r, Id::unique(name), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    seen.widget_info(|| egui::WidgetInfo::selected(egui::Role::Switch, true, on, name));
    let p = ui.painter();
    let round = look::cut_two(r, 0.45 * UNIT);
    p.add(PathShape::convex_polygon(round.clone(), if on { look::faded(look::CYAN, 0.3) } else { look::faded(look::GROUND, 0.8) }, PathStroke::NONE));
    p.add(PathShape::closed_line(round, Stroke::new(1.0, if on || seen.hovered() { look::CYAN } else { look::LINE })));
    let side = 0.95 * UNIT;
    let x = if on { r.right() - 0.45 * UNIT - side / 2.0 } else { r.left() + 0.45 * UNIT + side / 2.0 };
    p.rect_filled(Rect::from_center_size(pos2(x, r.center().y), Vec2::splat(side)), 0.0, if on { look::CYAN } else { look::SECOND });
    seen.clicked()
}

const SENDS: &str = "After each game, how it went is sent to who makes it, to fix and improve it: what this computer is made of, the settings, how fast the game draws, where you are in it and what you do there, its errors. Never your files, this computer's name or anything you type in the game. Deleted after 30 days. Off, nothing more is sent.";
const NAMED: &str = "So that who makes the game knows which runs are yours. Leave it empty if you like: they are then known by the code alone.";
const HAD: &str = "Deletes every run of yours the site has, and your nickname with them. The code is the one your runs are known by.";
/// Its lines in the settings: the last two only where there is something they are of.
pub(super) fn settings(ui: &mut Ui, shown: &mut Shown) {
    let line = |ui: &mut Ui| ui.allocate_exact_size(vec2(ui.available_width(), LINE * UNIT), Sense::hover()).0;
    let r = line(ui);
    named(ui, pos2(r.left(), r.center().y), "Send how my games went", SENDS);
    if switch(ui, Rect::from_center_size(pos2(r.right() - 1.7 * UNIT, r.center().y), vec2(3.4, 1.75) * UNIT), "Send how my games went", shown.runs.yes) {
        shown.asked.push(Asked::Answer { yes: !shown.runs.yes, name: shown.runs.name.clone() });
    }
    under(ui, r);
    if shown.runs.yes {
        let r = line(ui);
        let wide = named(ui, pos2(r.left(), r.center().y), "Nickname", NAMED);
        let field = Rect::from_min_max(pos2(r.left() + wide.max(9.0 * UNIT), r.center().y - 1.1 * UNIT), pos2(r.right(), r.center().y + 1.1 * UNIT));
        if nickname(ui, field, &mut shown.runs.name) && shown.runs.name != shown.runs.kept {
            shown.asked.push(Asked::Name(shown.runs.name.clone()));
        }
        under(ui, r);
    }
    if let Some(code) = shown.runs.code.clone().filter(|_| shown.runs.any) {
        let r = line(ui);
        let wide = named(ui, pos2(r.left(), r.center().y), "What was sent", HAD);
        ui.painter().text(pos2(r.left() + wide + 0.4 * UNIT, r.center().y), Align2::LEFT_CENTER, code, look::read(0.95), look::SECOND);
        if lesser(ui, Rect::from_center_size(pos2(r.right() - 3.4 * UNIT, r.center().y), vec2(6.8, 2.1) * UNIT), "Delete", true) {
            shown.asked.push(Asked::Forget);
        }
        if sign(ui, pos2(r.right() - 8.4 * UNIT, r.center().y), (Which::Saved, "See what is sent"), false) {
            shown.asked.push(Asked::Sent);
        }
        under(ui, r);
    }
}
