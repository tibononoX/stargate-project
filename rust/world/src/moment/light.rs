//! What is over an eye: its sky at the time, the light that comes down, how far the eye has opened to it.
use std::sync::Arc;

use base::num::V4;
use rules::galaxy::GalaxySky;
use rules::light::air::air_mass_table;
use rules::light::{V3, lum};
use rules::weather::WeatherKind;

use super::{Back, Crowns};
use crate::given::Frame;
use crate::numbers::covers::COVERS;
use crate::sky::eye::{Opened, Room, Round};
use crate::sky::given::{Seen, give_first_crowns, give_galaxy, give_light};
use crate::sky::light::{LandLight, land_around};
use crate::sky::seasons::Now;
use crate::sky::{Eye, Hour, Sky};
use crate::worlds::{Here, Placed};

pub struct Light {
    pub sky: Sky,
    pub hour: Hour,
    pub galaxy: Option<Arc<GalaxySky>>,
    pub crowns: Option<Crowns>,
    /// The star's light through its air, by its height and the place's: what the card reads.
    pub through: Vec<V4<f32>>,
    /// The northern lights held where they are told, their time and their flow, s.
    pub still: Option<[f64; 2]>,
    /// A room the eye is in, the jumper's cabin (none: out of doors): the eye metered by its light as much as it sees of it, as today's
    /// glSky360.ts `room`, told by whoever has it each frame.
    pub room: Option<Room>,
    /// The ground's fog and dust left out, the rest of the weather as it is (the Ascended Editor's Weather menu); never in the game.
    pub clear_air: bool,
    northern: [f64; 2],
    opened: Opened,
    stars: f64,
    tones: Box<Now>,
    around: V3,
}
/// What an eye looks through, when: the server's ms, the seconds since it was last told, a weather chosen by hand.
#[derive(Clone, Copy, Debug)]
pub struct When {
    pub time: f64,
    pub since: f64,
    pub forced: Option<WeatherKind>,
}

impl Light {
    /// None: its system cannot say where it is.
    pub fn new(p: &Placed) -> Option<Light> {
        let sky = Sky::new(p)?;
        Some(Light {
            hour: Hour::default(),
            galaxy: None,
            crowns: None,
            through: air_mass_table(sky.air_now()),
            still: None,
            room: None,
            clear_air: false,
            northern: [0.0; 2],
            opened: Opened::default(),
            stars: 1.0,
            tones: Box::new([[0.0; 3]; 2 * COVERS.len() * 3]),
            around: [0.2; 3],
            sky,
        })
    }
    /// The look from high up as the plan's part 11 has it, or today's (`Sky::from_high`); the star's light through its air made again for the air it
    /// takes. True: that table changed, and the card's is to be told again.
    pub fn look_from_high(&mut self, on: bool) -> bool {
        if self.sky.from_high == on {
            return false;
        }
        self.sky.from_high = on;
        self.through = air_mass_table(self.sky.air_now());
        true
    }
    /// How far the eye is open, 1 as by day; by how much its light is told then.
    pub fn open(&self) -> [f64; 2] {
        [self.opened.adapt, self.sky.exposure * self.opened.adapt]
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
        if let Some(t) = &back.light {
            let round = Round { reflects: lum(self.around), lamps: [0.0; 3], sun_seen: back.sun_seen.unwrap_or(1.0), look, room: self.room };
            let want = self.sky.wanted(&self.hour, e, t, back.read, &round);
            self.opened = self.opened.settled(want.open, self.room, when.since);
            self.stars = want.stars;
        }
        let [adapt, open] = self.open();
        let seen = Seen { adapt, drawn_at: adapt, stars: self.stars, sun_seen: back.sun_seen.unwrap_or(1.0), look };
        self.sky.give(&self.hour, e, &seen, f);
        // (The northern lights flow up to three times as fast as they break up.)
        self.northern[0] += when.since;
        self.northern[1] += when.since.min(0.25) * (1.0 + 2.0 * self.hour.aurora.as_ref().map_or(0.0, |a| a.now.dance));
        self.sky.give_aurora(&self.hour, e, open, self.still.unwrap_or(self.northern), f);
        self.sky.give_seasons(&self.hour, &self.tones, f);
        give_galaxy(self.galaxy.as_deref(), f);
        match &self.crowns {
            Some(c) => c.give(f),
            None => give_first_crowns(f),
        }
        let land = back.light.as_ref().map(|t| self.sky.land_light(&self.hour, e, t, over_sea, open));
        if let Some(l) = &land {
            give_light(l, self.around, f);
        }
        (land, seen)
    }
    /// What the sky's own pass is told otherwise.
    pub fn give_own(&self, e: &Eye, seen: &Seen, f: &mut Frame) {
        self.sky.give_own(&self.hour, e, seen, f);
    }
    /// What the ground under the eye gives back of its light.
    fn look_round(&mut self, here: &Here) {
        let mut shares = [0.0; 32];
        if let Some(k) = COVERS.iter().position(|c| *c == here.cover) {
            shares[k] = 1.0;
        }
        self.around = land_around(&shares, f64::from(here.half), here.cover.wooded(), &self.tones, &self.sky.colors);
    }
}
