//! The screen as text, for whoever drives the program without looking at it (`desk::driven`): each control a pass of egui laid out (what it is, its
//! name, its value, where it can be reached), the words drawn. The controls are AccessKit's, which egui holds (what a screen reader is told); where one
//! can be reached, and what lies over it, egui's own rectangles. Read only once asked (`asked`): a pass costs what it did till then.
use std::collections::HashMap;

use egui::accesskit::{NodeId, Role, Toggled};
use egui::{Context, FullOutput, Rect, Shape, ViewportId};

/// What is asked of a control by its number, with the next pass (`into_view`): the window library's caller passes it on, knowing nothing of egui.
pub type Ask = egui::Event;

/// A control: its number (egui's), what it is, its name (its own words; a bar's, a dropdown's, a field's, those at its row's left), its value (a
/// bar's, the figure at its right); its row's words at the left, by which one of several alike is told apart ("Seed ›"); the part of it that can be
/// reached, px (left, top, width, height; none: scrolled out, or another lies over it); whether it takes a click, whether it is dimmed.
#[derive(Clone, Debug, PartialEq)]
pub struct Control {
    pub id: u64,
    pub what: String,
    pub name: String,
    pub value: String,
    pub row: String,
    pub at: Option<[f32; 4]>,
    pub clicks: bool,
    pub dimmed: bool,
}
/// Words drawn, and where, px; what they are seen through (their list's own window).
#[derive(Clone, Debug, PartialEq)]
pub struct Words {
    pub text: String,
    pub at: [f32; 4],
    through: [f32; 4],
    /// A figure of play's own that slides by (the compass's): told only where all is asked, never found by its name.
    aside: bool,
}
/// What a pass showed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Screen {
    pub controls: Vec<Control>,
    pub words: Vec<Words>,
}

/// Asked of a context before its next pass: its controls told with each from then on.
pub fn asked(ctx: &Context) {
    ctx.enable_accesskit();
}
/// A control brought into view by its list's own scrolling, with the next pass.
pub fn into_view(id: u64) -> Ask {
    let action = egui::accesskit::Action::ScrollIntoView;
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest { action, target_tree: egui::accesskit::TreeId::ROOT, target_node: NodeId(id), data: None })
}

/// A rectangle, points, as px, moved by the place of what it is in.
fn px(r: Rect, ppp: f32) -> [f32; 4] {
    [r.min.x * ppp, r.min.y * ppp, r.width() * ppp, r.height() * ppp]
}
/// Words in one line, their ends cut.
fn line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
fn within([l, t, w, h]: [f32; 4], [x, y]: [f32; 2]) -> bool {
    x >= l && y >= t && x < l + w && y < t + h
}
fn middle([l, t, w, h]: [f32; 4]) -> [f32; 2] {
    [l + w / 2.0, t + h / 2.0]
}
/// The words of the control's own row, seen through the same window: at its left those of the first column, at its right the nearest.
fn beside<'a>(all: impl Iterator<Item = &'a Words>, at: [f32; 4], left: bool) -> String {
    let [x, y] = middle(at);
    let off = |w: &Words| (middle(w.at)[1] - y).abs();
    let of = all.filter(|w| within(w.through, [x, y]) && off(w) <= at[3].max(w.at[3]));
    let mut of: Vec<&Words> = of.filter(|w| if left { w.at[0] + w.at[2] <= at[0] + 1.0 } else { w.at[0] >= at[0] + at[2] - 1.0 }).collect();
    // (Two rows may be as near as that: the nearer one's. A row's name is not on its controls' line, what steps with it is: its column first.)
    if left {
        let first = of.iter().map(|w| w.at[0]).fold(f32::INFINITY, f32::min);
        of.retain(|w| w.at[0] <= first + w.at[3]);
    }
    let near = of.iter().map(|w| off(w)).fold(f32::INFINITY, f32::min);
    of.retain(|w| off(w) <= near + 0.3 * w.at[3]);
    of.into_iter().min_by(|a, b| a.at[0].total_cmp(&b.at[0])).map_or_else(String::new, |w| w.text.clone())
}
/// What the labels of a pass say and where they would be, drawn or not, each with the list it is in: by them what is out of sight is named.
struct Labels {
    parent: HashMap<NodeId, NodeId>,
    lists: std::collections::HashSet<NodeId>,
    all: Vec<(Option<NodeId>, Words)>,
}
impl Labels {
    fn of(nodes: &[(NodeId, egui::accesskit::Node)], ppp: f32) -> Labels {
        let parent: HashMap<NodeId, NodeId> = nodes.iter().flat_map(|(id, n)| n.children().iter().map(|c| (*c, *id))).collect();
        // (egui tells a list as it tells any group: what holds a scroll bar is one.)
        let lists = nodes.iter().filter(|(_, n)| n.role() == Role::ScrollBar).filter_map(|(id, _)| parent.get(id).copied()).collect();
        let mut l = Labels { parent, lists, all: Vec::new() };
        for (id, n) in nodes.iter().filter(|(_, n)| n.role() == Role::Label) {
            if let (Some(text), Some(at)) = (n.value().or(n.label()), place(n, ppp)) {
                l.all.push((l.list(*id), Words { text: line(text), at, through: [-1e9, -1e9, 2e9, 2e9], aside: false }));
            }
        }
        l
    }
    /// The list a node is in, the innermost.
    fn list(&self, of: NodeId) -> Option<NodeId> {
        std::iter::successors(self.parent.get(&of), |id| self.parent.get(id)).find(|id| self.lists.contains(id)).copied()
    }
    fn beside(&self, id: NodeId, at: [f32; 4], left: bool) -> String {
        let list = self.list(id);
        beside(self.all.iter().filter(|(l, _)| *l == list).map(|(_, w)| w), at, left)
    }
}
/// Where a node says it is, in sight or not, px.
fn place(n: &egui::accesskit::Node, ppp: f32) -> Option<[f32; 4]> {
    let b = n.bounds()?;
    Some([b.x0, b.y0, b.x1 - b.x0, b.y1 - b.y0].map(|v| v as f32 * ppp))
}
/// The figure of a bar's words: its first number, a length in m ("80 cm": 0.8).
pub fn figure(words: &str) -> Option<f64> {
    let begins = words.find(|c: char| c.is_ascii_digit())?;
    let less = words[..begins].ends_with(['-', '\u{2212}']);
    let rest = &words[begins..];
    let end = rest.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(rest.len());
    let v: f64 = rest[..end].trim_end_matches('.').parse().ok()?;
    let k = match rest[end..].split_whitespace().next() {
        Some("mm") => 1e-3,
        Some("cm") => 1e-2,
        Some("km") => 1e3,
        _ => 1.0,
    };
    Some(if less { -v * k } else { v * k })
}

impl Screen {
    /// Nothing shown.
    pub fn clear(&mut self) {
        self.controls.clear();
        self.words.clear();
    }
    /// What the pass just run showed, `full` its output, before its shapes are taken from it.
    pub fn read(&mut self, ctx: &Context, full: &FullOutput) {
        self.read_of(ViewportId::ROOT, ctx, full);
    }
    /// The same of a window of its own under it.
    pub fn read_of(&mut self, window: ViewportId, ctx: &Context, full: &FullOutput) {
        self.clear();
        let ppp = full.pixels_per_point;
        for s in &full.shapes {
            words(&s.shape, s.clip_rect, ppp, &mut self.words);
        }
        let Some(tree) = &full.platform_output.accesskit_update else { return };
        // (Where each can be reached: its own rectangle cut by its lists', and the layer over that place its own.)
        let reached: HashMap<NodeId, (Rect, egui::LayerId)> = ctx.viewport_for(window, |v| {
            let all = v.prev_pass.widgets.layers().flat_map(|(_, w)| w);
            all.map(|w| (w.id.accesskit_id(), (w.interact_rect, w.layer_id))).collect()
        });
        let named: HashMap<NodeId, &str> = tree.nodes.iter().filter_map(|(id, n)| Some((*id, n.label().or(n.value())?))).collect();
        let labels = Labels::of(&tree.nodes, ppp);
        for (id, n) in &tree.nodes {
            let clicks = n.supports_action(egui::accesskit::Action::Click) || n.supports_action(egui::accesskit::Action::SetValue);
            let of = n.labelled_by().iter().filter_map(|l| named.get(l).copied()).collect::<Vec<_>>().join(" ");
            let name = line(n.label().unwrap_or(&of));
            let value = match (n.toggled(), n.value(), n.numeric_value()) {
                (Some(t), _, _) => if t == Toggled::True { "on" } else { "off" }.to_string(),
                (_, Some(v), _) => line(v),
                (_, _, Some(v)) => format!("{}", (v * 1e4).round() / 1e4),
                _ => String::new(),
            };
            let at = reached.get(id).filter(|(r, _)| r.is_positive()).and_then(|(r, layer)| {
                // (egui says it of the main window alone, out of a pass: in another, the highest of its layers with something there.)
                let there = || reached.values().filter(|(o, _)| o.contains(r.center())).map(|(_, l)| *l).max_by_key(|l| (l.order, l == layer));
                let over = if window == ViewportId::ROOT { ctx.layer_id_at(r.center()) } else { there() };
                (over.is_none() || over == Some(*layer)).then(|| px(*r, ppp))
            });
            // (Out of sight, nothing of its row is drawn: its labels say it all the same.)
            let by = |left: bool| match (at, place(n, ppp)) {
                (Some(r), _) => beside(self.words.iter(), r, left),
                (None, Some(r)) => labels.beside(*id, r, left),
                _ => String::new(),
            };
            let row = by(true);
            // (One that draws its own words, with no name told: named by what is drawn on it. A dropdown tells what is chosen as its name, a bar and a
            // field nothing: named by their row.)
            let (name, value) = match (n.role(), at) {
                (Role::ComboBox, _) if !row.is_empty() => (row.clone(), if name.is_empty() { value } else { name }),
                (Role::Slider, _) if name.is_empty() => (row.clone(), by(false)),
                (Role::TextInput | Role::SpinButton, _) if name.is_empty() => (row.clone(), value),
                (_, Some(r)) if clicks && name.is_empty() => {
                    let on: Vec<&str> = self.words.iter().filter(|w| within(r, middle(w.at))).map(|w| &*w.text).collect();
                    (on.join(" "), value)
                }
                _ => (name, value),
            };
            let what = match n.role() {
                Role::Window | Role::TextRun => continue,
                Role::Label if name.is_empty() && value.is_empty() => continue,
                Role::Unknown | Role::GenericContainer if !clicks || (name.is_empty() && at.is_none()) || name.len() > 80 => continue,
                Role::Unknown | Role::GenericContainer => "place".to_string(),
                r => format!("{r:?}").to_lowercase(),
            };
            // (A label tells its words as its value.)
            let (name, value) = if what == "label" && name.is_empty() { (value, String::new()) } else { (name, value) };
            self.controls.push(Control { id: id.0, what, name, value, row, at, clicks: clicks && what_clicks(n.role()), dimmed: n.is_disabled() });
        }
        // (Those out of sight after the others, as they are laid out.)
        let laid: HashMap<u64, [f32; 4]> = tree.nodes.iter().filter_map(|(id, n)| Some((id.0, place(n, ppp)?))).collect();
        let by = |c: &Control| c.at.or(laid.get(&c.id).copied()).map_or((true, i32::MAX, 0, c.id), |[l, t, ..]| (c.at.is_none(), t as i32 / 6, l as i32, c.id));
        self.controls.sort_by_key(by);
    }

    /// The words within a rectangle, points, are figures of play's own that slide by.
    pub fn aside(&mut self, r: Rect, ppp: f32) {
        let r = px(r, ppp);
        self.words.iter_mut().filter(|w| within(r, middle(w.at))).for_each(|w| w.aside = true);
    }

    /// What lies under another window, px: neither seen nor reached there.
    pub fn covered(&mut self, by: [f32; 4]) {
        self.words.retain(|w| !within(by, middle(w.at)));
        self.controls.iter_mut().filter(|c| c.at.is_some_and(|at| within(by, middle(at)))).for_each(|c| c.at = None);
    }

    /// All of it laid into another's, moved by where it is there (a view's own screens, in the editor's window).
    pub fn laid_into(&self, whole: &mut Screen, [x, y]: [f32; 2]) {
        let moved = |[l, t, w, h]: [f32; 4]| [l + x, t + y, w, h];
        whole.controls.extend(self.controls.iter().map(|c| Control { at: c.at.map(moved), ..c.clone() }));
        whole.words.extend(self.words.iter().map(|w| Words { text: w.text.clone(), at: moved(w.at), through: moved(w.through), aside: w.aside }));
    }

    /// The control or the words so named: letter for letter, then its case apart; its whole name, or its row's words and it ("Seed ›"), before its
    /// beginning, that before a part of it; what takes a click before what doesn't. `nth`, from 1, of several as near; not told, and there are several: which they are.
    pub fn named(&self, name: &str, nth: Option<usize>) -> Result<Found<'_>, String> {
        let exact = line(name);
        let want = exact.to_lowercase();
        let near = |n: &str| {
            if n == exact {
                return 0;
            }
            let n = n.to_lowercase();
            if n == want {
                1
            } else if n.starts_with(&want) {
                2
            } else if n.contains(&want) {
                3
            } else {
                9
            }
        };
        let by_row = |c: &Control| Some(near(&format!("{} {}", c.row, c.name))).filter(|k| *k < 2).unwrap_or(9);
        let of = |c: &Control| near(&c.name).min(near(&c.value) + 4).min(by_row(c));
        let controls = self.controls.iter().map(|c| (2 * of(c) + usize::from(!c.clicks), Found::Control(c)));
        let words = self.words.iter().filter(|w| !w.aside).map(|w| (2 * near(&w.text) + 1, Found::Words(w)));
        let all: Vec<(usize, Found<'_>)> = controls.chain(words).filter(|(k, _)| *k < 18).collect();
        // (Words and a control that bear it whole, their capitals apart: the control.)
        let pressed = |(k, f): &(usize, Found<'_>)| *k <= 2 && matches!(f, Found::Control(c) if c.clicks);
        let all: Vec<_> = if all.iter().any(pressed) { all.into_iter().filter(pressed).collect() } else { all };
        let Some(best) = all.iter().map(|a| a.0).min() else { return Err(format!("nothing named \"{name}\" on the screen{}", self.nearest(name))) };
        // (One named by the words beside it alone, a bar, a field: an open list's may lie there. What bears the name itself comes first.)
        let lent = |f: &Found<'_>| matches!(f, Found::Control(c) if !c.row.is_empty() && c.name == c.row && matches!(&*c.what, "slider" | "textinput" | "spinbutton"));
        let own = all.iter().any(|(k, f)| *k == best && !lent(f) && matches!(f, Found::Control(c) if c.clicks));
        let all: Vec<_> = all.into_iter().filter(|(_, f)| !own || !lent(f)).collect();
        // (A control and the words drawn on it are one; of two controls one in the other, the inner: a tab, not the bar it is alone in.)
        let mut of: Vec<Found<'_>> = Vec::new();
        for (_, f) in all.into_iter().filter(|(k, _)| *k == best) {
            let same = |o: &Found<'_>| o.at().zip(f.at()).is_some_and(|(a, b)| within(a, middle(b)) || within(b, middle(a)));
            let wide = |f: &Found<'_>| f.at().map_or(0.0, |[_, _, w, h]| w * h);
            match of.iter().position(same) {
                None => of.push(f),
                Some(k) if matches!((of[k], f), (Found::Control(_), Found::Control(_))) && wide(&f) < wide(&of[k]) => of[k] = f,
                Some(_) => {}
            }
        }
        // (One control among words of its name: it.)
        let control = |f: &Found<'_>| matches!(f, Found::Control(c) if c.what != "label");
        if nth.is_none() && of.len() > 1 && of.iter().filter(|f| control(f)).count() == 1 {
            of.retain(control);
        }
        // (The one in sight, where the others are not: a dropdown's line, not a box of its name further down.)
        let sighted: Vec<Found<'_>> = of.iter().copied().filter(|f| f.at().is_some()).collect();
        match (nth, &of[..], &sighted[..]) {
            (Some(n), all, _) => all.get(n.wrapping_sub(1)).copied().ok_or(format!("only {} named \"{name}\"", all.len())),
            (None, [one], _) | (None, _, [one]) => Ok(*one),
            (None, all, _) => Err(format!("{0} named \"{name}\": {1}; say which, 1 to {0}", all.len(), all.iter().map(Found::told).collect::<Vec<_>>().join("; "))),
        }
    }

    /// The names there the most like one that is not there, to tell with it: by the pairs of letters they share.
    fn nearest(&self, name: &str) -> String {
        const LIKE: f64 = 0.35;
        let pairs = |t: &str| {
            let all: Vec<char> = t.to_lowercase().chars().collect();
            all.windows(2).map(|w| [w[0], w[1]]).collect::<Vec<_>>()
        };
        let want = pairs(name);
        let like = |t: &str| {
            let of = pairs(t);
            let both = want.iter().filter(|p| of.contains(p)).count();
            2.0 * both as f64 / (want.len() + of.len()).max(1) as f64
        };
        let names = self.controls.iter().map(|c| &*c.name).chain(self.words.iter().filter(|w| !w.aside).map(|w| &*w.text));
        let mut all: Vec<(f64, &str)> = names.map(|n| (like(n), n)).filter(|(k, _)| *k >= LIKE).collect();
        all.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(b.1)));
        all.dedup_by_key(|a| a.1);
        let all: Vec<String> = all.iter().take(3).map(|(_, n)| format!("\"{n}\"")).collect();
        if all.is_empty() { String::new() } else { format!("; the nearest: {}", all.join(", ")) }
    }

    /// The control of this number (`Found::id`), wherever it has been scrolled to since.
    pub fn numbered(&self, id: u64) -> Option<Found<'_>> {
        self.controls.iter().find(|c| c.id == id).map(Found::Control)
    }

    /// Whether these words are drawn, or name a control or its value.
    pub fn says(&self, words: &str) -> bool {
        let want = line(words).to_lowercase();
        let has = |t: &str| t.to_lowercase().contains(&want);
        self.words.iter().any(|w| has(&w.text)) || self.controls.iter().any(|c| has(&c.name) || has(&c.value))
    }

    /// A line each: the controls, then the words that no control's name nor value says, but those aside; `all`: those too.
    pub fn told(&self, all: bool) -> String {
        let mut out = String::new();
        for c in self.controls.iter().filter(|c| c.what != "label" || c.clicks) {
            out += &Found::Control(c).told();
            out += "\n";
        }
        let said = |w: &Words| {
            self.controls
                .iter()
                .any(|c| (c.what != "label" || c.clicks) && (c.name.contains(&w.text) || c.value.contains(&w.text)) && c.at.is_some_and(|a| within(a, middle(w.at))))
        };
        let mut rest: Vec<&Words> = self.words.iter().filter(|w| (all || !w.aside) && !said(w)).collect();
        rest.sort_by_key(|w| (w.at[1] as i32 / 6, w.at[0] as i32));
        for w in rest {
            out += &format!("words \"{}\" at {:.0},{:.0}\n", w.text, middle(w.at)[0], middle(w.at)[1]);
        }
        out
    }
}

/// What was found by its name.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Found<'a> {
    Control(&'a Control),
    Words(&'a Words),
}
impl Found<'_> {
    pub fn at(&self) -> Option<[f32; 4]> {
        match self {
            Found::Control(c) => c.at,
            Found::Words(w) => Some(w.at),
        }
    }
    /// Its middle, px; none: it cannot be reached.
    pub fn middle(&self) -> Option<[f32; 2]> {
        self.at().map(middle)
    }
    pub fn id(&self) -> Option<u64> {
        match self {
            Found::Control(c) => Some(c.id),
            Found::Words(_) => None,
        }
    }
    pub fn dimmed(&self) -> bool {
        matches!(self, Found::Control(c) if c.dimmed)
    }
    pub fn told(&self) -> String {
        match self {
            Found::Control(c) => {
                let at = c.at.map_or("out of sight".into(), |a| format!("at {:.0},{:.0}", middle(a)[0], middle(a)[1]));
                let value = if c.value.is_empty() { String::new() } else { format!(" = {}", c.value) };
                let row = if c.row.is_empty() || c.row == c.name || !c.clicks { String::new() } else { format!(" of \"{}\"", c.row) };
                format!("{} \"{}\"{row}{value} {at}{}", c.what, c.name, if c.dimmed { ", dimmed" } else { "" })
            }
            Found::Words(w) => format!("words \"{}\" at {:.0},{:.0}", w.text, middle(w.at)[0], middle(w.at)[1]),
        }
    }
}

/// Whether what has this role is a control, rather than words or a frame egui lets be clicked.
fn what_clicks(r: Role) -> bool {
    !matches!(r, Role::Label | Role::Pane | Role::ScrollView)
}

/// The words of a shape, seen through its clip.
fn words(s: &Shape, clip: Rect, ppp: f32, out: &mut Vec<Words>) {
    match s {
        Shape::Vec(all) => all.iter().for_each(|s| words(s, clip, ppp, out)),
        Shape::Text(t) => {
            let at = t.visual_bounding_rect().intersect(clip);
            let text = line(t.galley.text());
            if at.is_positive() && !text.is_empty() && t.opacity_factor > 0.0 {
                out.push(Words { text, at: px(at, ppp), through: px(clip, ppp), aside: false });
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, PointerButton, Pos2, RawInput, pos2, vec2};

    struct Page {
        window: ViewportId,
        ctx: Context,
        ticked: bool,
        far: f32,
        wide: f32,
        chosen: usize,
        pressed: u32,
        screen: Screen,
    }
    impl Page {
        fn new() -> Page {
            Page::of(ViewportId::ROOT)
        }
        fn of(window: ViewportId) -> Page {
            let ctx = Context::default();
            crate::look::set(&ctx);
            asked(&ctx);
            let mut p = Page { ctx, window, ticked: false, far: 2.0, wide: 5.0, chosen: 0, pressed: 0, screen: Screen::default() };
            p.pass(vec![]);
            p.pass(vec![]);
            p
        }
        fn pass(&mut self, events: Vec<Event>) {
            let raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(700.0, 400.0))), events, focused: true, viewport_id: self.window, ..Default::default() };
            let raw = RawInput { viewports: [(self.window, Default::default())].into_iter().collect(), ..raw };
            let ctx = self.ctx.clone();
            let full = ctx.run_ui(raw, |ui| {
                ui.checkbox(&mut self.ticked, "Its grass");
                crate::pages::row(ui, "Height", "How high it is.", |ui| crate::pages::bar(ui, &mut self.far, [0.0, 10.0, 0.1], |v| format!("{:.0} cm", v * 100.0)));
                crate::pages::row(ui, "Page", "Which.", |ui| {
                    egui::ComboBox::from_id_salt("page").selected_text(["Grass", "Cacti"][self.chosen]).show_ui(ui, |ui| {
                        for (k, name) in ["Grass", "Cacti"].iter().enumerate() {
                            if ui.selectable_label(k == self.chosen, *name).clicked() {
                                self.chosen = k;
                            }
                        }
                    });
                });
                self.pressed += 1000 * u32::from(ui.button("DHD d").clicked()) + 2000 * u32::from(ui.button("DHD D").clicked());
                for (k, row) in ["Seed", "Hour"].iter().enumerate() {
                    crate::pages::row(ui, row, "Stepped.", |ui| {
                        ui.label(format!("{k}"));
                        self.pressed += 10u32.pow(k as u32) * u32::from(crate::look::button(ui, "\u{203a}", true, false).clicked());
                    });
                }
                egui::ScrollArea::vertical().max_height(100.0).show(ui, |ui| {
                    for k in 0..40 {
                        self.pressed += 100 * u32::from(ui.button(format!("Row {k}")).clicked());
                    }
                    crate::pages::row(ui, "Width", "How wide it is.", |ui| crate::pages::bar(ui, &mut self.wide, [0.0, 10.0, 0.1], |v| format!("{v:.1} m")));
                });
                // (Another list under it: what is out of sight in the two lies at the same places.)
                egui::ScrollArea::vertical().id_salt("help").show(ui, |ui| {
                    for k in 0..90 {
                        ui.label(format!("HELP {k}"));
                    }
                });
            });
            self.screen.read_of(self.window, &ctx, &full);
        }
        fn click(&mut self, name: &str, nth: Option<usize>) {
            let [x, y] = self.screen.named(name, nth).unwrap_or_else(|e| panic!("{e}\n{}", self.screen.told(false))).middle().expect("reached");
            let pos = pos2(x, y);
            let button = |pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Default::default() };
            self.pass(vec![Event::PointerMoved(pos)]);
            self.pass(vec![button(true)]);
            self.pass(vec![button(false)]);
            self.pass(vec![]);
        }
    }

    #[test]
    fn a_control_is_told_by_its_name_and_clicked_where_it_is() {
        let mut p = Page::new();
        assert!(p.screen.told(false).contains("checkbox \"Its grass\" = off at"), "{}", p.screen.told(false));
        p.click("its GRASS", None);
        assert!(p.ticked && p.screen.told(false).contains("checkbox \"Its grass\" = on"), "{}", p.screen.told(false));
        assert!(p.screen.says("height") && !p.screen.says("depth") && p.screen.named("No such", None).is_err());
    }

    #[test]
    fn what_a_window_of_its_own_holds_is_reached() {
        let mut p = Page::of(ViewportId::from_hash_of("out"));
        p.click("Its grass", None);
        p.click("Page", None);
        p.click("Cacti", None);
        assert!(p.ticked && p.chosen == 1, "{}", p.screen.told(false));
    }

    #[test]
    fn what_lies_under_another_window_is_not_reached() {
        let mut p = Page::new();
        let [l, t, w, h] = p.screen.named("Its grass", None).ok().and_then(|f| f.at()).expect("in sight");
        p.screen.covered([l - 2.0, t - 2.0, w + 4.0, h + 4.0]);
        assert!(p.screen.named("Its grass", None).is_ok_and(|f| f.at().is_none()), "{}", p.screen.told(false));
        assert!(p.screen.named("Page", None).is_ok_and(|f| f.at().is_some()), "the rest as it was");
    }

    #[test]
    fn two_alike_are_told_apart_by_their_rows_or_their_number() {
        let mut p = Page::new();
        let two = p.screen.named("\u{203a}", None).expect_err("two of them");
        assert!(two.starts_with("2 named") && two.contains("of \"Seed\"") && p.screen.named("\u{203a}", Some(3)).is_err(), "{two}");
        p.click("Hour \u{203a}", None);
        assert_eq!(p.pressed, 10, "the one of its row");
        p.click("\u{203a}", Some(1));
        assert_eq!(p.pressed, 11, "the first of the two");
        // (Words of a button's name, elsewhere: the button. A name not there: those like it.)
        let elsewhere = Words { text: "page".into(), at: [900.0, 900.0, 30.0, 10.0], through: [0.0, 0.0, 2000.0, 2000.0], aside: false };
        p.screen.words.push(elsewhere);
        assert!(p.screen.named("page", None).is_ok_and(|f| matches!(f, Found::Control(_))));
        assert!(p.screen.named("Its grasz", None).is_err_and(|e| e.contains("the nearest: \"Its grass\"")));
        p.click("DHD D", None);
        assert_eq!(p.pressed, 2011, "letter for letter: a DHD's keys are told apart by their case alone");
    }

    #[test]
    fn a_dropdown_and_a_bar_are_named_by_their_row() {
        let mut p = Page::new();
        let told = p.screen.told(false);
        assert!(told.contains("combobox \"Page\" = Grass at") && told.contains("slider \"Height\" = 200 cm at"), "{told}");
        p.click("Page", None);
        p.click("Cacti", None);
        assert!(p.chosen == 1 && p.screen.told(false).contains("combobox \"Page\" = Cacti at"), "{}", p.screen.told(false));
        p.click("Height", None);
        assert!((p.far - 5.0).abs() < 0.11, "its middle: {}", p.far);
    }

    #[test]
    fn one_scrolled_out_of_sight_cannot_be_reached_till_it_is_brought_into_view() {
        let mut p = Page::new();
        let row = |p: &Page| p.screen.named("Row 30", None).map(|f| (f.at(), f.id())).expect("told, though out of sight");
        let (at, id) = row(&p);
        assert!(at.is_none(), "{at:?}");
        // (Another of its name in sight goes before it.)
        let other = p.screen.controls.iter().find(|c| c.name == "Row 30").cloned().map(|c| Control { at: Some([1.0, 2.0, 30.0, 10.0]), ..c }).expect("told");
        p.screen.controls.push(other);
        assert!(p.screen.named("Row 30", None).is_ok_and(|f| f.at().is_some()) && p.screen.named("Row 30", Some(1)).is_ok_and(|f| f.at().is_none()));
        p.screen.controls.pop();
        let rows: Vec<usize> = p.screen.controls.iter().filter(|c| c.at.is_none()).filter_map(|c| c.name.strip_prefix("Row ")?.parse().ok()).collect();
        assert!(rows.len() > 3 && rows.is_sorted(), "those out of sight told as they are laid out: {rows:?}");
        p.pass(vec![into_view(id.expect("a control"))]);
        for _ in 0..40 {
            p.pass(vec![]);
        }
        assert!(row(&p).0.is_some(), "{}", p.screen.told(false));
        p.click("Row 30", None);
        assert_eq!(p.pressed, 100);
    }

    #[test]
    fn one_out_of_sight_has_its_rows_name_and_its_figure_all_the_same() {
        let p = Page::new();
        let told = p.screen.told(false);
        assert!(told.contains("slider \"Width\" = 5.0 m out of sight"), "{told}");
        assert!(p.screen.named("Width", None).is_ok_and(|f| f.at().is_none() && f.id().is_some()), "{told}");
    }

    #[test]
    fn what_slides_by_is_told_only_where_all_is_asked() {
        let mut p = Page::new();
        let at = p.screen.words.iter().find(|w| w.text == "Height").expect("a row's word").at;
        assert!(p.screen.told(false).contains("words \"Height\"") && p.screen.named("Height", None).is_ok());
        p.screen.controls.clear();
        p.screen.aside(Rect::from_min_size(pos2(at[0], at[1]), egui::vec2(at[2], at[3])), 1.0);
        assert!(!p.screen.told(false).contains("Height") && p.screen.told(true).contains("words \"Height\""), "{}", p.screen.told(true));
        assert!(p.screen.named("Height", None).is_err(), "never found by its name");
    }

    #[test]
    fn a_figure_is_read_out_of_its_words_lengths_in_metres() {
        for (words, v) in [("1.2 m", 1.2), ("80 cm", 0.8), ("5 mm", 0.005), ("2.5 km", 2500.0), ("22 %", 22.0), ("\u{2212}3\u{b0}", -3.0), ("\u{d7} 1.1", 1.1), ("3.", 3.0)] {
            assert!(figure(words).is_some_and(|f| (f - v).abs() < 1e-9), "{words}: {:?}", figure(words));
        }
        assert_eq!(figure("as the world has it"), None);
    }
}
