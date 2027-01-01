//! The encyclopedia's two lists: its volumes, down the left; beside them, the entries of the one that is open, all of them from A to Z, or what is searched for.
use egui::{RichText, ScrollArea, Sense, Ui, vec2};

use super::all::Lore;
use super::drawn::{self, Row};
use super::{Side, State};
use crate::look::{self, CYAN, SECOND, UNIT, WHITE};

/// The volumes, the episodes' after the subjects'. Gives the one pressed.
pub fn volumes(ui: &mut Ui, l: &Lore, now: Option<Side>) -> Option<Side> {
    let mut to = None;
    ui.spacing_mut().item_spacing.y = 0.0;
    let mut row = |ui: &mut Ui, side: Side, key: &str, name: &str, n: usize| {
        let many = if n > 0 { n.to_string() } else { String::new() };
        let r = Row { icon: Some(key), name, beside: &many, on: now == Some(side), under: None }.show(ui, l);
        let holds = if let Side::Volume(v) = side { l.volumes[v].holds.as_str() } else { "" };
        let r = if holds.is_empty() { r } else { r.on_hover_text(holds) };
        if r.clicked() {
            to = Some(side);
        }
    };
    let episodes = |v: &super::all::Volume| v.key.starts_with("episodes");
    look::list(ui, ScrollArea::vertical().id_salt("volumes").auto_shrink([false, false]), |ui| {
        if !l.times.is_empty() {
            row(ui, Side::Times, "time", "Timeline", l.times.len());
        }
        if !l.links.is_empty() {
            row(ui, Side::Net, "net", "Net map", 0);
        }
        row(ui, Side::All, "all", "Everything, A to Z", (0..l.entries.len()).filter(|i| !l.is_episode(*i)).count());
        for (heading, told) in [("By subject", false), ("Every episode", true)] {
            let of: Vec<(usize, usize)> =
                (0..l.volumes.len()).filter(|v| episodes(&l.volumes[*v]) == told).map(|v| (v, l.entries.iter().filter(|e| e.volume == v).count())).filter(|v| v.1 > 0).collect();
            if of.is_empty() {
                continue;
            }
            ui.add_space(0.5 * UNIT);
            look::heading(ui, heading);
            ui.add_space(0.2 * UNIT);
            for (v, n) in of {
                row(ui, Side::Volume(v), drawn::key(&l.volumes[v].key), &l.volumes[v].name, n);
            }
        }
    });
    to
}

/// A name as it is put in order, its "The" left out.
fn ordered(name: &str) -> String {
    super::find::bare(name.strip_prefix("The ").unwrap_or(name))
}
/// The entries a side holds, as they are listed.
pub fn of(l: &Lore, side: Side) -> Vec<usize> {
    let mut all: Vec<usize> = match side {
        Side::Volume(v) => (0..l.entries.len()).filter(|i| l.entries[*i].volume == v).collect(),
        Side::All => (0..l.entries.len()).filter(|i| !l.is_episode(*i)).collect(),
        Side::Times | Side::Net => Vec::new(),
    };
    match side {
        Side::All => all.sort_by_cached_key(|i| ordered(&l.entries[*i].name)),
        _ => all.sort_by_key(|i| l.entries[*i].section),
    }
    all
}

/// How many of what is found are listed.
pub const MOST: usize = 200;
/// The list beside the volumes. Gives the entry pressed.
pub fn entries(ui: &mut Ui, l: &Lore, s: &State, slide: f32) -> Option<usize> {
    let mut to = None;
    let searched = !s.query.trim().is_empty();
    let read = s.at.read;
    ui.spacing_mut().item_spacing.y = 0.0;
    ui.multiply_opacity(slide.max(0.2));
    let mut jump = None;
    if searched {
        let n = s.listed.len();
        let said = match n {
            0 => "Nothing by these words".into(),
            _ if n > MOST => format!("{n} found, the first {MOST} here"),
            _ => format!("{n} found"),
        };
        ui.label(RichText::new(said).font(look::read(0.95)).color(SECOND));
        ui.add_space(0.4 * UNIT);
    } else if s.at.side == Side::All {
        jump = letters(ui, l, &s.listed);
    } else if let Side::Volume(v) = s.at.side {
        ui.label(RichText::new(&l.volumes[v].holds).font(look::read(0.95)).color(SECOND));
        ui.add_space(0.4 * UNIT);
    }
    let salt = if searched { format!("found {}", s.query) } else { format!("{:?}", s.at.side) };
    look::list(ui, ScrollArea::vertical().id_salt(salt).auto_shrink([false, false]), |ui| {
        let mut under = String::new();
        for (k, &i) in s.listed.iter().enumerate().take(if searched { MOST } else { usize::MAX }) {
            let e = &l.entries[i];
            let heading = match s.at.side {
                _ if searched => String::new(),
                Side::All => initial(&e.name),
                _ => l.volumes[e.volume].sections.get(e.section).cloned().unwrap_or_default(),
            };
            if heading != under {
                ui.add_space(0.6 * UNIT);
                let top = ui.cursor().top();
                look::heading(ui, &heading);
                if jump.as_ref() == Some(&heading) {
                    drawn::to_top(ui, egui::Rect::from_min_size(egui::pos2(ui.min_rect().left(), top), vec2(1.0, ui.clip_rect().height())));
                }
                ui.add_space(0.2 * UNIT);
                under = heading;
            }
            let beside = if let Some(m) = e.marks.first() {
                m
            } else if e.kind == "world" && !searched {
                ""
            } else {
                &e.kind
            };
            let place = s.places.get(k).cloned().flatten();
            let r = Row { icon: searched.then(|| drawn::icon_of(l, i)), name: &e.name, beside, on: read == Some(i), under: place }.show(ui, l);
            if read == Some(i) && s.fresh {
                r.scroll_to_me(None);
            }
            if r.clicked() {
                to = Some(i);
            }
        }
    });
    to
}
fn initial(name: &str) -> String {
    let c = ordered(name).chars().next().unwrap_or(' ');
    if c.is_ascii_digit() { "0\u{2013}9".into() } else { c.to_uppercase().collect() }
}
/// The letters there are names by, each leading down the list to its own.
fn letters(ui: &mut Ui, l: &Lore, listed: &[usize]) -> Option<String> {
    let mut all: Vec<String> = listed.iter().map(|i| initial(&l.entries[*i].name)).collect();
    all.dedup();
    let mut to = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        for c in all {
            let g = ui.painter().layout_no_wrap(c.clone(), look::strong(0.95), CYAN);
            let (r, response) = ui.allocate_exact_size(vec2(g.size().x.max(0.6 * UNIT) + 0.7 * UNIT, 1.6 * UNIT), Sense::click());
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &c));
            let lit = response.hovered() || response.has_focus();
            if lit {
                ui.painter().rect_filled(r, 0.0, look::DEEP);
            }
            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, &c, look::strong(0.95), if lit { WHITE } else { CYAN });
            if response.clicked() {
                to = Some(c);
            }
        }
    });
    ui.add_space(0.3 * UNIT);
    to
}
