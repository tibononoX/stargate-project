//! A view of the world (docs/ascended-editor-plan/02-the-program.md §4-5): the game's own world (`desk::flown::Flown`), beaten through the
//! game's own frame door (`desk::played`), drawn with no screen into its picture, the game's overlays (the address book, the aim, the compass,
//! the seated hints) drawn by the game's own screens into a picture of their own laid over it. The world's view is heard as the game is and
//! opens flying, the game's free camera, F6 putting one on foot; a viewer's (`crate::views`) is silent, its eye turned round a spot
//! (`crate::orbit`). Its input is taken only over its rectangle.
use std::path::Path;
use std::time::{Duration, Instant};

use base::jobs::Pool;
use base::profile::Profiler;
use desk::card::Card;
use desk::controls::Held;
use desk::flown::Flown;
use desk::fly::Fly;
use desk::reports::Reports;
use desk::screened::Screened;
use desk::skyward::Skyward;
use draw::scene::Scene;

/// egui's ids of the two pictures lent by the world's view: the world's, its overlays'; a viewer's the two next.
pub const WORLD: u64 = 1;
pub const OVER: u64 = 2;
const VIEWER: [u64; 2] = [3, 4];
/// The Model Viewer's.
pub const MODELS: [u64; 2] = [5, 6];
/// The view's size is snapped to so many pixels, and the scene made anew once it has held still so long.
const SNAP: u32 = 8;
const SETTLE: Duration = Duration::from_millis(300);

/// The patches a viewer's forest is kept to: its trees', its things'.
type Kept = (Option<([f64; 3], f64)>, Option<([f64; 3], f64)>);

/// Which of the world's own grow in a viewer's patch: its trees, its grass, what lies among them by its sort
/// (`desk::sown::Lies`, in its order).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grown {
    pub trees: bool,
    pub grass: bool,
    pub things: [bool; 6],
}
impl Grown {
    pub const ALL: Grown = Grown { trees: true, grass: true, things: [true; 6] };
    pub const NONE: Grown = Grown { trees: false, grass: false, things: [false; 6] };
    /// Its boxes in a line, as a layout keeps them.
    pub fn told(&self) -> [bool; 8] {
        let [a, b, c, d, e, f] = self.things;
        [self.trees, self.grass, a, b, c, d, e, f]
    }
}

pub struct View {
    pub flown: Flown,
    pub scene: Scene,
    pub fly: Fly,
    pub held: Held,
    pub(crate) grounds: Skyward,
    pub screened: Screened,
    /// A tab's trees stood in it (the Nature Viewer's).
    pub stood: crate::stood::Stood,
    /// Its grass as the Nature Viewer's grass page asks: a kind's numbers tried, it alone, its pictures painted anew.
    pub sown: crate::families::sown::Sown,
    /// Its land's pages for afar read back, for the Planet Viewer.
    pub paged: crate::planet::pages::Paged,
    /// A viewer's: its eye turned round a spot.
    pub orbit: Option<crate::orbit::Orbit>,
    /// A viewer's: how far round its spot the world's trees are drawn, m, its land a little farther (`bounded::ground`); past it, and its sky,
    /// a plain backdrop (`crate::bounded`); none, all of the world.
    pub reach: Option<f64>,
    /// Its colour (the web's tree maker's; the Model Viewer's own).
    pub backdrop: [f32; 4],
    /// How it is lit and which layers are drawn, of its own (the Model Viewer's); none, as the Light and layers tab has every view.
    pub lit: Option<crate::editor::lit::Lit>,
    bounded: Option<crate::bounded::Bounded>,
    /// A viewer's: which of the world's own grow in its patch (the Nature Viewer's boxes; its rows alone, none).
    pub grown: Grown,
    /// A viewer's: the level all its trees are drawn at, in full (0), their middle one (1), their far one (2); none, each by how far it is (its Level).
    pub level: Option<u8>,
    /// The patches the forest was last told to keep its trees and its things to (each its middle a place of the planet, its reach).
    kept: Option<Kept>,
    /// egui's ids of its two pictures.
    pub ids: [u64; 2],
    /// (Boxed: a view is handed on by value, each time a copy on the stack.)
    heard: Option<Box<desk::heard::Heard>>,
    /// Whose that is now; none ever opened of its own (a viewer's, a copy given orders).
    its: Its,
    pub(crate) quiet: bool,
    watch: desk::watch::Watch,
    pads: desk::pads::Pads,
    profiler: Profiler,
    /// Its rectangle in the window, px: left, top, width, height; none while it is not shown.
    pub rect: Option<[u32; 4]>,
    /// The part of it the seed's corner covers (`editor::seed`), px as `rect`: the pointer there is the corner's, not the view's.
    pub corner: Option<[u32; 4]>,
    /// The size asked and since when, till the scene takes it.
    wanted: Option<([u32; 2], Instant)>,
    /// The overlays' picture, the view's size.
    pub(crate) over: Option<wgpu::Texture>,
    /// The size last lent to the painter, and the worlds gone over to by then: lent again once the pictures are made anew, or are
    /// another scene's (a world opened in place, or gone to through the gate), or the overlays' own is there at last.
    pub lent: Option<([u32; 2], u32, bool)>,
    /// The keys are the view's (it was clicked last, and no field types).
    pub keyed: bool,
    /// The right button held over it: the mouse looks round while it is.
    pub(crate) looking: bool,
    /// On foot, the mouse caught by a click in the view, freed by Esc.
    pub(crate) caught: bool,
    pub(crate) pointer: Option<[f32; 2]>,
    /// The window has the focus: else the world is not beaten (but while it loads) and is silent.
    pub focused: bool,
    /// Its last frame was beaten: what it sent is read back.
    ran: bool,
    pub(crate) rides: Rides,
    /// What is heard of it is told by its viewer (`hears_ride`).
    ridden: bool,
    /// Frames drawn since the last count, and when it began; frames a second.
    frames: (u32, Instant),
    pub rate: f64,
}

/// Whose a view's sound is: its world's as the game plays it; lent to the Audio Tuner's map, which is heard by it as one flies; or nobody's, another place heard
/// in its stead.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Its {
    #[default]
    Own,
    Lent,
    Hushed,
}

/// What of the wormhole is in the world's picture (`crate::wormhole`): none of it; it alone, the world waiting where it is, unseen and unheard; its white, so much
/// of it, over the world.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum Rides {
    #[default]
    Not,
    Covers,
    White(f32),
}

impl View {
    /// No rows nor things stood in it, nothing cleared, no grass alone: a page of the Nature Viewer left.
    pub fn cleared(&mut self) {
        self.stood.stand(&[]);
        self.stood.clear_round(0.0);
        self.stood.turned(false);
        self.flown.show_things(&[]);
        self.sown.alone(None);
        if let Some(o) = &mut self.orbit {
            o.close = false;
        }
    }
    /// A world of `told` opened on `card`, its scene at `size`, waited for here (the editor's window never does: `crate::coming`).
    pub fn open(
        card: &Card,
        pool: &Pool,
        (told, root): (&desk::told::Told, &Path),
        (size, format): ([u32; 2], wgpu::TextureFormat),
        orbit: Option<crate::orbit::Aim>,
    ) -> Result<View, String> {
        let which = told.world.ok_or("no world to open (--world=3000)")?;
        let trust = desk::open::trust(card, told.by, &root.join("cache"));
        let start = desk::start::From { cache: Some(root.join("cache")), ..told.from.clone() };
        View::of(card, (told, root), Flown::new(card, pool, which, &start, (size, format), trust)?, orbit)
    }
    /// A view of a world made and its scene, flying over it (the game's free camera, even when it resumes); a viewer's, `orbit`: silent, its eye
    /// turned round a spot.
    pub fn of(card: &Card, (told, root): (&desk::told::Told, &Path), (mut flown, mut scene): (Flown, Scene), orbit: Option<crate::orbit::Aim>) -> Result<View, String> {
        flown.look_from_high(!told.old_look, card, &scene);
        let size = scene.size();
        scene.resize(&card.device, &card.queue, size)?;
        let mut screened = Screened::reading(&root.join(desk::screened::FILE));
        screened.keys_apart();
        screened.applied(Some(&mut flown), Some(&mut scene));
        if let Some(r) = told.resumed.as_ref().filter(|_| orbit.is_none()) {
            r.put(&mut flown, &mut screened);
        }
        // (Flying first, always: the character is put down by F6.)
        if flown.walks {
            flown.walk();
        }
        let mut heard = (!told.quiet && orbit.is_none()).then(|| Box::new(desk::heard::Heard::measured(root)));
        if let Some(h) = &mut heard {
            screened.heard(h);
        }
        let folder = root.join("worlds").join(&told.view).join("card");
        Ok(View {
            flown,
            scene,
            fly: Fly::over(),
            held: Held::default(),
            grounds: Skyward::default(),
            screened,
            stood: Default::default(),
            sown: Default::default(),
            paged: Default::default(),
            ids: if orbit.is_some() { VIEWER } else { [WORLD, OVER] },
            orbit: orbit.map(crate::orbit::Orbit::new),
            reach: None,
            backdrop: crate::bounded::BACKDROP,
            lit: None,
            bounded: None,
            grown: Grown::ALL,
            level: None,
            kept: None,
            its: Its::Own,
            quiet: heard.is_none(),
            heard,
            watch: desk::watch::Watch::new(root, folder),
            pads: Default::default(),
            profiler: Profiler::new(1024),
            rect: None,
            corner: None,
            wanted: None,
            over: None,
            lent: None,
            keyed: false,
            looking: false,
            caught: false,
            pointer: None,
            focused: true,
            ran: false,
            rides: Rides::Not,
            ridden: false,
            frames: (0, Instant::now()),
            rate: 0.0,
        })
    }

    /// A lost card met: the world made again on the new one, where it was.
    pub fn again(&mut self, card: &Card, pool: &Pool, root: &Path, by: desk::told::By, format: wgpu::TextureFormat) -> Result<(), String> {
        let size = self.scene.size();
        self.scene = self.flown.again(card, pool, (size, format), desk::open::trust(card, by, &root.join("cache")))?;
        self.screened.lost();
        self.stood.again();
        self.sown.again();
        (self.bounded, self.kept) = (None, None);
        (self.over, self.lent, self.grounds, self.rides) = (None, None, Skyward::default(), Rides::Not);
        Ok(())
    }

    /// The size the view's rectangle asks, snapped; the scene made at it once it has held still.
    fn sized(&mut self, card: &Card) -> Result<(), String> {
        let Some([_, _, w, h]) = self.rect else { return Ok(()) };
        let want = [(w / SNAP * SNAP).max(SNAP), (h / SNAP * SNAP).max(SNAP)];
        if want == self.scene.size() {
            self.wanted = None;
            return Ok(());
        }
        match self.wanted {
            Some((w, since)) if w == want && since.elapsed() >= SETTLE => {
                self.scene.resize(&card.device, &card.queue, want)?;
                (self.wanted, self.over, self.lent) = (None, None, None);
            }
            Some((w, _)) if w == want => {}
            _ => self.wanted = Some((want, Instant::now())),
        }
        Ok(())
    }

    /// One frame of the world into `encoder`: its beat by the game's door, its scene drawn into its picture, the game's overlays into theirs.
    pub fn frame(&mut self, (card, pool, reports): (&Card, &Pool, &Reports), encoder: &mut wgpu::CommandEncoder) -> Result<(), String> {
        self.paged.beat(card, &self.scene, &self.flown.over.land.afar);
        // (One that loads beats whether shown or not, the window looked at or not, or its world would never come: the seed changed with the Nature
        // Viewer in front, another window worked in meanwhile.)
        let loads = self.flown.loading().is_some();
        let seen = self.rect.is_some() && self.focused && self.rides != Rides::Covers;
        self.ran = loads || seen;
        // (Silenced where it is while it is not seen: its last beat's sounds would go on for ever.)
        if let Some(h) = self.heard.as_mut().filter(|_| !(self.ridden && self.its == Its::Own)) {
            h.silence(!seen || self.its == Its::Hushed || self.flown.is_waded());
        }
        if !self.ran {
            return Ok(());
        }
        self.sized(card)?;
        self.watch.look(card, pool, &mut self.scene);
        if let Some(h) = self.heard.as_mut().filter(|_| seen && self.its != Its::Hushed && !self.ridden && !self.flown.is_waded()) {
            h.beat(&self.flown, self.screened.input.time);
        }
        self.pads.read(&mut self.screened.input.pad);
        self.pads.shown(&mut self.screened.input.pads);
        // (The controllers only while the editor has the focus and the view the keys: gilrs reads them whatever window has it; a viewer's none, nor
        // one that loads.)
        if loads {
            self.screened.input.pad.clear();
        }
        if self.keyed && self.orbit.is_none() && !loads {
            self.held.pads.clone_from(&self.pads.list);
        } else {
            self.held.pads.clear();
        }
        self.stood.beat(card, &mut self.scene, &mut self.flown);
        self.sown.beat(card, &mut self.scene);
        if let Some(o) = &mut self.orbit {
            if let Some(framed) = self.stood.framing.take() {
                o.home(framed);
            } else if let Some(at) = self.stood.waits().filter(|_| o.away()) {
                // (Rows to stand by the gate, the eye sent far off before: back first, or their ground is never there to stand them on.)
                o.home(crate::orbit::Aim { at, ..o.asked });
            }
            o.place(&mut self.flown);
            self.kept_to();
        }
        self.fly.on();
        let width = self.scene.size()[0];
        let with = desk::played::With { card, pool, reports, profiler: &self.profiler };
        let there = desk::played::beat(&mut self.flown, &mut self.scene, (&self.fly, &mut self.held, &mut self.grounds), with, encoder, width)?;
        if there {
            self.scene.draw(&card.queue, encoder, None, None);
            if let (Some(reach), Some(o)) = (self.reach, &self.orbit) {
                let b = self.bounded.get_or_insert_with(|| crate::bounded::Bounded::new(&card.device));
                b.cut((&card.device, &card.queue), encoder, &self.scene, (o.ahead, o.off, crate::bounded::ground(reach)), self.backdrop);
            }
        }
        self.overlays(card, encoder);
        self.counted();
        Ok(())
    }

    /// A viewer's trees and things kept to its patch (none if unticked), told the forest once the patch moved a metre or something changed
    /// (each telling draws the sun's maps again); its grass shown or not.
    fn kept_to(&mut self) {
        let radius = self.flown.over.place().globe.radius;
        let Some(way) = self.orbit.as_ref().map(|o| o.middle_way(radius)) else { return };
        let within = |on: bool| if on { self.reach.map(|r| (way, r)) } else { Some((way, 0.0)) };
        let now = (within(self.grown.trees), within(self.grown.things.contains(&true)));
        let moved = |a: Option<([f64; 3], f64)>, b: Option<([f64; 3], f64)>| match (a, b) {
            (Some((a, r)), Some((b, s))) => r != s || (r > 0.0 && (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt() * radius > 1.0),
            (a, b) => a.is_some() != b.is_some(),
        };
        if self.kept.is_none_or(|k| moved(k.0, now.0) || moved(k.1, now.1)) {
            self.kept = Some(now);
            self.flown.keep_within(now);
        }
        self.flown.grass_shown(self.grown.grass);
        self.flown.leave_out(self.grown.things.map(|on| !on));
        self.flown.trees_at(self.level);
    }

    fn counted(&mut self) {
        self.frames.0 += 1;
        let since = self.frames.1.elapsed();
        if since >= Duration::from_millis(500) {
            self.rate = f64::from(self.frames.0) / since.as_secs_f64();
            self.frames = (0, Instant::now());
        }
    }

    /// The wormhole in its picture from now on, or none of it.
    pub(crate) fn rides_as(&mut self, card: &Card, to: Rides) -> Result<(), String> {
        if std::mem::replace(&mut self.rides, to) == Rides::Not && to == Rides::Not {
            return Ok(());
        }
        self.scene.trip_covers(to == Rides::Covers);
        self.scene.trip_white((&card.device, &card.queue), if let Rides::White(w) = to { Some(w) } else { None })
    }
    /// Its picture drawn with the wormhole in it, in a beat's stead, once it is the size its rectangle asks.
    pub(crate) fn ridden(&mut self, card: &Card, encoder: &mut wgpu::CommandEncoder) -> Result<(), String> {
        self.scene.draw(&card.queue, encoder, None, None);
        self.counted();
        self.sized(card)
    }

    /// The scene sent to the card: what it read back is taken.
    pub fn sent(&mut self) {
        if self.ran {
            self.flown.sent(&mut self.scene);
        }
    }

    /// Its two pictures lent to the painter, once they are made anew.
    pub fn lend(&mut self, painter: &mut draw::screens::Screens, device: &wgpu::Device) {
        let now = self.pictured();
        // (The overlays' is made as the world is beaten: not waited for while the wormhole covers it, or a view of another size would show nothing.)
        if self.lent == Some(now) || (self.over.is_none() && self.rides != Rides::Covers) {
            return;
        }
        painter.lend(device, self.ids[0], Some(self.scene.picture()), false);
        painter.lend(device, self.ids[1], self.over.as_ref(), false);
        self.lent = Some(now);
    }

    fn pictured(&self) -> ([u32; 2], u32, bool) {
        (self.scene.size(), self.flown.switches(), self.over.is_some())
    }
    /// Whether what is drawn is what is seen: its picture the size its rectangle asks, and lent.
    pub(crate) fn seen(&self) -> bool {
        self.wanted.is_none() && self.lent == Some(self.pictured())
    }

    /// The focus of the editor's window: without it the world waits and is silent.
    pub fn focus(&mut self, on: bool) {
        self.focused = on;
        if !on {
            self.let_go();
            // (At once: a window put away has no other frame.)
            self.heard.iter_mut().for_each(|h| h.silence(true));
        }
    }
    /// The game's own sound of it (none: it is silent).
    pub fn sounding(&self) -> Option<&desk::heard::Heard> {
        self.heard.as_deref()
    }

    /// Its sound is this from now on: as the game has it again, all of it, once it was lent.
    pub fn sounds_as(&mut self, its: Its) {
        if std::mem::replace(&mut self.its, its) != Its::Lent || its == Its::Lent {
            return;
        }
        if self.quiet {
            self.heard = None;
        } else if let Some(h) = &mut self.heard {
            h.given_back();
            self.screened.heard(h);
        }
    }
    /// Its sound lent, with its world and whether its sun rises there; `silent`, made where it had none of its own. None while its world is not in.
    pub fn lends(&mut self, silent: impl FnOnce() -> desk::heard::Heard) -> Option<(&Flown, bool, &mut desk::heard::Heard)> {
        self.sounds_as(Its::Lent);
        let (_, rises) = self.sounded()?;
        Some((&self.flown, rises, &mut **self.heard.get_or_insert_with(|| Box::new(silent()))))
    }
    /// Heard as one goes through the wormhole (`crate::wormhole`), as its viewer has it told (`beat`: by its own trip, in place of the game's); or not (`on`), silent where it
    /// is. `anew`: its bar was taken elsewhere since. (The Audio Tuner has it, or hushed it: not a word.)
    pub(crate) fn hears_ride(&mut self, (on, anew): (bool, bool), beat: impl FnOnce(&mut desk::heard::Heard, &Flown, f64)) {
        let on = on && self.rect.is_some() && self.focused;
        let began = !std::mem::replace(&mut self.ridden, true);
        let Some(h) = self.heard.as_mut().filter(|_| self.its == Its::Own) else { return };
        if anew || began {
            h.taken_elsewhere();
        }
        h.silence(!on);
        if on {
            beat(h, &self.flown, self.screened.input.time);
        }
    }
    /// The world's own again.
    pub(crate) fn hears_no_ride(&mut self) {
        if std::mem::take(&mut self.ridden) {
            self.heard.iter_mut().for_each(|h| h.taken_elsewhere());
        }
    }
    pub fn hearing(&mut self) -> Option<&mut desk::heard::Heard> {
        self.heard.as_deref_mut()
    }
    /// Heard by this from now on: what a test measures.
    pub fn heard_by(&mut self, h: desk::heard::Heard) {
        self.quiet = false;
        self.heard = Some(Box::new(h));
    }
    /// Its last frame was beaten: it is shown, one of the editor's windows looked at.
    pub fn runs(&self) -> bool {
        self.ran
    }

    /// Its world and whether its sun rises there, for the Audio Tuner; none while it is not in.
    pub fn sounded(&self) -> Option<(&Flown, bool)> {
        self.flown.loading().is_none().then(|| (&self.flown, self.here().hour.is_some_and(|h| h < 12.0)))
    }
    /// The hour where one is, 0 to 24, and where one is: the world's name, the place; as the game's screens are told them.
    pub fn here(&self) -> ui::Here {
        let mut here = ui::Here::default();
        let mut galaxy = None;
        desk::whereabouts::here_of(&mut here, &mut galaxy, &self.flown, (None, self.scene.size()));
        here
    }
    /// Where its compass is, shown as it was last drawn, in a rectangle the view fills.
    pub fn compass(&self, r: egui::Rect) -> Option<egui::Rect> {
        let [l, t, w, h] = self.screened.compass()?;
        Some(egui::Rect::from_min_size(r.min + egui::vec2(l, t) * r.size(), egui::vec2(w, h) * r.size()))
    }
    /// The hour where one is set to `hour`.
    pub fn set_hour(&mut self, hour: f64) {
        if let Some(now) = self.here().hour {
            self.flown.later((hour - now + 12.0).rem_euclid(24.0) - 12.0);
        }
    }
    /// Where its trees are in their year, 0 their spring's equinox, a quarter their summer's middle, as the forest tells them (desk::flown `year`):
    /// its north's, half a year on in its south (by the gate, as its trees stood there have it: `stood::south`; else by the eye's latitude).
    pub fn year(&self) -> f64 {
        let l = &self.flown.over.light;
        let south = match self.flown.over.under.chart.at_gate {
            true => crate::stood::south(self.flown.over.place()),
            false => self.here().on.is_some_and(|o| o[0] < 0.0),
        };
        (l.hour.season + 0.25 + if south { l.sky.tones.later() } else { 0.0 }).rem_euclid(1.0)
    }
    /// Its trees' time of year set to `phase` (`families::year::set`).
    pub fn set_year(&mut self, phase: f64) {
        crate::families::year::set(self, phase);
    }
}
