//! The layout (docs/ascended-editor-plan/02-the-program.md §7): our own window's frame (`ui::chrome`, from A3), the Windows menus by group in
//! its heading; the tabs docked under it (`dock.rs`, from A3: the View, and the others side by side, in rows or under tabs, dragged and
//! snapped); the status strip along the bottom. The tab in front is the last one clicked: its keys are its own, the Helpbook shows its page.
use egui::{Align2, Rect, pos2, vec2};
use ui::look;

use crate::dock::Dock;
use crate::tab::{Group, Host};
use crate::tabs::{Open, Which};

/// The strip's height; between the frame and what it holds, at its sides and its foot (past its cut corners), units.
const STRIP: f32 = 2.2;
const SIDES: f32 = 0.7;
/// The views' tabs' height over the view, units.
const VIEWS: f32 = 2.6;

pub struct Layout {
    /// The tab in front: the last one clicked.
    pub front: Which,
    pub dock: Dock,
    open: Vec<Open>,
    /// What each tab kept, read from the state file, given to it as it opens.
    kept: serde_json::Map<String, serde_json::Value>,
}

impl Layout {
    pub fn new(front: Which, kept: serde_json::Map<String, serde_json::Value>, dock: Option<&serde_json::Value>) -> Layout {
        let mut dock = Dock::new(dock);
        if front != Which::View {
            dock.show(front);
        }
        Layout { front, dock, open: Vec::new(), kept }
    }

    /// The whole window laid out over `ui`, in our own frame (`full`: it takes the whole screen); what the frame was asked for.
    pub fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>, full: bool) -> Option<ui::chrome::Asked> {
        ui::chrome::window(ui, ("ASCENDED EDITOR", full, SIDES), |ui, part| match part {
            ui::chrome::Part::Heading => self.menu(ui, host),
            ui::chrome::Part::Body => self.body(ui, host),
        })
    }

    /// The tabs docked, the strip under them.
    fn body(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        let all = ui.max_rect();
        let strip = Rect::from_min_max(pos2(all.left(), all.bottom() - STRIP * look::UNIT), all.max);
        let docked = Rect::from_min_max(all.min, pos2(all.right(), strip.top()));
        let titles: Vec<(Which, String)> = self.open.iter().map(|o| (o.which(), o.unsaved())).filter(|t| t.1 > 0).map(|(w, n)| (w, format!("{} ({n})", w.name()))).collect();
        // (A view not laid out this frame, its tab behind another's or shut, is neither beaten nor drawn.)
        for v in host.views.each() {
            v.rect = None;
        }
        let Layout { front, dock, open, kept } = self;
        host.front = *front;
        let mut pressed = None;
        let (shut, clicked) = child(ui, docked, "dock", |ui| {
            dock.ui(ui, &titles, |ui, which| {
                host.keyed = which == *front;
                pane(ui, which, (open, kept), host);
                if ui.rect_contains_pointer(ui.max_rect()) && ui.input(|i| i.pointer.any_pressed()) {
                    pressed = Some(which);
                }
            })
        });
        if let Some(w) = clicked.or(pressed).filter(|w| *w != Which::Helpbook) {
            *front = w;
        }
        for w in shut {
            self.shut(w, host);
        }
        crate::strip::ui(ui, strip, host.views.seen());
    }

    /// A tab shut: what it keeps kept, all it made let go of; the Tree viewer's own view with it.
    fn shut(&mut self, which: Which, host: &mut Host<'_>) {
        if let Some(k) = self.open.iter().position(|o| o.which() == which) {
            let o = self.open.swap_remove(k);
            if let Some(kept) = o.kept() {
                self.kept.insert(which.name().to_string(), kept);
            }
        }
        if which == Which::Trees {
            (host.views.trees, host.views.wanted, host.views.shown) = (None, false, crate::views::Shown::World);
        }
        if self.front == which {
            self.front = Which::View;
        }
    }

    /// The Windows menus, one by group, each a dropdown of its tabs; a group with no tab yet is not listed. The View is always there.
    fn menu(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        ui.horizontal_centered(|ui| {
            ui.label(egui::RichText::new("WINDOWS").font(look::titled(0.62)).color(look::HEADING));
            for g in Group::ALL {
                let tabs: Vec<Which> = Which::ALL.iter().copied().filter(|w| *w != Which::View && w.group() == g).collect();
                if tabs.is_empty() {
                    continue;
                }
                ui.menu_button(egui::RichText::new(g.name()).font(look::strong(0.9)).color(look::TEXT), |ui| {
                    for w in tabs {
                        let r = ui.selectable_label(self.dock.has(w), egui::RichText::new(w.name()).font(look::read(0.95)));
                        if r.hovered() {
                            look::tell(ui, w.name(), w.help().about);
                        }
                        if r.clicked() {
                            self.dock.show(w);
                            if w != Which::Helpbook {
                                self.front = w;
                            }
                            // (The Tree viewer's own view comes with it.)
                            if w == Which::Trees {
                                host.views.want_trees();
                            }
                            ui.close();
                        }
                    }
                });
            }
        });
    }

    /// What each open tab keeps, with what was kept of those not opened this time, for the state file.
    pub fn kept(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut all = self.kept.clone();
        for o in &self.open {
            if let Some(k) = o.kept() {
                all.insert(o.which().name().to_string(), k);
            }
        }
        all
    }

    /// A file dropped on the editor: offered to the tab in front, then to the others open.
    pub fn dropped(&mut self, file: &std::path::Path) -> bool {
        let front = self.front;
        self.open.sort_by_key(|o| o.which() != front);
        self.open.iter_mut().any(|o| o.dropped(file))
    }

    /// The card was lost: every tab made again from what it keeps.
    pub fn again(&mut self) {
        self.kept = self.kept();
        self.open.clear();
    }
}

/// A tab's body over `ui`'s rectangle, opened if it is not: the View under its views' tabs (once there are two); the others on the glass, in
/// a column that scrolls.
fn pane(ui: &mut egui::Ui, which: Which, (open, kept): (&mut Vec<Open>, &serde_json::Map<String, serde_json::Value>), host: &mut Host<'_>) {
    let k = match open.iter().position(|o| o.which() == which) {
        Some(k) => k,
        None => {
            open.push(which.open(host, kept.get(which.name())));
            open.len() - 1
        }
    };
    let r = ui.max_rect();
    let u = look::UNIT;
    if which == Which::View {
        let mut seen = r;
        if host.views.choices().count() > 1 {
            let bar = Rect::from_min_max(r.min, pos2(r.right(), r.top() + VIEWS * u));
            child(ui, bar.shrink2(vec2(0.6 * u, 0.3 * u)), "views", |ui| views_tabs(ui, host));
            seen.min.y = bar.bottom();
        }
        child(ui, seen, "view", |ui| open[k].ui(ui, host));
        return;
    }
    ui.painter().rect_filled(r, 0.0, look::GLASS[0]);
    child(ui, r.shrink(0.8 * u), which.name(), |ui| {
        egui::ScrollArea::vertical().id_salt(which.name()).show(ui, |ui| open[k].ui(ui, host));
    });
}

/// The views' tabs, side by side: the one shown lit.
fn views_tabs(ui: &mut egui::Ui, host: &mut Host<'_>) {
    ui.horizontal(|ui| {
        for s in host.views.choices().collect::<Vec<_>>() {
            if look::button(ui, s.name(), true, host.views.shown == s).clicked() {
                host.views.shown = s;
            }
        }
    });
}

/// A child `ui` over `r`, clipped to it.
fn child<R>(ui: &mut egui::Ui, r: Rect, id: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let mut c = ui.new_child(egui::UiBuilder::new().max_rect(r).id_salt(id));
    c.set_clip_rect(r.intersect(ui.clip_rect()));
    add(&mut c)
}

/// Text laid at `at` in a rectangle's left middle.
pub fn left_text(p: &egui::Painter, r: Rect, text: &str, font: egui::FontId, colour: egui::Color32) {
    p.text(pos2(r.left(), r.center().y), Align2::LEFT_CENTER, text, font, colour);
}
