//! The address book (today's `AddressBook.tsx`, as Play in 3D has it beside the DHD): the planet one is on at the top with its point of origin,
//! then each other one of the book with its address; a click lights its sequence on the DHD, again clears it. Its kinds of address, its stars
//! and its search wait for a book of more than a few worlds (this program's own, `desk`'s `dialling.rs`). And the dot in the middle of the view.
use egui::{Align2, Color32, Rect, Sense, Stroke, Ui, pos2, vec2};

use crate::look::{self, CHOSEN, CYAN, DEEP, LINE, SECOND, TEXT, UNIT};

/// A planet in it: its name, its address (six letters of the glyph font), its point of origin (one).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    pub name: String,
    pub address: String,
    pub poo: char,
}
/// The book as it is shown: where one is, the others, the one lit on the DHD.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Book {
    pub here: Entry,
    pub others: Vec<Entry>,
    pub lit: Option<usize>,
}
/// What is asked of it: an address picked (the one lit picked again: cleared); shut, by Esc.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asks {
    Pick(usize),
    Shut,
}

/// So wide, units, on the view's left.
const WIDE: f32 = 21.0;

/// The book drawn down the view's left side.
pub fn shown(ui: &mut Ui, screen: Rect, book: &Book, asked: &mut Option<Asks>) {
    let rows = book.others.len() as f32;
    let tall = (8.6 + 4.2 * rows.max(1.0)) * UNIT;
    let r = Rect::from_min_size(pos2(screen.left() + 2.0 * UNIT, screen.top() + 4.0 * UNIT), vec2(WIDE * UNIT, tall));
    look::frame(ui, r, 1.0);
    let p = ui.painter().clone();
    let inner = r.shrink(1.2 * UNIT);
    let mut y = inner.top();
    p.text(pos2(inner.left(), y), Align2::LEFT_TOP, "ADDRESS BOOK", look::titled(0.95), look::HEADING);
    p.text(pos2(inner.right(), y), Align2::RIGHT_TOP, (book.others.len() + 1).to_string(), look::read(1.0), SECOND);
    y += 2.0 * UNIT;
    // (Where one is: its name, its address, its point of origin.)
    let here = Rect::from_min_size(pos2(inner.left(), y), vec2(inner.width(), 4.4 * UNIT));
    p.rect_stroke(here, 0.0, Stroke::new(1.0, look::faded(LINE, 0.5)), egui::StrokeKind::Inside);
    p.text(here.left_top() + vec2(0.6 * UNIT, 0.4 * UNIT), Align2::LEFT_TOP, "You are here", look::read(0.8), look::LIME);
    p.text(here.left_top() + vec2(0.6 * UNIT, 1.4 * UNIT), Align2::LEFT_TOP, &book.here.name, look::strong(1.05), TEXT);
    p.text(here.left_bottom() + vec2(0.6 * UNIT, -0.4 * UNIT), Align2::LEFT_BOTTOM, &book.here.address, look::glyphs(1.5), SECOND);
    p.text(here.right_top() + vec2(-0.6 * UNIT, 0.4 * UNIT), Align2::RIGHT_TOP, "Point of origin", look::read(0.8), SECOND);
    p.text(here.right_bottom() + vec2(-0.6 * UNIT, -0.4 * UNIT), Align2::RIGHT_BOTTOM, book.here.poo.to_string(), look::glyphs(1.8), CYAN);
    y += 5.2 * UNIT;
    for (i, e) in book.others.iter().enumerate() {
        let row = Rect::from_min_size(pos2(inner.left(), y), vec2(inner.width(), 3.6 * UNIT));
        let response = ui.interact(row, egui::Id::NULL.with(("book", i)), Sense::click()).on_hover_text(if book.lit == Some(i) { "Lit on the DHD: click again to clear it" } else { "Click to light its sequence on the DHD" });
        let lit = book.lit == Some(i);
        let fill = if lit { CHOSEN } else if response.hovered() { look::faded(DEEP, 1.0) } else { look::faded(DEEP, 0.55) };
        p.rect_filled(row, 0.0, fill);
        p.rect_stroke(row, 0.0, Stroke::new(1.0, if lit || response.hovered() { CYAN } else { look::faded(LINE, 0.6) }), egui::StrokeKind::Inside);
        p.text(row.left_top() + vec2(0.6 * UNIT, 0.35 * UNIT), Align2::LEFT_TOP, &e.name, look::strong(1.0), TEXT);
        p.text(row.left_bottom() + vec2(0.6 * UNIT, -0.3 * UNIT), Align2::LEFT_BOTTOM, &e.address, look::glyphs(1.45), if lit { look::WHITE } else { CYAN });
        if response.clicked() {
            *asked = Some(Asks::Pick(i));
        }
        y += 4.2 * UNIT;
    }
    if book.others.is_empty() {
        p.text(pos2(inner.left(), y), Align2::LEFT_TOP, "No other address.", look::read(1.0), SECOND);
    }
}

/// The dot in the middle of the view: what the use key acts on through his eyes. Small, light, a dark ring round it to be seen on snow.
pub fn reticle(p: &egui::Painter, screen: Rect) {
    let c = screen.center();
    p.circle_filled(c, 2.6, Color32::from_black_alpha(90));
    p.circle_filled(c, 1.7, look::faded(TEXT, 0.85));
}
