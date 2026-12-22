//! The show's resources seen (the owner, 2026-12-22: "tags [...] that I can assign a picture or frame selection to"): every picture in
//! them, those put in by hand too, as tiles with their tags under; all, those with every tag picked, or those with none. A click
//! chooses a picture, a double click opens it in Windows' viewer. Each tile's picture read by ffmpeg (any of `resources::KINDS`) at one
//! size, in two threads, as it comes into view; as many kept on the card as the tool's budget gives them. The folder listed in a thread;
//! dropped, it waits for nothing.
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::{Arc, Condvar, Mutex};

use egui::{Align2, Color32, Rect, Sense, Stroke, StrokeKind, TextureHandle, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use crate::bar;
use crate::probe::Tools;
use crate::resources::{self, Shelf};
use crate::select::{Clicks, Held};
use crate::{Msg, Sent};

/// The pictures' size as read, pixels: each fitted in it, the rest clear.
pub const THUMB: [u32; 2] = [384, 216];

/// How many pictures a budget of pixels holds, one at least.
pub fn held(pixels: u64) -> usize {
    usize::try_from(pixels / (u64::from(THUMB[0]) * u64::from(THUMB[1]))).unwrap_or(usize::MAX).max(1)
}

struct Queue {
    wanted: VecDeque<String>,
    closed: bool,
}

/// The two threads that read the pictures.
struct Reader {
    queue: Arc<(Mutex<Queue>, Condvar)>,
}

impl Reader {
    fn new(tools: &Tools, root: PathBuf, sent: &Sent) -> Reader {
        let queue = Arc::new((Mutex::new(Queue { wanted: VecDeque::new(), closed: false }), Condvar::new()));
        for _ in 0..2 {
            let (queue, tools, root, sent) = (queue.clone(), tools.clone(), root.clone(), sent.clone());
            std::thread::spawn(move || {
                while let Some(file) = next(&queue) {
                    let rgba = read(&tools, &root.join(&file));
                    sent(Msg::Thumb(file, rgba));
                }
            });
        }
        Reader { queue }
    }

    /// What is wanted now, in place of what was and is not begun.
    fn want(&self, files: Vec<String>) {
        let (lock, wake) = &*self.queue;
        if let Ok(mut q) = lock.lock() {
            q.wanted = files.into();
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

fn next(queue: &(Mutex<Queue>, Condvar)) -> Option<String> {
    let (lock, wake) = queue;
    let mut q = lock.lock().ok()?;
    loop {
        if q.closed {
            return None;
        }
        if let Some(f) = q.wanted.pop_front() {
            return Some(f);
        }
        q = wake.wait(q).ok()?;
    }
}

/// ffmpeg's arguments for a picture fitted in `THUMB`, as RGBA.
pub fn thumb_arguments(path: &std::path::Path) -> Vec<String> {
    let [w, h] = THUMB;
    let mut a: Vec<String> = ["-v", "error", "-nostdin", "-i"].map(String::from).to_vec();
    a.push(path.to_string_lossy().into_owned());
    a.extend(["-frames:v", "1", "-vf"].map(String::from));
    a.push(format!("scale={w}:{h}:force_original_aspect_ratio=decrease,format=rgba,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2:color=black@0"));
    a.extend(["-f", "rawvideo", "-pix_fmt", "rgba", "-"].map(String::from));
    a
}

/// A picture read at `THUMB`; none if ffmpeg can't.
fn read(tools: &Tools, path: &std::path::Path) -> Option<Vec<u8>> {
    let out = tools.command("ffmpeg").args(thumb_arguments(path)).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    let [w, h] = THUMB;
    (out.stdout.len() == (w * h * 4) as usize).then_some(out.stdout)
}

/// What a click asked of a picture: what it does to those chosen, `select`.
enum Clicked {
    Choose(Held),
    Open,
}

pub struct Gallery {
    pub root: PathBuf,
    pub files: Vec<String>,
    pub chosen: BTreeSet<String>,
    /// Where a run starts, what a double click undoes.
    clicks: Clicks<String>,
    /// Only the pictures with no tag.
    pub bare: bool,
    /// Only the pictures with every tag picked.
    pub only_picked: bool,
    pictures: HashMap<String, TextureHandle>,
    failed: BTreeSet<String>,
    /// The pictures last seen first: those let go when too many are kept.
    seen: VecDeque<String>,
    asked: Vec<String>,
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
            bare: false,
            only_picked: false,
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
        self.files = files;
        let files: BTreeSet<&String> = self.files.iter().collect();
        self.chosen.retain(|c| files.contains(c));
        self.clicks.reset();
        self.pictures.retain(|f, _| files.contains(f));
        self.seen.retain(|f| files.contains(f));
        self.failed.clear();
        self.asked.clear();
    }

    /// The pictures shown: all, or those with every tag picked, or those with none.
    pub fn shown(&self, shelf: &Shelf) -> Vec<String> {
        let picked = shelf.picked();
        self.files
            .iter()
            .filter(|f| {
                let has = shelf.tags_of(f);
                if self.bare { has.is_empty() } else { !self.only_picked || picked.iter().all(|p| has.iter().any(|h| h.eq_ignore_ascii_case(p))) }
            })
            .cloned()
            .collect()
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

    /// A picture read, or not.
    pub fn take(&mut self, ctx: &egui::Context, file: String, rgba: Option<Vec<u8>>) {
        let Some(rgba) = rgba else {
            self.failed.insert(file);
            return;
        };
        let [w, h] = THUMB;
        let image = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
        let t = ctx.load_texture(format!("resource {file}"), image, egui::TextureOptions::LINEAR);
        self.pictures.insert(file.clone(), t);
        self.seen.retain(|s| *s != file);
        self.seen.push_back(file);
        self.fit();
    }

    /// The gallery in `r`, tiles `tile` wide; the pictures chosen by its clicks (`select`), the one to open by a double click.
    pub fn ui(&mut self, ui: &mut Ui, r: Rect, tile: f32, shelf: &Shelf) -> Option<String> {
        let shown = self.shown(shelf);
        let gap = 0.6 * UNIT;
        let tile = tile.min(r.width() - 2.0 * gap).max(UNIT);
        let tile_h = (tile * THUMB[1] as f32 / THUMB[0] as f32).round();
        let under = 2.8 * UNIT;
        // (Laid beside the scroll bar, always there.)
        let cols = (((r.width() - 2.0 * gap - bar::WIDTH - bar::MARGIN) / (tile + gap)).floor() as usize).max(1);
        let rows = shown.len().div_ceil(cols);
        let mut clicked = None;
        let (mut wanted, mut in_view) = (Vec::new(), 0);
        if shown.is_empty() {
            let words = if self.files.is_empty() { "No picture in the resources yet" } else { "No picture has these tags" };
            ui.painter().text(r.center(), Align2::CENTER_CENTER, words, look::read(1.1), look::SECOND);
        }
        let row_h = tile_h + under + gap;
        let whole = rows as f32 * row_h;
        let places: Vec<f32> = shown.iter().enumerate().filter(|(_, f)| self.chosen.contains(*f)).map(|(i, _)| (i / cols) as f32 * row_h + tile_h / 2.0).collect();
        let bar_id = egui::Id::NULL.with("frames-resources-bar");
        ui.scope_builder(egui::UiBuilder::new().max_rect(r.shrink(gap / 2.0)), |ui| {
            bar::styled(ui);
            let snap = bar::snapped(ui, bar_id, whole, &places);
            let mut area = egui::ScrollArea::vertical().id_salt("resources").auto_shrink(false);
            if let Some((offset, _)) = snap {
                area = area.vertical_scroll_offset(offset);
            }
            let out = area.show_rows(ui, row_h, rows, |ui, range| {
                for row in range {
                    let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), tile_h + under + gap), Sense::hover());
                    for c in 0..cols {
                        let Some(file) = shown.get(row * cols + c) else { break };
                        let at = Rect::from_min_size(pos2(line.left() + gap / 2.0 + c as f32 * (tile + gap), line.top()), vec2(tile, tile_h));
                        if let Some(k) = self.one(ui, at, file, shelf.tags_of(file), under) {
                            clicked = Some(((row * cols + c) as u64, k));
                        }
                        // (No more in view read than the card keeps: those read would let go of those in view, read again.)
                        in_view += 1;
                        if in_view <= self.most && !self.pictures.contains_key(file) && !self.failed.contains(file) {
                            wanted.push(file.clone());
                        }
                    }
                }
            });
            // (The pictures chosen marked on the bar; the one snapped to, lit.)
            let on = bar::rect(out.inner_rect, ui.max_rect());
            bar::remember(ui, bar_id, on, out.inner_rect.height());
            bar::marks(ui, on, whole, places.iter().map(|p| (*p, look::GREEN)));
            if let Some((_, p)) = snap {
                bar::lit(ui, on, whole, p);
            }
        });
        if wanted != self.asked {
            self.reader.want(wanted.clone());
            self.asked = wanted;
        }
        match clicked {
            Some((i, Clicked::Choose(held))) => {
                self.clicks.click(&mut self.chosen, i, held, |k| usize::try_from(k).ok().and_then(|k| shown.get(k).cloned()));
                None
            }
            Some((i, Clicked::Open)) => {
                self.clicks.opened(&mut self.chosen, i);
                usize::try_from(i).ok().and_then(|i| shown.get(i).cloned())
            }
            None => None,
        }
    }

    fn one(&mut self, ui: &mut Ui, r: Rect, file: &str, tags: &[String], under: f32) -> Option<Clicked> {
        let seen = ui.interact(r, ui.scope_id().with(file), Sense::click()).on_hover_text(file);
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
        let w = r.width();
        let line = |text: &str, y: f32, font, c| {
            let g = ui.painter().layout(text.to_string(), font, c, w);
            let shown = Rect::from_min_size(pos2(r.left(), y), vec2(w, 1.15 * UNIT));
            ui.painter().with_clip_rect(shown).galley(shown.min, g, c);
        };
        line(&words.0, r.bottom() + 0.2 * UNIT, look::read(0.95), words.1);
        let name = file.rsplit('/').next().unwrap_or(file);
        line(name, r.bottom() + 0.2 * UNIT + under / 2.0, look::read(0.85), look::SECOND);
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
