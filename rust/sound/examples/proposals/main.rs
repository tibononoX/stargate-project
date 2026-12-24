//! What is proposed for the sound (`sound/src/proposed.rs`), beside today's, to listen to: the same small place, hour and walk heard twice, first as the game plays
//! it, then as proposed, its own family alone; the second brought to the first's loudness so that neither wins by being louder, but for what hides, which is heard by
//! how much it takes; a file each, and how far apart the two were. No window, no world, no device.
//! `cargo run --profile live -p sound --example proposals -- <folder> [water|hides|night]`: a family, or all of them.
mod hides;
mod nights;
mod water;

use std::path::Path;
use std::sync::Arc;

use base::glam::Vec3;
use rules::environment::Biome;
use rules::system::Life;
use sound::RATE;
use sound::beds::{Land, Patch};
use sound::clips::Clips;
use sound::dsp::gain;
use sound::ears::{Ears, HEADS};
use sound::life::Moment;
use sound::loudness::Range;
use sound::meter::Meter;
use sound::place::{Around, EARTH, Nothing};
use sound::proposed::{Proposed, Set};
use sound::render::{Between, write_wav};
use sound::score::{Hearing, Listener, World};
use sound::wind::{BREEZE, Spot, rough_of};

const EARS: Ears = Ears::Headphones(HEADS[1]);
/// m from the ground to the ear.
pub const EAR: f32 = 1.7;

/// What lies so far east and north on the ground, whoever stands on it.
pub type Ground = Box<dyn Fn(f32, f32) -> Patch>;
/// A place to stand or to walk in, and what is heard there.
pub struct Scene {
    pub family: &'static str,
    pub name: &'static str,
    pub lasts: f32,
    pub land: Ground,
    /// Where the ear is at a time, s: east, north, m.
    pub walks: fn(f32) -> [f32; 2],
    /// What stands round it, told from where the ear is.
    pub around: Box<dyn Fn([f32; 2]) -> Box<dyn Around>>,
    pub world: World,
    pub moment: Moment,
    pub breeze: f32,
    pub proposed: Proposed,
    /// What else plays there, begun once and moved (a sound of the table, say): called a beat, with the time.
    pub also: fn(&mut Hearing, f64),
}
impl Scene {
    /// A mild noon on land where nothing lives, the ear still.
    pub fn new(family: &'static str, name: &'static str, land: Ground) -> Scene {
        Scene {
            family,
            name,
            lasts: 14.0,
            land,
            walks: |_| [0.0; 2],
            around: Box::new(|_| Box::new(Nothing)),
            world: World { biome: Biome::Plains, variant: None, lives: Life::None, habitability: 0.0, seed: 11 },
            moment: Moment { sun: 40.0, rising: Some(true), season: None, celsius: 15.0, wind: 3.0 },
            breeze: BREEZE,
            // (Its own family alone: what is heard to change is that.)
            proposed: match family {
                "water" => Proposed { water: Some(Set::OWN), ..Proposed::default() },
                "hides" => Proposed { hides: Some(Set::OWN), ..Proposed::default() },
                "night" => Proposed { night: Some(Set::OWN), ..Proposed::default() },
                _ => Proposed::ALL,
            },
            also: |_, _| {},
        }
    }
    /// All of it once, as today or as proposed.
    fn heard(&self, proposed: Proposed) -> Vec<f32> {
        let mut b = Between::new(EARS, Range::Normal, Arc::new(Clips::default()), RATE);
        b.hearing.world(&self.world);
        b.hearing.proposed = proposed;
        // (A few seconds before it begins: the ear settled, the sounds in their course.)
        const BEFORE: f64 = 4.0;
        let pcm = b.render(self.lasts + BEFORE as f32, |h, t| {
            let at = (self.walks)((t - BEFORE).max(0.0) as f32);
            let l = Listener { at: [f64::from(at[0]), f64::from(EAR), -f64::from(at[1])], ahead: [0.0, 0.0, -1.0], top: [0.0, 1.0, 0.0], up: [0.0, 1.0, 0.0], air: EARTH };
            let from = Standing { land: &self.land, at };
            let (trees, grass) = sound::beds::ring(&from).stands();
            let spot = Spot { breeze: self.breeze, high: EAR, rough: rough_of(trees, grass, false), rise: 0.0, from: Vec3::X };
            h.beat(t, &l, &*(self.around)(at), &from, &Moment { wind: h.wind.speed, ..self.moment }, &spot);
            (self.also)(h, t);
        });
        pcm[(BEFORE as f32 * RATE) as usize * 2..].to_vec()
    }
}
struct Standing<'a> {
    land: &'a Ground,
    at: [f32; 2],
}
impl Land for Standing<'_> {
    fn at(&self, east: f32, north: f32) -> Patch {
        sound::beds::within((self.land)(self.at[0] + east, self.at[1] + north), east.hypot(north))
    }
}

fn main() -> std::io::Result<()> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let family = std::env::args().nth(2);
    std::fs::create_dir_all(&folder)?;
    for s in water::scenes().into_iter().chain(hides::scenes()).chain(nights::scenes()).filter(|s| family.as_ref().is_none_or(|f| f == s.family)) {
        let loud = |x: &[f32]| {
            let mut m = Meter::new(EARS, RATE);
            m.hear(x);
            m.over(0, m.steps()).whole
        };
        let (today, mut new) = (s.heard(Proposed::default()), s.heard(s.proposed));
        let (a, b) = (loud(&today), loud(&new));
        // (Where one of the two is all but silent, that is the difference: left as it is; and what a thing hides is.)
        let apart = if a > -60.0 && b > -60.0 && s.family != "hides" { a - b } else { 0.0 };
        new.iter_mut().for_each(|x| *x *= gain(apart));
        let peak = today.iter().chain(&new).fold(0.0f32, |p, x| p.max(x.abs()));
        println!("{} {}: today's {a:.1} LUFS, proposed {b:.1}; highest {:.1} dBFS", s.family, s.name, 20.0 * peak.max(1e-6).log10());
        let both: Vec<f32> = today.into_iter().chain(new).collect();
        write_wav(&Path::new(&folder).join(format!("{} {}, as today then as proposed.wav", s.family, s.name)), &both, 2, RATE)?;
    }
    Ok(())
}
