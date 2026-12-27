//! A picture of the resources seen large, over their tiles (the owner, of the overview, 2026-12-24: a picture opens in the program, not in
//! another): the one before, the one after, chosen, its video opened at its frame, or itself in Windows' viewer; the tags at the left are its own
//! meanwhile. Read by the tiles' two threads at the size of its place, the next and the one before read ahead as the budget allows; its tile
//! shown till it comes.
use std::collections::HashMap;

use egui::{Align2, Color32, Key, Rect, TextureHandle, Ui, UiBuilder, pos2, vec2};
use ui::look::{self, UNIT};

use crate::gallery::{Gallery, whence};
use crate::icons::{Icon, icon};
use crate::resources::{Of, Shelf};

/// The bar under the picture: its words over its buttons under this width, points.
const ONE_LINE: f32 = 58.0 * UNIT;

pub enum Asked {
    /// Its video, at its frame.
    Video(Of),
    /// The picture in Windows' own viewer.
    Open(String),
}

pub struct Large {
    pub file: String,
    /// Its place among those shown, as last seen: where one goes on from if it is shown no more.
    at: usize,
    size: [u32; 2],
    /// The pictures read; none, it can't be.
    pictures: HashMap<String, Option<TextureHandle>>,
}

impl Large {
    pub fn new(file: String, at: usize) -> Large {
        Large { file, at, size: [0, 0], pictures: HashMap::new() }
    }

    pub fn take(&mut self, file: String, size: [u32; 2], picture: Option<TextureHandle>) {
        if size == self.size {
            self.pictures.insert(file, picture);
        }
    }

    /// Its pictures on the card, and the pixels of each.
    pub fn count(&self) -> (usize, u64) {
        (self.pictures.values().flatten().count(), u64::from(self.size[0]) * u64::from(self.size[1]))
    }

    /// The picture so many places on, or back, among those shown.
    fn step(&mut self, shown: &[String], by: isize) {
        let now = shown.iter().position(|f| *f == self.file).unwrap_or(self.at);
        if let Some((to, f)) = now.checked_add_signed(by).and_then(|to| Some((to, shown.get(to)?))) {
            (self.at, self.file) = (to, f.clone());
        }
    }
}

/// The picture of `g` seen large, in `r`; its pictures under `budget` pixels. `keyed`: its keys are read.
pub fn large(ui: &mut Ui, r: Rect, g: &mut Gallery, shelf: &Shelf, budget: u64, keyed: bool) -> Option<Asked> {
    g.sift(shelf);
    let mut l = g.large.take()?;
    let of = shelf.of(&l.file).and_then(|k| k.of.clone());
    let (mut asked, mut shut, mut clicked) = (None, false, None);
    if keyed {
        for key in ui.input(|i| {
            i.events
                .iter()
                .filter_map(|e| {
                    if let egui::Event::Key { key, pressed: true, modifiers, .. } = e
                        && !modifiers.ctrl
                    {
                        Some(*key)
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
        }) {
            match key {
                Key::ArrowRight | Key::ArrowDown => l.step(g.files_shown(), 1),
                Key::ArrowLeft | Key::ArrowUp => l.step(g.files_shown(), -1),
                Key::K => toggle(g, &l.file),
                Key::V => asked = of.clone().map(Asked::Video),
                Key::Escape => shut = true,
                _ => {}
            }
        }
    }
    let one_line = r.width() >= ONE_LINE;
    let bar_h = if one_line { 3.0 * UNIT } else { 7.0 * UNIT };
    let room = Rect::from_min_max(r.min, pos2(r.right(), (r.bottom() - bar_h).max(r.top() + UNIT)));
    shut |= picture(ui, room, &mut l, g, budget);
    let bar = Rect::from_min_max(pos2(r.left(), room.bottom()), r.max).shrink2(vec2(UNIT, 0.4 * UNIT));
    ui.scope_builder(UiBuilder::new().max_rect(bar), |ui| {
        ui.spacing_mut().item_spacing = vec2(0.4 * UNIT, 0.3 * UNIT);
        let video = of.is_some();
        if one_line {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                clicked = buttons(ui, &mut l, g, video, true);
                ui.add_space(UNIT);
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| said(ui, &l, g, shelf));
            });
        } else {
            ui.horizontal_wrapped(|ui| clicked = buttons(ui, &mut l, g, video, false));
            ui.horizontal_wrapped(|ui| said(ui, &l, g, shelf));
        }
    });
    match clicked {
        Some(Icon::Film) => asked = of.map(Asked::Video),
        Some(Icon::Elsewhere) => asked = Some(Asked::Open(l.file.clone())),
        Some(_) => shut = true,
        None => {}
    }
    g.large = Some(l);
    if shut {
        g.shut();
    }
    asked
}

/// The picture itself, fitted in `room`; whether it was clicked, to go back.
fn picture(ui: &Ui, room: Rect, l: &mut Large, g: &mut Gallery, budget: u64) -> bool {
    let ppp = ui.ctx().pixels_per_point();
    // (By 64 pixels, so a window sized doesn't have each read again at each pixel.)
    let size = [room.width(), room.height()].map(|s| ((((s * ppp) / 64.0).floor() * 64.0) as u32).clamp(64, 3840));
    if size != l.size {
        (l.size, l.pictures) = (size, HashMap::new());
    }
    let near = usize::try_from(budget / (u64::from(size[0]) * u64::from(size[1]))).unwrap_or(1).clamp(1, 3);
    let shown = g.files_shown();
    let at = shown.iter().position(|f| *f == l.file);
    let around = at.into_iter().flat_map(|i| [Some(i + 1), i.checked_sub(1)]).flatten().filter_map(|i| shown.get(i).cloned());
    let wanted: Vec<String> = std::iter::once(l.file.clone()).chain(around).take(near).collect();
    l.pictures.retain(|f, _| wanted.contains(f));
    g.want(wanted.iter().filter(|f| !l.pictures.contains_key(*f)).map(|f| (f.clone(), size)).collect());
    let p = ui.painter();
    p.rect_filled(room, 0.0, Color32::BLACK);
    let all = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    let boxed = Rect::from_center_size(room.center(), vec2(size[0] as f32, size[1] as f32) / ppp);
    match (l.pictures.get(&l.file), g.tile_of(&l.file)) {
        (Some(Some(t)), _) => {
            p.image(t.id(), boxed, all, Color32::WHITE);
        }
        (Some(None), _) => {
            p.text(room.center(), Align2::CENTER_CENTER, "This picture can't be read", look::read(1.0), look::SECOND);
        }
        (None, Some(t)) => {
            let [w, h] = crate::gallery::THUMB.map(|s| s as f32);
            let by = (boxed.width() / w).min(boxed.height() / h);
            p.image(t, Rect::from_center_size(room.center(), vec2(w, h) * by), all, Color32::from_gray(150));
        }
        (None, None) => {}
    }
    ui.interact(room, ui.scope_id().with("large picture"), egui::Sense::click()).clicked()
}

/// Where it is from, its place among those shown, its note.
fn said(ui: &mut Ui, l: &Large, g: &Gallery, shelf: &Shelf) {
    ui.spacing_mut().item_spacing.x = 1.2 * UNIT;
    let kept = shelf.of(&l.file);
    let shown = g.files_shown();
    if let Some(i) = shown.iter().position(|f| *f == l.file) {
        ui.label(egui::RichText::new(format!("{} of {}", i + 1, shown.len())).font(look::read(1.0)).color(look::SECOND));
    }
    let from = whence(&l.file, kept.and_then(|k| k.of.as_ref()));
    ui.add(egui::Label::new(egui::RichText::new(from).font(look::strong(1.1)).color(look::WHITE)).truncate());
    if let Some(note) = kept.map(|k| k.note.as_str()).filter(|n| !n.is_empty()) {
        ui.add(egui::Label::new(egui::RichText::new(note).font(look::read(1.0)).color(look::LIME)).truncate());
    }
}

/// The bar's buttons, from the right or from the left; which was clicked, but a step and a choice, done at once.
fn buttons(ui: &mut Ui, l: &mut Large, g: &mut Gallery, video: bool, from_right: bool) -> Option<Icon> {
    let is = g.chosen.contains(&l.file);
    let mut order = [0, 1, 2, 3, 4, 5];
    if from_right {
        order.reverse();
    }
    let mut asked = None;
    for b in order {
        match b {
            0 if icon(ui, Icon::Before, "The one before", true).clicked() => l.step(g.files_shown(), -1),
            1 if icon(ui, Icon::After, "The next one", true).clicked() => l.step(g.files_shown(), 1),
            2 if look::button(ui, if is { "Chosen" } else { "Choose" }, true, is).clicked() => toggle(g, &l.file),
            3 if video && icon(ui, Icon::Film, "Its video, at this frame", true).clicked() => asked = Some(Icon::Film),
            4 if icon(ui, Icon::Elsewhere, "Open in Windows' viewer", true).clicked() => asked = Some(Icon::Elsewhere),
            5 if icon(ui, Icon::Tiles, "Back to the tiles", true).clicked() => asked = Some(Icon::Tiles),
            _ => {}
        }
    }
    asked
}

fn toggle(g: &mut Gallery, file: &str) {
    if !g.chosen.remove(file) {
        g.chosen.insert(file.to_string());
    }
}
