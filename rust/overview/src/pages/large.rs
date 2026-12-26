//! A ticket's picture, or one of what came into the game, opened in the page's place (the owner, 2026-12-23: "Clicking a picture should open it IN the overviewer, not an external app"), as large as there is
//! room for, the others of its ticket at its sides. A film and a log still open in the program Windows has for them.
use std::path::PathBuf;

use egui::{Align2, Rect, Sense, Stroke, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use super::Shown;
use crate::parts::{laid, say};
use crate::read::issues::Kind;

/// The pictures of a ticket or of what came into the game, which of them is shown, and what was said of each; nothing, its file's name tells.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Large {
    pub all: Vec<PathBuf>,
    pub at: usize,
    pub words: Vec<String>,
}
impl Large {
    /// The `k`th of these files with the other pictures among them; none, if it is no picture.
    pub fn of(files: &[PathBuf], k: usize) -> Option<Large> {
        let is = |f: &&PathBuf| f.file_name().is_some_and(|n| Kind::of(&n.to_string_lossy()) == Kind::Picture);
        files.get(k).filter(is)?;
        Some(Large { at: files[..k].iter().filter(is).count(), all: files.iter().filter(is).cloned().collect(), words: Vec::new() })
    }
    /// The next one, or the one before: round and round.
    pub fn step(&mut self, on: bool) {
        let n = self.all.len().max(1);
        self.at = (self.at + if on { 1 } else { n - 1 }) % n;
    }
}

pub fn draw(ui: &mut Ui, r: Rect, large: &Large, shown: &mut Shown) {
    let Some(file) = large.all.get(large.at) else { return shown.large = None };
    let many = large.all.len() > 1;
    // (Over the whole of it, first: a click anywhere but on what lies on it closes it.)
    if ui.interact(r, ui.scope_id().with("large"), Sense::click()).clicked() {
        shown.large = None;
    }
    let p = ui.painter();
    let count = if many { format!("{} of {}", large.at + 1, large.all.len()) } else { String::new() };
    p.text(r.right_top(), Align2::RIGHT_TOP, count, look::strong(1.0), look::SECOND);
    let name = large.words.get(large.at).cloned().unwrap_or_else(|| file.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned()));
    say(p, r.min, laid(p, &name, look::strong(1.1), look::TEXT, r.width() - 10.0 * UNIT, 1));
    let place = Rect::from_min_max(r.min + vec2(3.2, 2.2) * UNIT, r.max - vec2(3.2, 0.0) * UNIT);
    let ppp = ui.ctx().pixels_per_point();
    let most = [(place.width() * ppp) as u32, (place.height() * ppp) as u32];
    shown.pictures.one_large(file, most);
    if let Some(t) = shown.pictures.of(file, most) {
        let size = t.resolution_vec2() / ppp;
        let corner = ((place.center() - size / 2.0).to_vec2() * ppp).round() / ppp;
        let at = Rect::from_min_size(corner.to_pos2(), size);
        p.image(t.id(), at, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), egui::Color32::WHITE);
        p.rect_stroke(at.expand(1.0 / ppp), 0.0, Stroke::new(1.0, look::faded(look::LINE, 0.6)), egui::StrokeKind::Outside);
    } else if shown.pictures.cannot(file, most) {
        p.text(place.center(), Align2::CENTER_CENTER, "This picture can't be read", look::read(1.1), look::SECOND);
    }
    if !many {
        return;
    }
    for (on, x) in [(false, r.left() + 1.3 * UNIT), (true, r.right() - 1.3 * UNIT)] {
        let side = Rect::from_center_size(pos2(x, place.center().y), vec2(2.6, 6.0) * UNIT);
        let seen = ui.interact(side, ui.scope_id().with(("large", on)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let (c, way) = (side.center(), if on { 0.45 } else { -0.45 } * UNIT);
        let pen = Stroke::new(2.0, if seen.hovered() { look::CYAN } else { look::SECOND });
        for y in [-1.1, 1.1] {
            ui.painter().line_segment([c + vec2(-way, y * UNIT), c + vec2(way, 0.0)], pen);
        }
        if seen.clicked()
            && let Some(l) = &mut shown.large
        {
            l.step(on);
        }
    }
}
