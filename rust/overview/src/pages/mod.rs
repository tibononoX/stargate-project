//! The pages, and what is round them: the heading that moves the window, the pages' names, the strip of figures, the keys.
mod bugs;
mod came;
mod figures;
mod now;
pub mod openers;
mod plan;

use egui::{Align2, Key, Painter, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use crate::opens::What;
use crate::parts;
use crate::view::View;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Now,
    Plan,
    Came,
    Bugs,
    Figures,
}
pub const PAGES: [(Page, &str, Key); 5] = [
    (Page::Now, "Now", Key::Num1),
    (Page::Plan, "The plan", Key::Num2),
    (Page::Came, "What came in", Key::Num3),
    (Page::Bugs, "Bugs", Key::Num4),
    (Page::Figures, "Figures", Key::Num5),
];

/// What the owner asked of the window by a click.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asked {
    Drag,
    PutAway,
    Full,
    Close,
    /// The Claude app, at its sessions that wait.
    Claude,
    Open(What),
    /// One of those that wait, gone from here for good.
    Settle(String),
}

/// What is shown of each page.
#[derive(Clone, Debug, Default)]
pub struct Shown {
    pub page: Page,
    /// All that waits, over the page's rest.
    pub all: bool,
    pub dial: usize,
    pub phase: Option<usize>,
    /// Which bugs, by their menu's line; the one opened.
    pub bugs: usize,
    pub bug: usize,
    /// Which list of what came in.
    pub came: usize,
    pub commit: Option<usize>,
    pub asked: Vec<Asked>,
}

const HELP: &str = "Everything here is read from what is kept on this computer already: the turns, the Claude app's own list of sessions and the task list each keeps, git, and \
the docs on the branch rust-conversion. Only the plan's steps, what is new for a player and the figures measured are told by the sessions, by one short command.\n\nWaits for you: the \
questions sessions left open, the things to try, and the sessions stopped with steps left. A click opens the Claude app at its sessions that wait. The cross takes one away from \
here for good; it changes nothing for its session.\n\nThe gate: a chevron a phase of the plan, orange once done, amber while in hand. The hours are guesses, said only where someone \
made one.\n\nThe game, Ascended \
Editor: the newest finished ones, from the branch rust-conversion, built again first where they are behind. One that is open comes to the front.\n\nThe rest only looks: it stops and \
deletes nothing.";

/// The whole window; `full`, whether it takes the whole screen.
pub fn draw(ui: &mut Ui, v: &View, shown: &mut Shown, full: bool) {
    let screen = ui.max_rect();
    edge(ui.painter(), screen);
    keys(ui, shown);
    header(ui, Rect::from_min_max(screen.min + vec2(2.4, 0.9) * UNIT, pos2(screen.right() - 1.6 * UNIT, screen.top() + 3.3 * UNIT)), v, shown, full);
    let inside = Rect::from_min_max(screen.min + vec2(2.4, 4.6) * UNIT, screen.max - vec2(2.4, 2.4) * UNIT);
    let (body, strip) = parts::under(inside, inside.height() / UNIT - 3.4);
    parts::strip(ui, strip, &v.tiles);
    let body = Rect::from_min_max(body.min, body.max - vec2(0.0, 0.9 * UNIT));
    match shown.page {
        Page::Now => now::draw(ui, body, v, shown),
        Page::Plan => plan::draw(ui, body, v, shown),
        Page::Came => came::draw(ui, body, v, shown),
        Page::Bugs => bugs::draw(ui, body, v, shown),
        Page::Figures => figures::draw(ui, body, v, shown),
    }
    let foot = pos2(screen.right() - 2.4 * UNIT, screen.bottom() - 1.3 * UNIT);
    let left = look::hint(ui.painter(), foot, "Esc", "put it away", 0.85);
    look::hint(ui.painter(), pos2(left - 1.2 * UNIT, foot.y), "1 to 5", "the pages", 0.85);
}

fn edge(p: &Painter, r: Rect) {
    let r = r.shrink(1.0);
    let mut edge = look::cut(r, 1.2 * UNIT);
    edge.push(edge[0]);
    p.add(egui::epaint::PathShape::line(edge, Stroke::new(2.0, look::FRAME)));
    for k in [0.3, 0.7] {
        let x = r.left() + r.width() * k;
        for y in [r.top() + 3.0, r.bottom() - 3.0] {
            p.hline(x - UNIT..=x + UNIT, y, Stroke::new(3.0, look::LINE));
        }
    }
}

fn keys(ui: &Ui, shown: &mut Shown) {
    let menu = egui::Popup::is_any_open(ui.ctx());
    ui.input(|i| {
        for (page, _, key) in PAGES {
            if i.key_pressed(key) {
                (shown.page, shown.all) = (page, false);
            }
        }
        if i.key_pressed(Key::Escape) && !menu {
            // (What is opened over a page is shut first.)
            if shown.all { shown.all = false } else { shown.asked.push(Asked::PutAway) }
        }
    });
}

fn header(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown, full: bool) {
    // (The row moves the window, as a title bar would: first, so what lies on it is pointed at before it.)
    let bar = ui.interact(r, ui.scope_id().with("bar"), Sense::click_and_drag());
    if bar.double_clicked() {
        shown.asked.push(Asked::Full);
    } else if bar.drag_started() && !full {
        shown.asked.push(Asked::Drag);
    }
    let title = ui.painter().text(pos2(r.left(), r.center().y), Align2::LEFT_CENTER, "STARGATE GALAXY // OVERVIEW", look::titled(1.25), look::CYAN);
    let mut x = title.right() + 3.0 * UNIT;
    for (page, name, _) in PAGES {
        let words = parts::laid(ui.painter(), name, look::strong(1.15), look::SECOND, r.width(), 1);
        let place = Rect::from_min_size(pos2(x, r.top()), vec2(words.size().x + 1.6 * UNIT, r.height()));
        let seen = ui.interact(place, ui.scope_id().with(name), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        if seen.clicked() {
            (shown.page, shown.all) = (page, false);
        }
        let on = shown.page == page;
        let colour = if on {
            look::WHITE
        } else if seen.hovered() {
            look::CYAN
        } else {
            look::SECOND
        };
        ui.painter().text(place.center(), Align2::CENTER_CENTER, name, look::strong(1.15), colour);
        if on {
            ui.painter().rect_filled(
                Rect::from_min_max(pos2(place.left() + 0.5 * UNIT, place.bottom() + 0.2 * UNIT), pos2(place.right() - 0.5 * UNIT, place.bottom() + 0.45 * UNIT)),
                0.0,
                look::CYAN,
            );
        }
        x = place.right();
    }
    ui.painter().hline(r.left()..=r.right() - 0.8 * UNIT, r.bottom() + 0.45 * UNIT, Stroke::new(1.0, look::faded(look::LINE, 0.6)));
    let mut right = r.right();
    for (what, does) in [("close", Asked::Close), ("full", Asked::Full), ("away", Asked::PutAway)] {
        let place = Rect::from_min_max(pos2(right - 2.3 * UNIT, r.top()), pos2(right, r.bottom()));
        right = place.left();
        if corner(ui, place, what, full) {
            shown.asked.push(does);
        }
    }
    let help = Rect::from_center_size(pos2(right - 1.2 * UNIT, r.center().y), vec2(1.3, 1.3) * UNIT);
    ui.scope_builder(egui::UiBuilder::new().max_rect(help), |ui| look::help(ui, HELP));
    let hour = ui.painter().text(pos2(help.left() - 1.0 * UNIT, r.center().y), Align2::RIGHT_CENTER, format!("{}  {}", v.day, v.hour), look::strong(1.15), look::LIME);
    if let Some(what) = openers::draw(ui, pos2(hour.left() - 1.6 * UNIT, r.center().y)) {
        shown.asked.push(Asked::Open(what));
    }
}

/// One of the window's three, lit where pointed at; whether it was clicked.
fn corner(ui: &mut Ui, r: Rect, what: &str, full: bool) -> bool {
    let seen = ui.interact(r, ui.scope_id().with(what), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let p = ui.painter();
    if seen.hovered() {
        p.rect_filled(r, 0.0, look::GLASS[1]);
    }
    let pen = Stroke::new(1.6, if seen.hovered() { look::CYAN } else { look::SECOND });
    let g = Rect::from_center_size(r.center(), vec2(0.75, 0.75) * UNIT);
    match what {
        "away" => {
            p.line_segment([g.left_bottom(), g.right_bottom()], pen);
        }
        "full" => {
            p.rect_stroke(if full { g.shrink(0.1 * UNIT) } else { g }, 0.0, pen, StrokeKind::Middle);
        }
        _ => {
            p.line_segment([g.left_top(), g.right_bottom()], pen);
            p.line_segment([g.right_top(), g.left_bottom()], pen);
        }
    }
    seen.clicked()
}
