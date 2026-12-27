//! The tags, down the left: one list for three uses, its heading saying which. In a video, those the frames kept next are given; in the
//! resources, those the pictures shown must all have; once some pictures there are chosen, or one is seen large, their own, given or taken
//! at a click. A field finds one as it is typed (Enter picks the first), or adds it; the last sets given are picked whole at a click. In
//! the alphabet's order, always at the same place; those a session asked for that have few pictures yet fold under the others.
use egui::{Align2, Color32, Id, Key, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use crate::app::{FrameTiles, Seen};
use crate::gallery::shortened;
use crate::head::{grouped, headed, plural};
use crate::resources::Tag;

/// A tag's row, its height, points; the list in two columns from this width.
const ROW: f32 = 1.5 * UNIT;
const TWO: f32 = 19.0 * UNIT;
/// A tag a session asked for with fewer pictures than this folds under the others (with none yet, it is shown: it is asked of the owner).
const RARE: usize = 5;

/// What a click on a tag does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Use {
    /// Picked for the frames kept next.
    Keep,
    /// The pictures shown must have it.
    Show,
    /// Given to the pictures chosen (so many), or taken from them.
    Give(usize),
}

/// How much a tag is on: not, on some of the pictures chosen, on all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum On {
    No,
    Some,
    All,
}

/// The field a tag is found by.
pub fn field() -> Id {
    Id::NULL.with("frames find a tag")
}

/// The tags whole: their heading, the field, the last sets, the list (scrolled in what is left of the place if `scrolled`).
pub fn panel(ui: &mut Ui, app: &mut FrameTiles, scrolled: bool) {
    ui.spacing_mut().item_spacing = vec2(0.4 * UNIT, 0.4 * UNIT);
    let to = app.tags_use();
    let heading = match to {
        Use::Keep => "Tags to keep with".to_string(),
        Use::Show => "Show those tagged".into(),
        Use::Give(1) if app.large().is_some() => "This picture's tags".into(),
        Use::Give(n) => format!("Tags of the {} chosen", grouped(n as u64)),
    };
    headed(
        ui,
        &heading,
        match to {
            Use::Keep => "Tags",
            Use::Show => "Pictures",
            Use::Give(_) => "Chosen pictures",
        },
    );
    if let Some(p) = &app.shelf.problem {
        ui.label(egui::RichText::new(p).font(look::read(0.95)).color(look::AMBER));
    }
    let found = found(ui, app);
    let having = app.having(to);
    sets(ui, app, &having);
    if scrolled {
        look::list(ui, egui::ScrollArea::vertical().id_salt("tags").auto_shrink(false), |ui| {
            ui.set_width(ui.available_width() - 0.4 * UNIT);
            list(ui, app, to, &found, &having);
        });
    } else {
        list(ui, app, to, &found, &having);
    }
}

/// The field, and the tags it finds, in order: all while it is empty; Enter picks the first, or adds what is typed where nothing is found.
fn found(ui: &mut Ui, app: &mut FrameTiles) -> Vec<Tag> {
    let typed = ui.add(egui::TextEdit::singleline(&mut app.shelf.new_tag).id(field()).hint_text("Find a tag, or add one").desired_width(f32::INFINITY).font(look::read(1.05)));
    let found = finds(&app.shelf.tags, &app.shelf.new_tag);
    if typed.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) && !app.shelf.new_tag.trim().is_empty() {
        if let Some(t) = first(&found, &app.shelf.new_tag) {
            app.use_tag(&t.name);
            app.shelf.new_tag.clear();
        } else {
            app.add_tag();
        }
        typed.request_focus();
    }
    found
}

/// The tags with these letters in their name, whatever their case, in the alphabet's order.
pub fn finds(tags: &[Tag], typed: &str) -> Vec<Tag> {
    let typed = typed.trim().to_lowercase();
    let mut out: Vec<Tag> = tags.iter().filter(|t| t.name.to_lowercase().contains(&typed)).cloned().collect();
    out.sort_by_key(|t| t.name.to_lowercase());
    out
}

/// The one Enter picks among those found: the one so named, else the first that begins so, else the first.
pub fn first<'a>(found: &'a [Tag], typed: &str) -> Option<&'a Tag> {
    let typed = typed.trim().to_lowercase();
    let by = |ok: fn(&str, &str) -> bool| found.iter().find(|t| ok(&t.name.to_lowercase(), &typed));
    by(|n, t| n == t).or_else(|| by(|n, t| n.starts_with(t))).or_else(|| found.first())
}

/// The last sets of tags given, a line each: picked whole at a click.
fn sets(ui: &mut Ui, app: &mut FrameTiles, having: &Having) {
    if app.shelf.sets.is_empty() {
        return;
    }
    ui.spacing_mut().item_spacing.y = 0.0;
    ui.add_space(0.3 * UNIT);
    ui.label(egui::RichText::new("Last used").font(look::read(0.9)).color(look::SECOND));
    let mut picked = None;
    for s in &app.shelf.sets {
        let words = s.join(", ");
        let (r, seen) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
        let on = are_on(having, s);
        let c = if on {
            look::LIME
        } else if seen.hovered() {
            look::CYAN
        } else {
            look::TEXT
        };
        lit(ui, r, seen.hovered());
        let g = ui.painter().layout_job(shortened(words.clone(), look::read(0.95), c, r.width() - 0.8 * UNIT));
        ui.painter().galley(pos2(r.left() + 0.4 * UNIT, r.center().y - g.size().y / 2.0), g, c);
        if seen.on_hover_text(words).clicked() {
            picked = Some(s.clone());
        }
    }
    if let Some(s) = picked {
        app.use_set(&s);
    }
    ui.add_space(0.4 * UNIT);
    let y = ui.cursor().top();
    ui.painter().hline(ui.max_rect().x_range(), y, Stroke::new(1.0, look::faded(look::LINE, 0.25)));
    ui.add_space(0.4 * UNIT);
}

fn list(ui: &mut Ui, app: &mut FrameTiles, to: Use, found: &[Tag], having: &Having) {
    ui.spacing_mut().item_spacing.y = 0.0;
    let typed = app.shelf.new_tag.trim().to_string();
    let rare = |t: &&Tag| typed.is_empty() && t.asked && (1..RARE).contains(&t.count);
    let (few, many): (Vec<&Tag>, Vec<&Tag>) = found.iter().partition(rare);
    // (Some pictures asked for: each tag's count is of those shown, so one sees which others they have.)
    let narrowed = app.gallery.as_ref().filter(|g| to == Use::Show && g.filter != crate::gallery::Filter::default());
    let counted = |tags: Vec<&Tag>| -> Vec<(Tag, bool)> {
        let count = |t: &Tag| narrowed.map_or(t.count, |g| g.having(&t.name));
        tags.into_iter().map(|t| (Tag { count: count(t), ..t.clone() }, narrowed.is_some())).collect()
    };
    let (many, few) = (counted(many), counted(few));
    let mut clicked = None;
    columns(ui, &many, having, to, &mut clicked);
    if !few.is_empty() {
        ui.add_space(0.3 * UNIT);
        if folded(ui, &format!("{} rarer", grouped(few.len() as u64)), app.shelf.rarer) {
            app.shelf.rarer = !app.shelf.rarer;
        }
        if app.shelf.rarer {
            columns(ui, &few, having, to, &mut clicked);
        }
    }
    if let Some(name) = clicked {
        app.use_tag(&name);
    }
    if !typed.is_empty() && !found.iter().any(|t| t.name.eq_ignore_ascii_case(&typed)) {
        ui.spacing_mut().item_spacing.y = 0.4 * UNIT;
        ui.add_space(0.4 * UNIT);
        ui.add(egui::TextEdit::singleline(&mut app.shelf.about).hint_text("What the new tag is for, if anything").desired_width(f32::INFINITY).font(look::read(1.0)));
        if look::button(ui, &format!("Add \"{typed}\""), false, false).clicked() {
            app.add_tag();
        }
    }
}

/// How each tag is now: how many are to have it for it to be all on (0: it is on or not), and how many have it.
pub type Having = (usize, std::collections::HashMap<String, usize>);

/// Tags in one or two columns, read down.
fn columns(ui: &mut Ui, tags: &[(Tag, bool)], (all, having): &Having, to: Use, clicked: &mut Option<String>) {
    let w = ui.available_width();
    let cols = if w >= TWO { 2 } else { 1 };
    let rows = tags.len().div_ceil(cols);
    let gap = 0.8 * UNIT;
    let each = (w - gap * (cols - 1) as f32) / cols as f32;
    let (r, _) = ui.allocate_exact_size(vec2(w, rows as f32 * ROW), Sense::hover());
    for (i, (t, narrowed)) in tags.iter().enumerate() {
        let at = Rect::from_min_size(pos2(r.left() + (i / rows) as f32 * (each + gap), r.top() + (i % rows) as f32 * ROW), vec2(each, ROW));
        let n = having.get(&t.name).copied().unwrap_or(0);
        let on = if n == 0 {
            On::No
        } else if n >= *all {
            On::All
        } else {
            On::Some
        };
        if ui.clip_rect().intersects(at) && row(ui, at, t, on, (to, *narrowed)) {
            *clicked = Some(t.name.clone());
        }
    }
}

/// A tag's row: a square, empty, half or full; its name; how many pictures have it, of those shown if only some are (`narrowed`: faint
/// where none has). Whether it was clicked.
fn row(ui: &Ui, r: Rect, t: &Tag, on: On, (to, narrowed): (Use, bool)) -> bool {
    let seen = ui.interact(r, ui.scope_id().with(("tag", &t.name)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let asked = t.asked && t.count == 0 && !narrowed;
    let c = match on {
        On::All | On::Some => look::LIME,
        On::No if seen.hovered() => look::CYAN,
        On::No if asked => look::AMBER,
        On::No if narrowed && t.count == 0 => look::faded(look::SECOND, 0.5),
        On::No => look::TEXT,
    };
    lit(ui, r, seen.hovered());
    let p = ui.painter();
    let s = 0.7 * UNIT;
    let square = Rect::from_center_size(pos2(r.left() + 0.4 * UNIT + s / 2.0, r.center().y), vec2(s, s));
    p.rect_stroke(square, 0.0, Stroke::new(1.0, if on == On::No { look::faded(c, 0.6) } else { c }), StrokeKind::Inside);
    if on == On::All {
        p.rect_filled(square.shrink(2.5), 0.0, c);
    } else if on == On::Some {
        p.rect_filled(Rect::from_center_size(square.center(), vec2(s - 5.0, 2.5)), 0.0, c);
    }
    let count = match t.count {
        0 if asked => "asked".into(),
        0 => String::new(),
        n => grouped(n as u64),
    };
    let n = p.text(pos2(r.right() - 0.3 * UNIT, r.center().y), Align2::RIGHT_CENTER, count, look::read(0.85), if asked { look::AMBER } else { look::SECOND });
    let left = square.right() + 0.5 * UNIT;
    let g = p.layout_job(shortened(t.name.clone(), look::read(1.0), c, n.left() - 0.4 * UNIT - left));
    let cut = g.elided;
    p.galley(pos2(left, r.center().y - g.size().y / 2.0), g, c);
    let does = match to {
        Use::Give(_) if on == On::All => "Click: taken from them",
        Use::Give(_) if on == On::Some => "On some of them; click: given to all",
        _ => "",
    };
    let words: Vec<&str> = [if cut { t.name.as_str() } else { "" }, t.about.as_str(), does].into_iter().filter(|w| !w.is_empty()).collect();
    let seen = if words.is_empty() { seen } else { seen.on_hover_text(words.join("\n")) };
    seen.clicked()
}

/// A line that opens and shuts what is under it; whether it was clicked.
fn folded(ui: &mut Ui, words: &str, open: bool) -> bool {
    let (r, seen) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
    let c = if seen.hovered() { look::CYAN } else { look::SECOND };
    let (x, y, w) = (r.left() + 0.75 * UNIT, r.center().y, 0.25 * UNIT);
    let tip = if open { -w } else { w };
    let p = ui.painter();
    p.line_segment([pos2(x - w, y - tip / 2.0), pos2(x, y + tip / 2.0)], Stroke::new(1.5, c));
    p.line_segment([pos2(x, y + tip / 2.0), pos2(x + w, y - tip / 2.0)], Stroke::new(1.5, c));
    p.text(pos2(r.left() + 1.6 * UNIT, y), Align2::LEFT_CENTER, words, look::read(0.95), c);
    seen.clicked()
}

fn lit(ui: &Ui, r: Rect, on: bool) {
    if on {
        ui.painter().rect_filled(r, 0.0, look::faded(look::LINE, 0.12));
    }
}

/// What the tags are for now, said in few words beside the button that keeps: `with DHD, Gate`.
pub fn with(app: &FrameTiles) -> (String, Color32) {
    let picked = app.shelf.picked();
    if picked.is_empty() { ("with no tag".into(), look::AMBER) } else { (format!("with {}", picked.join(", ")), look::LIME) }
}

impl FrameTiles {
    /// What a click on a tag does now.
    pub(crate) fn tags_use(&self) -> Use {
        match (self.seen, self.subjects().len()) {
            (Seen::Video, _) => Use::Keep,
            (Seen::Resources, 0) => Use::Show,
            (Seen::Resources, n) => Use::Give(n),
        }
    }

    /// The picture seen large, if one is.
    pub(crate) fn large(&self) -> Option<&str> {
        self.gallery.as_ref().and_then(|g| g.large.as_ref()).map(|l| l.file.as_str())
    }

    /// The pictures the tags are of: the one seen large, else those chosen.
    pub(crate) fn subjects(&self) -> Vec<String> {
        match (self.large(), &self.gallery) {
            (Some(f), _) => vec![f.to_string()],
            (None, Some(g)) => g.chosen.iter().cloned().collect(),
            (None, None) => Vec::new(),
        }
    }

    fn having(&self, to: Use) -> Having {
        let one = |t: &String| (t.clone(), 1);
        match to {
            Use::Keep => (1, self.shelf.picked.iter().map(one).collect()),
            Use::Show => (1, self.gallery.iter().flat_map(|g| &g.filter.tags).map(one).collect()),
            Use::Give(n) => {
                let mut have = std::collections::HashMap::new();
                for t in self.subjects().iter().flat_map(|f| self.shelf.tags_of(f)) {
                    *have.entry(t.clone()).or_default() += 1;
                }
                (n, have)
            }
        }
    }

    /// A tag clicked, or picked by Enter.
    pub(crate) fn use_tag(&mut self, name: &str) {
        let to = self.tags_use();
        match (to, &mut self.gallery) {
            (Use::Keep, _) => flip(&mut self.shelf.picked, name),
            (Use::Show, Some(g)) => {
                g.filter.bare = false;
                flip(&mut g.filter.tags, name);
            }
            (Use::Show, None) => {}
            (Use::Give(n), _) => {
                let take = self.having(to).1.get(name).is_some_and(|have| *have >= n);
                self.give(&[name.to_string()], take);
            }
        }
    }

    /// A set clicked: those tags and no other picked, or shown; given to the pictures chosen.
    pub(crate) fn use_set(&mut self, set: &[String]) {
        match (self.tags_use(), &mut self.gallery) {
            (Use::Keep, _) => self.shelf.picked = set.iter().cloned().collect(),
            (Use::Show, Some(g)) => {
                g.filter.bare = false;
                g.filter.tags = set.iter().cloned().collect();
            }
            (Use::Show, None) => {}
            (Use::Give(_), _) => self.give(set, false),
        }
    }
}

/// Whether a set is what is picked now, neither more nor less.
fn are_on((all, have): &Having, set: &[String]) -> bool {
    have.len() == set.len() && set.iter().all(|t| have.get(t).is_some_and(|n| n >= all))
}

fn flip(set: &mut std::collections::BTreeSet<String>, name: &str) {
    if !set.remove(name) {
        set.insert(name.to_string());
    }
}

/// What the last thing done to the pictures' tags was, in words, for the icon that undoes it.
pub fn undone(what: &crate::resources::Change, take: bool) -> String {
    let with: std::collections::BTreeSet<&str> = what.iter().flat_map(|(_, w)| w).map(String::as_str).collect();
    let with = with.into_iter().collect::<Vec<_>>().join(", ");
    let n = plural(what.len() as u64, "picture");
    if take { format!("Undo: give {with} back to {n}") } else { format!("Undo: take {with} from {n}") }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page::HELP;

    fn tag(name: &str) -> Tag {
        Tag { name: name.into(), about: String::new(), asked: false, count: 1 }
    }

    #[test]
    fn enter_picks_the_tag_so_named_else_the_first_that_begins_so() {
        let tags = ["Pod Room", "Engine Pods", "Pod", "Gate"].map(tag);
        let pick = |typed: &str| first(&finds(&tags, typed), typed).map(|t| t.name.clone());
        assert_eq!(finds(&tags, "").iter().map(|t| t.name.as_str()).collect::<Vec<_>>(), ["Engine Pods", "Gate", "Pod", "Pod Room"]);
        assert_eq!(pick("pod").as_deref(), Some("Pod"));
        assert_eq!(pick("pod r").as_deref(), Some("Pod Room"));
        assert_eq!(pick("ngi").as_deref(), Some("Engine Pods"));
        assert_eq!(pick("DHD"), None);
        assert!(!HELP.part("Tags").is_empty());
    }
}
