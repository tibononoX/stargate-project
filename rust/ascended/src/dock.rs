//! The tabs docked (phase A3; docs/ascended-editor-plan/02-the-program.md §7): side by side, in rows or a grid, or together under tabs; a tab
//! dragged shows where it lands, a cyan target, and snaps there; the edges between are dragged. The only file that names the docking library
//! (egui_tiles 0.19), its few calls through its `Behavior`, drawn in the gate room's look. The arrangement is kept in our own words (`Kept`).
use egui::{Color32, Id, Pos2, Rect, Stroke, Ui, Visuals};
use egui_tiles::{Behavior, Container, Grid, Linear, LinearDir, SimplificationOptions, TabState, Tile, TileId, Tiles, Tree, UiResponse};
use serde_json::{Value, json};
use ui::look;

use crate::tabs::Which;

/// An arrangement, as the state file keeps it: a tab; tabs together, the one in front; a row or a column of parts, each with its share; a grid.
#[derive(Clone, Debug, PartialEq)]
pub enum Kept {
    Tab(Which),
    Tabs(Vec<Kept>, usize),
    Row(Vec<(Kept, f32)>),
    Column(Vec<(Kept, f32)>),
    Grid(Vec<Kept>),
}

impl Kept {
    /// The first: the View, and a column at its right holding the Light and layers over the Helpbook (A1's).
    pub fn first() -> Kept {
        let tabs = |w| Kept::Tabs(vec![Kept::Tab(w)], 0);
        Kept::Row(vec![(tabs(Which::View), 3.0), (Kept::Column(vec![(tabs(Which::Light), 1.3), (tabs(Which::Helpbook), 1.0)]), 1.0)])
    }
    /// Its tabs, in order.
    pub fn tabs(&self) -> Vec<Which> {
        let mut all = Vec::new();
        self.each(&mut |w| all.push(w));
        all
    }
    fn each(&self, f: &mut impl FnMut(Which)) {
        match self {
            Kept::Tab(w) => f(*w),
            Kept::Tabs(k, _) | Kept::Grid(k) => k.iter().for_each(|k| k.each(f)),
            Kept::Row(k) | Kept::Column(k) => k.iter().for_each(|(k, _)| k.each(f)),
        }
    }
    /// One the editor can lay out: the View in it, no tab twice.
    pub fn whole(&self) -> bool {
        let all = self.tabs();
        all.contains(&Which::View) && all.iter().enumerate().all(|(k, w)| !all[..k].contains(w))
    }

    pub fn written(&self) -> Value {
        let parts = |k: &[(Kept, f32)]| Value::Array(k.iter().map(|(k, s)| json!([s, k.written()])).collect());
        match self {
            Kept::Tab(w) => json!(w.name()),
            Kept::Tabs(k, front) => json!({ "tabs": k.iter().map(Kept::written).collect::<Vec<_>>(), "front": front }),
            Kept::Row(k) => json!({ "row": parts(k) }),
            Kept::Column(k) => json!({ "column": parts(k) }),
            Kept::Grid(k) => json!({ "grid": k.iter().map(Kept::written).collect::<Vec<_>>() }),
        }
    }
    /// None: not one written so.
    pub fn read(v: &Value) -> Option<Kept> {
        if let Some(name) = v.as_str() {
            return Which::named(name).map(Kept::Tab);
        }
        let list = |key: &str| -> Option<Vec<Kept>> { v.get(key)?.as_array()?.iter().map(Kept::read).collect() };
        let parts = |key: &str| -> Option<Vec<(Kept, f32)>> {
            let pair = |p: &Value| Some((Kept::read(p.get(1)?)?, p.get(0)?.as_f64()? as f32));
            v.get(key)?.as_array()?.iter().map(pair).collect()
        };
        if let Some(k) = list("tabs") {
            let front = v.get("front").and_then(Value::as_u64).unwrap_or(0) as usize;
            return Some(Kept::Tabs(k, front));
        }
        parts("row").map(Kept::Row).or_else(|| parts("column").map(Kept::Column)).or_else(|| list("grid").map(Kept::Grid))
    }
}

/// Which part of a place a tab let go over it takes: with the tabs there, or half of it, on that side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    With,
    Left,
    Right,
    Above,
    Below,
}
/// Where a tab let go would land: the tabs there, which part of their place, both rectangles, points.
#[derive(Clone, Copy, Debug)]
pub struct Target {
    place: TileId,
    pub side: Side,
    whole: Rect,
    pub part: Rect,
}
impl Target {
    /// Shown over the dock, as the library shows its own.
    pub fn shown(&self, p: &egui::Painter) {
        lands(p, Some(self.whole), self.part);
    }
}

/// How high the tabs' titles are, points.
const BAR: f32 = 2.0 * look::UNIT;

pub struct Dock {
    tree: Tree<Which>,
    /// Its size at the last frame, points: a change goes to the View alone (`held`).
    size: Option<egui::Vec2>,
}

impl Dock {
    /// Laid out as kept, if that one is whole; else the first.
    pub fn new(kept: Option<&Value>) -> Dock {
        let kept = kept.and_then(|v| Kept::read(&joined(v))).filter(Kept::whole).unwrap_or_else(Kept::first);
        let mut tiles = Tiles::default();
        let root = laid(&mut tiles, &kept);
        Dock { tree: Tree::new(Id::unique("ascended-dock"), root, tiles), size: None }
    }
    /// The arrangement now, in our own words.
    pub fn kept(&self) -> Kept {
        self.tree.root().map_or_else(Kept::first, |r| read_back(&self.tree.tiles, r))
    }
    pub fn has(&self, which: Which) -> bool {
        self.tree.tiles.find_pane(&which).is_some()
    }
    /// Where a tab was laid out at the last frame, points; none if it is not shown.
    pub fn rect_of(&self, which: Which) -> Option<egui::Rect> {
        self.tree.tiles.rect(self.tree.tiles.find_pane(&which)?)
    }
    /// A tab taken away (into a window of its own): its place given to the others, to the View if they were side by side.
    pub fn remove(&mut self, which: Which) {
        if let Some(id) = self.tree.tiles.find_pane(&which) {
            yields(&mut self.tree.tiles, id);
            self.tree.remove_recursively(id);
        }
    }
    /// A tab brought in front: where it is, or with the tabs of the column at the right (beside the last tab that is not the View nor the
    /// Helpbook, else the Helpbook's); the Sound Map beside the View.
    pub fn show(&mut self, which: Which) {
        if !self.has(which) && which == Which::SoundMap {
            self.beside(which);
        }
        if !self.has(which) {
            let beside = self.tree.tiles.iter().filter_map(|(_, t)| if let Tile::Pane(w) = t { Some(*w) } else { None }).filter(|w| !matches!(w, Which::View | Which::SoundMap));
            let beside = beside.fold(None, |a: Option<Which>, w| if w == Which::Helpbook && a.is_some() { a } else { Some(w) });
            let id = self.tree.tiles.insert_pane(which);
            let parent = beside.and_then(|w| self.tree.tiles.find_pane(&w)).and_then(|p| self.tree.tiles.parent_of(p));
            match parent.and_then(|p| self.tree.tiles.get_mut(p)) {
                Some(Tile::Container(Container::Tabs(t))) => t.add_child(id),
                Some(Tile::Container(c)) => c.add_child(id),
                _ => self.alongside(id),
            }
        }
        self.tree.make_active(|_, t| matches!(t, Tile::Pane(w) if *w == which));
    }
    /// The window sized otherwise by `by`, points: all of it given to the View, every other tab kept as wide and as high as it was (the owner,
    /// 2026-12-22: "it should just make the viewport bigger and keep the texts and bars/menus/sidebar the same size"). Each row or column the
    /// View is in has its shares written in points, from its tiles' sizes at the last frame.
    pub fn held(&mut self, by: egui::Vec2) {
        let tiles = &mut self.tree.tiles;
        let Some(mut child) = tiles.find_pane(&Which::View) else { return };
        while let Some(parent) = tiles.parent_of(child) {
            let sizes: Option<Vec<(TileId, egui::Vec2)>> = match tiles.get(parent) {
                Some(Tile::Container(Container::Linear(l))) => l.children.iter().map(|c| Some((*c, tiles.rect(*c)?.size()))).collect(),
                _ => None,
            };
            if let (Some(sizes), Some(Tile::Container(Container::Linear(l)))) = (sizes, tiles.get_mut(parent)) {
                let along = |v: egui::Vec2| if l.dir == LinearDir::Horizontal { v.x } else { v.y };
                for (c, size) in sizes {
                    let grown = if c == child { along(by) } else { 0.0 };
                    l.shares.set_share(c, (along(size) + grown).max(look::UNIT));
                }
            }
            child = parent;
        }
    }
    /// Laid out the first time, `now` points: each row or column the View is in gives the tabs beside it the points they were kept at (shares
    /// written by `held`, adding up to a window's width), or their shares of a 1600 x 960 window (adding up to a few), the View the rest.
    fn fit(&mut self, now: egui::Vec2) {
        let tiles = &mut self.tree.tiles;
        let Some(mut child) = tiles.find_pane(&Which::View) else { return };
        while let Some(parent) = tiles.parent_of(child) {
            if let Some(Tile::Container(Container::Linear(l))) = tiles.get_mut(parent) {
                let along = |v: egui::Vec2| if l.dir == LinearDir::Horizontal { v.x } else { v.y };
                let sum: f32 = l.children.iter().map(|c| l.shares[*c]).sum();
                let scale = if sum > 100.0 { 1.0 } else { along(egui::vec2(1600.0, 960.0)) / sum.max(1e-3) };
                let others: f32 = l.children.iter().filter(|c| **c != child).map(|c| l.shares[*c] * scale).sum();
                for c in l.children.clone() {
                    let share = if c == child { (along(now) - others).max(10.0 * look::UNIT) } else { l.shares[c] * scale };
                    l.shares.set_share(c, share);
                }
            }
            child = parent;
        }
    }
    /// A tab at the right of the View, each half as wide as the View was; the others as they were.
    fn beside(&mut self, which: Which) {
        let tiles = &self.tree.tiles;
        let Some(view) = tiles.find_pane(&Which::View) else { return };
        // (The View with its title over it, and what is under tabs with it.)
        let view = tiles.parent_of(view).filter(|p| matches!(tiles.get(*p), Some(Tile::Container(Container::Tabs(_))))).unwrap_or(view);
        self.halved(which, view, Side::Right);
    }
    /// Where a tab let go at `at` (points of the window) would land: the same places the library gives one dragged within it, each half of the tabs there and
    /// all of them, the nearest by its middle; none: past the dock.
    pub fn target(&self, at: Pos2) -> Option<Target> {
        let tiles = &self.tree.tiles;
        let tabs = tiles.iter().filter(|(_, t)| matches!(t, Tile::Container(Container::Tabs(_))));
        let under = tabs.filter_map(|(id, _)| Some((*id, tiles.rect(*id)?))).filter(|(_, r)| r.contains(at));
        let (place, whole) = under.min_by(|a, b| a.1.area().total_cmp(&b.1.area()))?;
        let (left, right) = whole.split_left_right_at_fraction(0.5);
        let (above, below) = whole.split_top_bottom_at_fraction(0.5);
        let with = whole.split_top_bottom_at_y(whole.top() + BAR).1;
        let parts = [(Side::With, with), (Side::Left, left), (Side::Right, right), (Side::Above, above), (Side::Below, below)];
        let far = |r: &Rect| at.distance_sq(r.center());
        parts.into_iter().min_by(|a, b| far(&a.1).total_cmp(&far(&b.1))).map(|(side, part)| Target { place, side, whole, part })
    }
    /// A tab that is not in the dock put where it was let go (`target`), in front there.
    pub fn put(&mut self, which: Which, t: Target) {
        if self.has(which) {
            return;
        }
        if t.side != Side::With {
            return self.halved(which, t.place, t.side);
        }
        let pane = self.tree.tiles.insert_pane(which);
        if let Some(Tile::Container(Container::Tabs(tabs))) = self.tree.tiles.get_mut(t.place) {
            tabs.add_child(pane);
            tabs.set_active(pane);
        }
    }
    /// A tab on one side of a place, each half of what that place was; the others as they were.
    fn halved(&mut self, which: Which, place: TileId, side: Side) {
        let tiles = &mut self.tree.tiles;
        let dir = if matches!(side, Side::Above | Side::Below) { LinearDir::Vertical } else { LinearDir::Horizontal };
        let after = !matches!(side, Side::Left | Side::Above);
        let parent = tiles.parent_of(place);
        let pane = tiles.insert_pane(which);
        let own = tiles.insert_tab_tile(vec![pane]);
        if let Some(Tile::Container(Container::Linear(l))) = parent.and_then(|p| tiles.get_mut(p))
            && l.dir == dir
        {
            let half = 0.5 * l.shares[place];
            l.shares.set_share(place, half);
            l.shares.set_share(own, half);
            let at = l.children.iter().position(|c| *c == place).map_or(l.children.len(), |k| k + usize::from(after));
            return l.children.insert(at, own);
        }
        let both = if after { vec![place, own] } else { vec![own, place] };
        let row = tiles.insert_container(Linear::new(dir, both));
        match parent.and_then(|p| tiles.get_mut(p)) {
            Some(Tile::Container(Container::Linear(l))) => {
                l.shares.replace_with(place, row);
                l.children.iter_mut().filter(|c| **c == place).for_each(|c| *c = row);
            }
            Some(Tile::Container(Container::Tabs(t))) => {
                t.children.iter_mut().filter(|c| **c == place).for_each(|c| *c = row);
                t.set_active(row);
            }
            Some(Tile::Container(Container::Grid(g))) => {
                let at = g.children().position(|c| *c == place).unwrap_or(0);
                _ = g.replace_at(at, row);
            }
            _ => self.tree.root = Some(row),
        }
    }
    /// The tab dragged past the window's edge, by its title or, alone there, by the bar it is in; where the pointer is, points of the window. Never the View.
    fn past(&self, ui: &Ui) -> Option<(Which, Pos2)> {
        let at = ui.input(|i| i.pointer.interact_pos()).filter(|p| !ui.ctx().content_rect().contains(*p))?;
        let id = self.tree.dragged_id(ui.ctx())?;
        let id = match self.tree.tiles.get(id) {
            Some(Tile::Container(Container::Tabs(t))) if t.children.len() == 1 => t.children[0],
            _ => id,
        };
        self.tree.tiles.get_pane(&id).filter(|w| **w != Which::View).map(|w| (*w, at))
    }
    /// A tab at the right of all, the root made a row if it is not.
    fn alongside(&mut self, id: TileId) {
        let tabs = self.tree.tiles.insert_tab_tile(vec![id]);
        match self.tree.root().and_then(|r| self.tree.tiles.get_mut(r)) {
            Some(Tile::Container(Container::Linear(l))) if l.dir == LinearDir::Horizontal => l.add_child(tabs),
            _ => {
                let old = self.tree.root();
                self.tree.root = Some(self.tree.tiles.insert_horizontal_tile(old.into_iter().chain([tabs]).collect()));
            }
        }
    }
    /// Laid out over `ui`, each tab by `pane` (its rectangle, which tab); what was done to the tabs, told back.
    pub fn ui(&mut self, ui: &mut Ui, titles: &[(Which, String)], pane: impl FnMut(&mut Ui, Which)) -> Done {
        let now = ui.available_size();
        match self.size.replace(now) {
            None => self.fit(now),
            Some(was) if was != now => self.held(now - was),
            Some(_) => {}
        }
        // (Let go past the window's edge, a tab is out before the library lays the rest: it would put it in the nearest place.)
        let past = self.past(ui);
        let mut done = Done::default();
        if let Some((w, at)) = past.filter(|_| ui.input(|i| i.pointer.any_released())) {
            self.remove(w);
            done.taken = Some((w, Some(at)));
        }
        let mut b = Laid { pane, titles, past: past.is_some(), done };
        self.tree.ui(&mut b, ui);
        let done = b.done;
        self.evened();
        done
    }
    /// A tab the library just put in a row or a column has a share of 1 there, the others theirs in points (`fit`): it is given half of the larger of its
    /// neighbours', as one put there by us (`halved`).
    fn evened(&mut self) {
        for tile in self.tree.tiles.tiles_mut() {
            let Tile::Container(Container::Linear(l)) = tile else { continue };
            if l.children.iter().map(|c| l.shares[*c]).sum::<f32>() <= 100.0 {
                continue;
            }
            for (k, c) in l.children.clone().into_iter().enumerate().filter(|(_, c)| l.shares[*c] <= 1.0).collect::<Vec<_>>() {
                let beside = [k.checked_sub(1), Some(k + 1)].into_iter().flatten().filter_map(|n| l.children.get(n).copied());
                if let Some(n) = beside.max_by(|a, b| l.shares[*a].total_cmp(&l.shares[*b])) {
                    let half = 0.5 * l.shares[n];
                    l.shares.set_share(n, half);
                    l.shares.set_share(c, half);
                }
            }
        }
    }
}

/// An arrangement as the state file has it, its tabs kept under a name they had before (`Tab::WAS`) left out where their tab is there already:
/// the families' tabs, one with the Nature Viewer since 2026-12-22. A part left with none goes too.
fn joined(v: &Value) -> Value {
    fn names<'a>(v: &'a Value, all: &mut Vec<&'a str>) {
        match v {
            Value::String(s) => all.push(s),
            Value::Array(a) => a.iter().for_each(|v| names(v, all)),
            Value::Object(o) => o.values().for_each(|v| names(v, all)),
            _ => {}
        }
    }
    let mut all = Vec::new();
    names(v, &mut all);
    let mut there: Vec<Which> = all.iter().filter_map(|n| Which::named(n).filter(|w| w.name() == *n)).collect();
    // (Whether a part stays; its list without those that go, the tab in front still the one that was, if it stays.)
    fn left(v: &Value, there: &mut Vec<Which>) -> Option<Value> {
        if let Some(name) = v.as_str() {
            let Some(w) = Which::named(name).filter(|w| w.name() != name) else { return Some(v.clone()) };
            let new = !there.contains(&w);
            there.push(w);
            return new.then(|| v.clone());
        }
        let key = ["tabs", "row", "column", "grid"].into_iter().find(|k| v.get(k).is_some_and(Value::is_array))?;
        let shares = matches!(key, "row" | "column");
        let front = v.get("front").and_then(Value::as_u64).unwrap_or(0) as usize;
        let (mut parts, mut at) = (Vec::new(), 0);
        for (k, p) in v[key].as_array()?.iter().enumerate() {
            let stays = if shares { left(p.get(1)?, there).map(|q| json!([p[0], q])) } else { left(p, there) };
            if let Some(p) = stays {
                at = if k == front { parts.len() } else { at };
                parts.push(p);
            }
        }
        (!parts.is_empty()).then(|| if key == "tabs" { json!({ "tabs": parts, "front": at }) } else { json!({ key: parts }) })
    }
    left(v, &mut there).unwrap_or(Value::Null)
}

/// A tab about to go, the only one in its place of a row or a column that has the View too: that place given to the View, the others kept as large as they
/// were (as `Dock::held`).
fn yields(tiles: &mut Tiles<Which>, tab: TileId) {
    let alone = |id: &TileId| matches!(tiles.get(*id), Some(Tile::Container(Container::Tabs(t))) if t.children.len() == 1);
    let Some(place) = tiles.parent_of(tab).filter(alone) else { return };
    let (Some(row), Some(mut view)) = (tiles.parent_of(place), tiles.find_pane(&Which::View)) else { return };
    while let Some(up) = tiles.parent_of(view).filter(|up| *up != row) {
        view = up;
    }
    if tiles.parent_of(view) != Some(row) || view == place {
        return;
    }
    if let Some(Tile::Container(Container::Linear(l))) = tiles.get_mut(row) {
        let both = l.shares[view] + l.shares[place];
        l.shares.set_share(view, both);
    }
}

/// The tiles of an arrangement, the root's id.
fn laid(tiles: &mut Tiles<Which>, kept: &Kept) -> TileId {
    match kept {
        Kept::Tab(w) => tiles.insert_pane(*w),
        Kept::Tabs(k, front) => {
            let children: Vec<TileId> = k.iter().map(|k| laid(tiles, k)).collect();
            let active = children.get(*front).copied();
            let id = tiles.insert_tab_tile(children);
            if let (Some(a), Some(Tile::Container(Container::Tabs(t)))) = (active, tiles.get_mut(id)) {
                t.set_active(a);
            }
            id
        }
        Kept::Row(k) | Kept::Column(k) => {
            let dir = if matches!(kept, Kept::Row(_)) { LinearDir::Horizontal } else { LinearDir::Vertical };
            let children: Vec<(TileId, f32)> = k.iter().map(|(k, s)| (laid(tiles, k), *s)).collect();
            let mut l = Linear::new(dir, children.iter().map(|c| c.0).collect());
            for (id, s) in children {
                l.shares.set_share(id, s);
            }
            tiles.insert_container(l)
        }
        Kept::Grid(k) => {
            let children = k.iter().map(|k| laid(tiles, k)).collect();
            tiles.insert_container(Grid::new(children))
        }
    }
}

fn read_back(tiles: &Tiles<Which>, id: TileId) -> Kept {
    match tiles.get(id) {
        Some(Tile::Pane(w)) => Kept::Tab(*w),
        Some(Tile::Container(Container::Tabs(t))) => {
            let front = t.active.and_then(|a| t.children.iter().position(|c| *c == a)).unwrap_or(0);
            Kept::Tabs(t.children.iter().map(|c| read_back(tiles, *c)).collect(), front)
        }
        Some(Tile::Container(Container::Linear(l))) => {
            let parts = l.children.iter().map(|c| (read_back(tiles, *c), l.shares[*c])).collect();
            if l.dir == LinearDir::Horizontal { Kept::Row(parts) } else { Kept::Column(parts) }
        }
        Some(Tile::Container(Container::Grid(g))) => Kept::Grid(g.children().map(|c| read_back(tiles, *c)).collect()),
        None => Kept::Tabs(Vec::new(), 0),
    }
}

/// What was done to the tabs in a pass: those shut by their cross, the one clicked, the one asked to be taken out into a window of
/// its own, and where it was let go past the window's edge (points of the window; none: asked by its menu).
#[derive(Default)]
pub struct Done {
    pub shut: Vec<Which>,
    pub clicked: Option<Which>,
    pub taken: Option<(Which, Option<Pos2>)>,
}

/// The library's hooks, in the gate room's look: a tab's title from `titles`, its body by `pane`.
struct Laid<'a, F> {
    pane: F,
    titles: &'a [(Which, String)],
    /// The tab dragged is past the window's edge: let go there, it is taken out, and lands nowhere in the dock.
    past: bool,
    done: Done,
}

/// Where a tab would land, shown over the dock: the place `whose` it would join (if it is known), the part of it it would take.
fn lands(p: &egui::Painter, whose: Option<Rect>, part: Rect) {
    let line = Stroke::new(2.0, look::CYAN);
    if let Some(r) = whose {
        p.rect_stroke(r, 0.0, line, egui::StrokeKind::Inside);
    }
    p.rect(part, 0.0, look::faded(look::CYAN, 0.18), line, egui::StrokeKind::Inside);
}

impl<F: FnMut(&mut Ui, Which)> Behavior<Which> for Laid<'_, F> {
    fn pane_ui(&mut self, ui: &mut Ui, _: TileId, which: &mut Which) -> UiResponse {
        (self.pane)(ui, *which);
        UiResponse::None
    }
    fn tab_title_for_pane(&mut self, which: &Which) -> egui::WidgetText {
        let words = self.titles.iter().find(|t| t.0 == *which).map_or(which.name(), |t| t.1.as_str());
        egui::RichText::new(words).font(look::strong(0.82)).into()
    }
    fn on_tab_button(&mut self, tiles: &mut Tiles<Which>, id: TileId, r: egui::Response) -> egui::Response {
        let which = tiles.get_pane(&id).copied();
        if r.clicked() || r.drag_started() {
            self.done.clicked = which;
        }
        // (Its menu, the right button: any tab but the View taken out into a window of its own.)
        if let Some(w) = which.filter(|w| *w != Which::View) {
            egui::Popup::context_menu(&r).close_behavior(crate::settings::KEPT).show(|ui| {
                if ui.button(egui::RichText::new("Take out into a window").font(look::read(0.95))).clicked() {
                    self.done.taken = Some((w, None));
                    ui.close();
                }
            });
        }
        r
    }
    fn is_tab_closable(&self, tiles: &Tiles<Which>, id: TileId) -> bool {
        tiles.get_pane(&id).is_some_and(|w| *w != Which::View)
    }
    fn on_tab_close(&mut self, tiles: &mut Tiles<Which>, id: TileId) -> bool {
        self.done.shut.extend(tiles.get_pane(&id).copied());
        yields(tiles, id);
        true
    }
    fn simplification_options(&self) -> SimplificationOptions {
        SimplificationOptions { all_panes_must_have_tabs: true, ..SimplificationOptions::default() }
    }
    fn tab_bar_height(&self, _: &egui::Style) -> f32 {
        BAR
    }
    fn gap_width(&self, _: &egui::Style) -> f32 {
        3.0
    }
    fn min_size(&self) -> f32 {
        8.0 * look::UNIT
    }
    fn tab_title_spacing(&self, _: &Visuals) -> f32 {
        0.8 * look::UNIT
    }
    fn tab_bar_color(&self, _: &Visuals) -> Color32 {
        look::GROUND
    }
    fn tab_bg_color(&self, _: &Visuals, _: &Tiles<Which>, _: TileId, state: &TabState) -> Color32 {
        if state.active { look::GLASS[1] } else { look::GLASS[0] }
    }
    fn tab_outline_stroke(&self, _: &Visuals, _: &Tiles<Which>, _: TileId, state: &TabState) -> Stroke {
        Stroke::new(1.0, if state.active { look::LINE } else { look::faded(look::LINE, 0.35) })
    }
    fn tab_bar_hline_stroke(&self, _: &Visuals) -> Stroke {
        Stroke::new(1.0, look::FRAME)
    }
    fn tab_text_color(&self, _: &Visuals, _: &Tiles<Which>, _: TileId, state: &TabState) -> Color32 {
        if state.active { look::TEXT } else { look::SECOND }
    }
    fn paint_drag_preview(&self, _: &Visuals, p: &egui::Painter, whose: Option<Rect>, part: Rect) {
        if !self.past {
            lands(p, whose, part);
        }
    }
    /// The tab under the pointer; past the window's edge, what letting go there does.
    fn drag_ui(&mut self, tiles: &Tiles<Which>, ui: &mut Ui, id: TileId) {
        let title = self.tab_title_for_tile(tiles, id);
        egui::Frame::popup(ui.style()).show(ui, |ui| {
            ui.label(title);
            if self.past {
                ui.label(egui::RichText::new("into a window of its own").font(look::read(0.82)).color(look::CYAN));
            }
        });
    }
    fn dragged_overlay_color(&self, _: &Visuals) -> Color32 {
        look::faded(look::GROUND, 0.5)
    }
    fn resize_stroke(&self, _: &Ui, _: Id, state: egui::HighlightState) -> Stroke {
        match state {
            egui::HighlightState::Idle => Stroke::new(3.0, look::GROUND),
            _ => Stroke::new(3.0, look::CYAN),
        }
    }
}
