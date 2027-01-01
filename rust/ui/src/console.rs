//! The console: a line at the bottom of the screen to type a command in, opened by the key left of 1 (docs/rust-plan/36-the-console.md). What may be typed is told over it as one types, and
//! what it was answered over that; Tab completes it, the rest is told in grey, as in a good terminal. It knows no command: what fits the line is told to it (`fits`), what was typed is asked of the game (`Asked::typed`).
use egui::text::{CCursor, CCursorRange};
use egui::{Align2, Color32, Id, Rect, Sense, Ui, pos2, vec2};
use sim::binds::Key;

use crate::Input;
use crate::look::{self, UNIT};

/// What may be typed next: the whole line as it would be (none: what is to come is told alone, a figure), as it is listed, what it does.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fit {
    pub line: String,
    pub as_in: String,
    pub says: String,
}
/// So many lines given are kept, and so many answers.
const PAST: usize = 50;
const SAID: usize = 20;
/// An answer is read still so long after it came, s, the console shut.
const LASTS: f64 = 7.0;
const WIDE: f32 = 50.0;
/// Its right side, units from the view's left.
pub(crate) const RIGHT: f32 = 1.5 + WIDE;
const ROW: f32 = 1.5;
/// So many of what fits are seen at once.
const ROWS: usize = 8;

/// A name as it is compared: no care for capitals, dashes or quotes.
pub fn bare(s: &str) -> String {
    s.to_lowercase().chars().filter(|c| !matches!(c, '-' | '\'' | '\u{2019}' | '"')).collect()
}

struct Said {
    line: String,
    went: Result<String, String>,
    at: f64,
}
#[derive(Default)]
pub struct Console {
    open: bool,
    line: String,
    /// The lines given before, the last one last; which of them is shown, and what was being typed then.
    past: Vec<String>,
    back: Option<usize>,
    typed: String,
    said: Vec<Said>,
    fits: Vec<Fit>,
    /// Its first word is a command.
    whole: bool,
    /// The one of those gone to by Tab, the line then its own; what was typed before; the first row seen.
    chosen: Option<usize>,
    before: String,
    top: usize,
    /// Tab pressed, what fits not told yet for the line as it is.
    tabbed: bool,
    shift: bool,
    /// Whether one types at the line's end.
    at_end: bool,
    /// What those were last told for.
    asked_for: Option<String>,
    /// The line was written by itself: its end is where one goes on.
    ends: bool,
    /// The program's clock at the last frame, s.
    now: f64,
}
impl Console {
    pub fn is_open(&self) -> bool {
        self.open
    }
    /// The line as it is typed, once, when it is another than what fits was last told for. (Gone through their list, they stay those of what was typed.)
    pub fn wants(&mut self) -> Option<&str> {
        if self.chosen.and_then(|k| self.fits.get(k)).is_some_and(|f| f.line == self.line) {
            return None;
        }
        self.chosen = None;
        if !self.open || self.fresh() {
            return None;
        }
        self.asked_for = Some(self.line.clone());
        Some(&self.line)
    }
    fn fresh(&self) -> bool {
        self.asked_for.as_ref() == Some(&self.line)
    }
    /// What fits it, the likeliest first; `whole`: its first word is a command.
    pub fn told(&mut self, fits: Vec<Fit>, whole: bool) {
        (self.fits, self.whole, self.top) = (fits, whole, 0);
        if std::mem::take(&mut self.tabbed) {
            self.completes();
        }
    }
    /// What a line given came to.
    pub fn answered(&mut self, line: &str, went: Result<String, String>) {
        let told = |w: String| w.chars().next().map_or(String::new(), |c| c.to_uppercase().chain(w.chars().skip(1)).collect());
        self.said.push(Said { line: line.into(), went: went.map(told).map_err(told), at: self.now });
        if self.said.len() > SAID {
            self.said.remove(0);
        }
    }
    pub fn shut(&mut self) {
        self.open = false;
    }
    fn opened(&mut self) {
        *self = Console { open: true, past: std::mem::take(&mut self.past), said: std::mem::take(&mut self.said), now: self.now, ..Console::default() };
    }
    fn write(&mut self, line: String) {
        (self.line, self.ends) = (line, true);
    }
    /// A frame's keys, `own` the one that opens and shuts it; `may`: nothing else has the screen. The line given, if one is. Open, it takes every key: the field is left those it writes by.
    pub(crate) fn keys(&mut self, input: &mut Input, own: Key, may: bool) -> Option<String> {
        self.now = input.time;
        for (k, down) in &input.keys {
            if matches!(k.code(), "ShiftLeft" | "ShiftRight") {
                self.shift = *down;
            }
        }
        if !may {
            self.open = false;
            return None;
        }
        let mut given = None;
        for k in input.keys.iter().filter(|(_, down)| *down).map(|(k, _)| *k).collect::<Vec<_>>() {
            if self.open && k.code() == "Escape" && self.chosen.take().is_some() {
                let typed = std::mem::take(&mut self.before);
                self.write(typed);
                continue;
            }
            if k == own || (self.open && k.code() == "Escape") {
                // (The key types a letter of its own, which is none of the line's.)
                input.text.clear();
                if self.open {
                    self.shut()
                } else {
                    self.opened()
                }
                input.keys.clear();
                return given;
            }
            if self.open {
                match k.code() {
                    "Enter" | "NumpadEnter" => given = self.given().or(given),
                    "Tab" if self.chosen.is_some() => self.moves(!self.shift),
                    "Tab" if self.fresh() && input.text.is_empty() => self.completes(),
                    // (Letters of this very frame: once what fits them is told.)
                    "Tab" => self.tabbed = true,
                    "ArrowUp" | "ArrowDown" if self.chosen.is_some() => self.moves(k.code() == "ArrowDown"),
                    "ArrowUp" => self.goes(true),
                    "ArrowDown" => self.goes(false),
                    "ArrowRight" | "End" if self.at_end => {
                        if let Some(all) = self.rest().map(String::from) {
                            self.write(all);
                        }
                    }
                    _ => {}
                }
            }
        }
        if self.open {
            let past = self.fits.len().saturating_sub(ROWS);
            self.top = (self.top as f32 - input.wheel).round().clamp(0.0, past as f32) as usize;
            input.keys.retain(|(k, _)| matches!(k.code(), "Backspace" | "Delete" | "ArrowLeft" | "ArrowRight" | "Home" | "End"));
            (input.wheel, input.map) = (0.0, false);
            input.pad.clear();
            input.pushed.clear();
        }
        given
    }
    fn given(&mut self) -> Option<String> {
        // (A word gone to in the list, more to come after it: taken, and one goes on.)
        if self.chosen.take().is_some() && self.line.ends_with(' ') {
            self.ends = true;
            return None;
        }
        let line = std::mem::take(&mut self.line).trim().to_string();
        (self.back, self.ends) = (None, true);
        if line.is_empty() {
            return None;
        }
        self.past.retain(|p| *p != line);
        self.past.push(line.clone());
        if self.past.len() > PAST {
            self.past.remove(0);
        }
        Some(line)
    }
    /// Tab: what is certain of it written; where nothing more is, and several are left, the first of them gone to.
    fn completes(&mut self) {
        let all: Vec<&str> = self.fits.iter().map(|f| f.line.as_str()).filter(|l| !l.is_empty()).collect();
        let certain = match all[..] {
            [] => return,
            [one] => Some(one.to_string()),
            [first, ..] => {
                let same = |l: &str| first.chars().zip(l.chars()).take_while(|(a, b)| a.to_lowercase().eq(b.to_lowercase())).count();
                let n = all.iter().map(|l| same(l)).min().unwrap_or(0);
                let to: String = first.chars().take(n).collect();
                // (Never in the place of what was typed: "be pil" is no nearer as "be the ".)
                (n > self.line.chars().count() && bare(&to).starts_with(&bare(&self.line))).then_some(to)
            }
        };
        match certain {
            Some(to) => self.write(to),
            None => {
                self.before = self.line.clone();
                let last = if self.shift { self.fits.len() - 1 } else { 0 };
                self.takes(last);
            }
        }
    }
    /// The next of the list, or the one before: round and round.
    fn moves(&mut self, on: bool) {
        let n = self.fits.len();
        let k = self.chosen.unwrap_or(0);
        self.takes(if on { (k + 1) % n } else { (k + n - 1) % n });
    }
    /// One of those that fit gone to, seen in the list, the line its own.
    fn takes(&mut self, nth: usize) {
        if let Some(line) = self.fits.get(nth).map(|f| f.line.clone()).filter(|l| !l.is_empty()) {
            self.chosen = Some(nth);
            self.top = self.top.clamp((nth + 1).saturating_sub(ROWS), nth);
            self.write(line);
        }
    }
    /// The whole line it is likely to be: the last one given that begins so, else the likeliest of what fits.
    fn rest(&self) -> Option<&str> {
        if self.chosen.is_some() || self.line.trim().is_empty() {
            return None;
        }
        let goes_on = |l: &&str| begins(l, &self.line) && l.trim_end().chars().count() > self.line.chars().count();
        self.past.iter().rev().map(String::as_str).find(goes_on).or_else(|| self.fits.iter().map(|f| f.line.as_str()).filter(|_| !self.line.ends_with(' ')).find(goes_on))
    }
    /// The line given before the one shown, or after it, of those that begin as what was being typed: past the last, that.
    fn goes(&mut self, earlier: bool) {
        if self.back.is_none() {
            if !earlier {
                return;
            }
            self.typed = self.line.clone();
        }
        let at = self.back.unwrap_or(self.past.len());
        let fits = |k: &usize| begins(&self.past[*k], &self.typed);
        let to = if earlier { (0..at).rev().find(fits) } else { (at + 1..self.past.len()).find(fits) };
        match to {
            Some(k) => {
                self.back = Some(k);
                self.write(self.past[k].clone());
            }
            None if earlier => {}
            None => {
                self.back = None;
                let typed = std::mem::take(&mut self.typed);
                self.write(typed);
            }
        }
    }
    /// Those answers to be read now: all while it is open; shut, what came a moment ago.
    fn read(&self) -> &[Said] {
        let from = if self.open { 0 } else { self.said.iter().position(|s| self.now - s.at < LASTS).unwrap_or(self.said.len()) };
        &self.said[from..]
    }
    pub(crate) fn shows(&self) -> bool {
        self.open || !self.read().is_empty()
    }

    pub(crate) fn drawn(&mut self, ui: &mut Ui, screen: Rect) {
        let wide = (WIDE * UNIT).min(screen.width() - 3.0 * UNIT);
        let (left, bottom) = (screen.left() + 1.5 * UNIT, screen.bottom() - 1.5 * UNIT);
        let rows = self.fits.len().min(ROWS);
        let more = self.fits.len() - rows;
        let counted = if more > 0 { 1.2 * UNIT } else { 0.0 };
        let fits = if self.open { rows as f32 * ROW * UNIT + counted } else { 0.0 };
        let field = if self.open { 2.6 * UNIT } else { 0.0 };
        // (Its answers, laid out from the last one up.)
        let p = ui.painter().clone();
        let laid: Vec<_> = self
            .read()
            .iter()
            .map(|s| {
                let (words, c) = match &s.went {
                    Ok(w) => (w, look::TEXT),
                    Err(w) => (w, look::AMBER),
                };
                let all = if words.is_empty() { s.line.clone() } else { format!("{}\n{words}", s.line) };
                let mut job = egui::text::LayoutJob { wrap: egui::text::TextWrapping::wrap_at_width(wide - 2.0 * UNIT), ..Default::default() };
                let (first, rest) = all.split_at(s.line.len());
                job.append(first, 0.0, egui::TextFormat::simple(look::read(0.85), look::SECOND));
                job.append(rest, 0.0, egui::TextFormat::simple(look::read(0.9), c));
                p.layout_job(job)
            })
            .collect();
        let high: f32 = laid.iter().map(|g| g.size().y + 0.5 * UNIT).sum();
        let most = (0.6 * screen.height() - fits - field).max(4.0 * UNIT);
        let said = high.min(most);
        let r = Rect::from_min_max(pos2(left, bottom - said - fits - field - 0.9 * UNIT), pos2(left + wide, bottom));
        p.extend(look::framed(r, 1.0, look::glassed(ui)));
        let clip = Rect::from_min_size(r.left_top() + vec2(0.0, 0.45 * UNIT), vec2(wide, said));
        let within = p.with_clip_rect(clip);
        let mut y = clip.bottom();
        for g in laid.into_iter().rev() {
            y -= g.size().y + 0.5 * UNIT;
            within.galley(pos2(left + UNIT, y), g, look::TEXT);
        }
        look::goes_on(ui, clip, [high - said, 0.0]);
        if !self.open {
            return;
        }
        self.list(ui, Rect::from_min_size(pos2(left, clip.bottom()), vec2(wide, rows as f32 * ROW * UNIT)));
        if more > 0 {
            let at = pos2(r.right() - UNIT, clip.bottom() + fits - counted / 2.0);
            p.text(
                at,
                Align2::RIGHT_CENTER,
                self.chosen.map_or_else(|| self.fits.len().to_string(), |k| format!("{} of {}", k + 1, self.fits.len())),
                look::read(0.8),
                look::SECOND,
            );
        }
        self.field(ui, Rect::from_min_max(pos2(left + 0.6 * UNIT, r.bottom() - field + 0.2 * UNIT), pos2(r.right() - 0.6 * UNIT, r.bottom() - 0.4 * UNIT)));
    }
    /// What fits, a row each, the one gone to lit.
    fn list(&mut self, ui: &mut Ui, clip: Rect) {
        let p = ui.painter().with_clip_rect(clip);
        let (mut taken, rows) = (None, self.fits.len().min(ROWS));
        for (k, f) in self.fits.iter().enumerate().skip(self.top).take(rows) {
            let row = Rect::from_min_size(clip.left_top() + vec2(0.0, (k - self.top) as f32 * ROW * UNIT), vec2(clip.width(), ROW * UNIT));
            let over = ui.interact(row, Id::unique(("console fit", k)), Sense::click());
            let lit = self.chosen == Some(k);
            if lit || over.hovered() {
                p.rect_filled(row.shrink2(vec2(0.4 * UNIT, 0.0)), 0.0, look::faded(look::DEEP, if lit { 1.0 } else { 0.6 }));
            }
            if over.clicked() {
                taken = Some(k);
            }
            over.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &f.as_in));
            let cell = |text: &str, size: f32, c: Color32, wide: f32| {
                let mut job = egui::text::LayoutJob::simple_singleline(text.into(), look::read(size), c);
                job.wrap = egui::text::TextWrapping::truncate_at_width(wide);
                p.layout_job(job)
            };
            let at = |x: f32, g: &egui::Galley| pos2(row.left() + x, row.center().y - g.size().y / 2.0);
            let name = cell(&f.as_in, 0.95, if lit { look::CYAN } else { look::TEXT }, 15.0 * UNIT);
            let says = cell(&f.says, 0.9, look::SECOND, row.width() - 18.0 * UNIT);
            p.galley(at(UNIT, &name), name, look::TEXT);
            p.galley(at(17.0 * UNIT, &says), says, look::SECOND);
        }
        look::goes_on(ui, clip, [self.top, self.fits.len() - rows - self.top].map(|n| n as f32 * ROW * UNIT));
        if let Some(k) = taken {
            self.before = if self.chosen.is_some() { std::mem::take(&mut self.before) } else { self.line.clone() };
            self.takes(k);
        }
    }
    /// The line itself: its first word by whether it is a command; after it, in grey, what it is likely to be.
    fn field(&mut self, ui: &mut Ui, at: Rect) {
        let id = Id::unique("console line");
        if std::mem::take(&mut self.ends) {
            let mut state = egui::text_edit::TextEditState::load(ui.ctx(), id).unwrap_or_default();
            state.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(self.line.chars().count()))));
            state.store(ui.ctx(), id);
        }
        let word = match () {
            _ if self.whole => look::GREEN,
            _ if self.fits.is_empty() && self.fresh() => look::AMBER,
            _ => look::TEXT,
        };
        let mut layouter = |ui: &Ui, text: &dyn egui::TextBuffer, _: f32| {
            let text = text.as_str();
            let lead = text.len() - text.trim_start().len();
            let n = text[lead..].find(char::is_whitespace).map_or(text.len(), |n| lead + n);
            let mut job = egui::text::LayoutJob::default();
            job.append(&text[..n], 0.0, egui::TextFormat::simple(look::read(1.05), word));
            job.append(&text[n..], 0.0, egui::TextFormat::simple(look::read(1.05), look::TEXT));
            ui.painter().layout_job(job)
        };
        let mut within = ui.new_child(egui::UiBuilder::new().max_rect(at));
        let edit = egui::TextEdit::singleline(&mut self.line)
            .id(id)
            .font(look::read(1.05))
            .char_limit(200)
            .hint_text("Type a command")
            .desired_width(f32::INFINITY)
            .layouter(&mut layouter);
        let out = edit.show(&mut within);
        out.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Console"));
        out.response.request_focus();
        let n = self.line.chars().count();
        self.at_end = out.cursor_range.is_none_or(|c| c.primary.index.0 == n && c.is_empty());
        if let Some(rest) = self.rest().filter(|_| self.at_end) {
            let rest: String = rest.chars().skip(n).collect();
            within.painter().with_clip_rect(at).text(out.galley_pos + vec2(out.galley.size().x, 0.0), Align2::LEFT_TOP, rest, look::read(1.05), look::faded(look::SECOND, 0.55));
        }
    }
}
fn begins(line: &str, typed: &str) -> bool {
    line.to_lowercase().starts_with(&typed.to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    const OWN: Key = Key::of("Backquote");
    fn hit(c: &mut Console, code: &str, text: &str) -> (Option<String>, Input) {
        let mut i = Input { keys: vec![(Key::of(code), true)], text: text.into(), ..Input::default() };
        (c.keys(&mut i, OWN, true), i)
    }
    /// A line given, as if it had been typed.
    fn gives(c: &mut Console, line: &str) -> Option<String> {
        c.line = line.into();
        hit(c, "Enter", "").0
    }

    #[test]
    fn its_key_opens_and_shuts_it_and_types_nothing() {
        let mut c = Console::default();
        assert!(!hit(&mut c, "KeyW", "w").1.keys.is_empty() && !c.is_open(), "shut, the keys are the game's");
        let (_, i) = hit(&mut c, "Backquote", "²");
        assert!(c.is_open() && i.text.is_empty() && i.keys.is_empty());
        let (_, i) = hit(&mut c, "KeyW", "w");
        assert!(i.keys.is_empty() && i.text == "w", "open, what is typed alone is heard");
        hit(&mut c, "Backquote", "²");
        assert!(!c.is_open());
        hit(&mut c, "Backquote", "²");
        hit(&mut c, "Escape", "");
        assert!(!c.is_open());
        hit(&mut c, "Backquote", "²");
        c.keys(&mut Input::default(), OWN, false);
        assert!(!c.is_open(), "a world being opened shuts it");
    }
    #[test]
    fn the_lines_given_come_back_by_the_arrows() {
        let mut c = Console::default();
        hit(&mut c, "Backquote", "");
        assert_eq!(gives(&mut c, "  hour 18 "), Some("hour 18".into()));
        assert_eq!((gives(&mut c, "land"), gives(&mut c, "   ")), (Some("land".into()), None));
        gives(&mut c, "hour 6");
        for (code, line) in [
            ("ArrowUp", "hour 6"),
            ("ArrowUp", "land"),
            ("ArrowUp", "hour 18"),
            ("ArrowUp", "hour 18"),
            ("ArrowDown", "land"),
            ("ArrowDown", "hour 6"),
            ("ArrowDown", ""),
            ("ArrowDown", ""),
        ] {
            hit(&mut c, code, "");
            assert_eq!(c.line, line, "{code}");
        }
        c.line = "ho".into();
        for (code, line) in [("ArrowUp", "hour 6"), ("ArrowUp", "hour 18"), ("ArrowDown", "hour 6"), ("ArrowDown", "ho")] {
            hit(&mut c, code, "");
            assert_eq!(c.line, line, "those that begin as it is typed: {code}");
        }
        gives(&mut c, "hour 18");
        assert_eq!(c.past, ["land", "hour 6", "hour 18"], "each once");
    }
    /// The console with that typed, and what fits it told: lines, each whole.
    fn with(typed: &str, fits: &[&str]) -> Console {
        let mut c = Console::default();
        hit(&mut c, "Backquote", "");
        c.line = typed.into();
        assert_eq!(c.wants(), Some(typed));
        c.told(fits.iter().map(|l| Fit { line: (*l).into(), ..Fit::default() }).collect(), false);
        assert_eq!(c.wants(), None, "asked once");
        c
    }
    #[test]
    fn tab_writes_what_is_certain() {
        for (typed, fits, to) in [
            ("dia", &["dial "][..], "dial "),
            ("dial p4x6", &["dial P4X-639", "dial P4X-650"], "dial P4X-6"),
            ("dial chu", &["dial Chulak"], "dial Chulak"),
            ("dial p4x-636", &["dial Velona"], "dial Velona"),
            ("hour 1", &[""], "hour 1"),
            ("xyz", &[], "xyz"),
        ] {
            let mut c = with(typed, fits);
            hit(&mut c, "Tab", "");
            assert_eq!(c.line, to, "{typed}");
            assert_eq!(c.chosen, None);
        }
    }
    #[test]
    fn tab_goes_through_those_that_are_left() {
        let all = ["be the Tel'tak's pilot's seat", "be the pilot's seat", "be the pilot's other seat"];
        let mut c = with("be pil", &all);
        for (code, line) in [("Tab", all[0]), ("Tab", all[1]), ("ArrowDown", all[2]), ("Tab", all[0]), ("ArrowUp", all[2])] {
            hit(&mut c, code, "");
            assert_eq!(c.wants(), None, "{code}: the list stays");
            assert_eq!(c.line, line, "{code}");
        }
        hit(&mut c, "ShiftLeft", "");
        hit(&mut c, "Tab", "");
        assert_eq!(c.line, all[1], "Shift+Tab, back");
        hit(&mut c, "Escape", "");
        assert!(c.is_open() && c.line == "be pil", "what was typed given back first");
        hit(&mut c, "Tab", "");
        assert_eq!(c.line, all[2], "Shift held: from the last");
        assert_eq!(hit(&mut c, "Enter", "").0.as_deref(), Some(all[2]));
        // (A command's word gone to, more to come: Enter takes it.)
        let mut c = with("", &["help", "world "]);
        hit(&mut c, "Tab", "");
        hit(&mut c, "Tab", "");
        assert_eq!((hit(&mut c, "Enter", "").0, c.wants()), (None, Some("world ")));
    }
    /// Its last letters and Tab in one frame: completed once what fits them is told.
    #[test]
    fn tab_waits_for_what_fits_the_line_as_it_is() {
        let mut c = with("di", &["dial ", "distance "]);
        hit(&mut c, "Tab", "a");
        c.line.push('a');
        assert_eq!(c.wants(), Some("dia"));
        c.told(vec![Fit { line: "dial ".into(), ..Fit::default() }], false);
        assert_eq!(c.line, "dial ");
    }
    #[test]
    fn the_rest_in_grey_is_taken_by_the_right_arrow() {
        let mut c = with("dial c", &["dial Chulak"]);
        assert_eq!(c.rest(), Some("dial Chulak"));
        c.past = vec!["dial Cimmeria".into(), "land".into()];
        assert_eq!(c.rest(), Some("dial Cimmeria"), "what was given before goes first");
        assert_eq!(with("dial ", &["dial 865"]).rest(), None, "nothing of a name typed: none is likelier");
        c.at_end = false;
        hit(&mut c, "ArrowRight", "");
        assert_eq!(c.line, "dial c", "within the line it moves alone");
        c.at_end = true;
        hit(&mut c, "ArrowRight", "");
        assert_eq!((c.line.as_str(), c.rest()), ("dial Cimmeria", None));
    }
    #[test]
    fn a_long_list_follows_the_one_gone_to() {
        let all: Vec<String> = (0..30).map(|n| format!("world {}{n}", char::from(b'A' + n))).collect();
        let mut c = with("world ", &all.iter().map(String::as_str).collect::<Vec<_>>());
        for _ in 0..10 {
            hit(&mut c, "Tab", "");
        }
        assert_eq!((c.chosen, c.top), (Some(9), 2));
        hit(&mut c, "ShiftLeft", "");
        (0..10).for_each(|_| drop(hit(&mut c, "Tab", "")));
        assert_eq!((c.chosen, c.top), (Some(29), 22), "round by its end");
    }
    #[test]
    fn an_answer_is_read_a_while_once_it_is_shut() {
        let mut c = Console { now: 10.0, ..Console::default() };
        c.answered("hour 18", Ok("set".into()));
        assert!(c.shows() && c.said[0].went == Ok("Set".into()));
        c.now = 10.0 + LASTS + 0.1;
        assert!(!c.shows());
    }
}
