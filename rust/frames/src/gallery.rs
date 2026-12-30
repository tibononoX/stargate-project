//! The show's resources seen (the owner, 2026-12-22: "tags [...] that I can assign a picture or frame selection to"): every picture in
//! them, those put in by hand too, as tiles with their tags and their episode under; all, or those with every tag asked for, of one video,
//! or with no tag. A click chooses a picture, a double click shows it large (`large`). Each tile's picture read by ffmpeg (any of
//! `resources::KINDS`) at one size, in four threads, each once, as it comes into view; as many kept on the card as the tool's budget gives them. The
//! folder listed in a thread; dropped, it waits for nothing.
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::{Arc, Condvar, Mutex};

use egui::{Align2, Color32, Rect, Sense, Stroke, StrokeKind, TextureHandle, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use crate::bar;
use crate::grid::fitted;
use crate::large::Large;
use crate::probe::Tools;
use crate::resources::{self, Shelf};
use crate::select::{Clicks, Held};
use crate::spacing::time_written;
use crate::{Msg, Sent};

/// The pictures' size as read, pixels: each fitted in it, the rest clear.
pub const THUMB: [u32; 2] = [384, 216];

/// How many pictures a budget of pixels holds, one at least.
pub fn held(pixels: u64) -> usize {
    usize::try_from(pixels / (u64::from(THUMB[0]) * u64::from(THUMB[1]))).unwrap_or(usize::MAX).max(1)
}

/// A picture to read, and the size it is fitted in, pixels.
pub type Wanted = (String, [u32; 2]);

struct Queue {
    wanted: VecDeque<Wanted>,
    /// Those being read: asked again meanwhile, not read twice.
    reading: Vec<Wanted>,
    closed: bool,
}

/// How many threads read the pictures.
const READERS: usize = 4;

/// The threads that read them.
struct Reader {
    queue: Arc<(Mutex<Queue>, Condvar)>,
}

impl Reader {
    fn new(tools: &Tools, root: PathBuf, sent: &Sent) -> Reader {
        let queue = Arc::new((Mutex::new(Queue { wanted: VecDeque::new(), reading: Vec::new(), closed: false }), Condvar::new()));
        for _ in 0..READERS {
            let (queue, tools, root, sent) = (queue.clone(), tools.clone(), root.clone(), sent.clone());
            std::thread::spawn(move || {
                while let Some((file, size)) = next(&queue) {
                    let rgba = read(&tools, &root.join(&file), size);
                    sent(Msg::Thumb(file.clone(), size, rgba));
                    if let Ok(mut q) = queue.0.lock() {
                        q.reading.retain(|r| (&r.0, r.1) != (&file, size));
                    }
                }
            });
        }
        Reader { queue }
    }

    /// What is wanted now, in place of what was and is not begun.
    fn want(&self, files: Vec<Wanted>) {
        let (lock, wake) = &*self.queue;
        if let Ok(mut q) = lock.lock() {
            q.wanted = files.into_iter().filter(|f| !q.reading.contains(f)).collect();
            wake.notify_all();
        }
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        let (lock, wake) = &*self.queue;
        if let Ok(mut q) = lock.lock() {
            q.wanted.clear();
            q.closed = true;
        }
        // (A thread reading a picture ends once it is read; none is waited for.)
        wake.notify_all();
    }
}

fn next(queue: &(Mutex<Queue>, Condvar)) -> Option<Wanted> {
    let (lock, wake) = queue;
    let mut q = lock.lock().ok()?;
    loop {
        if q.closed {
            return None;
        }
        if let Some(f) = q.wanted.pop_front() {
            q.reading.push(f.clone());
            return Some(f);
        }
        q = wake.wait(q).ok()?;
    }
}

/// ffmpeg's arguments for a picture fitted in a size, as RGBA, the rest clear.
pub fn arguments(path: &std::path::Path, [w, h]: [u32; 2]) -> Vec<String> {
    let mut a: Vec<String> = ["-v", "error", "-nostdin", "-i"].map(String::from).to_vec();
    a.push(path.to_string_lossy().into_owned());
    a.extend(["-frames:v", "1", "-vf"].map(String::from));
    a.push(format!("scale={w}:{h}:force_original_aspect_ratio=decrease,format=rgba,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2:color=black@0"));
    a.extend(["-f", "rawvideo", "-pix_fmt", "rgba", "-"].map(String::from));
    a
}

/// A picture read at a size; none if ffmpeg can't.
fn read(tools: &Tools, path: &std::path::Path, [w, h]: [u32; 2]) -> Option<Vec<u8>> {
    let out = tools.command("ffmpeg").args(arguments(path, [w, h])).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    (out.stdout.len() == (w * h * 4) as usize).then_some(out.stdout)
}

/// What a click asked of a picture: what it does to those chosen, `select`.
enum Clicked {
    Choose(Held),
    Open,
}

/// Which pictures are shown, by where they come from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Whence {
    #[default]
    All,
    /// Pasted, or put in by hand.
    Elsewhere,
    /// Frames of this video, by its name as shown.
    Video(String),
}

/// The pictures asked for: those with every one of these tags, or with none, from there.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    pub tags: BTreeSet<String>,
    pub bare: bool,
    pub whence: Whence,
}

/// The pictures shown, and what they are counted by, made again when what is asked for or what is there changes.
#[derive(Default)]
struct Sifted {
    by: Filter,
    files: Vec<String>,
    /// Of those shown, how many have each tag.
    tags: HashMap<String, usize>,
    /// Every video some picture is of, how many; those of elsewhere; those with no tag.
    videos: BTreeMap<String, usize>,
    elsewhere: usize,
    bare: usize,
}

pub struct Gallery {
    pub root: PathBuf,
    pub files: Vec<String>,
    pub chosen: BTreeSet<String>,
    /// Where a run starts, what a double click undoes.
    clicks: Clicks<String>,
    pub filter: Filter,
    sifted: Sifted,
    /// What is there changed since it was sifted.
    pub stale: bool,
    /// The picture seen large.
    pub large: Option<Large>,
    /// The picture to scroll to: the one last seen large.
    focus: Option<String>,
    pictures: HashMap<String, TextureHandle>,
    failed: BTreeSet<String>,
    /// The pictures last seen first: those let go when too many are kept.
    seen: VecDeque<String>,
    asked: Vec<Wanted>,
    reader: Reader,
    /// The pictures kept on the card at most (`held`).
    most: usize,
}

impl Gallery {
    /// The resources in `root`, listed in a thread (`list`); their pictures read as they come into view.
    pub fn new(tools: &Tools, root: PathBuf, sent: &Sent) -> Gallery {
        let reader = Reader::new(tools, root.clone(), sent);
        resources::list(root.clone(), sent);
        Gallery {
            root,
            files: Vec::new(),
            chosen: BTreeSet::new(),
            clicks: Clicks::default(),
            filter: Filter::default(),
            sifted: Sifted::default(),
            stale: true,
            large: None,
            focus: None,
            pictures: HashMap::new(),
            failed: BTreeSet::new(),
            seen: VecDeque::new(),
            asked: Vec::new(),
            reader,
            most: held(crate::app::BUDGET / 4),
        }
    }

    /// The pictures listed again, in a thread (some put in by hand, some kept); then `Msg::Listed`.
    pub fn list(&self, sent: &Sent) {
        resources::list(self.root.clone(), sent);
    }

    /// The pictures listed: those read before kept, those that failed tried again.
    pub fn listed(&mut self, files: Vec<String>) {
        if self.files != files {
            self.clicks.reset();
            self.files = files;
        }
        let files: BTreeSet<&String> = self.files.iter().collect();
        self.chosen.retain(|c| files.contains(c));
        self.pictures.retain(|f, _| files.contains(f));
        self.seen.retain(|f| files.contains(f));
        self.failed.clear();
        self.asked.clear();
        self.stale = true;
    }

    /// The pictures shown: those the filter lets through.
    pub fn shown(&self, shelf: &Shelf) -> Vec<String> {
        self.files.iter().filter(|f| lets(&self.filter, shelf, f)).cloned().collect()
    }

    /// Those shown found again, and counted, if what is there or what is asked for changed; asked for anew, those chosen that aren't shown
    /// any more are let go, so nothing out of sight is tagged.
    pub fn sift(&mut self, shelf: &Shelf) {
        let anew = self.sifted.by != self.filter;
        if !self.stale && !anew {
            return;
        }
        let mut s = Sifted { by: self.filter.clone(), files: self.shown(shelf), ..Default::default() };
        for f in &self.files {
            let k = shelf.of(f);
            s.bare += usize::from(k.is_none_or(|k| k.tags.is_empty()));
            match k.and_then(|k| k.of.as_ref()) {
                Some(o) => *s.videos.entry(o.name.clone()).or_default() += 1,
                None => s.elsewhere += 1,
            }
        }
        for t in s.files.iter().flat_map(|f| shelf.tags_of(f)) {
            *s.tags.entry(t.clone()).or_default() += 1;
        }
        if anew {
            let shown: BTreeSet<&String> = s.files.iter().collect();
            self.chosen.retain(|c| shown.contains(c));
            self.clicks.reset();
            self.focus = s.files.first().cloned();
        }
        (self.sifted, self.stale) = (s, false);
    }

    /// The pictures shown, as last sifted.
    pub fn files_shown(&self) -> &[String] {
        &self.sifted.files
    }

    /// Of those shown, how many have this tag.
    pub fn having(&self, tag: &str) -> usize {
        self.sifted.tags.get(tag).copied().unwrap_or(0)
    }

    /// The videos some picture is of, each with how many.
    pub fn videos(&self) -> &BTreeMap<String, usize> {
        &self.sifted.videos
    }

    /// How many are of elsewhere, how many have no tag.
    pub fn counts(&self) -> (usize, usize) {
        (self.sifted.elsewhere, self.sifted.bare)
    }

    /// All those shown chosen.
    pub fn choose_all(&mut self) {
        self.chosen = self.sifted.files.iter().cloned().collect();
        self.clicks.reset();
    }

    /// The picture seen large let go, the tiles scrolled to it.
    pub fn shut(&mut self) {
        if let Some(l) = self.large.take() {
            self.focus = Some(l.file);
        }
    }

    /// The pictures kept on the card held under a budget of pixels: the least lately seen let go.
    pub fn limit(&mut self, pixels: u64) {
        self.most = held(pixels);
        self.fit();
    }

    fn fit(&mut self) {
        while self.seen.len() > self.most {
            if let Some(old) = self.seen.pop_front() {
                self.pictures.remove(&old);
            }
        }
    }

    /// How many pictures are on the card.
    pub fn count(&self) -> usize {
        self.pictures.len()
    }

    /// A picture's tile, if it is on the card.
    pub fn tile_of(&self, file: &str) -> Option<egui::TextureId> {
        self.pictures.get(file).map(|t| t.id())
    }

    /// A picture read, or not; at a tile's size, or at the large one's.
    pub fn take(&mut self, ctx: &egui::Context, file: String, size: [u32; 2], rgba: Option<Vec<u8>>) {
        let texture = rgba.map(|rgba| {
            let image = egui::ColorImage::from_rgba_unmultiplied(size.map(|s| s as usize), &rgba);
            ctx.load_texture(format!("resource {file}"), image, egui::TextureOptions::LINEAR)
        });
        if size != THUMB {
            if let Some(l) = &mut self.large {
                l.take(file, size, texture);
            }
            return;
        }
        let Some(t) = texture else {
            self.failed.insert(file);
            return;
        };
        self.pictures.insert(file.clone(), t);
        self.seen.retain(|s| *s != file);
        self.seen.push_back(file);
        self.fit();
    }

    /// What is wanted of the threads, if it changed.
    pub fn want(&mut self, wanted: Vec<Wanted>) {
        if wanted != self.asked {
            self.reader.want(wanted.clone());
            self.asked = wanted;
        }
    }

    /// The gallery in `r`, tiles `tile` wide; the pictures chosen by its clicks (`select`), the one a double click opens seen large.
    pub fn ui(&mut self, ui: &mut Ui, r: Rect, tile: f32, shelf: &Shelf) {
        self.sift(shelf);
        let shown = std::mem::take(&mut self.sifted.files);
        let gap = 0.6 * UNIT;
        // (Laid beside the scroll bar, always there.)
        let (cols, tile) = fitted(r.width() - 2.0 * gap - bar::WIDTH - bar::MARGIN, tile, gap);
        let cols = cols as usize;
        let tile_h = (tile * THUMB[1] as f32 / THUMB[0] as f32).round();
        let under = 2.8 * UNIT;
        let rows = shown.len().div_ceil(cols);
        let mut clicked = None;
        let (mut wanted, mut in_view) = (Vec::new(), 0);
        if shown.is_empty() {
            let words = if self.files.is_empty() { "No picture in the resources yet" } else { "No picture is all of these" };
            ui.painter().text(r.center(), Align2::CENTER_CENTER, words, look::read(1.1), look::SECOND);
        }
        let row_h = tile_h + under + gap;
        let whole = rows as f32 * row_h;
        let place = |i: usize| (i / cols) as f32 * row_h + tile_h / 2.0;
        let places: Vec<f32> =
            if self.chosen.is_empty() { Vec::new() } else { shown.iter().enumerate().filter(|(_, f)| self.chosen.contains(*f)).map(|(i, _)| place(i)).collect() };
        let bar_id = egui::Id::NULL.with("frames-resources-bar");
        let to = self.focus.take().and_then(|f| shown.iter().position(|s| *s == f));
        ui.scope_builder(egui::UiBuilder::new().max_rect(r.shrink(gap / 2.0)), |ui| {
            bar::styled(ui);
            let snap = bar::snapped(ui, bar_id, whole, &places);
            let mut area = egui::ScrollArea::vertical().id_salt("resources").auto_shrink(false);
            if let Some(i) = to {
                area = area.vertical_scroll_offset(((i / cols) as f32 * row_h - (r.height() - row_h) / 2.0).max(0.0));
            } else if let Some((offset, _)) = snap {
                area = area.vertical_scroll_offset(offset);
            }
            let out = area.show_rows(ui, row_h, rows, |ui, range| {
                for row in range {
                    let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), tile_h + under + gap), Sense::hover());
                    for c in 0..cols {
                        let Some(file) = shown.get(row * cols + c) else { break };
                        let at = Rect::from_min_size(pos2(line.left() + gap / 2.0 + c as f32 * (tile + gap), line.top()), vec2(tile, tile_h));
                        if let Some(k) = self.one(ui, at, file, shelf, under) {
                            clicked = Some((row * cols + c, k));
                        }
                        // (No more in view read than the card keeps: those read would let go of those in view, read again.)
                        in_view += 1;
                        if in_view <= self.most && !self.pictures.contains_key(file) && !self.failed.contains(file) {
                            wanted.push((file.clone(), THUMB));
                        }
                    }
                }
                ui.clip_rect()
            });
            bar::fading(ui, out.inner, &out.state, out.content_size.y);
            // (The pictures chosen marked on the bar; the one snapped to, lit.)
            let on = bar::rect(out.inner_rect, ui.max_rect());
            bar::remember(ui, bar_id, on, out.inner_rect.height());
            bar::marks(ui, on, whole, places.iter().map(|p| (*p, look::GREEN)));
            if let Some((_, p)) = snap {
                bar::lit(ui, on, whole, p);
            }
        });
        self.want(wanted);
        match clicked {
            Some((i, Clicked::Choose(held))) => {
                self.clicks.click(&mut self.chosen, i as u64, held, |k| usize::try_from(k).ok().and_then(|k| shown.get(k).cloned()));
            }
            Some((i, Clicked::Open)) => {
                self.clicks.opened(&mut self.chosen, i as u64);
                self.large = shown.get(i).map(|f| Large::new(f.clone(), i));
            }
            None => {}
        }
        self.sifted.files = shown;
    }

    fn one(&mut self, ui: &mut Ui, r: Rect, file: &str, shelf: &Shelf, under: f32) -> Option<Clicked> {
        let kept = shelf.of(file);
        let tags = shelf.tags_of(file);
        let seen = ui.interact(r, ui.scope_id().with(file), Sense::click()).on_hover_ui(|ui| {
            ui.set_max_width(24.0 * UNIT);
            for words in [tags.join(", "), kept.map_or_else(String::new, |k| k.note.clone()), file.to_string()].into_iter().filter(|w| !w.is_empty()) {
                ui.label(egui::RichText::new(words).font(look::read(0.95)).color(look::TEXT));
            }
        });
        let p = ui.painter();
        p.rect_filled(r, 0.0, Color32::from_rgb(0x03, 0x10, 0x1a));
        match self.pictures.get(file) {
            Some(t) => {
                p.image(t.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                if let Some(at) = self.seen.iter().position(|s| s == file) {
                    let s = self.seen.remove(at).unwrap_or_default();
                    self.seen.push_back(s);
                }
            }
            None if self.failed.contains(file) => {
                p.text(r.center(), Align2::CENTER_CENTER, "Can't be read", look::read(0.9), look::SECOND);
            }
            None => {}
        }
        let chosen = self.chosen.contains(file);
        let edge = if chosen {
            Stroke::new(3.0, look::GREEN)
        } else if seen.hovered() {
            Stroke::new(1.0, look::CYAN)
        } else {
            Stroke::new(1.0, look::faded(look::LINE, 0.3))
        };
        p.rect_stroke(r, 0.0, edge, StrokeKind::Inside);
        let words = if tags.is_empty() { ("no tag".to_string(), look::AMBER) } else { (tags.join(", "), look::LIME) };
        let line = |text: String, y: f32, size: f32, c| {
            let g = ui.painter().layout_job(shortened(text, look::read(size), c, r.width()));
            ui.painter().galley(pos2(r.left(), y), g, c);
        };
        line(words.0, r.bottom() + 0.2 * UNIT, 0.95, words.1);
        line(whence(file, kept.and_then(|k| k.of.as_ref())), r.bottom() + 0.2 * UNIT + under / 2.0, 0.85, look::SECOND);
        if seen.double_clicked() {
            Some(Clicked::Open)
        } else if seen.clicked() {
            Some(Clicked::Choose(Held::at_click(ui)))
        } else {
            None
        }
    }

    /// A picture opened in Windows' own viewer.
    pub fn open(&self, file: &str) {
        std::process::Command::new("explorer").arg(self.root.join(file)).spawn().ok();
    }
}

/// Whether a picture is one asked for.
fn lets(by: &Filter, shelf: &Shelf, file: &str) -> bool {
    let kept = shelf.of(file);
    let tags = shelf.tags_of(file);
    let from = match &by.whence {
        Whence::All => true,
        Whence::Elsewhere => kept.is_none_or(|k| k.of.is_none()),
        Whence::Video(v) => kept.and_then(|k| k.of.as_ref()).is_some_and(|o| o.name == *v),
    };
    from && if by.bare { tags.is_empty() } else { by.tags.iter().all(|w| tags.iter().any(|t| t.eq_ignore_ascii_case(w))) }
}

/// Where a picture is from, in a line: its time first, then its video; else its file's name.
pub fn whence(file: &str, of: Option<&resources::Of>) -> String {
    of.map_or_else(|| file.rsplit('/').next().unwrap_or(file).to_string(), |o| format!("{}  {}", time_written(o.seconds, ':'), o.name))
}

/// Words on one line, "…" at its end where they are longer than `width`.
pub fn shortened(text: String, font: egui::FontId, c: Color32, width: f32) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::simple_singleline(text, font, c);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(1.0));
    job
}
