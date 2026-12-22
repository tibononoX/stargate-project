//! The tool's one door, `FrameTiles`: its state and its screen (the video opened, the spacing and the tiles' size, the shots' scores, the
//! frames chosen, the large view), laid out as the gate room's computer (`ui::look`): the header, the settings down the left, the tiles, the
//! figures along the bottom. Whatever window holds it, its runner or the editor to come, only calls `ui`: its threads wake that window
//! through egui (`Context::request_repaint`), and what they sent is taken in at the next frame.
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};

use egui::{Align2, Rect, Ui, UiBuilder, pos2, vec2};
use ui::look::{self, UNIT};

use crate::decode::{Decoder, Run};
use crate::gallery::{self, Gallery};
use crate::grid::{self, Clicked, Kept};
use crate::probe::{Tools, Video, probe};
use crate::resources::{self, Shelf};
use crate::scan::Scan;
use crate::spacing::{Rate, Score, Spacing, THRESHOLD, Tiles, cuts_of, run_of, times_text};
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

/// What the main part shows: the video's frames, or the show's resources.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    Video,
    Resources,
}

/// Tiles' widths, points.
pub const TILE: (f32, f32, f32) = (80.0, 520.0, 220.0);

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
    /// The tile last chosen or opened: Shift+click chooses from it.
    anchor: Option<u64>,
    pub(crate) folder: Option<PathBuf>,
    /// The show's resources: their tags, those picked, what is typed.
    pub(crate) shelf: Shelf,
    pub(crate) seen: Seen,
    /// Their pictures, once they are seen.
    pub(crate) gallery: Option<Gallery>,
    pub(crate) note: String,
    /// The tile to scroll to (the one last seen large).
    focus: Option<u64>,
    focused: Option<u64>,
    /// What the threads sent, not taken in yet.
    received: Receiver<Msg>,
}

impl FrameTiles {
    /// The tool for the window of this context (its look set by `ui::look::set`); a video to open at once, or none.
    pub fn new(ctx: &egui::Context, tools: Tools, first: Option<PathBuf>) -> FrameTiles {
        let (to, received) = mpsc::channel();
        let wake = ctx.clone();
        let sent: Sent = Arc::new(move |m| {
            if to.send(m).is_ok() {
                wake.request_repaint();
            }
        });
        let mut app = FrameTiles {
            tools,
            sent,
            opening: None,
            video: None,
            problem: None,
            decoder: None,
            decoders: 0,
            asked: Vec::new(),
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
            anchor: None,
            folder: None,
            shelf: Shelf::new(resources::first_folder()),
            seen: Seen::Video,
            gallery: None,
            note: String::new(),
            focus: None,
            focused: None,
            received,
        };
        if let Some(p) = first {
            app.open(p);
        }
        app
    }

    /// A video to open: read by ffprobe beside the window.
    pub fn open(&mut self, path: PathBuf) {
        self.decoder = None;
        self.scan = None;
        (self.video, self.problem, self.scanned, self.view, self.focus, self.focused, self.rate_picked, self.folder, self.anchor) =
            (None, None, None, None, None, None, None, None, None);
        self.scores.clear();
        self.chosen.clear();
        self.kept.clear();
        self.asked.clear();
        self.note.clear();
        self.opening = Some(path.clone());
        let (tools, sent) = (self.tools.clone(), self.sent.clone());
        std::thread::spawn(move || sent(Msg::Probed(probe(&tools, &path))));
    }

    /// The show's resources kept in this folder, in place of the owner's database (`resources::HOME`).
    pub fn set_resources(&mut self, folder: PathBuf) {
        self.shelf = Shelf::new(folder);
        self.gallery = None;
        if self.seen == Seen::Resources {
            self.see(Seen::Resources);
        }
    }

    /// The video's frames, or the resources (listed again).
    pub(crate) fn see(&mut self, s: Seen) {
        self.seen = s;
        if s == Seen::Resources {
            self.shelf.read();
            match &mut self.gallery {
                Some(g) => g.scan(),
                None => self.gallery = Some(Gallery::new(&self.tools, self.shelf.files.root.clone(), &self.sent)),
            }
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
        self.note = format!("Saving {} frame{}", frames.len(), if frames.len() == 1 { "" } else { "s" });
        outside::save(&self.tools, &v, frames, folder, &self.sent);
    }

    /// Frames kept in the show's resources with the tags picked.
    pub(crate) fn tag_frames(&mut self, frames: Vec<u64>) {
        let Some(v) = self.read() else { return };
        if frames.is_empty() {
            return;
        }
        if let Some(p) = &self.shelf.problem {
            self.note = p.clone();
            return;
        }
        self.note = format!("Keeping {} frame{}", frames.len(), if frames.len() == 1 { "" } else { "s" });
        resources::tag_frames(&self.tools, &v, frames, self.shelf.picked(), self.shelf.note.clone(), self.shelf.files.clone(), &self.sent);
    }

    /// The pictures chosen in the resources given the tags picked, or with `take` the tags taken from them.
    pub(crate) fn tag_pictures(&mut self, take: bool) {
        let Some(g) = &self.gallery else { return };
        let files: Vec<String> = g.chosen.iter().cloned().collect();
        if files.is_empty() || (take && self.shelf.picked.is_empty()) {
            self.note = if files.is_empty() { "Choose pictures first: click them".into() } else { "Pick the tags to take".into() };
            return;
        }
        if let Some(p) = &self.shelf.problem {
            self.note = p.clone();
            return;
        }
        resources::retag(files, self.shelf.picked(), take, self.shelf.note.clone(), self.shelf.files.clone(), &self.sent);
    }

    /// The picture on the clipboard, or the picture files copied, kept with the tags picked.
    pub(crate) fn paste(&mut self) {
        if let Some(p) = &self.shelf.problem {
            self.note = p.clone();
            return;
        }
        self.note = "Pasting".into();
        resources::paste(self.shelf.picked(), self.shelf.note.clone(), self.shelf.files.clone(), &self.sent);
    }

    /// The resources' folder in Explorer, to put pictures in by hand.
    pub(crate) fn show_folder(&mut self) {
        if let Err(e) = resources::show(&self.shelf.files.root) {
            self.note = format!("Not opened: {e}");
        }
    }

    /// The tag typed added, and picked.
    pub(crate) fn add_tag(&mut self) {
        if let Err(e) = self.shelf.add() {
            self.note = e;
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
                Msg::Probed(Ok(v)) if Some(&v.path) == self.opening.as_ref() => {
                    self.video = Some(v);
                    self.restart();
                    if self.choice == Choice::Shots {
                        self.start_scan();
                    }
                }
                Msg::Probed(Err(e)) => self.problem = Some(e),
                Msg::Probed(Ok(_)) => {}
                Msg::Picture(id, _) | Msg::Missing(id, ..) if id != self.decoders => {}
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
                    self.shelf.read();
                    if let Some(g) = &mut self.gallery {
                        g.scan();
                    }
                }
                Msg::Thumb(file, rgba) => {
                    if let Some(g) = &mut self.gallery {
                        g.take(ctx, file, rgba);
                    }
                }
                Msg::Opened(Some(p)) => self.open(p),
                Msg::Folder(Some(p)) => {
                    self.note = format!("Frames go to {}", p.display());
                    self.folder = Some(p);
                }
                Msg::Resources(Some(p)) => {
                    let kept = resources::settings_file().map(|s| resources::remember(&s, &p));
                    self.note = match kept {
                        Some(Err(e)) => format!("Resources in {}, not remembered: {e}", p.display()),
                        _ => format!("Resources in {}", p.display()),
                    };
                    self.set_resources(p);
                }
                Msg::Opened(None) | Msg::Folder(None) | Msg::Resources(None) => {}
                Msg::Copied(ok) => self.note = if ok { "Copied".into() } else { "Not copied".into() },
            }
        }
    }

    /// The whole tool, over the rect `ui` is given; the frame round it is the window's (its runner's, or the editor's tab).
    pub fn ui(&mut self, ui: &mut Ui) {
        self.taken(ui.ctx());
        let inner = ui.max_rect();
        let head = Rect::from_min_size(inner.min, vec2(inner.width(), 2.6 * UNIT));
        let strip = Rect::from_min_max(pos2(inner.left(), inner.bottom() - 4.2 * UNIT), inner.max);
        let side = Rect::from_min_max(pos2(inner.left(), head.bottom() + UNIT), pos2(inner.left() + 17.0 * UNIT, strip.top() - UNIT));
        let main = Rect::from_min_max(pos2(side.right() + 1.5 * UNIT, side.top()), pos2(inner.right(), side.bottom()));
        side::head(ui, head, self);
        ui.scope_builder(UiBuilder::new().max_rect(side), |ui| side::settings(ui, self));
        side::strip(ui, strip, self);
        self.main(ui, main);
    }

    fn main(&mut self, ui: &mut Ui, r: Rect) {
        ui.painter().rect_stroke(r, 0.0, egui::Stroke::new(1.0, look::faded(look::LINE, 0.25)), egui::StrokeKind::Inside);
        if self.seen == Seen::Resources {
            let Some(g) = &mut self.gallery else { return };
            match g.ui(ui, r, self.tile, &self.shelf) {
                Some(gallery::Clicked::Choose(f)) => {
                    if !g.chosen.remove(&f) {
                        g.chosen.insert(f);
                    }
                }
                // (A double click's first click chose it: let go again.)
                Some(gallery::Clicked::Open(f)) => {
                    if !g.chosen.remove(&f) {
                        g.chosen.insert(f.clone());
                    }
                    g.open(&f);
                }
                None => {}
            }
            return;
        }
        let (Some(v), Some(tiles)) = (self.read(), self.tiles()) else {
            let words = match (&self.problem, &self.opening) {
                (Some(p), _) => format!("This file can't be read: {p}"),
                (None, Some(_)) => "Reading the video…".into(),
                (None, None) => "Open a video, or drop it on this window".into(),
            };
            ui.painter().text(r.center(), Align2::CENTER_CENTER, words, look::read(1.1), look::SECOND);
            return;
        };
        let mut runs = Vec::new();
        if let Some(view) = &mut self.view {
            let asked = viewer::view(ui, r, view, &v, &tiles, &self.chosen, &self.shelf.picked());
            runs.extend(view.wanted(&v));
            match asked {
                Some(Asked::Close(frame)) => {
                    self.focus = Some(tiles.from(frame + 1).saturating_sub(1));
                    self.focused = self.focus;
                    self.view = None;
                }
                Some(Asked::Choose(f)) => {
                    toggle(&mut self.chosen, f);
                    self.anchor = Some(tiles.from(f + 1).saturating_sub(1));
                }
                Some(Asked::Save(f)) => self.save(vec![f]),
                Some(Asked::Tag(f)) => self.tag_frames(vec![f]),
                Some(Asked::Copy(f)) => self.copy(&[f]),
                None => {}
            }
        } else {
            let (clicked, wanted) = grid::grid(ui, r, &tiles, &mut self.kept, &v, self.tile, &self.chosen, (self.focus.take(), self.focused));
            runs.extend(wanted);
            match clicked {
                Some(Clicked::Open(i)) => {
                    self.view = Some(View::new(tiles.frame_of(i)));
                    self.anchor = Some(i);
                }
                Some(Clicked::Choose(i, f)) => {
                    toggle(&mut self.chosen, f);
                    self.anchor = Some(i);
                }
                Some(Clicked::Range(i)) => {
                    let from = self.anchor.unwrap_or(i);
                    self.chosen.extend(run_of(from, i).map(|k| tiles.frame_of(k)));
                    self.anchor = Some(i);
                }
                None => {}
            }
        }
        if runs != self.asked
            && let Some(d) = &self.decoder
        {
            d.want(runs.clone());
            self.asked = runs;
        }
    }
}

fn toggle(set: &mut BTreeSet<u64>, f: u64) {
    if !set.remove(&f) {
        set.insert(f);
    }
}
