//! The jumper's HUD (rust/docs/systems/the-jumpers-hud.md) as desk lays it each frame: from the seat it is flown from, its power up or going, out of
//! the eye the frame is drawn from (not from the chase view); the pane as that eye sees it, the flight's figures; laid by `hud_edge.rs` with
//! `hud_painter.rs`, told the scene, which draws it on the glass (`draw::hud`). Its letters made where the window or the view's width changes.
use web_time::Instant;

use draw::hud::Block;
use draw::scene::Scene;
use forms::jumper::hull::measures::{SUNK, face_surface};
use forms::jumper::shape::SHAPE;
use forms::jumper::windshield::{PANE, glass};
use sim::ship::{matrix_of, out_of};
use sim::space::Which as By;
use sim::craft::Hud as Kind;
use sim::views::{foot_of, ways_in};

use crate::card::Card;
use crate::hud_edge::{Engine, Flight, Laid, Mode, Rail, edge, runs};
pub use crate::hud_lens::{Lens, Pane};
use crate::displays::light::{self, Light};
use crate::displays::sheet::Sheet;
use crate::displays::tablet::ahead::FAR;
use crate::hud_modes::{ByMode, Land, tablet};
use crate::hud_painter::Painter;
use crate::hud_signs::Sign;

/// The second round's pictures' pixels a radian (1,584 px wide at 91.5°): a point of theirs, so much of a radian here.
pub const POINTS: f64 = 771.0;
/// The letters' sizes, points: figures; their units; what is said in the tab and under the height; small words; the smallest; a display's heading; then
/// the third round's displays': a row in hand, its time there, a warning, a row.
pub const SIZES: [f64; 10] = [17.0, 12.0, 11.5, 11.0, 10.5, 15.0, 16.0, 14.0, 13.0, 12.5];
/// How deep in the face the pane is: its plane, m off the face (`forms::jumper::windshield`); where the frame's face round it is, out of which its
/// opening's wall goes down to the pane (the windshield's `UP` over the face it is sunk in).
const DEEP: f64 = -SUNK - PANE;
const RIM: f64 = 0.03 - SUNK;
/// The sun so far under the level (its sine), it is day no more.
const DUSK: f64 = -0.05;
/// Under this speed, m/s, where it goes is not said.
const STILL: f64 = 1.0;

/// What it keeps from frame to frame: its painter and its marks; the glass's outline on its own reckoning; the pane's plane in the jumper's own frame
/// (where that reckoning begins, its ways across and up), and the frame's face's round it; the rail for a seat on either side; what the letters were
/// made for (the window's width, the view's); the rail's points on the window and a line's, kept; what its modes keep (`hud_modes.rs`); how long it
/// took this frame.
pub struct Hud {
    pub(crate) painter: Painter,
    outline: Vec<[f32; 2]>,
    pub(crate) plane: [[f64; 3]; 3],
    rim: [[f64; 3]; 3],
    rails: [Rail; 2],
    made_for: Option<(u32, u32)>,
    on: Vec<Option<[f64; 2]>>,
    line: Vec<[f64; 2]>,
    fades: Vec<f32>,
    pub(crate) modes: ByMode,
    /// What is seen of its speed (`sped.rs`), laid beside it.
    pub(crate) sped: crate::sped::Sped,
    /// What it lays on the land itself (`onland.rs`).
    pub onland: crate::onland::OnLand,
    /// The displays called out of the rail (`displays.rs`).
    pub displays: crate::displays::Displays,
    took: std::time::Duration,
    /// As one sees the jumper from outside (`hud_outside.rs`).
    pub(crate) outside: crate::hud_outside::Outside,
    /// Whether the jumper keeps itself off the ground, as the player has it.
    pub(crate) avoids: crate::piloting::Avoids,
    /// Precision mode, in space: its throttle gentler (`sim::flying::Flying::fine`).
    pub(crate) precise: bool,
    /// Its options as its list has them (`hud_options.rs`).
    pub(crate) options: crate::hud_options::Options,
    /// Laid this frame: at the controls, its power up.
    pub(crate) up: bool,
    /// Laid and not shown (F5): to feel its speed by all the rest.
    pub(crate) hid: bool,
    /// Whether it is drawn; `up`, whether it is at hand too: one sits where it is flown from.
    pub(crate) lit: bool,
    /// The eye at rest it is laid for (`from_seat`).
    sat: Option<(sim::craft::Craft, [f64; 3])>,
    heights: Heights,
}
/// Its height's figures, and who holds it back, as they give way to those over another world, softly: 231,208 km over a moon was 9,001 km over its planet
/// from one frame to the next, and told which one its frame had taken the jumper in (2026-12-25).
#[derive(Default)]
struct Heights {
    /// Which world they are over, by its place on the system's map; when they were last told; for how long they give way, s.
    over: u32,
    laid: Option<Instant>,
    since: Option<f64>,
    now: HeightTold,
    was: HeightTold,
}
type HeightTold = ((Option<Sign>, f64), Option<(Sign, f64)>, crate::hud_painter::Words);
/// So long the old ones take to go, then the new ones to come, s.
const GIVES_WAY: f64 = 0.4;
/// Those not laid for so long, s, give way to nothing: they were not seen.
pub(crate) const SHOWN: f64 = 2.0;
impl Heights {
    /// What of them is shown this frame, `s` after the last, how much less of it.
    fn told(&mut self, f: &mut Flight, over: u32, s: f64) {
        if core::mem::replace(&mut self.over, over) != over && self.laid.is_some_and(|l| l.elapsed().as_secs_f64() < SHOWN) {
            (self.was, self.since) = (self.now, Some(-s));
        }
        (self.now, self.laid) = ((f.height, f.under, f.read.most), Some(Instant::now()));
        self.since = self.since.map(|t| t + s);
        match self.since.map(|t| t / GIVES_WAY) {
            Some(t) if t < 1.0 => ((f.height, f.under, f.read.most), f.read.less) = (self.was, t as f32),
            Some(t) if t < 2.0 => f.read.less = (2.0 - t) as f32,
            _ => self.since = None,
        }
    }
}
impl Default for Hud {
    fn default() -> Hud {
        let outline: Vec<[f64; 2]> = glass();
        let surf = face_surface(&SHAPE);
        let plane_at = |h: f64| {
            let o = surf.at(0.0, 0.0, h);
            [o, sub(surf.at(1.0, 0.0, h), o), sub(surf.at(0.0, 1.0, h), o)]
        };
        let (plane, rim) = (plane_at(DEEP), plane_at(RIM));
        let rails = [Rail::of(&outline, 1.0), Rail::of(&outline, -1.0)];
        let most = rails.iter().map(|r| r.points.len()).max().unwrap_or(0);
        Hud {
            painter: Painter::default(),
            outline: outline.iter().map(|p| [p[0] as f32, p[1] as f32]).collect(),
            plane,
            rim,
            rails,
            made_for: None,
            on: Vec::with_capacity(most),
            line: Vec::with_capacity(most),
            fades: Vec::with_capacity(most),
            modes: ByMode::default(),
            sped: Default::default(),
            onland: Default::default(),
            displays: Default::default(),
            outside: Default::default(),
            avoids: Default::default(),
            precise: false,
            options: Default::default(),
            took: std::time::Duration::ZERO,
            up: false,
            hid: false,
            lit: false,
            sat: None,
            heights: Default::default(),
        }
    }
}

impl Hud {
    /// Its letters at their sizes, a point so many pixels of a window so wide, on the card with the glass's outline: made anew where either changes.
    fn lettered(&mut self, card: &Card, scene: &mut Scene, (wide, own): (u32, f64)) -> Result<(), String> {
        let wanted = (wide, (own * 1000.0).round() as u32);
        let remade = self.made_for != Some(wanted) || self.painter.letters.is_none();
        if remade {
            self.painter.letters = Some(ui::letters::made(&SIZES.map(|s| (s * own) as f32)));
            self.made_for = Some(wanted);
        }
        if let Some(l) = self.painter.letters.as_ref().filter(|_| remade || !scene.hud_has()) {
            scene.hud_put((&card.device, &card.queue), &l.picture, l.size, &self.outline)?;
        }
        Ok(())
    }
}
impl Hud {
    /// What the player has of it turned by its key, on or off: itself, seen from outside; whether the jumper keeps itself off the ground.
    fn turned(&mut self, a: crate::controls::Act, outside: bool) {
        use crate::controls::Act;
        let (on, turned) = match a {
            Act::Outside if outside => (&mut self.outside.on, &self.outside.turned),
            Act::Avoids => (&mut self.avoids.each[self.avoids.of as usize], &self.avoids.turned),
            Act::Precision => {
                self.precise = !self.precise;
                return;
            }
            _ => return,
        };
        *on = !*on;
        turned.set(true);
    }
}
/// What a HUD is laid by, whichever it is: how it is seen, so many pixels a point; the flight, what its displays are told of it, what is asked of them; the land, what stands on it; where
/// the eye is; the ship flown; the world.
struct Seen<'a> {
    lens: &'a Lens,
    unit: f64,
    outside: bool,
    flight: &'a Flight,
    told: &'a crate::displays::Flown<'a>,
    asked: &'a crate::controls::Shown,
    land: &'a Land<'a>,
    forest: &'a crate::forest::Forest,
    at: &'a world::moment::At,
    pilot: &'a crate::piloting::Piloting,
    over: &'a world::moment::Over,
}
/// The planes what is laid stands on, so that the cockpit hides what is behind it: the first marks', the others' and which is the first of those; how many corners of the glass's outline end it.
type Planes = ([Pane; 2], usize, u32);
impl Hud {
    /// The jumper's, along its windshield's rim; its lights run along it since so long ago, s.
    fn on_rim(&mut self, by: &Seen<'_>, since: f64) -> Planes {
        let (h, lens, b) = (self, by.lens, &by.pilot.flying.ship);
        let turn = matrix_of(b.q);
        let seen = |[o, a, u]: [[f64; 3]; 3]| Pane {
            origin: lens.turned(sub(add(b.at, out_of(&turn, o)), lens.eye)),
            across: lens.turned(out_of(&turn, a)),
            up: lens.turned(out_of(&turn, u)),
        };
        let (pane, rim) = if by.outside { [h.outside.pane(lens, by.unit); 2].into() } else { (seen(h.plane), seen(h.rim)) };
        // (Across the glass, the place of the eye at rest: its own frame's port way, from the jumper's middle.)
        let across = if by.outside { 0.0 } else { h.sat.map_or(0.0, |s| s.1[0]) };
        let rail = if by.outside { &h.outside.rail } else { &h.rails[usize::from(across < 0.0)] };
        let outline = if by.outside { &h.outside.edge[..] } else { &h.outline[..] };
        // (The displays: what was asked of them, and what they darken, before all else is laid.)
        let glass = crate::displays::Glass { lens, rim: &rim, rail, flat: by.outside.then_some(by.unit) };
        h.displays.begun(&mut h.painter, &glass, h.rim, &h.rails, by.told, by.asked);
        let from = h.painter.marks.len();
        let mut laid = Laid { lens, rim: &rim, across, rail, on: &mut h.on, line: &mut h.line, fades: &mut h.fades };
        let edged = edge(&mut h.painter, &mut laid, by.flight);
        runs(&mut h.painter, &mut laid, (edged.sign, since));
        let world = h.painter.marks.len();
        h.modes.lay(&mut h.painter, (&laid, &edged, by.flight), (by.land, by.forest), (by.at, b, by.pilot.high), (outline, by.pilot, by.over), (&mut h.displays, &glass, by.told, [from, world]));
        // (None from outside: the window alone ends it.)
        ([pane, pane], usize::MAX, if by.outside { 0 } else { h.outline.len() as u32 })
    }
    /// How the eye sees what is fixed to the jumper's glass (`hud_lens::Still`), the seat's at rest at `eye` in the ship's own frame, its window's pixels a radian `focal`: none, too near it.
    fn stilled(&self, lens: Lens, b: &sim::ship::Body, (eye, focal): ([f64; 3], f64)) -> Option<Lens> {
        let turn = matrix_of(b.q);
        // (At rest he looks along the nose, level with it: right is to its starboard.)
        let [port, up, nose] = ways_in(b.q);
        let rests = [scale(port, -1.0), up, nose];
        let from = sub(add(foot_of(b), out_of(&turn, eye)), b.at);
        let was = |v: [f64; 3]| rests.map(|r| dot(r, v));
        let [o, a, u] = self.rim.map(|v| out_of(&turn, v));
        let now = Pane { origin: lens.turned(sub(add(b.at, o), lens.eye)), across: lens.turned(a), up: lens.turned(u) };
        let was = Pane { origin: was(sub(o, from)), across: was(a), up: was(u) };
        // (The true eye's three ways as the eye at rest has them.)
        let axes = [lens.axes[0], lens.axes[1], scale(lens.axes[2], -1.0)].map(|x| rests.map(|r| dot(r, x)));
        lens.stilled([now, was], axes, focal, &self.outline)
    }
    /// One that stands in the cockpit as a sheet of light, before the eye at rest in the seat, `eye` in the ship's own frame (docs/teltak-plan/hud.md).
    fn in_cockpit(&mut self, by: &Seen<'_>, eye: [f64; 3]) -> Planes {
        let (h, lens, b) = (self, by.lens, &by.pilot.flying.ship);
        let ship = tablet::ways(lens, b.q);
        let rests = lens.turned(sub(add(foot_of(b), out_of(&matrix_of(b.q), eye)), lens.eye));
        let light = Light::of(rests, ship, h.displays.tablet.bent());
        let sheet = if by.outside { Sheet::flat(lens, by.unit) } else { Sheet::standing(lens, light) };
        let window = h.outside.pane(lens, by.unit);
        // (Seen from back in the ship, its lines and its lights as much finer as it is smaller.)
        if h.displays.left {
            h.painter.unit *= light.nearer();
        }
        h.displays.tablet_begun(&sheet, by.told, by.asked);
        let seen = tablet::Seen { lens, sheet: &sheet, window: &window, edge: &h.outside.edge, ship, outside: by.outside };
        let split = h.modes.lay_on_sheet(&mut h.painter, &seen, (by.land, by.forest), (by.at, b, by.pilot.high), (by.pilot, by.over), (&mut h.displays, by.told, by.flight));
        let far = Pane { origin: [0.0, 0.0, FAR], across: [1.0, 0.0, 0.0], up: [0.0, 1.0, 0.0] };
        if by.outside { ([window, window], usize::MAX, 0) } else { ([far, light.plane()], split, 0) }
    }
}
impl Hud {
    /// None of it this frame.
    fn dark(&mut self, card: &Card, scene: &mut Scene, started: Instant) -> Result<(), String> {
        self.painter.marks.clear();
        (self.up, self.lit) = (false, false);
        self.displays.let_go();
        self.took = started.elapsed();
        scene.hud_told(&card.queue, &Block::default(), &[]);
        Ok(())
    }
    /// The eye at rest it is laid for, in the ship's own frame: of the seat it is flown from now (which, and where his eyes are once set down); left, of the last one; never sat in, the pilot's.
    fn from_seat(&mut self, craft: sim::craft::Craft, seat: Option<(Option<usize>, Option<[f64; 3]>)>) -> [f64; 3] {
        let of = |k: Option<usize>| sim::seated::eyes_of(craft, k.unwrap_or_else(|| sim::seated::pilot_of(craft)));
        if let Some((place, eye)) = seat {
            self.sat = Some((craft, eye.unwrap_or_else(|| of(place))));
        }
        let (_, eye) = self.sat.filter(|s| s.0 == craft).unwrap_or_else(|| (craft, of(None)));
        self.sat = Some((craft, eye));
        eye
    }
}
impl crate::flown::Flown {
    /// The HUD this frame, told the scene: none but from the seat the jumper is flown from, its power up or going down (its engine
    /// on or off); seen from outside it, the window's own, as the player has it.
    pub(crate) fn hud_laid(&mut self, card: &Card, scene: &mut Scene) -> Result<(), String> {
        let (started, star) = (Instant::now(), self.star_seen());
        // (None on a bare world's frames, as no jumper is drawn there: the land and the sky alone, compared frame to frame.)
        let asked = self.controls.displays.take();
        let (outside, much) = self.chased.as_ref().map_or((false, 1.0), |c| c.hud());
        for a in asked.acts() {
            self.hud.turned(a, self.chased.is_some());
        }
        self.hud.options_told();
        // (Left for a walk in it, its engine on, it stays lit at its place: the owner, 2026-12-28. Nobody's keys are its own then.)
        let (pilots, aboard) = (self.pilots(), self.seated || self.walking.is_aboard());
        let shown = !self.bare && aboard && self.walking.map.is_none() && if outside { pilots && self.hud.outside.on } else { true };
        let power = self.power;
        let lit = shown && power.up * much > 0.002;
        (self.hud.up, self.hud.lit, self.hud.displays.left) = (lit && pilots, lit, !pilots);
        if !self.hud.up {
            self.hud.displays.let_go();
        }
        let asked = if self.hud.up { asked } else { Default::default() };
        let Some(p) = self.ship.as_ref().filter(|_| lit) else { return self.hud.dark(card, scene, started) };
        let b = &p.flying.ship;
        let size = scene.size();
        let focal_of = |wide: f32| f64::from(size[0]) / (2.0 * f64::from(wide));
        let kind = b.craft.spec().hud;
        let points = if kind == Kind::Tablet { light::POINTS } else { POINTS };
        let (focal, rests) = (focal_of(self.wide()), focal_of(self.own_wide()));
        let own = rests / points;
        // (Laid on the window itself, as large however wide its speed makes the view.)
        let on_window = crate::hud_outside::Outside::unit(size.map(f64::from), own) * if kind == Kind::Tablet { crate::hud_outside::SMALLER } else { 1.0 };
        let fixed = kind == Kind::Rim && !outside;
        let (unit, own) = if outside { (on_window, on_window) } else { (if fixed { own } else { focal / points }, own) };
        let sat = self.boarding.as_ref().and_then(|b| b.sitting.as_ref());
        let eye = self.hud.from_seat(b.craft, pilots.then(|| (sat.map(|s| s.place), sat.and_then(|s| s.eye))));
        let h = &mut self.hud;
        // (Its letters at their sizes on this window for the width the player set, as sharp and as large while the view widens with the speed; made
        // anew where the window or that width changes; given again to a new card.)
        h.lettered(card, scene, (size[0], own))?;
        let [ex, ez] = self.over.under.chart.flat(self.at.up, self.over.radius());
        let lens = Lens::of([ex, self.at.y, ez], &self.at, focal, size.map(f64::from));
        let Some(lens) = (if fixed { h.stilled(lens, b, (eye, rests)) } else { Some(lens) }) else { return h.dark(card, scene, started) };
        let set = (self.controls.throttle(), self.over.radius());
        let mut flight = Flight { engine: Engine::of(&power, !b.touching), read: h.modes.read(p, set, h.avoids.loose()), ..flight_of(p, set.0, set.1, self.over.under.sea()) };
        let over = height_over(p, (&self.others, self.over.light.hour.heavens.axes), &mut flight).unwrap_or(h.modes.places.me as u32);
        h.heights.told(&mut flight, over, self.when.since);
        h.painter.begin(unit);
        h.painter.own = own;
        let day = dot(self.at.up, self.over.light.hour.heavens.sun) > DUSK;
        let (ramp, waits) = self.boarding.as_ref().map_or(([0.0; 2], false), |b| (b.goes()[0], b.waits()));
        let dial = self.gated.as_ref().map_or_else(Default::default, |g| g.dial(self.when.played));
        // (Not warned of the ground it is brought down to: the hand that has it slows for it.)
        let own = !h.modes.arriving.bringing.has_it();
        let meets = [h.displays.under.meets(), h.modes.path.filter(|_| h.modes.by.is_none()).and_then(|p| p.meets).map(|m| m.after)].map(|m| m.filter(|_| own));
        let told = crate::displays::Flown::of(p, (flight.mode, flight.throttle), (self.torch.head, ramp, waits), (self.over.under.sea(), day), meets, dial);
        let under = &self.over.under;
        let land = Land { place: &under.place, chart: &under.chart, squares: self.made.squares(), radius: self.over.radius(), sea: under.sea(), moored: &self.berths };
        h.modes.places.named = h.onland.names();
        let by = Seen { lens: &lens, unit, outside, flight: &flight, told: &told, asked: &asked, land: &land, forest: &self.forest, at: &self.at, pilot: p, over: &self.over };
        let ([pane, stands], split, outline) = match kind {
            Kind::Rim => {
                let took = h.modes.arriving.bringing.since().unwrap_or(f64::INFINITY);
                h.on_rim(&by, if power.engine { p.feeling.since.min(power.since).min(took) } else { f64::INFINITY })
            }
            Kind::Tablet => h.in_cockpit(&by, eye),
        };
        self.controls.presses |= core::mem::take(&mut h.displays.presses);
        if h.displays.ready && h.displays.small.any() {
            scene.solids_sized(&card.device, h.displays.small.size())?;
            h.displays.small.told(&card.queue, scene);
        }
        // (The hologram's own picture, drawn first in the frame: its pass's.)
        if let Some(pic) = h.modes.pictured() {
            scene.holo_sized(&card.device, pic.size)?;
            scene.holo_told((&card.device, &card.queue), &pic.block, pic.used, &pic.flat, &pic.stood);
        }
        let f = |v: [f64; 3]| [v[0] as f32, v[1] as f32, v[2] as f32, 0.0];
        let ground = self.moment.frame.u_groundLight;
        let block = Block {
            window: [size[0] as f32, size[1] as f32],
            per_px: (1.0 / focal) as f32,
            bright: (power.up * much) as f32 * h.options.light,
            marks: 0,
            outline,
            over_land: over_land([ground.x, ground.y, ground.z]),
            split: split.min(u32::MAX as usize) as u32,
            origin: f(pane.origin),
            across: f(pane.across),
            up: f(pane.up),
            star,
            stands: [f(stands.origin), f(stands.across), f(stands.up)],
            laid: lens.told(),
        };
        scene.hud_told(&card.queue, &block, if h.hid { &[] } else { &h.painter.marks });
        h.took = started.elapsed();
        Ok(())
    }
}
impl crate::flown::Flown {
    /// How many marks its HUD laid this frame.
    pub fn hud_marks(&self) -> usize {
        self.hud.painter.marks.len()
    }
    /// How long its HUD took to lay this frame.
    pub fn hud_took(&self) -> std::time::Duration {
        self.hud.took
    }
    /// At how many points of its relief in hover the land's height is read.
    pub fn hud_relief(&self) -> usize {
        self.hud.modes.relief.held()
    }
    /// What its hologram's picture was told this frame, if it was: how many trees by their pictures, and how many corners of flat faces.
    pub fn hud_picture(&self) -> Option<(usize, usize)> {
        self.hud.modes.pictured().map(|p| (p.stood.len(), p.flat.len()))
    }
    /// Its path in space this frame, if it is in space mode: in how many seconds it meets the ground (none: it does not, in the turn followed), its
    /// highest and lowest over the ground (m).
    pub fn hud_path(&self) -> Option<(Option<f64>, [f64; 2])> {
        self.hud.modes.path.map(|p| (p.meets.map(|m| m.after), p.apses))
    }
    /// How many places of the land its world has for it (`hud_places.rs`).
    pub fn hud_places(&self) -> usize {
        self.hud.modes.places.list.len()
    }
    /// How many things standing its relief keeps, and whether the jumper may set down where it is.
    pub fn hud_landing(&self) -> (usize, Option<crate::hud_relief::Landing>) {
        let r = &self.hud.modes.relief;
        (r.kept(), r.landing(&self.hud.modes.room))
    }
}

/// What the edge shows of a flight: its mode; its throttle's setting; its nose; where it goes and how fast as the land sees it (in space mode its drive
/// along its nose with it: the chart's speed across stretched to its height, as today's `seenOf`); its height over the sea, over what is under it, and in
/// space how high its orbit takes it.
fn flight_of(p: &crate::piloting::Piloting, throttle: f64, radius: f64, sea: Option<f64>) -> Flight {
    let (f, b) = (&p.flying, &p.flying.ship);
    let (mode, nose, drive, speed) = (p.mode(), ways_in(b.q)[2], p.driven(), p.speed(radius));
    let going = (speed > STILL).then(|| p.goes(radius));
    let high = b.at[1] - sea.unwrap_or(0.0);
    // (Its legs give a little as it stands: "-0.0 m".)
    let over = p.high.map(|r| r.max(0.0));
    let (height, under) = match mode {
        Mode::Hover => (over.map_or((None, high), |r| (Some(Sign::Over), r)), Some((Sign::High, high))),
        Mode::Flight => ((None, high), over.map(|r| (Sign::Over, r))),
        Mode::Space | Mode::Orbit => ((None, high), f.aloft.as_ref().map(|a| (Sign::Peak, apoapsis(p, a, drive, radius) - sea.unwrap_or(0.0))).filter(|u| u.1.is_finite())),
    };
    Flight { mode, throttle: if b.flies { throttle } else { 0.0 }, nose, going, speed, height, under, engine: Engine::RUNS, read: Default::default() }
}
/// In space, held back by another world than the one its frame is of, or by a star: its height told over that one, whose name the tab says, as it will be once that
/// one's frame has taken it (`switching.rs`), so that nothing of it says when: which one, by its place on the system's map. (Hovering 113 km over its
/// planet it said 232,048 km, those over the moon it came from, till the planet's frame took it: 2026-12-25.)
fn height_over(p: &crate::piloting::Piloting, (others, axes): (&crate::switching::Others, [[f64; 3]; 3]), flight: &mut Flight) -> Option<u32> {
    let by = p.flying.space?.1?;
    let o = p.bodies().iter().find(|b| b.key == by && by != By::Home)?;
    let a = p.seen_from(o, axes)?;
    // (By its own numbers once it is made, those its frame will go by.)
    let its = others.ahead.get(o.id?).map(|w| &w.over);
    let (radius, sea) = its.map_or((o.radius, 0.0), |w| (w.radius(), w.under.sea().unwrap_or(0.0)));
    let pull = its.map_or(sim::drive::GM_EARTH * o.mass / (o.radius * o.radius), crate::piloting::pull_of);
    let high = dot(a.p, a.p).sqrt() - radius - sea;
    let v = add(a.v, scale(ways_in(a.q)[2], p.driven()));
    // (Falling off for good, it has no highest to tell; nor over a star, but in orbit mode: slow for its pull, that would be the same height told twice.)
    let star = matches!(by, By::Sun | By::Star(_)) && flight.mode != Mode::Orbit;
    let under = if flight.mode.out() { (Sign::Peak, sim::aloft::apses_of(a.p, v, pull, radius)[0] - sea) } else { (Sign::High, high) };
    (flight.height, flight.under) = ((None, high), Some(under).filter(|u| u.1.is_finite() && !star));
    o.id
}
/// How high its orbit takes it over the planet's radius, m (endless: falling off for good): as the stars see it go, the planet's turning added.
fn apoapsis(p: &crate::piloting::Piloting, a: &sim::aloft::Aloft, drive: f64, radius: f64) -> f64 {
    let w = p.spin();
    let turning = [w[1] * a.p[2] - w[2] * a.p[1], w[2] * a.p[0] - w[0] * a.p[2], w[0] * a.p[1] - w[1] * a.p[0]];
    let v = add(add(a.v, turning), scale(ways_in(a.q)[2], drive));
    sim::aloft::apses_of(a.p, v, p.gravity(), radius)[0]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn scale(a: [f64; 3], k: f64) -> [f64; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}

/// For tests: the pilot's seat's lens and the glass's rim, looking ahead (pitched down a little), and the glass's outline on the window.
#[cfg(test)]
pub(crate) fn seated() -> (Lens, Pane, Vec<[f32; 2]>) {
    let (lens, rim) = seated_at(1.0);
    (lens, rim, Hud::default().outline)
}
/// The plane the rail is on, in the jumper's own frame: where the glass's reckoning begins, its ways across and up it.
#[cfg(test)]
pub(crate) fn plane_of_the_rail() -> [[f64; 3]; 3] {
    Hud::default().rim
}
/// The same from the seat on that side (1 the pilot's, -1 the co-pilot's), the outline left out.
#[cfg(test)]
pub(crate) fn seated_at(side: f64) -> (Lens, Pane) {
    seated_wider(side, 1.0)
}
/// The same with the view so many times as wide (1.1: as its speed widens it at the most, at the widest a player may set).
#[cfg(test)]
pub(crate) fn seated_wider(side: f64, wider: f64) -> (Lens, Pane) {
    let hud = Hud::default();
    let turn = matrix_of([1.0, 0.0, 0.0, 0.0]);
    let eye = [0.56 * side, 1.499, 1.589];
    let at = world::moment::At { up: [0.0, 1.0, 0.0], y: 0.0, yaw: core::f64::consts::PI, pitch: 0.15, roll: 0.0 };
    let lens = Lens::of(eye, &at, 771.0 / wider, [1584.0, 861.0]);
    let rim = Pane { origin: lens.turned(sub(out_of(&turn, hud.rim[0]), eye)), across: lens.turned(out_of(&turn, hud.rim[1])), up: lens.turned(out_of(&turn, hud.rim[2])) };
    (lens, rim)
}

/// How bright a light is to the eye (1: a white sheet by day).
fn luma([r, g, b]: [f32; 3]) -> f32 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}
/// How many times as dark a display's pane is over land as over the sky, by the light that land sends up as the eye sees it (1: a white sheet by day): a
/// wood's or a meadow's a little over twice; snow's and bare dust's more, where words of light were lost till 2026-12-23.
pub(crate) fn over_land(ground: [f32; 3]) -> f32 {
    let t = ((luma(ground) - 0.2) / 0.5).clamp(0.0, 1.0);
    2.3 + 1.4 * t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud_edge::Flight;
    use world::moment::At;

    /// However one's head is turned, or standing far back in the cabin, the jumper banked: each place of the glass is laid where the eye at rest has it, and drawn where the glass is
    /// truly seen; what is out there is drawn where it is truly seen through it; at rest nothing is moved at all.
    #[test]
    fn it_stands_still_on_the_glass() {
        let hud = Hud::default();
        let near = |a: Option<[f64; 2]>, b: Option<[f64; 2]>, of: &str| {
            let (a, b) = (a.expect(of), b.expect(of));
            assert!((a[0] - b[0]).hypot(a[1] - b[1]) < 1e-3, "{of}: {a:?}, {b:?}");
        };
        for side in [1.0, -1.0] {
            let eye = [0.56 * side, 1.499 + sim::ship::Body::parked([0.0; 3], 0.0).at[1], 1.589];
            let (c, s) = (0.2f64.cos(), 0.2f64.sin());
            let mut b = sim::ship::Body::parked([40.0, 300.0, -7.0], 0.7);
            b.q = sim::ship::times(b.q, [c, 0.6 * s, 0.0, 0.8 * s]);
            let turn = matrix_of(b.q);
            let [port, up, nose] = ways_in(b.q);
            let seen = |lens: &Lens, v: [f64; 3]| lens.turned(sub(add(b.at, out_of(&turn, v)), lens.eye));
            // (The eye so far from the seat's, its head turned so far round and down, in the ship.)
            let looks = |off: [f64; 3], yaw: f64, down: f64, focal: f64| {
                let ahead = [0, 1, 2].map(|k| nose[k] * yaw.cos() * down.cos() + port[k] * yaw.sin() * down.cos() - up[k] * down.sin());
                let right = [0, 1, 2].map(|k| nose[k] * yaw.sin() - port[k] * yaw.cos());
                let over = [right[1] * ahead[2] - right[2] * ahead[1], right[2] * ahead[0] - right[0] * ahead[2], right[0] * ahead[1] - right[1] * ahead[0]];
                let from = add(foot_of(&b), out_of(&turn, add(eye, off)));
                Lens { eye: from, axes: [right, over, scale(ahead, -1.0)], focal, size: [1584.0, 861.0], still: None }
            };
            let rest = looks([0.0; 3], 0.0, 0.0, 771.0);
            let glass = |q: [f64; 2]| add(hud.rim[0], add(scale(hud.rim[1], q[0]), scale(hud.rim[2], q[1])));
            for (off, yaw, down, focal) in [([0.0; 3], 0.0, 0.0, 771.0), ([0.0; 3], 0.5, 0.2, 771.0), ([0.05, -0.02, 0.1], -0.6, -0.1, 640.0), ([-0.5 * side, 0.2, -3.0], 0.1, 0.05, 700.0)] {
                let truly = looks(off, yaw, down, focal);
                let l = hud.stilled(truly, &b, (eye, 771.0)).expect("far enough");
                for q in [[0.3 * side, 0.4], [0.5 * side, 0.2], [0.1, 0.6]] {
                    let at = l.on_window(seen(&l, glass(q)));
                    near(at, rest.on_window(seen(&rest, glass(q))), "laid");
                    near(l.to_window(at.expect("laid")), truly.on_window(seen(&truly, glass(q))), "drawn");
                    // (What is out there on that way.)
                    let far = scale(seen(&truly, glass(q)), 9e3);
                    near(l.on_window(far).and_then(|w| l.to_window(w)), truly.on_window(far), "out there");
                    near(l.from_window(truly.on_window(far).expect("seen")), at, "the cursor");
                }
                assert!((0..3).all(|k| (l.ahead()[k] - nose[k]).abs() < 1e-9));
                // (The horizon's line goes through what is level; from far back, its nose up, it is not seen through the glass at all.)
                let h = crate::hud_flight::horizon(&l, side);
                assert!(h.is_some() || off[2] < -1.0);
                if let Some((h, level)) = h.zip(l.on_window(l.turned([nose[0], 0.0, nose[2]]))) {
                    assert!(h.under(level).abs() < 1e-3, "{}", h.under(level));
                }
            }
        }
    }

    /// From the pilot's seat (and the co-pilot's) of a jumper, looking ahead, down at the sill and round, every line of its edge lies on the glass:
    /// where its way from the eye meets the pane, inside the glass's outline, never off it nor over the frame.
    #[test]
    fn the_edge_lies_on_the_glass() {
        let mut hud = Hud::default();
        let glass: Vec<[f64; 2]> = glass();
        let inside = |p: [f64; 2]| {
            let mut inside = false;
            for i in 0..glass.len() {
                let (a, b) = (glass[i], glass[(i + glass.len() - 1) % glass.len()]);
                if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
                    inside = !inside;
                }
            }
            inside
        };
        let (w, h) = (1584.0, 861.0);
        let turn = matrix_of([1.0, 0.0, 0.0, 0.0]);
        let mut lines = 0;
        for side in [1.0, -1.0] {
            for (yaw, pitch) in [(0.0, 0.15), (0.3, 0.3), (-0.25, 0.0), (0.0, 0.45)] {
                let eye = [0.56 * side, 1.499, 1.589];
                let at = At { up: [0.0, 1.0, 0.0], y: 0.0, yaw: core::f64::consts::PI + yaw, pitch, roll: 0.0 };
                let lens = Lens::of(eye, &at, 771.0, [w, h]);
                let seen =
                    |[o, a, u]: [[f64; 3]; 3]| Pane { origin: lens.turned(sub(out_of(&turn, o), eye)), across: lens.turned(out_of(&turn, a)), up: lens.turned(out_of(&turn, u)) };
                let (pane, rim) = (seen(hud.plane), seen(hud.rim));
                // (No nose nor where it goes on the window: the rail's lines alone.)
                let flight = Flight { mode: Mode::Flight, throttle: 0.5, nose: [0.0, 0.0, -1.0], going: None, speed: 0.0, height: (None, 0.0), under: None, engine: Engine::RUNS, read: Default::default() };
                hud.painter.begin(1.0);
                let rail = &hud.rails[usize::from(side < 0.0)];
                edge(&mut hud.painter, &mut Laid { lens: &lens, rim: &rim, across: eye[0], rail, on: &mut hud.on, line: &mut hud.line, fades: &mut hud.fades }, &flight);
                assert!(hud.painter.marks.len() > 40, "{side} {yaw} {pitch}: {} marks", hud.painter.marks.len());
                let n = cross(pane.across, pane.up);
                for m in &hud.painter.marks {
                    for end in [[m[0][0], m[0][1]], [m[0][2], m[0][3]]] {
                        let way = [(f64::from(end[0]) - 0.5 * w) / 771.0, (0.5 * h - f64::from(end[1])) / 771.0, 1.0];
                        let off = sub(scale(way, dot(n, pane.origin) / dot(n, way)), pane.origin);
                        let on = [dot(off, pane.across), dot(off, pane.up)];
                        assert!(inside(on), "seat {side}, looking {yaw} {pitch}: {end:?} meets the pane at {on:?}, off the glass");
                        lines += 1;
                    }
                }
            }
        }
        println!("{lines} ends of lines, all on the glass");
    }

    /// A display's pane is as it was over leaves and grass, by day or night, and darker over snow and a bare moon's dust.
    #[test]
    fn a_pane_is_darker_over_bright_land_alone() {
        let over = |v: f32| over_land([v; 3]);
        assert_eq!([0.0, 0.05, 0.15].map(over), [2.3; 3]);
        assert!(over(0.45) > 2.9 && (over(0.8) - 3.7).abs() < 1e-5);
    }

    /// From either pilot's seat, its nose level, high or low and banked, all that flight mode lays is on the glass: with its nose high the level is behind
    /// the sill, and its line was drawn on the cabin till 2026-12-23. The room for its heading between the sill's tabs is on the glass.
    #[test]
    fn the_horizon_keeps_to_the_glass() {
        let mut hud = Hud::default();
        for side in [1.0, -1.0] {
            let mut laid_at = [0; 5];
            for (k, pitch) in [-0.5, 0.0, 0.25, 0.3, 0.9].into_iter().enumerate() {
                for roll in [0.0, 0.5, -0.5, 1.4] {
                    let (lens, rim) = banked(&hud, side, pitch, roll);
                    let flight = Flight { mode: Mode::Flight, throttle: 0.5, nose: [0.0, 0.0, 1.0], going: None, speed: 0.0, height: (None, 0.0), under: None, engine: Engine::RUNS, read: Default::default() };
                    hud.painter.begin(1.0);
                    let rail = &hud.rails[usize::from(side < 0.0)];
                    let mut laid = Laid { lens: &lens, rim: &rim, across: 0.56 * side, rail, on: &mut hud.on, line: &mut hud.line, fades: &mut hud.fades };
                    let edged = edge(&mut hud.painter, &mut laid, &flight);
                    let glass = crate::hud_dock::Glass::new(&lens, &rim, &hud.outline, 1.0);
                    assert!(edged.between.is_some_and(|q| glass.through(q)), "seat {side}: its heading's room {:?}", edged.between);
                    let from = hud.painter.marks.len();
                    let seen = crate::hud_flight::Seen { north: [0.0, 0.0, 1.0], east: [-1.0, 0.0, 0.0], going: Some([0.0, 0.0, 1.0]) };
                    crate::hud_flight::flight(&mut hud.painter, (&laid, &glass), &edged, &seen);
                    for m in &hud.painter.marks[from..] {
                        for end in [[m[0][0], m[0][1]], [m[0][2], m[0][3]]] {
                            // (The tick at the rail is on its line.)
                            let near = [[0.0, 0.0], [2.0, 0.0], [-2.0, 0.0], [0.0, 2.0], [0.0, -2.0]];
                            let on = near.iter().any(|d| glass.through([f64::from(end[0]) + d[0], f64::from(end[1]) + d[1]]));
                            assert!(on, "seat {side}, pitch {pitch}, roll {roll}: {end:?} is off the glass");
                        }
                    }
                    laid_at[k] += hud.painter.marks.len() - from;
                }
            }
            assert!(laid_at[1] > 40 && laid_at[4] < laid_at[1] / 2, "{laid_at:?}");
        }
    }

    /// As its nose goes up and the horizon comes down to the sill, from either seat and whichever way north lies: no line nor letter of the compass is over the
    /// sill's figures, its heading's between the two tabs alone. (The N was written over the height, a tick over the mode, till 2026-12-24.)
    #[test]
    fn nothing_of_the_compass_is_over_the_sill_s_figures() {
        let mut hud = Hud::default();
        hud.painter.letters = Some(ui::letters::made(&SIZES.map(|s| s as f32)));
        let (mut letters, mut would) = (0, 0);
        for side in [1.0, -1.0] {
            for (pitch, turn) in (-30..=30).flat_map(|k| (-9..=9).map(move |j| (0.01 * f64::from(k), 0.05 * f64::from(j)))) {
                let (lens, rim) = banked(&hud, side, pitch, 0.0);
                let flight = Flight { mode: Mode::Flight, throttle: 0.5, nose: [0.0, 0.0, 1.0], going: None, speed: 312.4, height: (None, 12_794.0), under: Some((Sign::Over, 9_272.0)), engine: Engine::RUNS, read: Default::default() };
                hud.painter.begin(1.0);
                let rail = &hud.rails[usize::from(side < 0.0)];
                let mut laid = Laid { lens: &lens, rim: &rim, across: 0.56 * side, rail, on: &mut hud.on, line: &mut hud.line, fades: &mut hud.fades };
                let edged = edge(&mut hud.painter, &mut laid, &flight);
                let (between, tabs) = (edged.between.expect("its heading's room"), edged.tabs.expect("its tabs"));
                let glass = crate::hud_dock::Glass::new(&lens, &rim, &hud.outline, 1.0);
                glass.keep_tabs(tabs);
                let from = hud.painter.marks.len();
                let north = [turn.sin(), 0.0, turn.cos()];
                let seen = crate::hud_flight::Seen { north, east: [-turn.cos(), 0.0, turn.sin()], going: Some([0.0, 0.0, 1.0]) };
                crate::hud_flight::flight(&mut hud.painter, (&laid, &glass), &edged, &seen);
                would += usize::from(lens.way(north).is_some_and(|w| glass.through([w[0], w[1] + 24.0]) && glass.on_tabs([w[0], w[1] + 14.0, w[0], w[1] + 21.0], 0.0)));
                for m in hud.painter.marks[from..].iter().filter(|m| m[3][0] == 0.0) {
                    let [ax, ay, bx, by] = m[0].map(f64::from);
                    let on = (0..=8).map(|k| f64::from(k) / 8.0).any(|t| {
                        let (x, y) = (ax + t * (bx - ax), ay + t * (by - ay));
                        glass.on_tabs([x, y, x, y], 0.0)
                    });
                    assert!(!on, "seat {side}, pitch {pitch}, north at {turn}: a line {:?} over {tabs:?}", m[0]);
                }
                for m in hud.painter.marks[from..].iter().filter(|m| m[3][0] == 1.0) {
                    let [x, y, w, h] = m[0].map(f64::from);
                    let on = glass.on_tabs([x + 3.0, y + 3.0, x + w - 3.0, y + h - 3.0], 0.0);
                    assert!(!on || (x + 0.5 * w - between[0]).abs() < 24.0, "seat {side}, pitch {pitch}, north at {turn}: a letter at {x:.0}, {y:.0} over {tabs:?}");
                    letters += 1;
                }
            }
        }
        println!("{letters} letters, an N kept off the figures {would} times");
        assert!(letters > 500 && would > 20, "{letters}, {would}");
    }

    /// The lens of a seat's eye and the glass's rim, the jumper pitched and banked about its nose, the eye with it.
    fn banked(hud: &Hud, side: f64, pitch: f64, roll: f64) -> (Lens, Pane) {
        let ((sp, cp), (sr, cr)) = ((0.5 * pitch).sin_cos(), (0.5 * roll).sin_cos());
        let turn = matrix_of([cp * cr, sp * cr, -sp * sr, cp * sr]);
        let eye = out_of(&turn, [0.56 * side, 1.499, 1.589]);
        let at = At { up: [0.0, 1.0, 0.0], y: 0.0, yaw: core::f64::consts::PI, pitch, roll };
        let lens = Lens::of(eye, &at, 771.0, [1584.0, 861.0]);
        let [o, a, u] = hud.rim;
        let rim = Pane { origin: lens.turned(sub(out_of(&turn, o), eye)), across: lens.turned(out_of(&turn, a)), up: lens.turned(out_of(&turn, u)) };
        (lens, rim)
    }

    /// From either pilot's seat looking ahead, the jumper banked any way up to upside down (the seat's eye with it, so the glass stays where it is on the
    /// window), the horizon is drawn from where it crosses the rail into the glass: the part of it drawn holds the view's middle, and runs on into the
    /// glass from where it crosses the rail.
    #[test]
    fn the_horizon_runs_into_the_glass_at_any_bank() {
        let mut hud = Hud::default();
        for side in [1.0, -1.0] {
            let mut corner: Option<[f64; 2]> = None;
            for pitch in [0.0, 0.1] {
                for roll in [0.0, 0.6, -0.6, 1.2, -1.2, 1.7, -1.7, 2.6, -2.6, core::f64::consts::PI] {
                    // (Banked about its nose, right wing down for a roll to the right; its seat's eye with it.)
                    let turn = matrix_of([(0.5 * roll).cos(), 0.0, 0.0, (0.5 * roll).sin()]);
                    let eye = out_of(&turn, [0.56 * side, 1.499, 1.589]);
                    let at = At { up: [0.0, 1.0, 0.0], y: 0.0, yaw: core::f64::consts::PI, pitch, roll };
                    let lens = Lens::of(eye, &at, 771.0, [1584.0, 861.0]);
                    let seen = |[o, a, u]: [[f64; 3]; 3]| Pane {
                        origin: lens.turned(sub(out_of(&turn, o), eye)),
                        across: lens.turned(out_of(&turn, a)),
                        up: lens.turned(out_of(&turn, u)),
                    };
                    let rim = seen(hud.rim);
                    let flight = Flight { mode: Mode::Flight, throttle: 0.5, nose: [0.0, 0.0, 1.0], going: None, speed: 0.0, height: (None, 0.0), under: None, engine: Engine::RUNS, read: Default::default() };
                    hud.painter.begin(1.0);
                    let rail = &hud.rails[usize::from(side < 0.0)];
                    let mut laid = Laid { lens: &lens, rim: &rim, across: 0.56 * side, rail, on: &mut hud.on, line: &mut hud.line, fades: &mut hud.fades };
                    let edged = edge(&mut hud.painter, &mut laid, &flight);
                    // (The glass where it is on the window whatever the bank: the eye banks with it.)
                    let c = laid.on[rail.corner].expect("its corner on the window");
                    let first = *corner.get_or_insert(c);
                    assert!(pitch > 0.0 || (c[0] - first[0]).hypot(c[1] - first[1]) < 1e-6, "seat {side}, roll {roll}: the glass's corner moved to {c:?} from {first:?}");
                    let h = crate::hud_flight::horizon(&lens, rail.side).expect("a horizon");
                    let (h, cross) = crate::hud_flight::oriented(&laid, edged.sign, h);
                    let from = cross.map_or(h.from, |(c, _)| h.from.max(h.along_to(c) + 20.0));
                    assert!(from < 0.0 && h.to > 0.0, "seat {side}, pitch {pitch}, roll {roll}: drawn from {from} to {}, crossing {cross:?}", h.to);
                    if let Some((c, n)) = cross {
                        assert!(n[0] * h.along[0] + n[1] * h.along[1] > 0.0 && h.along_to(c) < 0.0, "seat {side}, roll {roll}: it runs out of the glass at {c:?}");
                    }
                }
            }
        }
    }

    fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
        [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
    }
}
