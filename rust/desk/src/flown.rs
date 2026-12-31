//! A world made from its seed, flown over freely from its ground to space, or walked on: all of it, its land, its sky and its light, by our own rules.
use std::f64::consts::TAU;
use std::time::Duration;
use web_time::Instant;

use base::jobs::Pool;
use draw::given::Given;
use draw::ground::SQUARES;
use draw::programs::Trust;
use draw::scene::Scene;
use world::moment::{At, Back, Chart, Moment, Over, Room, View, When};
use world::pieces::{Detail, Land};
use world::worlds::{Eye, Which};

use crate::card::Card;
use crate::fly::WIDE;
use crate::lent::lent;
use crate::made::{LONG, Made};
use crate::open;
use crate::start::From;

/// How far the squares reach round an eye, times their own: as far as the finest pieces are drawn (today's reachFor).
pub(crate) const REACH: f64 = 4.2353;
/// A part of a beat timed: its name, when it began, how long it took.
pub type Timed = (&'static &'static str, Instant, Duration);
/// The near ground kept (`draw::rings`) holds its colours as the season had them: painted again once its year has turned by so much (as life
/// goes, every half an hour on the shortest year, 20 days; its tiles four a frame, the land worked out at each pixel meanwhile).
const SEASON_STEP: f64 = 1e-3;

/// Whether the near ground kept is to be painted again: painted when its year stood at `was`, it stands at `now` (its share, 0 to 1).
fn season_turned(was: Option<f64>, now: f64) -> bool {
    was.is_some_and(|w| {
        let d = (now - w).rem_euclid(1.0);
        d.min(1.0 - d) > SEASON_STEP
    })
}
/// Whether the near ground kept lies on another chart than this one, `kept` the last it was told of: a jump lays it anew, and what is kept by its place on
/// it would be shown at the new place, the last one's (cobbles, sand and grass in squares round the eye, 2026-12-23).
pub(crate) fn chart_laid(kept: &mut Option<Chart>, chart: Chart) -> bool {
    kept.replace(chart).is_some_and(|c| c != chart)
}
/// As the season turns (`kept`, the season last kept), the near ground kept painted again (the owner, 2026-12-21, "Phase 4 leftover (repainted as
/// seasons), needs to be done"). Whether it turned: what else is made again with it.
pub(crate) fn season(kept: &mut Option<f64>, season: f64, scene: &mut Scene) -> bool {
    let turned = season_turned(*kept, season);
    if turned {
        scene.ground_anew();
        *kept = Some(season);
    }
    kept.get_or_insert(season);
    turned
}
/// What hands ask in a beat: to the right, up, ahead, each from -1 to 1; by how much faster.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hands {
    pub go: [f64; 3],
    pub fast: f64,
}

pub struct Flown {
    pub(crate) made: Made,
    pub over: Over,
    pub at: At,
    /// Where a run begins by the gate, as `start::From` tells it (`place`; never where a resumed run or a report put the eye): Respawn puts one
    /// back there.
    pub(crate) start: ([f64; 5], Option<[f64; 6]>),
    /// The world a run begins on, and when (`anew.rs`).
    pub(crate) home: crate::anew::Home,
    pub walks: bool,
    /// Who walks, while on foot. (Boxed, as its trees, its land's lay and its HUD are: the largest things here, and a world made is handed on by value several times, each a copy on the stack.)
    pub walking: Box<crate::walking::Walking>,
    /// The free camera's own place, once it is out in space (`freed.rs`).
    pub(crate) freed: crate::freed::Freed,
    /// From world to world through the gate.
    pub trip: crate::tripping::Trip,
    /// One in the water of the open gate (`crossing.rs`).
    pub crossing: crate::crossing::Crossing,
    /// Its beats, and what was asked in each while that is kept.
    pub(crate) paced: crate::beats::Paced,
    /// The puddle jumper by its gate, once its ground is there; whether one sits in its pilot's seat; the hands on its controls.
    pub ship: Option<crate::piloting::Piloting>,
    /// Its drawing; the view from outside it while one sits in it (none: from one's eyes).
    pub(crate) shipped: Vec<crate::shipped::Shipped>,
    pub(crate) ringed: crate::ringed::Ringed,
    pub(crate) chased: Option<crate::beats::Chased>,
    /// How far off that is, as the wheel set it, m.
    pub outside_far: crate::beats::Far,
    /// Where one walks through the grass and went these last seconds: pushed aside there.
    pub(crate) trail: world::moment::trodden::Trail,
    /// What crossed the ground of each world and left its track there (`sim::tracks`), kept in files.
    pub(crate) tracks: crate::walked::Walked,
    /// The player's own places: their marks, the systems bookmarked.
    pub placed: crate::placed::OwnPlaces,
    /// Of them, what the card was told.
    pub(crate) shown: Option<crate::tracked::Shown>,
    /// The marks of ships near, which keep down what grew there.
    pub(crate) marks: crate::pressing::Marks,
    /// How long since one that fades was looked for, s.
    pub(crate) fade: f64,
    /// What of it one walks on, its ramp, its door, its lamps; one being set down into it.
    pub boarding: Option<crate::boarding::Boarding>,
    pub seated: bool,
    pub(crate) controls: crate::controls::Controls,
    /// The worlds of its system beside its own, made ahead as the jumper nears them; what a scene of another is opened with.
    pub others: crate::switching::Others,
    pub(crate) screen: wgpu::TextureFormat,
    pub(crate) trust: Trust,
    pub(crate) wide: f32,
    pub(crate) when: When,
    pub(crate) pace: crate::clocked::Pace,
    pub(crate) still: bool,
    /// The other ships there are, and what is in each, made ahead.
    pub berths: crate::berths::Berths,
    /// Those that are on other worlds, and where each last stood.
    pub fleet: crate::fleet::Fleet,
    /// The last beat's parts, what each took: told to the developer's panel.
    pub parts: Vec<Timed>,
    /// What its frames had made of its land, for the run's log.
    pub land_made: crate::telemetry::land::Made,
    /// What a frame may have made of it, as its card keeps up.
    pub allowed: crate::allowed::Allowed,
    pub moment: Moment,
    pub(crate) began: Instant,
    last: Instant,
    /// Its trees, grown as it is flown over.
    pub(crate) forest: Box<crate::forest::Forest>,
    /// What the eye sees this beat: asked by all that is drawn into the view (`sight.rs`).
    pub(crate) sight: crate::sight::Sight,
    /// How its land lies round the ear, for what is heard: asked of it a few places a frame (`lay.rs`).
    pub lay: Box<crate::lay::Lay>,
    /// Its gate, once it is first seen on its own world.
    pub gated: Option<crate::gated::Gated>,
    /// The first world of the book dialled so long ago, ms (`--dialled`).
    pub(crate) dialled: Option<f64>,
    /// The world the player began on.
    pub(crate) own: Option<u32>,
    /// Fires on the gate's chart, m: lamps alone, laid by a view that asks for them (`Flown::camp`).
    pub(crate) fires: Vec<[f64; 3]>,
    /// What glows of what grows round the eye, by night.
    pub(crate) shine: crate::glowing::Glowing,
    /// The light of what is molten near the eye.
    pub(crate) lava: crate::lava_light::LavaLight,
    /// The caves near.
    pub(crate) caved: crate::caved::Caved,
    /// The use key was pressed on foot since the last frame, by nothing nearer taken: the DHD's, if one is at it.
    pub(crate) uses: bool,
    /// Every tree near made at once: while all of it is waited for.
    pub(crate) whole: bool,
    /// Its land alone, no tree on it: for what is told of the land.
    pub bare: bool,
    /// The shadows of what stands on its land, the sun's maps drawn and read; the Ascended Editor's switch (on in the game).
    pub shadows: bool,
    /// Its woods' colours from afar were given (a view's): its own trees' are not told over them.
    pub crowns_told: bool,
    /// How much the views move with what one does, the player's comfort: 1 as the game has it, 0 still.
    pub motion: f64,
    /// How strong the suns' rays in the eye and their flares are: 1 as they are, 0 none.
    pub rays: f64,
    /// How much of its creeping plant a gate wears, whatever its world's draw (`--creepers`).
    pub creepers: Option<(f64, Option<u32>)>,
    /// How fine the land is drawn, as the player's graphics set it.
    detail: Detail,
    /// Its card is a small one (`Card::is_small`): less is held (`screened::Gets`).
    pub(crate) small: bool,
    /// Where its year stood when the near ground kept was last painted whole again.
    pub(crate) kept_season: Option<f64>,
    pub(crate) kept_on: Option<Chart>,
    /// Its map's levels asked for from so many times as high as they are (1; more, to compare with a finer drawing: `pops::finer`).
    pub(crate) finer: f64,
    /// Drawn as the reference (rust-plan/13, step 0; `reference.rs`): every level of its map read wherever it is held, its squares pinned, no page
    /// baked for afar shown.
    pub(crate) reference: bool,
    /// His flashlight and the jumper's headlight (`torch.rs`).
    /// The jumper's power, held by itself, and its engine as the HUD shows it.
    pub power: sim::aboard::power::Power,
    pub torch: crate::torch::Torch,
    /// What he uses: his hand going to it, what of it is lit (`using.rs`).
    pub(crate) used: crate::using::Used,
    /// What he carries, and what of it is on.
    pub kit: sim::kit::Kit,
    /// Its land drawn without its air, its colour as it is lit (`--before-air`, `scales.rs`): the frame's `u_albedo` told -1.
    pub before_air: bool,
    /// Its clouds from high up, behind the weather's switch.
    pub clouded: crate::clouded::Clouded,
    /// The jumper's HUD, from the seat it is flown from; what is seen of its speed with it.
    /// (Boxed: the largest thing here, and a world made is handed on by value several times, each a copy on the stack.)
    pub(crate) hud: Box<crate::hud::Hud>,
    /// A world being opened in place (the Ascended Editor's: `opening.rs`).
    pub(crate) opening: crate::opening::Opening,
    /// Itself, being made again from what was saved (`remade.rs`).
    pub remade: crate::remade::Remade,
    /// Put somewhere by `--at`: so high over its own ground, once that is read there (the eye's `y` is over the gate's ground, which a place
    /// thousands of km off may be kilometres over or under); none once it stands there.
    pub(crate) landing: Option<f64>,
    /// Its load, told part by part till all of it is in round the eye (`loading.rs`).
    pub load: crate::loading::Load,
    /// Whether its last beat had all it is drawn with.
    pub(crate) drawn: bool,
    /// How many points its frames are drawn at, at the most, as the player's graphics set it (`Scene::drawn_as`); none, the window's own.
    pub(crate) points: Option<u32>,
    /// What stands by the gate shown as a viewer asks (the Ascended Editor's Model Viewer: `posed.rs`); none: as play has it.
    pub posed: Option<crate::posed::Posed>,
    /// One taken through the gate's water to a moment, as a viewer asks (the Ascended Editor's Wormhole Viewer: `wading.rs`); none: as play has it.
    pub(crate) wading: Option<Box<crate::wading::Wading>>,
    /// How near its ground a flying eye may come, m: one standing's height (`walking::EYES`), but where a viewer looks at what is small.
    pub lowest: f64,
}

/// The scene a world is drawn in, its programs asked for, not waited for (`open::waited_told`).
fn scene_of(card: &Card, pool: &Pool, over: &Over, window: ([u32; 2], wgpu::TextureFormat), trust: Trust) -> Result<Scene, String> {
    let kind = if over.light.sky.airless() { "airless" } else { "living" };
    let mut scene = Scene::new(&card.device, &card.queue, pool, Given::empty(window.0, kind), window.1, trust)?;
    scene.over(&card.device, &card.queue, &(&*over).into())?;
    Ok(scene)
}

/// The eye where a run begins: told outright, or on its gate's chart (east and south, m; how high over its ground; round and down, degrees).
fn started((place, at): ([f64; 5], Option<[f64; 6]>), radius: f64) -> At {
    let [x, z, high, yaw, pitch] = place;
    match at {
        Some([x, y, z, high, yaw, pitch]) => At { up: [x, y, z], y: high, yaw, pitch, roll: 0.0 },
        None => At::on_chart(&Chart::default(), [x, z], high, yaw.to_radians(), pitch.to_radians(), radius),
    }
}

/// The same as a run is told it (`From`), on its world's map if it names a place there; how high over its ground it is then to be put, once that is read.
pub(crate) fn first_eye(over: &mut Over, from: &From) -> (At, Option<f64>) {
    let place = over.place().clone();
    // (Its chart laid under the eye there, as a flight there lays it: else a shot keeps it at the gate, and draws only the far look; where a report was made,
    // thousands of km off, its near ground stood in blocks a quarter of a metre wide.)
    let Some((way, [y, yaw, pitch])) = from.on_map(place.mapped.facts.seed) else {
        let mut at = started((from.place, from.at), over.radius());
        if from.at.is_some() {
            over.follow(&mut at);
        }
        return (at, None);
    };
    let mut at = At { up: place.globe.from_map(way), y, yaw, pitch, roll: 0.0 };
    over.follow(&mut at);
    (at, Some(y))
}

impl Flown {
    /// Where a run begins, by the gate of the world one is on: on foot there, through one's own eyes (as a run begins, the owner, 2026-12-21).
    pub(crate) fn stands_at_start(&mut self) {
        self.at = started(self.start, self.over.radius());
        (self.walks, self.landing) = (true, None);
        self.trip.stands();
        self.walking.anew();
    }
    /// A world waited for, and the scene it is drawn in.
    pub fn new(card: &Card, pool: &Pool, which: Which, from: &From, window: ([u32; 2], wgpu::TextureFormat), trust: Trust) -> Result<(Flown, Scene), String> {
        let (flown, mut scene) = Flown::new_told(card, pool, which, from, window, trust, &mut |step, within| Flown::making_told(card, which, step, within))?;
        open::whole(&mut scene, pool)?;
        Ok((flown, scene))
    }
    /// The same, the step it is at told as it goes, again and again (`loading::STEPS`, its first four: its maps, its gate, its sky and its land,
    /// its shaders): a loading screen drawn meanwhile (the game's start).
    pub fn new_told(
        card: &Card,
        pool: &Pool,
        which: Which,
        from: &From,
        window: ([u32; 2], wgpu::TextureFormat),
        trust: Trust,
        told: &mut dyn FnMut(usize, f64),
    ) -> Result<(Flown, Scene), String> {
        let began = Instant::now();
        // (Nothing is played meanwhile: the whole computer is at it, till it is made and `settle_anew`'s or `settled`'s wait is over.)
        pool.all_hands(true);
        let mut load = crate::loading::Load::new(pool);
        let mut told = |step: usize, within: f64| {
            load.at(step);
            told(step, within);
        };
        let mut which = which;
        let (made, place) = loop {
            let (made, place) = Made::new(which, (from.gate, from.today_s_land, from.keeper()), SQUARES, (pool, &mut |step| told(step, 0.0)))?;
            let Some(another) = from.first.as_ref().and_then(|f| f.another(&place)) else { break (made, place) };
            which = another;
        };
        told(2, 0.0);
        let (detail, few) = crate::screened::at_first(card.is_small());
        let mut over = Over::new(place.clone(), Land::new(&place, detail)).ok_or("its system cannot say where it is")?;
        println!("its world in {:.2} s", began.elapsed().as_secs_f64());
        told(3, 0.0);
        let mut scene = scene_of(card, pool, &over, window, trust.clone())?;
        // (Its trees grown and its rocks made by whichever threads its shaders leave: the shaders were asked for first.)
        let forest = Box::new(crate::forest::Forest::new(&place, pool));
        let start = (from.place, None);
        let (at, landing) = first_eye(&mut over, from);
        let wide = from.wide.map_or(WIDE.to_radians().tan(), |w| w as f32);
        let (mut when, pace) = crate::clocked::starts(from, &place.gate.env.day);
        crate::clocked::at_hour(&mut over, &mut when, from.hour);
        let (still, moment, last) = (from.now.is_some(), Moment::default(), Instant::now());
        let mut flown = Flown { marks: Default::default(), ringed: Default::default(), clouded: Default::default(), posed: None, creepers: None, wading: None, lowest: crate::walking::EYES, gated: None, dialled: from.dialled, own: from.own.or(from.first.is_some().then_some(which.seed)), land_made: Default::default(), allowed: Default::default(), shine: Default::default(), fires: Vec::new(), lava: Default::default(), caved: Default::default(), uses: false, made, over, at, start, home: crate::anew::Home::new(which, from), walks: false, walking: Box::new(crate::walking::Walking::of(from.who)), paced: Default::default(), freed: Default::default(), ship: None, shipped: Vec::new(), chased: None, tracks: Default::default(), placed: Default::default(), shown: None, fade: 0.0, outside_far: Default::default(), trail: Default::default(), boarding: None, seated: false, controls: Default::default(), others: Default::default(), trip: Default::default(), crossing: Default::default(), screen: window.1, trust, wide, when, pace, still, moment, began, last, forest, sight: Default::default(), lay: Default::default(), whole: false, bare: false, shadows: true, crowns_told: false, motion: 1.0, rays: 1.0, detail, small: card.is_small(), kept_season: None, kept_on: None, finer: 1.0, reference: false, power: Default::default(), torch: Default::default(), used: Default::default(), kit: Default::default(), before_air: false, parts: Vec::new(), berths: pool.into(), fleet: Default::default(), hud: Default::default(), opening: Default::default(), remade: Default::default(), landing, load: Default::default(), drawn: false, points: None };
        // (And its squares and its woods' tiles meanwhile: they were begun once the last shader was there, 13 to 60 s after, until 2026-12-23.)
        flown.clouded.on = from.weather && !from.clear;
        flown.others.ahead.thrift = few;
        // (Its gate and its near ground's room meanwhile too: 0.3 s of the first frame shown, 2026-12-31.)
        let beside = crate::gate_ahead::Beside::begun((card, pool), &mut flown);
        // (Not with today's look, which is told after: `look_from_high`.)
        open::waited_told(&mut scene, pool, &mut |scene| {
            told(3, scene.programs.come());
            if !from.today_s_land {
                flown.meanwhile(card, pool, scene);
            }
        })?;
        beside.taken(&mut flown);
        load.aside();
        flown.load = load;
        pool.all_hands(false);
        Ok((flown, scene))
    }

    /// Whether what its near ground's rings are kept in waits for its next frame.
    pub fn rings_made(&self) -> bool {
        self.ringed.there()
    }
    /// On another card, the last one lost: its land to be made again, its light read again.
    pub fn again(&mut self, card: &Card, pool: &Pool, window: ([u32; 2], wgpu::TextureFormat), trust: Trust) -> Result<Scene, String> {
        self.over.land = Land::new(self.over.place(), self.detail);
        self.over.air_shade.anew();
        self.over.back = Back::default();
        self.over.shaded_anew();
        self.trip.lost();
        self.others.ahead.lost();
        self.opening.ahead.lost();
        self.gated.iter_mut().chain(&mut self.others.gate_left).for_each(|g| g.lost());
        self.others.gate_made = None;
        // (The ships' meshes and their corners' shade were on it too: ticket 239.)
        self.shipped.clear();
        self.ringed.lost();
        let mut scene = scene_of(card, pool, &self.over, window, trust)?;
        open::waited_told(&mut scene, pool, &mut |_| {})?;
        if let Some(g) = &self.over.light.galaxy {
            scene.stars(&card.device, &card.queue, g)?;
        }
        // (Its woods and all that lies among them, the walls of the caves near and the tracks on its ground: put on a card once each, and none was there again.)
        self.forest.again(self.over.place(), pool);
        (self.caved, self.shown) = Default::default();
        self.remade_anew();
        Ok(scene)
    }
    /// On a card short of memory: fewer worlds made ahead.
    pub fn thrifty(&mut self) {
        self.others.ahead.thrift = true;
    }
    /// The look from high up as the plan's part 11 has it, or today's (`--old-look`): its air's tables told again for it.
    pub fn look_from_high(&mut self, on: bool, card: &Card, scene: &Scene) {
        // (What stands and the ground one is on, worked out here, by the same: world::patch::Globe::from_high.)
        if self.over.place().globe.from_high.swap(on, std::sync::atomic::Ordering::Relaxed) != on {
            self.forest.away();
        }
        if self.over.light.look_from_high(on) {
            scene.through_anew(&card.queue, &self.over);
        }
    }
    /// The far land coloured by its levels, or not (F4, `--levels`): the sky's and the globe's alike.
    pub fn tint_levels(&mut self, on: bool) {
        self.over.place().globe.tinted.store(on, std::sync::atomic::Ordering::Relaxed);
        self.over.light.sky.tinted = on;
    }
    pub fn levels_tinted(&self) -> bool {
        self.over.light.sky.tinted
    }
    fn light_told(&mut self, tall: f32) {
        // (The eye metered by a ship's cabin as much as it sees of it: else, at night, its lamps blew it white.)
        self.over.light.room = self.cabin_seen(tall.into()).filter(|(c, _)| c.share > 0.0).map(|(c, lighting)| Room { share: c.share, opens: c.opens, lux: c.lux, day: c.day, lighting }).or_else(|| self.cave_seen());
        self.over.light.sky.rays = self.rays;
        self.over.light.eye_at_once(self.unwatched());
    }
    /// The suns behind a ship's walls, `s` seconds on. Their maps of what stands: drawn again as its trees come, or not at all.
    fn suns_told(&mut self, unmade: bool, s: f64) {
        self.suns_behind_walls(s);
        let s = &mut self.over.suns;
        (s.on, s.stood, s.unmade, s.crowded) = (!self.bare && self.shadows && self.over.light.casts(), self.forest.stood(), unmade, self.forest.crowded(s.crowded));
    }
    /// Its view so wide, from its left edge to its right, degrees.
    pub fn widen(&mut self, degrees: f32) {
        self.wide = (degrees / 2.0).to_radians().tan();
    }
    /// Its frames drawn at so many points at the most from the next beat on (`points`).
    pub fn drawn_at(&mut self, most: Option<u32>) {
        self.points = most;
    }
    /// Its land drawn so fine from now on: made again round one.
    pub fn detailed(&mut self, d: Detail) {
        if d != self.detail {
            self.detail = d;
            self.over.land = Land::new(self.over.place(), d);
        }
    }
    /// How fine its land is drawn.
    pub fn detail(&self) -> Detail {
        self.detail
    }
    /// Trees stood from outside (the Ascended Editor's), and a clearing among the world's own, on the gate's chart: drawn from the next beat.
    pub fn show(&mut self, shown: &[crate::forest::Shown], cleared: Option<([f64; 2], f64)>) {
        self.forest.show(shown, cleared);
    }
    /// The world's own trees, and its things, each kept to a patch round a place of the planet (its unit way from the middle, its reach, m),
    /// or not (the Ascended Editor's Nature Viewer): none past it drawn, nor their shadows; a reach of 0, none of them at all.
    pub fn keep_within(&mut self, kept: (Option<([f64; 3], f64)>, Option<([f64; 3], f64)>)) {
        self.forest.keep_within(kept);
    }
    /// Which sorts of the world's own things are left out, by `sown::Lies` (the Ascended Editor's Nature Viewer).
    pub fn leave_out(&mut self, left: crate::sown::Left) {
        self.forest.leave_out(left);
    }
    /// Its grass drawn, near and far, or none of it (the Ascended Editor's Nature Viewer).
    pub fn grass_shown(&mut self, on: bool) {
        self.forest.grass_shown(on);
    }
    /// Its weather held clear, or as its world has it (the Ascended Editor's Light and layers): from the next beat.
    pub fn hold_clear(&mut self, clear: bool) {
        self.when.hold_clear(clear);
    }
    /// Whether its weather is held clear.
    pub fn held_clear(&self) -> bool {
        self.when.held_clear()
    }
    /// All its near trees drawn at one level, in full (0), their middle one (1) or their far one (2); none, each by its size on the screen (the Ascended
    /// Editor's Level).
    pub fn trees_at(&mut self, level: Option<u8>) {
        self.forest.drawn_at(level);
    }
    /// Low cacti of any form shown apart, past its world's own (the Ascended Editor's Nature Viewer): made and put on the card with the next beat,
    /// as the things' kinds `shown_kinds` gives; drawn by the world's own kinds' programs, as the game draws them.
    pub fn sow_shown<K: Into<crate::sown::Own>>(&mut self, kinds: Vec<K>) {
        self.forest.things_mut().sow_shown(kinds);
    }
    /// Stones of any rock and any way they came shown apart in their place (`Lying::strew_shown`): drawn by the world's own stones' programs.
    pub fn strew_shown(&mut self, kinds: Vec<crate::stones::Stone>) {
        self.forest.things_mut().strew_shown(kinds);
    }
    /// The things' kinds those shown apart are, once on the card (`desk::sown::SHOWN` on).
    pub fn shown_kinds(&self) -> core::ops::Range<usize> {
        self.forest.things().shown_kinds()
    }
    /// Things shown where they are asked, of any kind on the card (today's, the world's own, those shown apart), listed and culled with the world's
    /// own each beat (`Flown::show` the trees').
    pub fn show_things(&mut self, shown: &[crate::lying::ShownThing]) {
        self.forest.show_things(shown);
    }
    /// Its own world's squares, once they are there: what its land is drawn from (the Ascended Editor reads its height by them).
    pub fn squares(&self) -> Option<&world::worlds::Squares> {
        self.made.squares()
    }
    /// How high the land is at a place of the chart, over the gate's ground, m, as one walks on it; none: not there yet.
    pub fn land_at(&mut self, at: [f64; 2]) -> Option<f64> {
        let way = self.over.under.chart.way(at, self.over.radius());
        self.over.under.bottom(way, self.made.squares()?, f64::INFINITY)
    }
    /// Its forest: its trees standing near and their models (the Ascended Editor measures a patch's woods by them), read only.
    pub fn forest(&self) -> &crate::forest::Forest {
        &self.forest
    }
    /// The tangent of half its view's width now: the player's, a little more in the jumper as its speed widens it (`sim::felt`), and more from outside.
    pub fn wide(&self) -> f32 {
        let seat = self.ship.as_ref().filter(|_| self.seated).map_or(0.0, |p| p.feeling.half_wider(self.motion));
        let more = self.chased.as_ref().map_or(seat, |c| c.wider);
        if more > 0.0 { (self.wide.atan() + more as f32).tan() } else { self.wide }
    }
    /// The same as the player set it: what is made for a width, or steered by it, keeps to this one.
    pub fn own_wide(&self) -> f32 {
        self.wide
    }
    /// The window lost the keys: all let go.
    pub fn let_go(&mut self) {
        self.controls.let_go();
        self.hud.displays.let_go();
    }
    /// Its world's time, ms.
    pub fn now(&self) -> f64 {
        self.when.time
    }
    /// Whether the eye stands where it was put: an eye put by `--at` waits till its ground is read there, then stands so high over it.
    pub fn landed(&mut self) -> bool {
        let (Some(high), Some(squares)) = (self.landing, self.made.squares()) else { return self.landing.is_none() };
        if let Some(ground) = self.over.under.floor(self.at.up, squares) {
            (self.at.y, self.landing) = (ground + high, None);
        }
        self.landing.is_none()
    }
    /// How high over the ground, m.
    pub fn high(&self) -> f64 {
        self.at.y - self.over.under.high
    }
    /// How high over the highest land as far round as its trees are drawn, m; under it, as low as it is less than none.
    fn above(&self) -> f64 {
        let (over, globe) = (&self.over, &self.over.place().globe);
        self.at.y - globe.land[0] - over.land.bounds.highest_round(globe.to_map(self.at.up), over.under.reach.trees, globe.radius)
    }
    /// Whether one stands on its land, for how the world is drawn: not up from a seat of a jumper in the air, whose view is the seat's own (the owner,
    /// 2026-12-25: "View doesn't look right when walking inside the jumper while it's flying": the land had no air before it, the sky no planet).
    /// Nor out of it on foot so high over the land (the owner, 2026-12-27: "the planet's render looks off when that character is stranded in space").
    pub fn on_the_land(&self) -> bool {
        /// So high over the land, m, he stands on none of it.
        const OFF_IT: f64 = 1000.0;
        let carried = self.walking.is_aboard() && self.ship.as_ref().is_some_and(|p| !p.flying.ship.touching);
        self.walks && !self.seated && !carried && self.walking.feet().is_none_or(|p| p[1] - self.over.under.high < OFF_IT)
    }
    /// On foot, the eye the frame is drawn from: the camera after him; the DHD used by hand, over its dial or turned a little after the mouse.
    pub fn eye_on_foot(&self) -> Option<At> {
        let mut at = self.walking.drawn.filter(|_| self.walks && !self.seated)?;
        if let Some(put) = self.eye_put() {
            return Some(put);
        }
        if let Some(h) = self.gated.as_ref().map(|g| &g.hand) {
            let (chart, r) = (self.over.under.chart, self.over.radius());
            let [yaw, pitch] = h.turned();
            (at.yaw, at.pitch) = (at.yaw + yaw, at.pitch + pitch);
            at = h.over(|p| chart.way(p, r)).unwrap_or(at);
        }
        Some(self.eye_by_the_water(at))
    }
    /// A beat of it: what was made taken in, its moment told, the frame before it begun. False: something it is drawn with is not there yet.
    pub fn beat(&mut self, card: &Card, pool: &Pool, scene: &mut Scene, encoder: &mut wgpu::CommandEncoder, s: f64) -> Result<bool, String> {
        self.paced.begins(scene);
        self.others.leaving.beat(pool);
        // (Its parts told and let go by whoever shows them; kept no longer where none does.)
        if self.parts.len() > 512 {
            self.parts.clear();
        }
        self.landed();
        self.outside_told();
        self.stops_told();
        let part = (&"the worlds beside, the trip", Instant::now());
        self.others(card, pool, scene, s)?;
        if self.wading.is_some() { self.wades(scene) } else { self.trip(card, pool, scene)? }
        self.opened(card, pool, scene)?;
        self.made_again(card, pool, scene)?;
        self.parts.push((part.0, part.1, part.1.elapsed()));
        // (On foot, the frame is drawn from where the camera after him is, not his eyes: from there for this frame only.)
        let kept = self.evened();
        let (body, mut aloft) = (self.at, None);
        if let Some(eye) = self.eye_on_foot() {
            self.at = eye;
        } else if !self.walks || self.seated {
            // (Flying free, or sat in the jumper, the star map's ground: the view up over the camera, as today's.)
            let (chart, r, last) = (self.over.under.chart, self.over.radius(), self.over.under.high);
            let (under, squares) = (&mut self.over.under, self.made.squares());
            let land = |x: f64, z: f64| squares.and_then(|q| under.floor(chart.way([x, z], r), q)).unwrap_or(last);
            if let Some(at) = self.walking.aloft((&body, self.seated), (&chart, r), land, s) {
                (self.at, aloft) = (at, Some(last));
            }
        }
        // (His flashlight or the jumper's headlight, from the eye the frame is drawn from: `torch.rs`.)
        self.torch_beat(scene, &card.queue, s);
        self.over.land.lacks = scene.lacks_land();
        let there = self.seen_beat(card, pool, scene, encoder, s);
        // (Another world's land drawn beside, by its own scene, before this one's frame lays it in.)
        let size = scene.drawn_size();
        let view = View { walks: self.on_the_land(), wide: self.wide(), tall: size[1] as f32 / size[0] as f32, across: size[0] };
        let part = (&"the worlds beside", Instant::now());
        card.queue.laps.whole(encoder, "the worlds beside", |encoder| self.beside_beat(card, scene, encoder, &view))?;
        self.parts.push((part.0, part.1, part.1.elapsed()));
        self.at = body;
        self.put_back(kept);
        // (The ground under one again, not under the map's camera: how high one is, what is heard there go by it.)
        if let Some(last) = aloft {
            let under = &mut self.over.under;
            under.high = self.made.squares().and_then(|q| under.floor(body.up, q)).unwrap_or(last);
        }
        if let Some(squares) = self.made.squares() {
            let part = (&"the land asked for what is heard", Instant::now());
            let under = &self.over.under;
            let season = (TAU * self.over.light.hour.season).cos();
            self.lay.beat(&under.place, squares, &under.chart, (self.at.up, (self.at.y - under.high).max(0.0)), season);
            self.parts.push((part.0, part.1, part.1.elapsed()));
        }
        // (A page's programs come one by one behind the loading screen: a frame that lacks one is not drawn, whatever else of it is there. Its world
        // came sooner than they did, and it was black till the last: 2026-12-23.)
        self.drawn = matches!(there, Ok(true)) && !scene.lacks(true);
        // (Its programs another draws for, now that nothing waits for them: two at a time, or they had taken every one of the jobs' threads. None in a
        // page: a minute and a half of its browser's compilers, all its windows held still if it is left meanwhile, and no less for the card, 2026-12-23.)
        if !self.settles() && !cfg!(target_arch = "wasm32") {
            scene.programs.more(pool, 2);
            self.others.ahead.other_kind(card, pool, (&self.over, self.screen), &self.trust);
        }
        if self.settles() {
            self.load.beat(&self.parts, pool);
        }
        there
    }
    /// Another sky's stars, once they are there.
    fn stars_come(&mut self, card: &Card, scene: &mut Scene) -> Result<(), String> {
        if let Some(g) = self.made.stars() {
            scene.stars(&card.device, &card.queue, &g)?;
            self.over.light.galaxy = Some(g);
        }
        Ok(())
    }
    /// Where one walks through the grass, and went these last seconds, its feet's: pushed aside there, by and by standing again.
    fn trail_beat(&mut self, card: &Card, scene: &mut Scene, s: f64) {
        self.trail.step((self.walks && !self.seated && !self.trip.going() && !self.walking.is_aboard()).then(|| self.walking.feet()).flatten(), s);
        scene.grass_trodden(&card.queue, &self.trail.told());
    }
    /// The frame's beat, as seen from where `at` is now.
    fn seen_beat(&mut self, card: &Card, pool: &Pool, scene: &mut Scene, encoder: &mut wgpu::CommandEncoder, s: f64) -> Result<bool, String> {
        self.others.left_since(s);
        self.stars_come(card, scene)?;
        scene.drawn_as(&card.device, &card.queue, self.points)?;
        let (size, place, r) = (scene.drawn_size(), self.over.place().clone(), self.over.radius());
        let view = View { walks: self.on_the_land(), wide: self.wide(), tall: size[1] as f32 / size[0] as f32, across: size[0] };
        let on = self.eye_over(&place);
        let part = (&"the world's making", Instant::now());
        // (Other worlds' squares round the same eye with its own, if their lands are drawn beside: `beside.rs`.)
        self.beside_at();
        self.made.beat(on, (&self.over.land.wanted, &self.over.land.afar.asks), self.others.asks(), pool);
        self.parts.push((part.0, part.1, part.1.elapsed()));
        let most = self.land_may(scene);
        let squares = self.made.squares().ok_or("no world")?;
        let part = (&"the land chosen", Instant::now());
        let seen = self.over.seen(&self.at, &view);
        (self.over.land.afar.able, self.over.land.afar.off, self.over.land.hurried) = (scene.afar_able(), self.reference, self.hurries());
        self.over.land.beat(&place, squares, &seen, self.began.elapsed().as_secs_f64(), most);
        self.parts.push((part.0, part.1, part.1.elapsed()));
        let part = (&"the land told the card", Instant::now());
        scene.afar_before(encoder);
        // (What its land baked for afar told this beat, not taken: all of it the next.)
        self.over.land.afar.all = !scene.land(&card.queue, encoder, &place, squares, &self.over.land);
        if self.over.land.afar.all {
            return Ok(false);
        }
        self.parts.push((part.0, part.1, part.1.elapsed()));
        self.clocks_on(s);
        self.light_told(view.tall);
        self.suns_told(!scene.suns_there(), s);
        self.over.air_shade.on = true;
        self.presses_beat(scene, &card.queue, s);
        self.placed_beat(pool);
        let squares = self.made.squares().ok_or("no world")?;
        let part = (&"the moment, its light and air", Instant::now());
        self.over.at(&self.at, &view, squares, &self.when, &mut self.moment);
        self.caved.from_under(self.eye_there(), &mut self.over, &mut self.moment);
        moment_told(&mut self.moment, &self.others, self.over.light.hour.planets.iter().map(|p| p.body), (self.before_air, self.reference));
        // (The near ground's rings made once its eye comes down near its land: a world's scene drawn beside never has them.)
        self.ringed.beat((card, pool), scene, (self.high(), view.narrowest()))?;
        let there = scene.told(&card.queue, encoder, &self.moment, &self.over);
        card.queue.laps.lap(encoder, "the sky's tables");
        // (The land baked for afar: this beat's pages, its table.)
        scene.afar(&card.device, &card.queue, encoder, &self.moment.frame, (&self.over.land.afar, &place, squares))?;
        card.queue.laps.baked(encoder, self.land_counted(scene));
        if season(&mut self.kept_season, self.over.light.hour.season, scene) {
            self.over.land.afar.anew();
        }
        self.clouds_beat((card, pool), scene, encoder, s)?;
        card.queue.laps.lap(encoder, "the weather");
        self.parts.push((part.0, part.1, part.1.elapsed()));
        // (Its trees: a metre's pixels a metre away, at the player's own width, not its speed's; the year's moment for its north, how much later its south's.)
        let (focal, year) = (f64::from(size[0]) / (2.0 * f64::from(self.wide)), (self.over.light.hour.season + 0.25, self.over.light.sky.tones.later()));
        self.trail_beat(card, scene, s);
        if !self.bare {
            // (What the eye sees: its view, and what the ground and the thick woods hide, put in before anything is listed to be drawn.)
            let part = (&"what the eye sees", Instant::now());
            self.sight.look(&self.at, &self.over.under.chart, &seen, self.over.land.apart(), r);
            self.forest.occlude(&mut self.sight, &self.over.under.chart, r);
            if self.walking.hollows.within() {
                self.sight.from_under();
            }
            self.sight.rise();
            self.parts.push((part.0, part.1, part.1.elapsed()));
            // (Its gate first: what it casts is in the sun's map its trees are drawn into.)
            // (Each taken out while it is drawn, the rest of the world read meanwhile.)
            lent(self, |f| &mut f.gated, |f, gated| {
                let part = (&"the gate", Instant::now());
                f.gate_beat(gated, (card, pool), scene, focal);
                f.parts.push((part.0, part.1, part.1.elapsed()));
                let squares = f.made.squares().ok_or("no world")?;
                f.forest.creep(f.creepers_beat((card, scene, pool), &place, squares, gated));
                Ok::<(), String>(())
            })?;
            lent(self, |f| &mut f.crossing, |f, crossing| {
                if f.wading.is_some() { f.wade_told(crossing, scene, &card.queue) } else { f.beyond_beat(crossing, scene, &card.queue, s) }
            });
            let drawn = lent(self, |f| &mut f.shipped, |f, shipped| f.ships_beat(shipped, (card, pool), scene, focal))?;
            self.parts.push(drawn);
            self.person_comes();
            self.person_beat((card, scene), s)?;
            self.uses = false;
            let part = (&"the woods", Instant::now());
            if let Some(alone) = self.trees_yet() {
                let squares = self.made.squares().ok_or("no world")?;
                self.forest.trees_alone = alone;
                self.forest.beat((card, scene, pool), (&place, squares), (&self.at, (&self.over.under.chart, (&self.over.under.grass, self.over.under.grass_by)), &self.sight), (focal, (self.high(), self.above()), (self.over.under.reach.trees, self.over.under.reach.models)), year, (self.haste(), &self.over.suns.draws, self.over.back.ground.is_some()));
            }
            self.parts.extend([(part.0, part.1, part.1.elapsed())].into_iter().chain(self.forest.parts.drain(..)));
            self.caves_beat((card, scene, pool), &place)?;
            self.over.light.fields = *self.forest.fields();
            // (The woods' colour from afar: its own trees', once their pictures are read, unless a view's was asked for.)
            if let Some(c) = self.forest.crowns().filter(|_| !self.crowns_told) {
                self.over.light.crowns_come(c, self.far_over());
            }
        }
        let part = (&"the HUD", Instant::now());
        self.hud_beat(card, pool, scene)?;
        self.parts.push((part.0, part.1, part.1.elapsed()));
        Ok(there)
    }
    /// A frame of it without a window, `s` seconds on: its beat, sent to the card and waited for.
    pub fn frame(&mut self, card: &Card, pool: &Pool, scene: &mut Scene, s: f64) -> Result<bool, String> {
        let mut encoder = card.device.create_command_encoder(&Default::default());
        let there = self.beat(card, pool, scene, &mut encoder, s)?;
        card.queue.send(encoder.finish());
        self.sent(scene);
        card.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
        Ok(there)
    }
    /// What of it needs none of its programs, made while they are compiled: its squares round the eye, its trees, its tiles near and far.
    fn meanwhile(&mut self, card: &Card, pool: &Pool, scene: &mut Scene) {
        let place = self.over.place().clone();
        self.made.beat(self.eye_over(&place), (&[], &[]), std::iter::empty(), pool);
        self.forest.meanwhile((card, scene, pool), &place, (&self.at, &self.over.under.chart), ((self.high(), self.above()), self.over.under.reach.trees));
    }
    /// The eye as its world's squares are asked round it.
    fn eye_over(&self, place: &world::worlds::Placed) -> Eye {
        Eye { at: place.globe.to_map(self.at.up).map(|v| v * (1.0 + self.at.y / self.over.radius())), high: self.high().max(0.0) / self.finer, reach: REACH }
    }
    /// The seconds since it was last asked.
    pub fn since(&mut self) -> f64 {
        let s = self.last.elapsed().as_secs_f64();
        self.last = Instant::now();
        s.min(0.25)
    }

    /// All it wants waited for: its land whole, its light read back, the eye settled.
    pub fn settled(&mut self, card: &Card, pool: &Pool, scene: &mut Scene) -> Result<(), String> {
        let from = Instant::now();
        let mut come = crate::loading::Forward::default();
        pool.all_hands(true);
        // (Its trees first, grown on the pool's threads.)
        while !self.bare && (self.forest.waits() || self.creepers_wait()) && from.elapsed() < LONG {
            self.forest.taken(card, scene);
            self.waits_told(card, &mut come);
            std::thread::sleep(Duration::from_millis(1));
        }
        // (The land its own while after the trees: grown slowly, with the processor busy, they had taken all of it, and the land failed at once.)
        let from = Instant::now();
        let mut still = 0;
        self.whole = true;
        while still < 40 {
            let mut encoder = card.device.create_command_encoder(&Default::default());
            self.began -= Duration::from_secs(1);
            self.beat(card, pool, scene, &mut encoder, 1.0)?;
            card.queue.send(encoder.finish());
            self.sent(scene);
            card.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
            // (Its far trees' tiles come from the jobs' threads: given a moment, so that few beats go by meanwhile.)
            if !self.bare && self.forest.waits_afield() {
                std::thread::sleep(Duration::from_millis(5));
            }
            self.waits_told(card, &mut come);
            let waiting = self.waited();
            // (Its clouds too, which no loading screen waits for: they come in on their own as one plays.)
            still = if self.clouded.waits() || waiting.iter().any(|w| w.0) { 0 } else { still + 1 };
            if from.elapsed() > LONG {
                pool.all_hands(false);
                let what: Vec<&str> = waiting.iter().filter(|w| w.0).map(|w| w.1).collect();
                return Err(format!("not settled in {} s: {} still wait ({} pieces; its clouds {}; its trees: {}; {})", LONG.as_secs(), what.join(", "), self.over.land.waiting(), self.clouded.waits(), self.forest.waits_for(), self.over.land.told()));
            }
        }
        self.whole = false;
        pool.all_hands(false);
        self.berths.wait();
        println!("all of it in {:.2} s", from.elapsed().as_secs_f64());
        self.load.over();
        Ok(())
    }
}

/// What the moment is told past its sky and land: the land's colour before its air, if asked (`--before-air`); the moons and planets whose lands
/// are drawn beside, laid in since the beat before (`others`): their balls left out of the sky (`bodies`, which each of the sky's planets is), their
/// lands drawn by their own scenes.
/// `reference`: drawn as the reference (`reference.rs`), every level of its map read wherever it is held.
fn moment_told(moment: &mut Moment, o: &crate::switching::Others, bodies: impl Iterator<Item = Option<usize>>, (before_air, reference): (bool, bool)) {
    if before_air {
        moment.frame.u_albedo = -1.0;
    }
    crate::reference::every_level(moment, reference);
    let apart = |id: usize| o.beside.iter().any(|b| b.shown && b.id as usize == id) && o.laid.iter().flatten().any(|l| l.0 as usize == id);
    moment.apart(bodies.enumerate().filter(|(_, b)| b.is_some_and(apart)).map(|(k, _)| k));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Painted again once its year has turned by a thousandth, either way, across the year's end too; not before.
    #[test]
    fn the_ground_kept_is_painted_again_as_the_season_turns() {
        assert!(!season_turned(None, 0.3));
        assert!(!season_turned(Some(0.3), 0.3005));
        assert!(season_turned(Some(0.3), 0.3015));
        assert!(season_turned(Some(0.3), 0.2985));
        assert!(!season_turned(Some(0.9998), 0.0003));
        assert!(season_turned(Some(0.9995), 0.0010));
    }
    /// Begun again on another chart, once; not on the same one, nor the first time.
    #[test]
    fn the_ground_kept_is_painted_again_on_another_chart() {
        let (gate, radius) = (Chart::default(), 6.0e6);
        let mut there = gate;
        assert!(there.follow(&mut At { up: [0.6, 0.8, 0.0], y: 2.0, yaw: 0.0, pitch: 0.0, roll: 0.0 }, radius));
        let mut kept = None;
        assert!(!chart_laid(&mut kept, gate) && !chart_laid(&mut kept, gate));
        assert!(chart_laid(&mut kept, there) && !chart_laid(&mut kept, there));
    }
}
