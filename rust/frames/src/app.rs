//! The tool's one door, `FrameTiles`: its state, and what it does with what its threads sent (the video opened, the spacing and the tiles'
//! size, the shots' scores, the frames chosen, kept or saved, the resources' pictures and their tags); its screen is `layout`'s, in the look
//! of the gate room's computer (`ui::look`). Whatever window holds it, its runner or the editor
//! (docs/ascended-editor-plan, part 03 §5), only calls `ui`, inside the rect it is given: its threads wake that window through egui
//! (`Context::request_repaint`), and what they sent is taken in at the next frame. No frame waits: the disk and ffmpeg are the threads'.
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};

use crate::decode::{Decoder, Run};
use crate::gallery::{self, Gallery};
use crate::grid::Kept;
use crate::large::Large;
use crate::probe::{Tools, Video, probe};
use crate::resources::{self, Change, Of, Shelf};
use crate::scan::Scan;
use crate::select::Clicks;
use crate::settings::{self, Keeping, Settings, Started};
use crate::spacing::{Rate, Score, Spacing, THRESHOLD, Tiles, cuts_of, times_text};
use crate::tags::Use;
use crate::transfer;
use crate::viewer::View;
use crate::{Msg, Sent, outside};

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
    pub(crate) decoder: Option<Decoder>,
    /// The decoder's number: what an earlier one still sends is left.
    decoders: u32,
    asked: Vec<Run>,
    /// The tiles given to the decoder to make in the background, by their count, first and last frames and size: given again when they change.
    pub(crate) planned: Option<(u64, u64, u64, [u32; 2])>,
    /// The tiles' size in pixels, as last laid out.
    pub(crate) size: [u32; 2],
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
    pub(crate) view: Option<View>,
    pub(crate) chosen: BTreeSet<u64>,
    /// Where a run of tiles starts, what a double click undoes (`select`).
    pub(crate) clicks: Clicks<u64>,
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
    pub(crate) focus: Option<u64>,
    pub(crate) focused: Option<u64>,
    /// The frame last seen large, kept for next time.
    pub(crate) last_frame: Option<u64>,
    /// The videos in the folder of the one opened, by name.
    pub(crate) beside: Vec<PathBuf>,
    /// The frames chosen of the videos left, till they are opened again.
    left: HashMap<PathBuf, BTreeSet<u64>>,
    /// The last tags given to pictures, or taken from them (true): what undoing them puts back.
    pub(crate) changed: Option<(Change, bool)>,
    /// A text was being typed as the last frame ended.
    pub(crate) typing: bool,
    /// Its keys hinted behind a "?" (`hints_behind`).
    pub(crate) behind: bool,
    /// Its settings as kept, and what waits for them.
    keeping: Keeping,
    /// The pixels its pictures may take on the card.
    pub(crate) budget: u64,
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
            beside: Vec::new(),
            left: HashMap::new(),
            changed: None,
            typing: false,
            behind: false,
            keeping: Keeping { written: None, writer, first, given: false, resume: None, large: false },
            budget: BUDGET,
            received,
        }
    }

    /// Its pictures on the card held under this many pixels, at once and from now on (the editor's budget: some 16 million beside a world).
    pub fn set_budget(&mut self, pixels: u64) {
        self.budget = pixels;
        self.limit();
    }

    /// Its keys hinted behind a "?" in the corner, shown while it is pointed at (as the Ascended Editor's are: the owner, 2026-12-24), in place of
    /// all said there.
    pub fn hints_behind(&mut self) {
        self.behind = true;
    }

    pub(crate) fn limit(&mut self) {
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
        if let Some(v) = &self.video {
            self.left.insert(v.path.clone(), std::mem::take(&mut self.chosen));
        }
        self.decoder = None;
        self.scan = None;
        (self.video, self.problem, self.scanned, self.view, self.focus, self.focused, self.rate_picked, self.last_frame) = (None, None, None, None, None, None, None, None);
        self.clicks.reset();
        (self.keeping.resume, self.keeping.large) = (None, false);
        self.scores.clear();
        self.chosen.clear();
        self.kept.clear();
        self.asked.clear();
        self.note.clear();
        self.opening = Some(path.clone());
        outside::beside(&path, &self.sent);
        let (tools, sent) = (self.tools.clone(), self.sent.clone());
        std::thread::spawn(move || sent(Msg::Probed(probe(&tools, &path))));
    }

    /// The frame a picture of the resources is, seen large in its video, opened if it isn't.
    pub(crate) fn go(&mut self, of: Of) {
        self.seen = Seen::Video;
        if self.video.as_ref().is_some_and(|v| resources::key(&v.path.to_string_lossy()) == resources::key(&of.source)) {
            self.view = Some(View::new(of.frame, shares(self.budget).1));
            return;
        }
        self.open(PathBuf::from(&of.source));
        (self.keeping.resume, self.keeping.large) = (Some(of.frame), true);
    }

    /// Why no tile is shown: none opened, one being read, one that can't be.
    pub(crate) fn waiting(&self) -> String {
        match (&self.problem, &self.opening, &self.keeping.first) {
            (Some(p), ..) => format!("This file can't be read: {p}"),
            (None, Some(_), _) | (None, None, Some(_)) => "Reading the video…".into(),
            (None, None, None) => "Open a video, or drop it on this window".into(),
        }
    }

    /// The show's resources kept in this folder, in place of the one remembered (`--resources`, for one run; or one chosen).
    pub fn set_resources(&mut self, folder: PathBuf) {
        self.keeping.given = true;
        self.shelf = Shelf::new(folder);
        (self.gallery, self.changed) = (None, None);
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

    /// The resources' pictures listed; those chosen, by their files.
    pub fn pictures_listed(&self) -> usize {
        self.gallery.as_ref().map_or(0, |g| g.files.len())
    }
    pub fn pictures_chosen(&self) -> Vec<String> {
        self.gallery.iter().flat_map(|g| g.chosen.iter().cloned()).collect()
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

    /// Tags given to the pictures chosen (or the one seen large), or taken from them: only where it changes something, so it can be undone.
    pub(crate) fn give(&mut self, tags: &[String], take: bool) {
        let what: Change = self
            .subjects()
            .into_iter()
            .map(|f| {
                let has = self.shelf.tags_of(&f);
                let with = tags.iter().filter(|t| has.contains(t) == take).cloned().collect::<Vec<_>>();
                (f, with)
            })
            .filter(|(_, with)| !with.is_empty())
            .collect();
        self.change(what, take);
    }

    /// The last change to the pictures' tags undone; that can be undone in turn.
    pub fn undo(&mut self) {
        if let Some((what, take)) = self.changed.clone() {
            self.change(what, !take);
        }
    }

    fn change(&mut self, what: Change, take: bool) {
        if !what.is_empty() && self.shelf_ok() {
            self.note = "Writing…".into();
            resources::retag(what.clone(), take, self.shelf.files.clone(), &self.sent);
            self.changed = Some((what, take));
        }
    }

    /// The note typed given to these pictures.
    pub(crate) fn give_note(&mut self, to: Vec<String>) {
        if !to.is_empty() && self.shelf_ok() {
            resources::noted(to, std::mem::take(&mut self.shelf.note), self.shelf.files.clone(), &self.sent);
        }
    }

    /// The tags a picture pasted is given: those of the pictures shown, so it is seen among them.
    pub(crate) fn pasted_with(&self) -> Vec<String> {
        self.gallery.iter().flat_map(|g| g.filter.tags.iter().cloned()).collect()
    }

    /// The picture on the clipboard, or the picture files copied, kept with the tags asked for of those shown.
    pub(crate) fn paste(&mut self) {
        if self.shelf_ok() {
            self.note = "Pasting".into();
            resources::paste(self.pasted_with(), String::new(), self.shelf.files.clone(), &self.sent);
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
    pub(crate) fn taken(&mut self, ctx: &egui::Context) {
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
                Msg::Framed(frames) => {
                    for f in frames {
                        self.chosen.remove(&f);
                    }
                }
                Msg::Beside(all) => self.beside = all,
                Msg::Kept(r) => {
                    self.note = r.unwrap_or_else(|e| e);
                    self.reread();
                }
                Msg::Thumb(file, size, rgba) => {
                    if let Some(g) = &mut self.gallery {
                        g.take(ctx, file, size, rgba);
                    }
                }
                Msg::Shelf(root, r) if root == self.shelf.files.root => {
                    self.shelf.took(r);
                    if let Some(g) = &mut self.gallery {
                        g.stale = true;
                    }
                }
                Msg::Shelf(..) => {}
                Msg::Added(Ok(name)) => {
                    (self.shelf.new_tag, self.shelf.about) = (String::new(), String::new());
                    self.added(&name);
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
        // (The background held while frames are kept or saved, or the resources seen, whose pictures are read then; let go on after.)
        if let Some(d) = &self.decoder {
            d.hold(!self.jobs.is_empty() || self.seen == Seen::Resources);
        }
    }

    /// A tag added is used at once: picked for the frames, or given to the pictures chosen.
    fn added(&mut self, name: &str) {
        match self.tags_use() {
            Use::Keep => drop(self.shelf.picked.insert(name.to_string())),
            Use::Give(_) => self.give(&[name.to_string()], false),
            Use::Show => {}
        }
    }

    /// The video opened, read: decoded, scanned if its shots are the tiles, back at the frame last seen.
    fn probed(&mut self, v: Video) {
        self.chosen = self.left.remove(&v.path).unwrap_or_default();
        self.video = Some(v);
        self.restart();
        if self.choice == Choice::Shots {
            self.start_scan();
        }
        if let (Some(f), Some(t)) = (self.keeping.resume.take(), self.tiles()) {
            let i = t.from(f + 1).saturating_sub(1);
            (self.focus, self.focused) = (Some(i), Some(i));
            if std::mem::take(&mut self.keeping.large) {
                self.view = Some(View::new(f, shares(self.budget).1));
                self.last_frame = Some(f);
            }
        }
    }

    /// Its settings written, if they changed.
    pub(crate) fn kept_now(&mut self) {
        let now = self.settings();
        self.keeping.keep(now);
    }

    /// The runs asked of the decoder, when they changed.
    pub(crate) fn ask(&mut self, runs: &[Run]) {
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
        let (large, each) = self.gallery.as_ref().and_then(|g| g.large.as_ref()).map_or((0, 0), Large::count);
        let pixels = self.kept.pixels() + view as u64 * vw * vh + pictures as u64 * u64::from(tw) * u64::from(th) + large as u64 * each;
        (pixels, self.kept.count() + view + pictures + large)
    }
}
