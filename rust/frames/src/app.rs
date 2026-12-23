//! The tool's one door, `FrameTiles`: its state and its screen (the video opened, the spacing and the tiles' size, the shots' scores, the
//! frames chosen, the large view), laid out as the gate room's computer (`ui::look`): the header, the settings down the left, the tiles, the
//! figures along the bottom; under its least size, all in one column that scrolls. Whatever window holds it, its runner or the editor to
//! come (docs/ascended-editor-plan, part 03 §5), only calls `ui`, inside the rect it is given: its threads wake that window through egui
//! (`Context::request_repaint`), and what they sent is taken in at the next frame. No frame waits: the disk and ffmpeg are the threads'.
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};

use egui::{Rect, Sense, Ui, UiBuilder, pos2, vec2};
use ui::look::{self, UNIT};

use crate::decode::{Decoder, Run};
use crate::gallery::{self, Gallery};
use crate::grid::{self, Clicked, Kept};
use crate::probe::{Tools, Video, probe};
use crate::resources::{self, Shelf};
use crate::scan::Scan;
use crate::select::Clicks;
use crate::settings::{self, Keeping, Settings, Started};
use crate::spacing::{Rate, Score, Spacing, THRESHOLD, Tiles, cuts_of, times_text};
use crate::transfer;
use crate::viewer::{self, Asked, View};
use crate::{Msg, Sent, outside, side};

/// Which frames become tiles, as chosen on the left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    EveryFrame,
    EveryFrames,
    EverySeconds,
    Shots,
}

/// Frames being kept in the resources or saved, as one job: what it is, so many made of so many.
pub(crate) struct Job {
    pub(crate) what: &'static str,
    pub(crate) done: usize,
    pub(crate) total: usize,
}

impl Job {
    pub(crate) const KEEPING: &str = "Keeping";
    pub(crate) const SAVING: &str = "Saving";
}

/// What the main part shows: the video's frames, or the show's resources.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    Video,
    Resources,
}

/// Tiles' widths, points: the least, the most, the first.
pub const TILE: (f32, f32, f32) = (80.0, 520.0, 220.0);
/// The pixels its pictures take on the card at most, unless the window holding it gives another budget (`set_budget`): some 512 MB.
pub const BUDGET: u64 = 128_000_000;
/// Its least size for the settings beside the tiles, points; under it, one column that scrolls.
pub const WIDE: f32 = 40.0 * UNIT;
pub const TALL: f32 = 28.0 * UNIT;

/// A budget shared: the tiles', the large view's, the resources' pictures'.
pub fn shares(budget: u64) -> (u64, u64, u64) {
    (budget / 2, budget / 4, budget / 4)
}

pub struct FrameTiles {
    pub(crate) tools: Tools,
    pub(crate) sent: Sent,
    pub(crate) opening: Option<PathBuf>,
    pub(crate) video: Option<Video>,
    pub(crate) problem: Option<String>,
    decoder: Option<Decoder>,
    /// The decoder's number: what an earlier one still sends is left.
    decoders: u32,
    asked: Vec<Run>,
    /// The tiles given to the decoder to make in the background, by their count, first and last frames and size: given again when they change.
    planned: Option<(u64, u64, u64, [u32; 2])>,
    /// The tiles' size in pixels, as last laid out.
    size: [u32; 2],
    scan: Option<Scan>,
    /// The scan's number: what an earlier one still sends is left.
    scans: u32,
    /// How far the scan is, 0 to 1; none, no scan yet.
    pub(crate) scanned: Option<f32>,
    pub(crate) scores: Vec<Score>,
    pub(crate) choice: Choice,
    pub(crate) every_frames: u64,
    pub(crate) every_seconds: f64,
    pub(crate) tile: f32,
    pub(crate) threshold: f32,
    /// A frame rate picked by hand, in place of the video's.
    pub(crate) rate_picked: Option<Rate>,
    pub(crate) kept: Kept,
    view: Option<View>,
    pub(crate) chosen: BTreeSet<u64>,
    /// Where a run of tiles starts, what a double click undoes (`select`).
    clicks: Clicks<u64>,
    pub(crate) folder: Option<PathBuf>,
    /// The show's resources: their tags, those picked, what is typed.
    pub(crate) shelf: Shelf,
    pub(crate) seen: Seen,
    /// Their pictures, once they are seen.
    pub(crate) gallery: Option<Gallery>,
    pub(crate) note: String,
    /// The frames being kept or saved, by their job's number: the background held till all are done.
    pub(crate) jobs: BTreeMap<u32, Job>,
    jobs_begun: u32,
    /// The tile to scroll to (the one last seen large).
    focus: Option<u64>,
    focused: Option<u64>,
    /// The frame last seen large, kept for next time.
    last_frame: Option<u64>,
    /// Its settings as kept, and what waits for them.
    keeping: Keeping,
    /// The pixels its pictures may take on the card.
    budget: u64,
    /// What the threads sent, not taken in yet.
    received: Receiver<Msg>,
}

impl FrameTiles {
    /// The tool for the window of this context (its look set by `ui::look::set`); a video to open, or none (then the last one, if it is
    /// still there). Returns at once: its settings and its resources' tags are read by a thread, and the video opened after.
    pub fn new(ctx: &egui::Context, tools: Tools, first: Option<PathBuf>) -> FrameTiles {
        FrameTiles::kept_in(ctx, tools, first, settings::file())
    }

    /// The tool keeping its settings in `file`; none: nothing read or written (its tests).
    pub fn kept_in(ctx: &egui::Context, tools: Tools, first: Option<PathBuf>, file: Option<PathBuf>) -> FrameTiles {
        let (to, received) = mpsc::channel();
        let wake = ctx.clone();
        let sent: Sent = Arc::new(move |m| {
            if to.send(m).is_ok() {
                wake.request_repaint();
            }
        });
        let writer = settings::writer(file.clone(), &sent);
        settings::start(file, &sent);
        FrameTiles {
            tools,
            sent,
            opening: None,
            video: None,
            problem: None,
            decoder: None,
            decoders: 0,
            asked: Vec::new(),
            planned: None,
            size: [0, 0],
            jobs: BTreeMap::new(),
            jobs_begun: 0,
            scan: None,
            scans: 0,
            scanned: None,
            scores: Vec::new(),
            choice: Choice::EverySeconds,
            every_frames: 12,
            every_seconds: 2.0,
            tile: TILE.2,
            threshold: THRESHOLD.2,
            rate_picked: None,
            kept: Kept::default(),
            view: None,
            chosen: BTreeSet::new(),
            clicks: Clicks::default(),
            folder: None,
            shelf: Shelf::new(PathBuf::new()),
            seen: Seen::Video,
            gallery: None,
            note: String::new(),
            focus: None,
            focused: None,
            last_frame: None,
            keeping: Keeping { written: None, writer, first, given: false, resume: None },
            budget: BUDGET,
            received,
        }
    }

    /// Its pictures on the card held under this many pixels, at once and from now on (the editor's budget: some 16 million beside a world).
    pub fn set_budget(&mut self, pixels: u64) {
        self.budget = pixels;
        self.limit();
    }

    fn limit(&mut self) {
        let (tiles, view, pictures) = shares(self.budget);
        self.kept.limit(tiles);
        if let Some(v) = &mut self.view {
            v.budget = view;
        }
        if let Some(g) = &mut self.gallery {
            g.limit(pictures);
        }
    }

    /// A video to open: read by ffprobe beside the window (once the settings say where ffprobe is).
    pub fn open(&mut self, path: PathBuf) {
        if self.keeping.written.is_none() {
            self.keeping.first = Some(path);
            return;
        }
        self.decoder = None;
        self.scan = None;
        (self.video, self.problem, self.scanned, self.view, self.focus, self.focused, self.rate_picked, self.last_frame) = (None, None, None, None, None, None, None, None);
        self.clicks.reset();
        self.keeping.resume = None;
        self.scores.clear();
        self.chosen.clear();
        self.kept.clear();
        self.asked.clear();
        self.note.clear();
        self.opening = Some(path.clone());
        let (tools, sent) = (self.tools.clone(), self.sent.clone());
        std::thread::spawn(move || sent(Msg::Probed(probe(&tools, &path))));
    }

    /// The show's resources kept in this folder, in place of the one remembered (`--resources`, for one run; or one chosen).
    pub fn set_resources(&mut self, folder: PathBuf) {
        self.keeping.given = true;
        self.shelf = Shelf::new(folder);
        self.gallery = None;
        self.reread();
    }

    /// The video's frames, or the resources (listed again).
    pub(crate) fn see(&mut self, s: Seen) {
        self.seen = s;
        if s == Seen::Resources {
            self.reread();
        }
    }

    /// The resources' tags read again, and their pictures listed again if they are seen; in threads.
    pub(crate) fn reread(&mut self) {
        if !self.shelf.ready() {
            return;
        }
        resources::read(&self.shelf.files, &self.sent);
        if self.seen == Seen::Resources {
            match &self.gallery {
                Some(g) => g.list(&self.sent),
                None => {
                    let mut g = Gallery::new(&self.tools, self.shelf.files.root.clone(), &self.sent);
                    g.limit(shares(self.budget).2);
                    self.gallery = Some(g);
                }
            }
        }
    }

    /// What it opens with, read: its settings applied (those given to it kept: where ffmpeg is, the resources' folder), its resources'
    /// tags, then the video given, or the last one, back at its frame.
    fn started(&mut self, s: Started) {
        let Started { settings: k, resources, shelf } = s;
        if self.tools.folder.is_none() {
            self.tools.folder.clone_from(&k.ffmpeg);
        }
        if self.folder.is_none() {
            self.folder.clone_from(&k.frames);
        }
        self.choice = k.spacing.unwrap_or(self.choice);
        self.every_frames = k.every_frames.unwrap_or(self.every_frames);
        self.every_seconds = k.every_seconds.unwrap_or(self.every_seconds);
        self.threshold = k.threshold.unwrap_or(self.threshold);
        self.tile = k.tile.unwrap_or(self.tile);
        if !self.keeping.given {
            self.shelf = Shelf::new(resources);
            self.shelf.took(shelf);
            if self.seen == Seen::Resources {
                self.reread();
            }
        }
        self.keeping.written = Some(k.clone());
        if let Some(p) = self.keeping.first.take() {
            self.open(p);
        } else if self.opening.is_none()
            && let Some(v) = k.video
        {
            self.open(v);
            (self.keeping.resume, self.last_frame) = (k.frame, k.frame);
        }
    }

    /// The frames chosen, in order.
    pub fn chosen(&self) -> Vec<u64> {
        self.chosen.iter().copied().collect()
    }

    /// Its settings as they are now, as they are kept.
    pub fn settings(&self) -> Settings {
        let was = self.keeping.written.as_ref();
        Settings {
            ffmpeg: self.tools.folder.clone(),
            frames: self.folder.clone(),
            resources: None,
            spacing: Some(self.choice),
            every_frames: Some(self.every_frames),
            every_seconds: Some(self.every_seconds),
            threshold: Some(self.threshold),
            tile: Some(self.tile),
            // (A video being opened, or that can't be, leaves the last one read.)
            video: self.video.as_ref().map(|v| v.path.clone()).or_else(|| was.and_then(|w| w.video.clone())),
            frame: self.view.as_ref().map(|v| v.frame).or(self.last_frame),
        }
    }

    /// The video as the program reads it: its own rate, or the one picked.
    pub(crate) fn read(&self) -> Option<Video> {
        self.video.clone().map(|mut v| {
            v.rate = self.rate_picked.unwrap_or(v.rate);
            v
        })
    }

    /// The decoder made again for the video as read (a rate picked).
    pub(crate) fn restart(&mut self) {
        self.decoder = None;
        self.kept.clear();
        self.asked.clear();
        self.planned = None;
        if let Some(v) = self.read() {
            self.decoders += 1;
            self.decoder = Some(Decoder::new(&self.tools, &v, &self.sent, self.decoders));
        }
        if let Some(v) = &mut self.view {
            v.clear();
        }
    }

    pub(crate) fn start_scan(&mut self) {
        self.scan = None;
        self.scores.clear();
        let Some(v) = self.read() else { return };
        self.scans += 1;
        match Scan::start(&self.tools, &v, &self.sent, self.scans) {
            Ok(s) => (self.scan, self.scanned) = (Some(s), Some(0.0)),
            Err(e) => self.note = e,
        }
    }

    pub(crate) fn stop_scan(&mut self) {
        self.scan = None;
        self.scans += 1;
        self.scanned = self.scanned.map(|s| s.min(0.99));
    }

    pub(crate) fn scanning(&self) -> bool {
        self.scan.is_some() && self.scanned.is_some_and(|s| s < 1.0)
    }

    pub(crate) fn spacing(&self) -> Spacing {
        match self.choice {
            Choice::EveryFrame => Spacing::Frames(1),
            Choice::EveryFrames => Spacing::Frames(self.every_frames),
            Choice::EverySeconds => Spacing::Seconds(self.every_seconds),
            Choice::Shots => Spacing::Shots,
        }
    }

    pub(crate) fn tiles(&self) -> Option<Tiles> {
        let v = self.read()?;
        let cuts = if self.choice == Choice::Shots { cuts_of(&self.scores, self.threshold, v.rate) } else { Vec::new() };
        Some(Tiles::new(self.spacing(), v.frames(), v.rate, &cuts))
    }

    pub(crate) fn save(&mut self, frames: Vec<u64>) {
        let Some(v) = self.read() else { return };
        if frames.is_empty() {
            return;
        }
        let folder = self.folder.clone().unwrap_or_else(|| outside::first_folder(&v));
        self.note.clear();
        let job = self.begin(Job::SAVING, frames.len());
        outside::save(&self.tools, &v, frames, folder, self.shelf.picked(), job, &self.sent);
    }

    /// A job of frames kept or saved begun: its number. The background is held till it is done.
    fn begin(&mut self, what: &'static str, total: usize) -> u32 {
        self.jobs_begun += 1;
        self.jobs.insert(self.jobs_begun, Job { what, done: 0, total });
        if let Some(d) = &self.decoder {
            d.hold(true);
        }
        self.jobs_begun
    }

    /// The frames being kept or saved, of every job: so many made of so many.
    pub fn working(&self) -> (usize, usize) {
        self.jobs.values().fold((0, 0), |(d, t), j| (d + j.done, t + j.total))
    }

    /// Whether the resources can be tagged now; else why not, said.
    fn shelf_ok(&mut self) -> bool {
        if !self.shelf.ready() {
            self.note = "Reading the resources…".into();
            return false;
        }
        if self.shelf.moving {
            self.note = "Moving the resources…".into();
            return false;
        }
        if let Some(p) = &self.shelf.problem {
            self.note = p.clone();
            return false;
        }
        true
    }

    /// Frames kept in the show's resources with the tags picked.
    pub(crate) fn tag_frames(&mut self, frames: Vec<u64>) {
        let Some(v) = self.read() else { return };
        if frames.is_empty() || !self.shelf_ok() {
            return;
        }
        self.note.clear();
        let job = self.begin(Job::KEEPING, frames.len());
        resources::tag_frames(&self.tools, &v, frames, (self.shelf.picked(), self.shelf.note.clone()), self.shelf.files.clone(), job, &self.sent);
    }

    /// The pictures chosen in the resources given the tags picked, or with `take` the tags taken from them.
    pub(crate) fn tag_pictures(&mut self, take: bool) {
        let Some(g) = &self.gallery else { return };
        let files: Vec<String> = g.chosen.iter().cloned().collect();
        if files.is_empty() || (take && self.shelf.picked.is_empty()) {
            self.note = if files.is_empty() { "Choose pictures first: click them".into() } else { "Pick the tags to take".into() };
            return;
        }
        if self.shelf_ok() {
            resources::retag(files, self.shelf.picked(), take, self.shelf.note.clone(), self.shelf.files.clone(), &self.sent);
        }
    }

    /// The picture on the clipboard, or the picture files copied, kept with the tags picked.
    pub(crate) fn paste(&mut self) {
        if self.shelf_ok() {
            self.note = "Pasting".into();
            resources::paste(self.shelf.picked(), self.shelf.note.clone(), self.shelf.files.clone(), &self.sent);
        }
    }

    /// The resources' folder in Explorer, to put pictures in by hand.
    pub(crate) fn show_folder(&mut self) {
        if self.shelf.ready() {
            resources::show(self.shelf.files.root.clone(), &self.sent);
        }
    }

    /// The tag typed added, and picked (once written).
    pub(crate) fn add_tag(&mut self) {
        if self.shelf.new_tag.trim().is_empty() {
            self.note = "Type the tag's name".into();
        } else if self.shelf_ok() {
            resources::add(self.shelf.files.clone(), self.shelf.new_tag.clone(), self.shelf.about.clone(), &self.sent);
        }
    }

    pub(crate) fn copy(&mut self, frames: &[u64]) {
        let Some(v) = self.read() else { return };
        if !frames.is_empty() {
            outside::copy(times_text(&v.name(), frames, v.rate), &self.sent);
        }
    }

    /// What the threads sent, taken in at the frame (the pictures need the screen's context).
    fn taken(&mut self, ctx: &egui::Context) {
        while let Ok(msg) = self.received.try_recv() {
            match msg {
                Msg::Started(s) => self.started(*s),
                Msg::Probed(Ok(v)) if Some(&v.path) == self.opening.as_ref() => self.probed(v),
                Msg::Probed(Err(e)) => self.problem = Some(e),
                Msg::Probed(Ok(_)) => {}
                Msg::Picture(id, _) | Msg::Missing(id, ..) if id != self.decoders => {}
                // (Only the frame drawn again: the figure of the tiles made.)
                Msg::Made(_) => {}
                Msg::Step(job, done, total) if done >= total => drop(self.jobs.remove(&job)),
                Msg::Step(job, done, _) => {
                    if let Some(j) = self.jobs.get_mut(&job) {
                        j.done = j.done.max(done);
                    }
                }
                Msg::Picture(_, p) if p.view => {
                    if let Some(v) = &mut self.view {
                        v.take(ctx, p);
                    }
                }
                Msg::Picture(_, p) => self.kept.insert(ctx, p),
                Msg::Missing(_, f, true) => {
                    if let Some(v) = &mut self.view {
                        v.missed(&f);
                    }
                }
                Msg::Missing(_, f, false) => self.kept.missed(&f),
                Msg::Scores(id, s) if id == self.scans => self.scores.extend(s),
                Msg::Scanned(id, s) if id == self.scans => self.scanned = Some(self.scanned.map_or(s, |o| o.max(s))),
                Msg::Scores(..) | Msg::Scanned(..) => {}
                Msg::Saved(r) => self.note = r.unwrap_or_else(|e| e),
                Msg::Kept(r) => {
                    self.note = r.unwrap_or_else(|e| e);
                    self.reread();
                }
                Msg::Thumb(file, rgba) => {
                    if let Some(g) = &mut self.gallery {
                        g.take(ctx, file, rgba);
                    }
                }
                Msg::Shelf(root, r) if root == self.shelf.files.root => self.shelf.took(r),
                Msg::Shelf(..) => {}
                Msg::Added(Ok(name)) => {
                    self.shelf.picked.insert(name);
                    (self.shelf.new_tag, self.shelf.about) = (String::new(), String::new());
                }
                Msg::Added(Err(e)) | Msg::Note(e) => self.note = e,
                Msg::Listed(root, files) => {
                    if let Some(g) = self.gallery.as_mut().filter(|g| g.root == root) {
                        g.listed(files);
                    }
                }
                Msg::Opened(Some(p)) => self.open(p),
                Msg::Folder(Some(p)) => {
                    self.note = format!("Frames go to {}", p.display());
                    self.folder = Some(p);
                }
                // (Those already kept go with them: `transfer`.)
                Msg::Resources(Some(p)) if self.shelf.ready() && !self.shelf.moving => {
                    self.shelf.moving = true;
                    self.note = format!("Moving the resources to {}…", p.display());
                    transfer::start(self.shelf.files.clone(), p, &self.sent);
                }
                Msg::Resources(Some(p)) => self.note = format!("Not moved to {}: the resources are being read or moved", p.display()),
                Msg::Moved(to, Ok(said)) => {
                    self.keeping.chose(&to);
                    self.set_resources(to);
                    self.note = said;
                }
                Msg::Moved(_, Err(e)) => {
                    self.shelf.moving = false;
                    self.note = e;
                }
                Msg::Opened(None) | Msg::Folder(None) | Msg::Resources(None) => {}
                Msg::Copied(ok) => self.note = if ok { "Copied".into() } else { "Not copied".into() },
            }
        }
        // (The background held while frames are kept or saved, a decoder made meanwhile too; let go on once all are.)
        if let Some(d) = &self.decoder {
            d.hold(!self.jobs.is_empty());
        }
    }

    /// The video opened, read: decoded, scanned if its shots are the tiles, back at the frame last seen.
    fn probed(&mut self, v: Video) {
        self.video = Some(v);
        self.restart();
        if self.choice == Choice::Shots {
            self.start_scan();
        }
        if let (Some(f), Some(t)) = (self.keeping.resume.take(), self.tiles()) {
            let i = t.from(f + 1).saturating_sub(1);
            (self.focus, self.focused) = (Some(i), Some(i));
        }
    }

    /// The whole tool, inside the rect `ui` is given (no frame nor title of its own: the window's, or the editor's tab); its keys read
    /// only if `keyed` (the window or the tab in front is its own). Its settings kept as they change.
    pub fn ui(&mut self, ui: &mut Ui, keyed: bool) {
        self.taken(ui.ctx());
        self.limit();
        let inner = ui.max_rect();
        ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
            ui.set_clip_rect(inner.intersect(ui.clip_rect()));
            if inner.width() >= WIDE && inner.height() >= TALL {
                self.two_columns(ui, inner, keyed);
            } else {
                self.one_column(ui, inner, keyed);
            }
        });
        let now = self.settings();
        self.keeping.keep(now);
    }

    /// The header, the settings down the left, the tiles at their right, the figures along the bottom.
    fn two_columns(&mut self, ui: &mut Ui, inner: Rect, keyed: bool) {
        let head = Rect::from_min_size(inner.min, vec2(inner.width(), 2.6 * UNIT));
        let strip = Rect::from_min_max(pos2(inner.left(), inner.bottom() - side::strip_height(inner.width(), self)), inner.max);
        let side = Rect::from_min_max(pos2(inner.left(), head.bottom() + UNIT), pos2(inner.left() + 17.0 * UNIT, strip.top() - UNIT));
        let main = Rect::from_min_max(pos2(side.right() + 1.5 * UNIT, side.top()), pos2(inner.right(), side.bottom()));
        side::head(ui, head, self);
        ui.scope_builder(UiBuilder::new().max_rect(side), |ui| side::settings(ui, self));
        side::strip(ui, strip, self);
        self.main(ui, main, keyed);
    }

    /// All one under the other, scrolled: the header, the tiles (the rest of the rect), the settings, the figures.
    fn one_column(&mut self, ui: &mut Ui, inner: Rect, keyed: bool) {
        egui::ScrollArea::vertical().id_salt("one column").auto_shrink(false).show(ui, |ui| {
            let w = ui.available_width();
            side::head_column(ui, self);
            ui.add_space(0.6 * UNIT);
            let used = ui.min_rect().height();
            let (main, _) = ui.allocate_exact_size(vec2(w, (inner.height() - used - 0.6 * UNIT).max(14.0 * UNIT)), Sense::hover());
            self.main(ui, main, keyed);
            ui.add_space(UNIT);
            side::all(ui, self);
            ui.add_space(UNIT);
            let (strip, _) = ui.allocate_exact_size(vec2(w, side::strip_height(w, self)), Sense::hover());
            side::strip(ui, strip, self);
        });
    }

    fn main(&mut self, ui: &mut Ui, r: Rect, keyed: bool) {
        ui.painter().rect_stroke(r, 0.0, egui::Stroke::new(1.0, look::faded(look::LINE, 0.25)), egui::StrokeKind::Inside);
        if self.seen == Seen::Resources {
            let Some(g) = &mut self.gallery else { return };
            if keyed && escaped(ui) {
                g.chosen.clear();
            }
            let r = viewer::tile_hints(ui, r);
            if let Some(f) = g.ui(ui, r, self.tile, &self.shelf) {
                g.open(&f);
            }
            return;
        }
        let (Some(v), Some(tiles)) = (self.read(), self.tiles()) else {
            let words = match (&self.problem, &self.opening, &self.keeping.first) {
                (Some(p), ..) => format!("This file can't be read: {p}"),
                (None, Some(_), _) | (None, None, Some(_)) => "Reading the video…".into(),
                (None, None, None) => "Open a video, or drop it on this window".into(),
            };
            let shown = ui.painter().layout(words, look::read(1.1), look::SECOND, r.width() - 2.0 * UNIT);
            ui.painter().galley(r.center() - shown.size() / 2.0, shown, look::SECOND);
            return;
        };
        let mut runs = Vec::new();
        if let Some(view) = &mut self.view {
            let asked = viewer::view(ui, r, view, &v, &tiles, &self.chosen, &self.shelf.picked(), keyed);
            runs.extend(view.wanted(&v));
            match asked {
                Some(Asked::Close(frame)) => {
                    self.focus = Some(tiles.from(frame + 1).saturating_sub(1));
                    self.focused = self.focus;
                    self.last_frame = Some(frame);
                    self.view = None;
                }
                Some(Asked::Choose(f)) => {
                    toggle(&mut self.chosen, f);
                    self.clicks.at(tiles.from(f + 1).saturating_sub(1));
                }
                Some(Asked::Save(f)) => self.save(vec![f]),
                Some(Asked::Tag(f)) => self.tag_frames(vec![f]),
                Some(Asked::Copy(f)) => self.copy(&[f]),
                None => {}
            }
        } else {
            let r = viewer::tile_hints(ui, r);
            let asked = grid::grid(ui, r, &tiles, &mut self.kept, &v, self.tile, &self.chosen, (self.focus.take(), self.focused));
            runs.extend(asked.runs);
            self.size = asked.size;
            // (What is asked first, then the background: else its processes take the tiles in view.)
            self.ask(&runs);
            if let Some(d) = &self.decoder {
                d.focus(asked.first);
                // (Every tile, made in the background: given again when they change, as the shots' scan goes or the size does.)
                let n = tiles.count();
                let key = (n, if n > 0 { tiles.frame_of(0) } else { 0 }, if n > 0 { tiles.frame_of(n - 1) } else { 0 }, asked.size);
                if self.planned != Some(key) {
                    d.plan(Arc::new((0..n).map(|i| tiles.frame_of(i)).collect()), asked.size);
                    self.planned = Some(key);
                }
            }
            let clicked = asked.clicked;
            if keyed && escaped(ui) {
                self.chosen.clear();
            }
            match clicked {
                // (Its first click chose it, or let it go: undone.)
                Some(Clicked::Open(i)) => {
                    self.clicks.opened(&mut self.chosen, i);
                    self.view = Some(View::new(tiles.frame_of(i), shares(self.budget).1));
                    self.last_frame = Some(tiles.frame_of(i));
                }
                Some(Clicked::Choose(i, held)) => self.clicks.click(&mut self.chosen, i, held, |k| (k < tiles.count()).then(|| tiles.frame_of(k))),
                None => {}
            }
        }
        self.ask(&runs);
    }

    /// The runs asked of the decoder, when they changed.
    fn ask(&mut self, runs: &[Run]) {
        if runs != self.asked.as_slice()
            && let Some(d) = &self.decoder
        {
            d.want(runs.to_vec());
            self.asked = runs.to_vec();
        }
    }

    /// The tiles made, on disk, of the tiles of the video at their size now.
    pub fn made(&self) -> (usize, u64) {
        let made = self.decoder.as_ref().map_or(0, |d| d.store().count(self.size));
        (made, self.tiles().map_or(0, |t| t.count()))
    }

    /// Shut, as the window does: its tiles on disk removed now (waited for), those of the decoders before too.
    pub fn close(&mut self) {
        if let Some(d) = &self.decoder {
            d.close();
        }
        crate::store::close_all(&crate::store::folder());
    }

    /// The pictures it holds on the card: the tiles', the large view's, the resources', in pixels and in pictures.
    pub fn held(&self) -> (u64, usize) {
        let view = self.view.as_ref().map_or(0, View::count);
        let pictures = self.gallery.as_ref().map_or(0, Gallery::count);
        let (vw, vh) = self.view.as_ref().map_or((0, 0), |v| (u64::from(v.size()[0]), u64::from(v.size()[1])));
        let [tw, th] = gallery::THUMB;
        let pixels = self.kept.pixels() + view as u64 * vw * vh + pictures as u64 * u64::from(tw) * u64::from(th);
        (pixels, self.kept.count() + view + pictures)
    }
}

/// Esc pressed, and not to a text being typed: what is chosen let go.
fn escaped(ui: &Ui) -> bool {
    !ui.ctx().text_edit_focused() && ui.input(|i| i.key_pressed(egui::Key::Escape))
}

fn toggle(set: &mut BTreeSet<u64>, f: u64) {
    if !set.remove(&f) {
        set.insert(f);
    }
}
