//! The layout (docs/ascended-editor-plan/02-the-program.md §7): our own window's frame (`ui::chrome`, from A3), the Windows menus by group in
//! its heading; the tabs docked under it (`dock.rs`, from A3: the View, and the others side by side, in rows or under tabs, dragged and
//! snapped); the status strip along the bottom. The tab in front is the last one clicked: its keys are its own, the Helpbook shows its page.
use egui::{Align2, Rect, pos2, vec2};
use ui::look;

use crate::brought::Stands;
use crate::dock::Dock;
use crate::sounds::aside::Where;
use crate::tab::{Group, Host, Over};
use crate::tabs::{Open, Which};
use crate::views::{Shown, Views};

/// The strip's height; between the frame and what it holds, at its sides and its foot (past its cut corners), units.
const STRIP: f32 = 2.2;
const SIDES: f32 = 0.7;
/// The views' tabs' height over the view, units.
const VIEWS: f32 = 2.6;
/// How far in from a window's corner the pointer holds a tab let go past the edge: on its heading, points.
const HELD: egui::Vec2 = vec2(6.0 * look::UNIT, 2.0 * look::UNIT);

/// A tab taken out into a window of its own (A3, step 4): which, where its window was and how big, pixels (none: where Windows puts it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Out {
    pub which: Which,
    pub at: Option<[i32; 2]>,
    pub size: [u32; 2],
}

impl Out {
    /// Its window's size at first, pixels.
    pub const SIZE: [u32; 2] = [720, 880];
    /// egui's viewport for its window: the same for the same tab, run after run.
    pub fn viewport(&self) -> egui::ViewportId {
        Out::viewport_of(self.which)
    }
    pub fn viewport_of(which: Which) -> egui::ViewportId {
        egui::ViewportId::from_hash_of(("ascended-out", which.name()))
    }
    pub fn written(&self) -> serde_json::Value {
        serde_json::json!({ "tab": self.which.name(), "at": self.at, "size": self.size })
    }
    /// None: not one written so, or the View (it stays in the editor's window).
    pub fn read(v: &serde_json::Value) -> Option<Out> {
        let which = Which::named(v.get("tab")?.as_str()?).filter(|w| *w != Which::View)?;
        let pair = |key: &str| -> Option<[i64; 2]> { Some([v.get(key)?.get(0)?.as_i64()?, v.get(key)?.get(1)?.as_i64()?]) };
        let at = pair("at").map(|[x, y]| [x as i32, y as i32]);
        let size = pair("size").map_or(Out::SIZE, |[w, h]| [w.clamp(200, 8000) as u32, h.clamp(200, 8000) as u32]);
        Some(Out { which, at, size })
    }
}

pub struct Layout {
    /// The tab in front: the last one clicked.
    pub front: Which,
    pub dock: Dock,
    /// The tabs taken out, each in a window of its own; one asked to be brought before the others (from the Windows menus).
    pub out: Vec<Out>,
    pub raise: Option<Which>,
    open: Vec<Open>,
    /// What each tab kept, read from the state file, given to it as it opens.
    kept: serde_json::Map<String, serde_json::Value>,
    /// How many tabs were made, from the start: one moved keeps what it holds, never made again.
    pub made: u32,
    /// The editor's settings (its Settings menu).
    pub settings: crate::settings::Settings,
    /// The session that opened this copy, and what for (`whose.rs`); none: the owner's own.
    pub whose: Option<[String; 2]>,
    /// Where the editor's windows stand, told by the host before each pass.
    pub stands: Stands,
    /// The tab out held by its handle over the editor's window, and where, points of it (`brought`).
    pub brought: Option<(Which, egui::Pos2)>,
}

impl Layout {
    pub fn new(front: Which, kept: serde_json::Map<String, serde_json::Value>, (dock, out): (Option<&serde_json::Value>, &[Out])) -> Layout {
        let mut dock = Dock::new(dock);
        let mut outs: Vec<Out> = Vec::new();
        for o in out.iter().filter(|o| o.which != Which::View) {
            if outs.iter().all(|k| k.which != o.which) {
                dock.remove(o.which);
                outs.push(*o);
            }
        }
        if front != Which::View && outs.iter().all(|o| o.which != front) {
            dock.show(front);
        }
        Layout { front, dock, out: outs, raise: None, open: Vec::new(), kept, made: 0, settings: Default::default(), whose: None, stands: Default::default(), brought: None }
    }

    /// With these settings (as kept).
    pub fn set(self, settings: crate::settings::Settings) -> Layout {
        Layout { settings, ..self }
    }

    /// A copy opened by this session.
    pub fn run_by(self, whose: Option<[String; 2]>) -> Layout {
        Layout { whose, ..self }
    }

    /// A tab taken out of the dock into a window of its own (all but the View): what it holds goes with it.
    pub fn take_out(&mut self, which: Which) {
        self.take_out_at(which, None);
    }
    /// The same, its window's heading under the place it was let go at, points of the editor's window (none: where Windows puts it).
    pub fn take_out_at(&mut self, which: Which, at: Option<egui::Pos2>) {
        if which == Which::View || self.out.iter().any(|o| o.which == which) {
            return;
        }
        self.dock.remove(which);
        // (The Sound Map wide enough for its levels beside it.)
        let at = at.map(|p| self.stands.main.on_screen(p - HELD).map(|v| v.round() as i32));
        self.out.push(Out { which, at, size: if which == Which::SoundMap { [1100, 820] } else { Out::SIZE } });
    }
    /// A window out shut: its tab back in the dock, as it was.
    pub fn put_back(&mut self, which: Which) {
        if let Some(k) = self.out.iter().position(|o| o.which == which) {
            self.out.remove(k);
            self.brought = None;
            self.dock.show(which);
        }
    }

    /// A window out's own pass, over `ui`, in our frame (`full`: it takes the whole screen); what its frame was asked for.
    pub fn ui_out<'h, 'a: 'h>(&mut self, ui: &mut egui::Ui, over: impl Into<Over<'h, 'a>>, which: Which, full: bool) -> Option<ui::chrome::Asked> {
        let mut over = over.into();
        over.told(self.front, true);
        let Layout { front, open, kept, made, whose, .. } = self;
        let mut handle = None;
        let asked = ui::chrome::window(ui, (&which.name().to_uppercase(), full, SIDES), |ui, part| {
            if part == ui::chrome::Part::Heading {
                let (mark, rest) = crate::brought::placed(ui.max_rect());
                handle = Some(crate::brought::handle(ui, mark));
                whose.iter().for_each(|w| crate::whose::ui(ui, rest, w));
            } else {
                pane(ui, which, (open, kept, made), &mut over);
                if which != Which::Helpbook && ui.input(|i| i.pointer.any_pressed()) && ui.rect_contains_pointer(ui.max_rect()) {
                    *front = which;
                }
            }
        });
        handle.iter().for_each(|h| self.handled(which, h));
        asked
    }

    /// The whole window laid out over `ui`, in our own frame (`full`: it takes the whole screen); what the frame was asked for.
    pub fn ui<'h, 'a: 'h>(&mut self, ui: &mut egui::Ui, over: impl Into<Over<'h, 'a>>, full: bool) -> Option<ui::chrome::Asked> {
        let mut over = over.into();
        // (Each window out declared to egui in this pass, or it forgets it: their passes are run by the host, one after another.)
        for o in &self.out {
            ui.ctx().show_viewport_deferred(o.viewport(), egui::ViewportBuilder::default().with_title(o.which.name()), |_, _| {});
        }
        ui::chrome::window(ui, ("ASCENDED EDITOR", full, SIDES), |ui, part| match part {
            ui::chrome::Part::Heading => self.menu(ui, over.views()),
            ui::chrome::Part::Body => self.body(ui, &mut over),
        })
    }

    /// The tabs docked, the strip under them.
    fn body(&mut self, ui: &mut egui::Ui, over: &mut Over<'_, '_>) {
        let all = ui.max_rect();
        let strip = Rect::from_min_max(pos2(all.left(), all.bottom() - STRIP * look::UNIT), all.max);
        let docked = Rect::from_min_max(all.min, pos2(all.right(), strip.top()));
        let titles: Vec<(Which, String)> = self.open.iter().map(|o| (o.which(), o.unsaved())).filter(|t| t.1 > 0).map(|(w, n)| (w, format!("{} ({n})", w.name()))).collect();
        // (A view not laid out this frame, its tab behind another's or shut, is neither beaten nor drawn.)
        for v in over.views().into_iter().flat_map(Views::each) {
            v.rect = None;
        }
        // (Nor is the Sound Map heard, but in its window.)
        let windowed = self.out.iter().any(|o| o.which == Which::SoundMap);
        if let Some(s) = over.views().and_then(|vs| vs.sounds.as_mut()) {
            s.laid = windowed;
        }
        let Layout { front, dock, open, kept, made, .. } = self;
        let mut pressed = None;
        let done = child(ui, docked, "dock", |ui| {
            dock.ui(ui, &titles, |ui, which| {
                over.told(*front, which == *front);
                pane(ui, which, (open, kept, made), over);
                if ui.rect_contains_pointer(ui.max_rect()) && ui.input(|i| i.pointer.any_pressed()) {
                    pressed = Some(which);
                }
            })
        });
        if let Some(w) = done.clicked.or(pressed).filter(|w| *w != Which::Helpbook) {
            *front = w;
        }
        for w in done.shut {
            self.shut(w, over.views());
        }
        if let Some((w, at)) = done.taken {
            self.take_out_at(w, at);
        }
        // (One out held over the dock by its handle: where it would land.)
        self.brought.and_then(|(_, at)| self.dock.target(at)).iter().for_each(|t| t.shown(ui.painter()));
        match over.views().and_then(|vs| vs.sounds.as_mut()).and_then(|s| s.wants.take()) {
            Some(Where::Window) => self.take_out(Which::SoundMap),
            Some(Where::Beside) => {
                self.put_back(Which::SoundMap);
                self.dock.show(Which::SoundMap);
            }
            None => {}
        }
        crate::strip::ui(ui, strip, over.views().map(|vs| vs.seen()));
    }

    /// A tab shut: what it keeps kept, all it made let go of; a viewer's own view with it.
    fn shut(&mut self, which: Which, views: Option<&mut Views>) {
        if let Some(k) = self.open.iter().position(|o| o.which() == which) {
            let o = self.open.swap_remove(k);
            if let Some(kept) = o.kept() {
                self.kept.insert(which.name().to_string(), kept);
                // (Under its name alone from now on: not again under one it had before.)
                which.was().iter().for_each(|w| _ = self.kept.remove(*w));
            }
        }
        match (which, views) {
            (Which::Nature, Some(vs)) => vs.shut(Shown::Nature),
            (Which::Models, Some(vs)) => vs.shut(Shown::Models),
            (Which::Ships, Some(vs)) => vs.shut(Shown::Ship),
            (Which::Textures, Some(vs)) => (vs.textures, vs.shown) = (None, Shown::World),
            (Which::Wormhole, Some(vs)) => (vs.wormhole, vs.shown) = (None, Shown::World),
            (Which::Sounds, Some(vs)) => vs.sounds_shut(false, self.open.iter().any(|o| o.which() == Which::SoundMap)),
            (Which::SoundMap, Some(vs)) => vs.sounds_shut(true, self.open.iter().any(|o| o.which() == Which::Sounds)),
            _ => {}
        }
        if self.front == which {
            self.front = Which::View;
        }
    }

    /// The Windows menus, one by group, each a dropdown of its tabs; a group with no tab yet is not listed. The View is always there.
    fn menu(&mut self, ui: &mut egui::Ui, mut views: Option<&mut Views>) {
        let row = ui.max_rect();
        let menus = ui.horizontal_centered(|ui| {
            ui.label(egui::RichText::new("WINDOWS").font(look::titled(0.62)).color(look::HEADING));
            for g in Group::ALL {
                let tabs: Vec<Which> = Which::ALL.iter().copied().filter(|w| *w != Which::View && w.group() == g).collect();
                if tabs.is_empty() {
                    continue;
                }
                crate::settings::menu(ui, g.name(), |ui| {
                    for w in tabs {
                        let out = self.out.iter().any(|o| o.which == w);
                        let r = ui.selectable_label(self.dock.has(w) || out, egui::RichText::new(w.name()).font(look::read(0.95)));
                        if r.hovered() {
                            look::tell(ui, w.name(), w.help().about);
                        }
                        if r.clicked() {
                            // (One out: its window brought before the others.)
                            if out {
                                self.raise = Some(w);
                            } else {
                                self.dock.show(w);
                            }
                            if w != Which::Helpbook {
                                self.front = w;
                            }
                            // (The Nature Viewer's own view comes with it.)
                            match (w, &mut views) {
                                (Which::Nature, Some(vs)) => vs.want_trees(),
                                (Which::Models, Some(vs)) => vs.want_models(),
                                (Which::Ships, Some(vs)) => vs.want_ship(),
                                (Which::Textures, Some(vs)) => _ = vs.want_textures(),
                                (Which::Sounds, Some(vs)) => _ = vs.want_sounds(),
                                (Which::Wormhole, Some(vs)) => _ = vs.want_wormhole(),
                                _ => {}
                            }
                            ui.close();
                        }
                    }
                });
            }
            drop(self.settings.weather_menu(ui));
            self.settings.menu(ui);
            ui.min_rect().right()
        });
        let past = Rect::from_min_max(pos2(menus.inner + 1.5 * look::UNIT, row.top()), row.max);
        self.whose.iter().for_each(|w| crate::whose::ui(ui, past, w));
    }

    /// What each open tab keeps, with what was kept of those not opened this time, for the state file.
    pub fn kept(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut all = self.kept.clone();
        for o in &self.open {
            if let Some(k) = o.kept() {
                all.insert(o.which().name().to_string(), k);
                o.which().was().iter().for_each(|w| _ = all.remove(*w));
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
/// a column that scrolls. Before there is a world, one that needs it says so.
fn pane(ui: &mut egui::Ui, which: Which, (open, kept, made): (&mut Vec<Open>, &serde_json::Map<String, serde_json::Value>, &mut u32), over: &mut Over<'_, '_>) {
    let mut at = open.iter().position(|o| o.which() == which);
    if at.is_none() {
        // (Kept under its name, or under one it had before: `Tab::WAS`.)
        let had = std::iter::once(which.name()).chain(which.was().iter().copied()).find_map(|n| kept.get(n));
        let new = match over {
            Over::World(host) => Some(which.open(host, had)),
            Over::Coming(bare) => which.bare(bare),
        };
        if let Some(o) = new {
            *made += 1;
            open.push(o);
            at = Some(open.len() - 1);
        }
    }
    let r = ui.max_rect();
    let u = look::UNIT;
    let mut laid = |ui: &mut egui::Ui, over: &mut Over<'_, '_>| match (at, over) {
        (Some(k), Over::World(host)) => open[k].ui(ui, host),
        (Some(k), Over::Coming(bare)) => open[k].ui_bare(ui, bare),
        (None, _) => {}
    };
    if which == Which::View {
        let mut seen = r;
        if let Over::World(host) = over
            && host.views.choices().count() > 1
        {
            let bar = Rect::from_min_max(r.min, pos2(r.right(), r.top() + VIEWS * u));
            child(ui, bar.shrink2(vec2(0.6 * u, 0.3 * u)), "views", |ui| views_tabs(ui, host));
            seen.min.y = bar.bottom();
        }
        child(ui, seen, "view", |ui| laid(ui, over));
        return;
    }
    // (The Sound Map takes all of its place, as a view does.)
    if which == Which::SoundMap && at.is_some() {
        return child(ui, r, "the sound", |ui| laid(ui, over));
    }
    ui.painter().rect_filled(r, 0.0, look::GLASS[0]);
    if at.is_none() {
        ui.painter_at(r).text(r.center(), Align2::CENTER_CENTER, "WAITING FOR THE WORLD…", look::titled(0.7), look::SECOND);
        return;
    }
    child(ui, r.shrink(0.8 * u), which.name(), |ui| {
        look::list(ui, egui::ScrollArea::vertical().id_salt(which.name()), |ui| laid(ui, over));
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
