//! The land's 32 covers as they are heard (docs/rust-plan/21-the-sound/04-the-covers.md): what stands and grows on each, what is under the boots, who lives
//! there and when it calls, each a line of the table; every world deals its own from them, by its seed. In the land's own order
//! (`world::numbers::covers::COVERS`; desk's `round` holds the two together). Today's voices only: what a line asks for that they have not is not here yet.
use base::stream::Stream;
use rules::environment::Variant;
use rules::system::Life as Lives;

use crate::calls::{ChorusKind, SongKind};
use crate::flock::Kinds;
use crate::foley::Ground;
use crate::life::{Active, ChorusOf, Class, DroneOf, Life, Singer, chorus_of, singer_of};
use crate::score::World;
use crate::songs::Song;

/// One cover, as it is heard.
#[derive(Clone, Copy, Debug)]
pub struct Cover {
    pub name: &'static str,
    /// How much of it is trees, and how much low growth, 0 to 1: what the wind plays on, where birds perch and insects sit.
    pub trees: f32,
    pub grass: f32,
    pub ground: Ground,
    /// How much of its own ground is standing water, 0 to 1: where its frogs are besides its waters' edges.
    pub wet: f32,
    /// How many kinds of birds, which songs they have (one named twice is twice as likely), when they sing.
    birds: (f32, f32),
    songs: &'static [SongKind],
    sings: Active,
    /// Its night's birds and its beasts, each with its chance on a world; when each beast calls.
    night: &'static [(SongKind, f32)],
    beasts: &'static [(SongKind, f32, Active)],
    /// Its insects: the chance of each, and how thick it is, 0 to 1.
    insects: &'static [(ChorusKind, f32, f32)],
    /// The chance of frogs, at its fresh waters and on its wet ground (1 and more: a second kind as often as not); of bees; of flies.
    frogs: f32,
    bees: f32,
    flies: f32,
}
const fn still(name: &'static str, trees: f32, grass: f32, ground: Ground) -> Cover {
    Cover { name, trees, grass, ground, wet: 0.0, birds: (0.0, 0.0), songs: &[], sings: Active::Dawn, night: &[], beasts: &[], insects: &[], frogs: 0.0, bees: 0.0, flies: 0.0 }
}
use Active::{Dawn, Day, Dusk, Night};
use ChorusKind::{Cicadas as Ci, Crickets as Cr, Grasshoppers as Gr, Katydids as Ka};
use SongKind::{Bellow, Bugle, Caw, Chirps, Churr, Coo, Cry, Hoot, Howl, Pipe, Roar, Trill, Warble, Whistle, Whoop};

pub const COVERS: [Cover; 32] = [
    still("ice", 0.0, 0.0, Ground::Snow),
    // (A croak or a thin whistle, far.)
    Cover { birds: (1.0, 1.0), songs: &[Caw, Whistle], ..still("bare rock", 0.0, 0.0, Ground::Rock) },
    // (No crickets: its insects whine.)
    Cover {
        birds: (2.0, 4.0),
        songs: &[Pipe, Trill, Whistle],
        sings: Day,
        night: &[(Hoot, 0.3)],
        beasts: &[(Howl, 0.4, Night)],
        flies: 1.0,
        ..still("tundra", 0.0, 0.6, Ground::Moss)
    },
    Cover {
        birds: (1.0, 3.0),
        songs: &[Whistle, Whistle, Trill, Caw],
        night: &[(Hoot, 0.8)],
        beasts: &[(Howl, 0.7, Night), (Bugle, 0.4, Dawn)],
        ..still("taiga", 0.6, 0.3, Ground::Moss)
    },
    Cover {
        birds: (3.0, 6.0),
        songs: &[Whistle, Warble, Whistle, Chirps, Coo, Caw],
        night: &[(Hoot, 0.7)],
        beasts: &[(Bugle, 0.3, Dawn), (Howl, 0.15, Night)],
        insects: &[(Cr, 0.7, 0.7)],
        frogs: 0.6,
        bees: 0.3,
        ..still("woods", 0.7, 0.4, Ground::Litter)
    },
    Cover {
        birds: (2.0, 4.0),
        songs: &[Trill, Trill, Warble, Chirps],
        night: &[(Churr, 0.3)],
        beasts: &[(Bellow, 0.2, Dusk)],
        insects: &[(Gr, 1.0, 1.0), (Cr, 0.9, 0.8)],
        frogs: 0.5,
        bees: 0.4,
        ..still("meadows", 0.0, 0.9, Ground::Grass)
    },
    Cover {
        birds: (1.0, 3.0),
        songs: &[Trill, Trill, Whistle],
        night: &[(Churr, 0.2)],
        beasts: &[(Howl, 0.4, Night)],
        insects: &[(Gr, 0.8, 0.7), (Cr, 0.4, 0.4)],
        bees: 0.1,
        ..still("steppe", 0.0, 0.8, Ground::Grass)
    },
    // (Its doves coo through the heat; its night is louder than its day.)
    Cover {
        birds: (3.0, 5.0),
        songs: &[Coo, Caw, Coo, Chirps, Whistle],
        night: &[(Churr, 0.5), (Hoot, 0.3)],
        beasts: &[(Roar, 0.7, Night), (Whoop, 0.6, Night), (Bellow, 0.25, Dusk)],
        insects: &[(Cr, 1.0, 1.0), (Gr, 0.6, 0.5), (Ci, 0.4, 0.4)],
        frogs: 0.6,
        bees: 0.2,
        ..still("savanna", 0.15, 0.7, Ground::Dirt)
    },
    // (No trills of open land; what roars there roars at dawn.)
    Cover {
        birds: (4.0, 6.0),
        songs: &[Whistle, Caw, Coo, Warble, Whistle, Caw],
        night: &[(Hoot, 0.6), (Churr, 0.3)],
        beasts: &[(Roar, 0.7, Dawn), (Whoop, 0.4, Dawn)],
        insects: &[(Cr, 0.9, 0.9), (Ka, 0.9, 1.0), (Ci, 1.0, 0.9)],
        frogs: 1.0,
        wet: 0.4,
        bees: 0.1,
        ..still("jungle", 0.9, 0.3, Ground::WetLitter)
    },
    // (Night is when it lives: a far yip, a small owl, a cricket near a bush.)
    Cover { night: &[(Hoot, 0.4)], beasts: &[(Howl, 0.4, Night)], insects: &[(Cr, 0.4, 0.3)], ..still("desert", 0.0, 0.04, Ground::Gravel) },
    Cover { birds: (0.0, 1.0), songs: &[Caw], ..still("badlands", 0.0, 0.05, Ground::Dirt) },
    Cover { birds: (1.0, 2.0), songs: &[Whistle, Whistle, Chirps], sings: Day, ..still("high ground", 0.0, 0.3, Ground::Gravel) },
    Cover { birds: (0.0, 1.0), songs: &[Chirps, Whistle, Caw], ..still("lava plain", 0.0, 0.03, Ground::Gravel) },
    Cover { birds: (0.0, 2.0), songs: &[Whistle, Pipe], sings: Day, ..still("frost-broken stone", 0.0, 0.05, Ground::Rock) },
    still("dried sea bed", 0.0, 0.0, Ground::Salt),
    still("sand sea", 0.0, 0.0, Ground::Sand),
    // (By the sea more than by the hour.)
    Cover { birds: (1.0, 3.0), songs: &[Cry, Pipe, Cry], sings: Day, insects: &[(Cr, 0.3, 0.3)], ..still("beach", 0.05, 0.1, Ground::Sand) },
    Cover { birds: (0.0, 1.0), songs: &[Whistle], sings: Day, ..still("polar desert", 0.0, 0.0, Ground::Gravel) },
    Cover { birds: (0.0, 1.0), songs: &[Whistle, Trill], ..still("cold desert", 0.0, 0.1, Ground::Gravel) },
    // (Sung from high in the air: no whistles from perches, there are none.)
    Cover { birds: (2.0, 3.0), songs: &[Trill, Trill, Pipe, Caw], sings: Day, beasts: &[(Howl, 0.2, Night)], frogs: 0.2, ..still("tussock moor", 0.0, 0.9, Ground::Grass) },
    Cover {
        birds: (3.0, 5.0),
        songs: &[Whistle, Coo, Warble, Whistle],
        night: &[(Hoot, 0.5)],
        beasts: &[(Bugle, 0.2, Dawn)],
        insects: &[(Cr, 0.8, 0.7), (Ci, 0.3, 0.4)],
        frogs: 0.4,
        bees: 0.3,
        ..still("evergreen forest", 0.7, 0.3, Ground::Litter)
    },
    // (Noon is its loudest hour.)
    Cover {
        birds: (2.0, 4.0),
        songs: &[Warble, Whistle, Chirps, Coo],
        night: &[(Hoot, 0.6), (Churr, 0.3)],
        insects: &[(Ci, 1.0, 1.0), (Cr, 0.9, 0.7), (Gr, 0.4, 0.4)],
        frogs: 0.2,
        bees: 0.8,
        ..still("Mediterranean scrub", 0.25, 0.5, Ground::Gravel)
    },
    Cover {
        birds: (2.0, 3.0),
        songs: &[Trill, Chirps, Trill],
        night: &[(Churr, 0.8)],
        insects: &[(Gr, 0.7, 0.6), (Cr, 0.4, 0.3)],
        frogs: 0.2,
        bees: 0.9,
        ..still("heath and moor", 0.02, 0.8, Ground::Grass)
    },
    // (Few, loud, pure voices.)
    Cover { birds: (1.0, 3.0), songs: &[Whistle, Whistle, Caw], night: &[(Hoot, 0.4)], frogs: 0.7, wet: 0.2, ..still("temperate rainforest", 0.85, 0.4, Ground::WetLitter) },
    Cover {
        birds: (2.0, 4.0),
        songs: &[Pipe, Cry, Pipe, Caw],
        beasts: &[(Bellow, 0.5, Dusk)],
        insects: &[(Cr, 0.5, 0.4), (Gr, 0.3, 0.3)],
        frogs: 1.6,
        flies: 0.7,
        wet: 0.8,
        ..still("marsh", 0.15, 1.0, Ground::Mud)
    },
    Cover {
        birds: (2.0, 4.0),
        songs: &[Caw, Caw, Whistle, Chirps],
        night: &[(Hoot, 0.5)],
        beasts: &[(Bellow, 0.4, Dusk)],
        insects: &[(Cr, 0.7, 0.6), (Ka, 0.5, 0.6), (Ci, 0.4, 0.5)],
        frogs: 1.6,
        flies: 0.8,
        wet: 1.0,
        ..still("swamp forest", 0.6, 0.5, Ground::Mud)
    },
    // (The quietest wet place but for its frogs; it does not run.)
    Cover { birds: (1.0, 2.0), songs: &[Pipe, Trill], beasts: &[(Bellow, 0.4, Dusk)], frogs: 1.0, wet: 0.6, flies: 1.0, ..still("bog", 0.05, 0.6, Ground::Mud) },
    // (Salt water: no frogs.)
    Cover { birds: (2.0, 3.0), songs: &[Cry, Caw, Churr], sings: Day, insects: &[(Cr, 0.6, 0.6), (Ka, 0.3, 0.4), (Ci, 0.4, 0.5)], ..still("mangrove", 0.6, 0.2, Ground::Mud) },
    Cover { birds: (2.0, 3.0), songs: &[Pipe, Pipe, Cry], sings: Day, insects: &[(Cr, 0.2, 0.3)], ..still("salt marsh", 0.0, 0.8, Ground::Mud) },
    // (All the dry land's life in a strip.)
    Cover {
        birds: (3.0, 6.0),
        songs: &[Whistle, Coo, Chirps, Warble, Caw],
        night: &[(Hoot, 0.5)],
        insects: &[(Cr, 0.9, 0.9), (Ci, 0.4, 0.5)],
        frogs: 1.2,
        wet: 0.2,
        bees: 0.2,
        ..still("green ribbon", 0.5, 0.6, Ground::Dirt)
    },
    still("fresh lava", 0.0, 0.0, Ground::Ash),
    Cover { birds: (1.0, 3.0), songs: &[Chirps, Whistle, Caw], insects: &[(Cr, 0.5, 0.4)], ..still("old lava", 0.25, 0.3, Ground::Dirt) },
];

/// So many wide choruses at once: one of each insect, two of frogs.
pub const CROWDS: usize = 6;
fn slot(kind: ChorusKind) -> usize {
    match kind {
        Cr => 0,
        Ka => 1,
        Ci => 2,
        Gr => 3,
        _ => 4,
    }
}
/// What lives in one cover of a world: who sings alone; its choruses, each in its own place and how thick it is there; its bees; its flies.
#[derive(Clone, Debug, Default)]
pub struct Lot {
    pub singers: Vec<Singer>,
    pub crowds: [Option<(ChorusOf, f32)>; CROWDS],
    pub bees: Option<DroneOf>,
    pub flies: Option<DroneOf>,
    /// Its day's birds, those too far to be told where they are.
    pub flock: Option<DroneOf>,
}
impl Lot {
    /// A world's one life, told by its biome, as a lot of the whole land.
    pub fn whole(life: &Life) -> Lot {
        Lot { singers: life.singers.clone(), crowds: core::array::from_fn(|k| life.choruses.get(k).map(|c| (*c, 1.0))), bees: None, flies: None, flock: None }
    }
}
/// So many kinds of each voice a world has: two of its covers have the same, or not.
const KINDS: f64 = 3.0;
/// What a world deals to one of its covers: who, by its seed and the cover's own line; each voice one of the world's few of its kind, so that the wood's bird
/// that also lives by the river is the same bird. Nothing where it has no complex life.
pub fn lot_of(cover: usize, w: &World) -> Lot {
    let mut lot = Lot::default();
    if w.lives != Lives::Complex {
        return lot;
    }
    let (c, rich) = (&COVERS[cover], w.richness());
    let r = &mut Stream::new(w.seed, 440 + cover as u32);
    let mut sings = |r: &mut Stream, kind: SongKind, class: Class, active: Active| {
        let which = (r.share() * KINDS) as u32;
        lot.singers.push(singer_of(&mut Stream::new(w.seed, 600 + 8 * kind as u32 + which), kind, class, active, None, rich));
    };
    if !c.songs.is_empty() {
        let kinds = r.between(f64::from(c.birds.0), f64::from(c.birds.1) + 0.99) as f32 * (0.6 + 0.4 * rich) - 0.4;
        for _ in 0..kinds.round().max(c.birds.0.min(1.0)) as usize {
            if let Some(k) = r.pick(c.songs) {
                sings(r, *k, Class::Bird, c.sings);
            }
        }
    }
    for (k, odds) in c.night {
        if r.share() < f64::from(*odds) {
            sings(r, *k, Class::Bird, if *k == Churr { Dusk } else { Night });
        }
    }
    for (k, odds, when) in c.beasts {
        if r.share() < f64::from(*odds) {
            sings(r, *k, Class::Beast, *when);
        }
    }
    let crowd = |k: ChorusKind, n: u32| chorus_of(&mut Stream::new(w.seed, 900 + 8 * k as u32 + n), k, rich);
    for (k, odds, thick) in c.insects {
        if r.share() < f64::from(*odds) {
            lot.crowds[slot(*k)] = Some((crowd(*k, 0), *thick));
        }
    }
    let frogs = c.frogs + if w.variant == Some(Variant::Lakes) && c.frogs > 0.0 { 0.6 } else { 0.0 };
    if r.share() < f64::from(frogs) {
        lot.crowds[4] = Some((crowd(ChorusKind::Frogs, 0), 1.0));
        if frogs >= 1.0 && r.share() < 0.5 {
            lot.crowds[5] = Some((crowd(ChorusKind::Frogs, 1), 1.0));
        }
    }
    let bees = c.bees + if matches!(w.variant, Some(Variant::Flowers | Variant::Spring | Variant::Maquis)) && c.bees > 0.0 { 0.6 } else { 0.0 };
    if r.share() < f64::from(bees) {
        lot.bees = Some(DroneOf::Bees(Stream::new(w.seed, 990).between(180.0, 260.0).round() as f32));
    }
    if r.share() < f64::from(c.flies) {
        // (Midges as often as not; flies.)
        let mut own = Stream::new(w.seed, 991);
        let hz = if own.share() < 0.55 { own.between(460.0, 620.0) } else { own.between(150.0, 215.0) };
        lot.flies = Some(DroneOf::Flies(hz.round() as f32));
    }
    let mut kinds = Kinds::default();
    let birds = lot.singers.iter().filter(|s| s.class == Class::Bird && Song::is(s.kind));
    kinds.iter_mut().zip(birds).for_each(|(k, s)| *k = Some((s.kind, s.pitch, s.seed)));
    lot.flock = kinds[0].map(|_| DroneOf::Flock(kinds, c.sings));
    lot
}
