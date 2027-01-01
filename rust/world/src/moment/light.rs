//! What is over an eye: its sky at the time, the light that comes down, how far the eye has opened to it.
use std::sync::Arc;

use base::num::{V2, V4};
use rules::galaxy::GalaxySky;

use rules::light::rim::Rim;
use rules::light::{SUN_CD, V3, lum};

use super::{Back, Crowns};
use crate::given::Frame;
use crate::numbers::covers::COVERS;
use crate::sky::eye::{Opened, Room, Round, settled_to};
use crate::sky::given::{Seen, give_first_crowns, give_galaxy, give_light};
use crate::sky::light::{LandLight, land_around, north_of};
use crate::sky::northern::Northern;
use crate::sky::seasons::{Now, Year, snow_on};
use crate::sky::shine::{ByHeight, ShineTold};
use crate::sky::{Eye, Hour, SUN_SIZE, Sky};
use crate::weather::AtEye;
use crate::worlds::{Here, Placed};

/// How much the lamps one carries close the eye (his flashlight, the jumper's headlight; `carried`): a share of the way they would (in its log), and
/// at most by so much. All the way, as today's, the land outside the beam went black at night (the owner, 2026-12-22: "much less prominent
/// (still needs to adapt but not make anything outside the beam dark)").
pub const CARRIED: (f64, f64) = (0.25, 2.0);

/// How much of the way (in its log) the eye is used to a lamp's own light, where that lights the night: the gate's, his flashlight's, the jumper's headlight's. As open as it
/// is to the dark, it saw the ground 5 m before an open gate eleven times brighter than white (ticket 139; the owner, 2026-12-24); closed for the
/// lamp, all else went black (the owner, 2026-12-22, `CARRIED`). So each is seen by an eye used to it, as one's sight settles by where one looks.
pub const USED: f64 = 0.7;
/// What a lit thing gives back of a lamp's light, on the whole: for how bright it is.
const GIVES: f64 = 0.2;
/// What the eye takes the land for where a lamp's light opens it (`Sky::opened_by_lamp`), and the least the land round it is taken to give back.
const METERED: (f64, f64) = (0.25, 0.03);
/// What snow gives back, as the cover of ice does (`land_around`).
const SNOW: f64 = 0.93;

/// How a lamp's light is told: by how much, as `Light::open`'s second; how many cd/m² more a thing lit by a 1 of it is than its picture says.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Used {
    pub open: f64,
    pub cd: f64,
}

pub struct Light {
    pub sky: Sky,
    pub hour: Hour,
    pub galaxy: Option<Arc<GalaxySky>>,
    pub crowns: Option<Crowns>,
    /// Its fields of flowers' colours now, from afar (`u_fields`), told by who has its plants (desk/src/sown.rs).
    pub fields: [[f32; 4]; 32],
    /// How far they have come over the first ones, 0 to 1: all at once as a world opens, in `CROWNS_COME` s where it is seen already (`crowns_come`).
    crowned: f64,
    /// The star's light through its air, by its height and the place's: what the card reads.
    pub through: Vec<V4<f32>>,
    /// The same of its air's rim, seen from outside it.
    pub rim: Rim,
    /// The northern lights held where they are told, their time and their flow, s.
    pub still: Option<[f64; 2]>,
    /// A room the eye is in, the jumper's cabin (none: out of doors): the eye metered by its light as much as it sees of it, as today's
    /// glSky360.ts `room`, told by whoever has it each frame.
    pub room: Option<Room>,
    /// The lamps one carries, his flashlight or the jumper's headlight: their pool on the land before the eye as its meter takes it, a share of the
    /// Sun's light by colour (desk `torch.rs`, `sim::torch`), told by whoever has them each frame.
    pub carried: V3,
    /// The ground's fog and dust left out, the rest of the weather as it is (the Ascended Editor's Weather menu); never in the game.
    pub clear_air: bool,
    /// The Ascended Editor's Light and layers, never in the game: its lamp over the world's light; the northern lights, the hills' shadow left out.
    pub lamp: Option<Lamp>,
    pub no_northern: bool,
    pub no_hills: bool,
    /// The light on a ship where the eye is, this beat, while it is in the air (`Sky::ship_light`).
    pub aboard: Option<LandLight>,
    /// What comes up to it from the lit side of its world, high or low (`Sky::shine`).
    pub shine: Option<ShineTold>,
    /// What it is worked out from, kept while its air stays what it is.
    by_height: Option<ByHeight>,
    /// The world's own light on its land this beat, under a lamp: what its sky's own pass is told.
    own: Option<LandLight>,
    northern: [f64; 2],
    /// What they cast on the land.
    cast: Northern,
    opened: Opened,
    stars: f64,
    tones: Box<Now>,
    around: V3,
    /// Whether snow falls on it; what the land round the eye gives back, its snow told, as the eye has settled to it.
    snows: bool,
    pale: Option<f64>,
}
/// The Ascended Editor's lamp (its phase A4; docs/ascended-editor-plan/02-the-program.md §6), a development light laid over the world's on its land,
/// only the frame's numbers changed: the way to it in the land's frame (as `LandLight::from`, up its second), its colour (white 1), its strength (1,
/// its star's light above its air), whether the sky's light on the land is its own (`LAMP_SKY` of it) or the world's, whether it casts shadows (the
/// hills' and the sun's maps by its way; else none read). The sky, its sun's disc, the air's light stay the world's; the eye meters it as a lamp
/// round it (`Round::lamps`), so that it opens to it at night as by day. Never in the game.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lamp {
    pub way: V3,
    pub colour: V3,
    pub strength: f64,
    pub sky: bool,
    pub shadows: bool,
}
/// How much of a lamp's light its own sky gives the land.
pub const LAMP_SKY: f64 = 0.25;
/// The lowest a lamp stands, its way's up: 5° (the shaders take light from above the horizon).
pub const LAMP_LOWEST: f64 = 0.0872;

impl Lamp {
    /// Its way, a unit long, no lower than `LAMP_LOWEST`.
    pub fn from(&self) -> V3 {
        let flat = self.way[0].hypot(self.way[2]);
        let up = (self.way[1] / self.way.iter().map(|c| c * c).sum::<f64>().sqrt().max(1e-9)).clamp(LAMP_LOWEST, 1.0);
        let side = (1.0 - up * up).sqrt();
        if flat < 1e-9 { [0.0, 1.0, 0.0] } else { [self.way[0] / flat * side, up, self.way[2] / flat * side] }
    }
    /// Its light, by colour, as a star's is (the Sun's from the Earth 1), `star` its world's.
    pub fn light(&self, star: V3) -> V3 {
        let k = self.strength * lum(star);
        self.colour.map(|c| c * k)
    }
    /// The world's light on its land with it laid over: from its way, its light as strong as the eye is open (`open`, as `land_light` takes it).
    pub fn over(&self, world: &LandLight, star: V3, open: f64) -> LandLight {
        let light = self.light(star).map(|c| c * open / core::f64::consts::PI);
        let ambient = if self.sky { light.map(|c| c * LAMP_SKY) } else { world.ambient };
        LandLight { from: self.from(), direct: light, ambient, wide: SUN_SIZE, ..Default::default() }
    }
    /// What the eye meters of it, on the land round it.
    fn round(&self, star: V3) -> V3 {
        let light = self.light(star);
        let share = self.from()[1] + if self.sky { LAMP_SKY } else { 0.0 };
        light.map(|c| c * share)
    }
}

/// What an eye looks through, when: the world's moment, the rules' clock's ms; what is played, real ms (the gusts in its grass: `desk::clocked`); the
/// seconds since it was last told; a weather chosen by hand.
#[derive(Clone, Copy, Debug)]
pub struct When {
    pub time: f64,
    pub played: f64,
    pub since: f64,
    pub forced: Option<AtEye>,
}

impl When {
    /// Its weather held clear, or as its world has it (the Ascended Editor's Light and layers).
    pub fn hold_clear(&mut self, clear: bool) {
        self.forced = clear.then_some(AtEye::CLEAR);
    }
    pub fn held_clear(&self) -> bool {
        self.forced == Some(AtEye::CLEAR)
    }
}

/// A world seen already as its woods' own crowns are read: they come over the first ones in so many seconds, no wood of it changing colour at once.
const CROWNS_COME: f64 = 8.0;

impl Light {
    /// Its woods' crowns told, as their trees' pictures have them now; `seen`: the world is on show, its land from afar by the first ones till now.
    pub fn crowns_come(&mut self, crowns: Crowns, seen: bool) {
        if seen && self.crowns.is_none() {
            self.crowned = 0.0;
        }
        self.crowns = Some(crowns);
    }
    /// None: its system cannot say where it is.
    pub fn new(p: &Placed) -> Option<Light> {
        let sky = Sky::new(p)?;
        Some(Light {
            hour: Hour::default(),
            galaxy: None,
            crowns: None,
            fields: [[0.0; 4]; 32],
            crowned: 1.0,
            through: sky.turns.table(sky.air_now()),
            rim: Rim::of(sky.air_now(), sky.refract),
            still: None,
            room: None,
            carried: [0.0; 3],
            clear_air: false,
            lamp: None,
            no_northern: false,
            no_hills: false,
            aboard: None,
            shine: None,
            by_height: None,
            own: None,
            northern: [0.0; 2],
            cast: Northern::default(),
            opened: Opened::default(),
            stars: 1.0,
            tones: Box::new([[0.0; 3]; 2 * COVERS.len() * 3]),
            around: [0.2; 3],
            snows: Year::of(p, 0.0).snows,
            pale: None,
            sky,
        })
    }
    /// The look from high up as the plan's part 11 has it, or today's (`Sky::from_high`); the star's light through its air made again for the air it
    /// takes. True: that table changed, and the card's is to be told again.
    pub fn look_from_high(&mut self, on: bool) -> bool {
        if self.sky.from_high == on {
            return false;
        }
        self.sky.look_from_high(on);
        self.through = self.sky.turns.table(self.sky.air_now());
        self.rim = Rim::of(self.sky.air_now(), self.sky.refract);
        true
    }
    /// Over to this world from the one left, in one frame: the eye as open as it was, and only then used to what it sees here, slowly. (On its own, it
    /// was as open as whoever is far off this world: at the switch the cockpit went twice as bright and came back in a second and a half, 2026-12-25;
    /// and the stars went out for the beats its sky's light was not read back yet.)
    pub fn eye_from(&mut self, left: &Light) {
        self.opened = left.opened.handed(left.sky.exposure, self.sky.exposure);
        self.stars = left.stars;
    }
    /// The eye used at once to what it sees from now on, as nobody watches it; or in its own time again.
    pub fn eye_at_once(&mut self, on: bool) {
        self.opened.at_once = on;
    }
    /// Whether the eye is not used yet to the light.
    pub fn eye_settles(&self) -> bool {
        self.opened.settles()
    }
    /// How far the eye is open, 1 as by day; by how much its light is told then.
    pub fn open(&self) -> [f64; 2] {
        [self.opened.adapt, self.sky.exposure * self.opened.adapt]
    }
    /// What the land round the eye gives back, on the whole, the snow that lies on it told, as the eye has settled to it.
    pub fn gives_back(&self) -> f64 {
        self.pale.unwrap_or(METERED.0)
    }
    /// How a lamp's light is told, `light` what it throws where it shines, a share of the Sun's by colour: for an eye used to it most of the way
    /// (`USED`), where the eye is more open than that; else, by day, as all light is. It is used to it on the land round it, as pale as that is: by one
    /// strength for all, a jungle's floor was lost in the beam or snow was white in it.
    pub fn used_to(&self, light: V3) -> Used {
        let open = self.open()[1];
        let pale = self.gives_back().max(METERED.1) / METERED.0;
        let its = self.sky.exposure * self.sky.opened_by_lamp(light.map(|c| c * pale), 0.0);
        if its >= open {
            return Used { open, cd: 0.0 };
        }
        let told = open * (its / open).powf(USED);
        Used { open: told, cd: GIVES * SUN_CD * (1.0 / told - 1.0 / open) }
    }
    /// `look`: where it looks, out in space alone, where a sun is in the eye by that. `over_sea`: how high the ground under it is, m. Answers the light on the
    /// land, once the card has told its table.
    pub fn give(&mut self, e: &Eye, look: Option<V3>, (here, over_sea): (&Here, f64), back: &Back, when: &When, f: &mut Frame) -> (Option<LandLight>, Seen) {
        self.sky.at(when.time, when.forced, e, &mut self.hour);
        if self.clear_air {
            self.hour.mist = [0.0; 4];
        }
        self.sky.tones.now(self.hour.season, &mut self.tones);
        self.look_round(here);
        self.settle(here, when.since);
        if let Some(t) = &back.light {
            let lamps = self.lamp.map_or([0.0; 3], |l| l.round(self.sky.star));
            let round = Round { reflects: lum(self.around), lamps, sun_seen: back.sun_seen.map_or(1.0, |s| s[0]), look, room: self.room };
            let mut want = self.sky.wanted(&self.hour, e, t, back.read, &round);
            // (The lamps one carries close it a little: some of the way, `CARRIED`, never to less than a share of how open it is without them.)
            if self.carried != [0.0; 3] {
                let lit = self.sky.wanted(&self.hour, e, t, back.read, &Round { lamps: core::array::from_fn(|k| lamps[k] + self.carried[k]), ..round });
                want.open *= (lit.open / want.open).min(1.0).powf(CARRIED.0).max(1.0 / CARRIED.1);
            }
            // (Under a lamp, no wider than to a land lit by it alone: at night as by day, not opened by the dark sky; but by a room as much as it is
            // what the eye sees, its lamps its own.)
            let open = self.lamp.map_or(want.open, |l| {
                let least = want.open.min(self.sky.opened_by_lamp(l.round(self.sky.star), e.high));
                least * (want.open / least).powf(self.room.map_or(0.0, |r| r.share.clamp(0.0, 1.0)))
            });
            // (Just come from another world, whose sky's light is not read back yet: held as it was.)
            if back.read.is_some() || !self.opened.from_another() {
                self.stars = self.opened.stars(self.stars, want.stars, when.since);
                self.opened = self.opened.settled(open, self.room, when.since);
            }
        }
        let [adapt, open] = self.open();
        let seen = Seen { adapt, drawn_at: adapt, stars: self.stars, suns_seen: back.sun_seen.unwrap_or([1.0; 3]), look };
        self.sky.give(&self.hour, e, &seen, f);
        // (The northern lights flow up to three times as fast as they break up.)
        self.northern[0] += when.since;
        self.northern[1] += when.since.min(0.25) * (1.0 + 2.0 * self.hour.aurora.as_ref().map_or(0.0, |a| a.now.dance));
        self.sky.give_aurora(&self.hour, e, open, self.still.unwrap_or(self.northern), f);
        if self.no_northern {
            f.u_auroraOn = V2::new(0.0, 0.0);
        }
        self.cast.beat(&self.hour, when.since);
        let cast = self.cast.give(&self.hour, e, self.sky.radius / 1000.0, open, f);
        self.sky.give_seasons(&self.hour, &self.tones, f);
        give_galaxy(self.galaxy.as_deref(), f);
        f.u_fields = self.fields.map(|[r, g, b, much]| V4::new(r, g, b, much));
        match &self.crowns {
            Some(c) if self.crowned >= 1.0 => c.give(1.0, f),
            crowns => {
                give_first_crowns(f);
                if let Some(c) = crowns {
                    self.crowned = (self.crowned + when.since / CROWNS_COME).min(1.0);
                    c.give(self.crowned as f32, f);
                }
            }
        }
        let mut land = back.light.as_ref().map(|t| self.sky.land_light(&self.hour, e, t, over_sea, open));
        self.aboard = back.light.as_ref().map(|t| self.sky.ship_light(&self.hour, e, t, over_sea, open));
        for l in [&mut land, &mut self.aboard] {
            if let Some((l, n)) = l.as_mut().zip(cast.as_ref()) {
                l.under_the_northern(n);
            }
        }
        // (Under a lamp, the world's kept for its sky's own pass.)
        self.own = land.filter(|_| self.lamp.is_some());
        let lamped = |l: LandLight| self.lamp.map_or(l, |lamp| lamp.over(&l, self.sky.star, open));
        let (land, aboard) = (land.map(lamped), self.aboard.map(lamped));
        self.aboard = aboard;
        // (Under a lamp, a viewer's, no world is round it.)
        self.shine = land.as_ref().zip(back.light.as_ref()).filter(|_| self.lamp.is_none()).map(|(l, t)| self.sky.shine(&self.hour, e, (t, &mut self.by_height), l, self.around, open));
        if let Some(l) = &land {
            give_light(l, self.around, f);
        }
        (land, seen)
    }
    /// Out in space, the strongest other sun as it lights what flies there: its way as the land lies, its light as the eye is open.
    /// `y`: how high it is, m.
    pub fn beside_out_there(&self, y: f64) -> Option<[V3; 2]> {
        let (h, k) = (&self.hour, self.open()[1] / core::f64::consts::PI);
        let ((s, i), cast) = h.suns.iter().zip(1..h.hides.len()).zip(&h.cast[1..]).max_by(|a, b| lum(a.0.0.light).total_cmp(&lum(b.0.0.light)))?;
        let comes = self.sky.sun_out_there(h, i, y);
        Some([[s.at[0], s.at[1], -s.at[2]], cast.on(core::array::from_fn(|c| h.star[c] * s.light[c] * comes[c] * k))])
    }
    /// What the sky's own pass is told otherwise: under a lamp, the world's own light.
    pub fn give_own(&self, e: &Eye, seen: &Seen, f: &mut Frame) {
        self.sky.give_own(&self.hour, e, seen, f);
        if let Some(l) = &self.own {
            give_light(l, self.around, f);
        }
    }
    /// Whether what stands casts shadows on its land: under a lamp, as it is told.
    pub fn casts(&self) -> bool {
        self.lamp.is_none_or(|l| l.shadows)
    }
    /// The eye settled to what the ground under it gives back, `s` later: at once as a world is come to, then by degrees, or a lamp's light would jump as
    /// he steps from grass onto sand.
    fn settle(&mut self, here: &Here, s: f64) {
        let snow = snow_on(here, Year::at(self.hour.season, self.snows));
        let now = (lum(self.around) * (1.0 - snow) + SNOW * snow).max(METERED.1);
        self.pale = Some(settled_to(self.pale, now, s));
    }
    /// What the ground under the eye gives back of its light.
    fn look_round(&mut self, here: &Here) {
        let mut shares = [0.0; 32];
        if let Some(k) = COVERS.iter().position(|c| *c == here.cover) {
            shares[k] = 1.0;
        }
        // (By its north's share: half its year's swing, in degrees, was given for it, and a wood red in autumn lit all that was out of the sun by pure red,
        // ticket 102.)
        self.around = land_around(&shares, north_of(here.north), here.cover.wooded(), &self.tones, &self.sky.colors);
    }
}
