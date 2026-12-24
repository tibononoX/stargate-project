//! Where the audio tuner's ear stands: on one of the game's 32 covers, flat ground all round, with a shore, a brook, a pond or a lake if they are asked; told the
//! game's sound as a world is (`desk::lay`, `desk::round`), by the same rules. It is heard by its cover, as the game asks its land; or, all of it, by a biome, as
//! the game heard a world before its sound was told the land: by the biome of its gate (`biome_of`).
use base::glam::Vec3;
use desk::cold::Frost;
use desk::lay::told;
use desk::round::{air_of, cover, met, spot_in, spot_over};
use rules::environment::{BIOMES, Biome, Season};
use rules::system::Life;
use sound::beds::{BARE, Land, Of, Patch, Water, ring};
use sound::covers::COVERS as HEARD;
use sound::life::Moment;
use sound::place::{Around, Met, Stuff};
use sound::score::{Listener, World};
use sound::wind::Spot;
use world::map::covers::{QuickBiome as Q, game_biome};
use world::numbers::covers::{COVERS, Cover, beside};

use super::look::Look;
use super::stands::PAST;

/// m from the ground to the ear.
pub const EAR: f64 = 1.7;
/// How far east its sea begins, m; how far north its brook runs, east to west; its pond's middle, east and north, and how wide it is from there.
pub const SHORE: f32 = 60.0;
pub const BROOK: f32 = 25.0;
pub const POND: ([f32; 2], f32) = ([-21.0, -21.0], 12.0);
/// Its lake, told the same way, its near bank where the pond's is: wide enough for a breeze to raise waves on it, which none does on the pond.
pub const LAKE: ([f32; 2], f32) = ([-154.0, -154.0], 200.0);
/// Half its brook's width, m; how much a river so wide carries on the land, to the ear (`desk::lay::carried`).
pub const HALF: f32 = 2.0;
pub const CARRIES: f32 = 0.13;
/// How much its ground rises from its still waters, m a metre.
const SLOPE: f32 = 0.05;
/// How far west its edge with another cover lies, m, north to south; the walk across it, from so far east to so far, and how fast, m/s.
pub const EDGE: f32 = -30.0;
pub const WALK: [f32; 2] = [45.0, -90.0];
pub const PACE: f32 = 1.4;
/// How far from its middle the ear may be taken, m.
pub const STRAYS: f32 = 200.0;
/// The gate and the jumper, east and north, where the world has none: before the ear as it opens.
pub const GATE: [f64; 2] = [0.0, 25.0];
pub const JUMPER: [f64; 2] = [-14.0, 8.0];
/// Where it is, degrees north: the sun's way over it.
const LATITUDE: f64 = 45.0;

/// The hours that have a name: the sun as high as this, degrees, going up or down (none: the day's middle, or the night's).
pub const TIMES: [(&str, Option<(f64, bool)>); 4] = [("Dawn", Some((2.0, true))), ("Noon", None), ("Dusk", Some((-1.0, false))), ("Midnight", None)];
/// m/s over open ground, 10 m up.
pub const WINDS: [(&str, f32); 5] = [("Still", 0.0), ("Light air", 3.0), ("The game's breeze", sound::wind::BREEZE), ("A wind", 11.0), ("A gale", 19.0)];
/// How habitable its world is (the Earth's 1); none: nothing lives there that calls.
pub const LIVES: [(&str, Option<f32>); 4] = [("None", None), ("Poor", Some(0.2)), ("Middling", Some(0.5)), ("Rich", Some(0.8))];
/// Its air's pressure, the Earth's 1.
pub const AIRS: [(&str, f64); 4] = [("None", 0.0), ("Thin, as on Mars", 0.016), ("As ours", 1.0), ("Thick", 5.0)];
/// Its own: the opened world's, as the game tells its life; none on a cover's own place, which has no year.
pub const SEASONS: [(&str, Option<Season>); 7] = [
    ("Its own", None),
    ("Spring", Some(Season::Spring)),
    ("Summer", Some(Season::Summer)),
    ("Autumn", Some(Season::Autumn)),
    ("Winter", Some(Season::Winter)),
    ("The dry season", Some(Season::Dry)),
    ("The wet season", Some(Season::Wet)),
];

pub fn names() -> Vec<String> {
    COVERS.iter().map(|c| desk::hud_land::cover_name(*c).to_string()).collect()
}
/// The biomes a place can be heard as: all that lie open to a sky.
pub fn biomes() -> impl Iterator<Item = Biome> {
    BIOMES.into_iter().filter(|b| !matches!(b, Biome::Undersea | Biome::Cavern | Biome::Icecave))
}
/// The biome a gate on a cover would have: what the game heard all its world as, before its land. One on no map: that of the first cover it lies beside.
pub fn biome_of(c: Cover) -> Biome {
    let of = |q: Q| game_biome(q, false, false);
    match c {
        Cover::Map(q) => of(q),
        Cover::SaltMarsh => Biome::Beach,
        Cover::FreshLava | Cover::OldLava => of(Q::LavaPlain),
        other => beside(other).first().map_or(Biome::Plains, |q| of(*q)),
    }
}
/// Whether it lies by the sea.
pub fn coast(c: Cover) -> bool {
    matches!(c, Cover::Map(Q::Beach) | Cover::Mangrove | Cover::SaltMarsh)
}
/// Its warmth to begin with, °C: a mild day's there.
pub fn warmth(c: Cover) -> f32 {
    match c {
        Cover::Map(q) => match q {
            Q::Ice | Q::SeaIce => -15.0,
            Q::PolarDesert => -10.0,
            Q::FrostBrokenStone => -2.0,
            Q::Tundra | Q::HighGround => 4.0,
            Q::BareRock | Q::ColdDesert => 6.0,
            Q::TussockMoor => 8.0,
            Q::Taiga | Q::LavaPlain | Q::Sea => 10.0,
            Q::HeathAndMoor | Q::TemperateRainforest => 12.0,
            Q::Woods | Q::Meadows | Q::Steppe => 16.0,
            Q::EvergreenForest => 18.0,
            Q::Beach | Q::Mediterranean => 22.0,
            Q::Savanna | Q::Badlands => 26.0,
            Q::Jungle | Q::DriedSeaBed => 27.0,
            Q::Desert | Q::SandSea => 31.0,
        },
        Cover::Bog => 10.0,
        Cover::Marsh | Cover::SaltMarsh | Cover::OldLava => 16.0,
        Cover::SwampForest => 22.0,
        Cover::Mangrove | Cover::GreenRibbon => 26.0,
        Cover::FreshLava => 30.0,
    }
}

fn tilt(season: Option<Season>) -> f64 {
    match season {
        Some(Season::Summer) => 23.4,
        Some(Season::Winter) => -23.4,
        _ => 0.0,
    }
}
/// The sun over its horizon at an hour, degrees; whether it goes up.
pub fn sun(hour: f64, season: Option<Season>) -> (f64, bool) {
    let (lat, dec, h) = (LATITUDE.to_radians(), tilt(season).to_radians(), ((hour - 12.0) * 15.0).to_radians());
    ((lat.sin() * dec.sin() + lat.cos() * dec.cos() * h.cos()).clamp(-1.0, 1.0).asin().to_degrees(), hour < 12.0)
}
/// The hour of one of `TIMES`.
pub fn hour_of(time: usize, season: Option<Season>) -> f64 {
    let Some((high, up)) = TIMES[time].1 else { return if time == 1 { 12.0 } else { 0.0 } };
    let (lat, dec) = (LATITUDE.to_radians(), tilt(season).to_radians());
    let h = ((high.to_radians().sin() - lat.sin() * dec.sin()) / (lat.cos() * dec.cos())).clamp(-1.0, 1.0).acos().to_degrees() / 15.0;
    if up { 12.0 - h } else { 12.0 + h }
}

/// What a place is heard by: its cover (its number in `COVERS`), as the game asks its land; or a biome, the same all over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    Cover(usize),
    Biome(Biome),
}

/// A piece of flat land, by how much of it are trees and grass, with the water asked for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Small {
    /// How much of it are trees and grass, which cover it is; the same of the land past its edge, if it has one.
    pub trees: f32,
    pub grass: f32,
    pub of: Of,
    pub beyond: Option<(f32, f32, Of)>,
    pub shore: bool,
    pub brook: bool,
    pub pond: bool,
    pub lake: bool,
    /// What the cold does to its ground and its waters, where it is heard by its cover (a biome's knew none).
    pub frost: Frost,
    /// Where the ear is on it, m east and north of its middle: what is asked of it is asked from there.
    pub from: [f32; 2],
}
/// Bare ground, dry, no edge to it, the ear in its middle.
pub const OPEN: Small =
    Small { trees: 0.0, grass: 0.0, of: Of::Biome, beyond: None, shore: false, brook: false, pond: false, lake: false, frost: Frost { snow: false, fresh: false, salt: false }, from: [0.0; 2] };
impl Small {
    /// What its waters' banks are found by (`sound::banks`), at a place so far east and north of the ear: how far its brook's edge is; how high the ground stands
    /// over its still water and its sea, a gentle slope all the way.
    fn banks(&self, east: f32, north: f32) -> (f32, f32) {
        let (east, north) = (east + self.from[0], north + self.from[1]);
        let away = if self.brook && !self.frost.fresh { Small::away(north) } else { f32::INFINITY };
        let sea = if self.shore { SHORE - east } else { f32::INFINITY };
        (away, SLOPE * sea.min(self.still(east, north)))
    }
    /// How far the edge of its lake is from a place of its own, or its pond's, m; less than none, in it.
    fn still(&self, east: f32, north: f32) -> f32 {
        let ([x, y], wide) = if self.lake { LAKE } else { POND };
        if self.lake || self.pond { (east - x).hypot(north - y) - wide } else { f32::INFINITY }
    }
    /// How far its brook's edge is from a place so far north of its middle, m, as the land tells a river's (`River::away`).
    fn away(north: f32) -> f32 {
        ((north - BROOK).abs() - HALF).max(0.0)
    }
    /// What lies so far east and north of the ear, a water taken `more` m wider than it is.
    fn within(&self, east: f32, north: f32, more: f32) -> Patch {
        let (east, north) = (east + self.from[0], north + self.from[1]);
        let (trees, grass, of) = self.beyond.filter(|_| east < EDGE).unwrap_or((self.trees, self.grass, self.of));
        let pond = self.still(east, north) <= more;
        if let Of::Cover(of) = of {
            let still = if self.shore && east > SHORE { Water::Sea } else if pond { Water::Lake } else { Water::Dry };
            let river = (self.brook && still != Water::Sea && Small::away(north) <= more).then_some((CARRIES, HALF));
            let ice = if still == Water::Sea { self.frost.salt } else { self.frost.fresh };
            return told(of, (river, still), (self.frost.snow, ice), more);
        }
        if self.shore && east > SHORE {
            Patch { water: Water::Sea, ..BARE }
        } else if self.brook && Small::away(north) <= more {
            Patch { water: Water::River(CARRIES), ..BARE }
        } else if pond {
            Patch { water: Water::Lake, ..BARE }
        } else {
            Patch { trees, grass, of, ..BARE }
        }
    }
    /// As it is drawn: its waters as wide as they are (its brook, narrower than what is drawn of the land, a line of its own).
    pub fn drawn(&self, east: f32, north: f32) -> Patch {
        Small { brook: false, ..*self }.within(east, north, 0.0)
    }
    /// What its brook's own line is, where it runs: its water, or its ice.
    pub fn bed(&self) -> Patch {
        self.within(0.0, BROOK, 0.0)
    }
}
impl Land for Small {
    /// (The sound asks the land in sixteen directions at seven distances only (`sound::beds`): a water narrower than between two of them is met by the
    /// nearest, or it would not be heard at all.)
    fn at(&self, east: f32, north: f32) -> Patch {
        let far = east.hypot(north);
        let p = if self.brook && (self.pond || self.lake) && Small::away(north + self.from[1]) > 0.4 * far {
            Small { brook: false, ..*self }.within(east, north, 0.2 * far)
        } else {
            self.within(east, north, if self.brook { 0.4 } else { 0.2 } * far)
        };
        let (away, over) = self.banks(east, north);
        Patch { away, over, ..p }
    }
}
impl Around for Small {
    fn ray(&self, from: Vec3, dir: Vec3, far: f32) -> Option<Met> {
        let m = met((from, dir, far), EAR, None, |_, _| 0.0)?;
        let p = from + dir * m.far;
        let water = self.within(p.x, p.z, 1.5).water != Water::Dry;
        Some(if water { Met { stuff: Stuff::Water, ..m } } else { m })
    }
}

/// Where the ear is after so long a walk to and fro, from so far east of the middle to so far, m.
pub fn along(seconds: f64, [from, to]: [f32; 2]) -> f32 {
    let long = f64::from(from - to);
    let gone = (seconds * f64::from(PACE)).rem_euclid(2.0 * long);
    from - gone.min(2.0 * long - gone) as f32
}
/// The walk there is to take: past what stands before the ear, or across the edge.
pub fn walk(l: &Look) -> [f32; 2] {
    if l.between.is_some() { [PAST, -PAST] } else { WALK }
}
/// All a place tells the game's sound.
pub struct Set {
    pub land: Small,
    pub listener: Listener,
    pub spot: Spot,
    pub world: World,
    pub sun: (f64, bool),
}
/// Which way the ear looks, degrees from north by east, along the ground (the chart's east, up, south).
pub fn ahead(turned: f64) -> [f64; 3] {
    let a = turned.to_radians();
    [a.sin(), 0.0, -a.cos()]
}
/// A place's own, by what it is heard by and what is asked of it: the pressure of its air, its warmth, how habitable (none: nothing calls), its voices' seed.
pub fn set(by: By, [shore, brook, pond, lake]: [bool; 4], (pressure, celsius): (f64, f32), (lives, seed): (Option<f32>, u32), (turned, breeze): (f64, f32)) -> Set {
    let (biome, of, (trees, grass)) = match by {
        By::Cover(k) => (biome_of(COVERS[k]), Of::Cover(k as u8), (HEARD[k].trees, HEARD[k].grass)),
        By::Biome(b) => (b, Of::Biome, cover(b)),
    };
    let frost = if of == Of::Biome { Frost::default() } else { Frost::at(celsius.into()) };
    let land = Small { trees, grass, shore, brook, pond, lake, of, frost, ..OPEN };
    let up = [0.0, 1.0, 0.0];
    let lives = lives.map_or((Life::None, 0.0), |h| (Life::Complex, h));
    Set {
        land,
        listener: Listener { at: [0.0, EAR, 0.0], ahead: ahead(turned), top: up, up, air: air_of(false, pressure, celsius, false) },
        spot: Spot { breeze, ..if of == Of::Biome { spot_over(biome, EAR as f32, seed) } else { spot_in(&ring(&land), EAR as f32, seed) } },
        world: World { biome, variant: None, lives: lives.0, habitability: lives.1, seed },
        sun: (0.0, false),
    }
}
/// The place asked for, its voices the world's (`own`) but where others are.
pub fn of(l: &Look, own: u32) -> Set {
    let k = l.cover.unwrap_or(0);
    let world = (LIVES[l.life].1, l.seed.unwrap_or(own));
    let of = |by: By| set(by, l.waters(), (AIRS[l.air].1, l.celsius), world, (l.turned, l.wind));
    let s = of(l.biome.map_or(By::Cover(k), By::Biome));
    let past = l.beyond.map(|k| of(By::Cover(k)));
    let beyond = past.as_ref().map(|p| (p.land.trees, p.land.grass, p.land.of));
    // (The land one stands on slows the wind, the other's over some 30 m: over dry ground, as if there were no water.)
    let spot = past.map_or(s.spot, |p| Spot { rough: s.spot.rough + (p.spot.rough - s.spot.rough) * l.crossed(), ..s.spot });
    let at = [f64::from(l.stands[0]), EAR, -f64::from(l.stands[1])];
    let land = Small { beyond, from: l.stands, ..s.land };
    Set { land, spot, listener: Listener { at, ..s.listener }, sun: sun(l.hour, SEASONS[l.season].1), ..s }
}
impl Set {
    pub fn moment(&self, season: Option<Season>, wind: f32) -> Moment {
        Moment { sun: self.sun.0 as f32, rising: Some(self.sun.1), season, celsius: self.listener.air.celsius, wind }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cover_has_the_biome_a_gate_there_gave() {
        for c in COVERS {
            let b = biome_of(c);
            assert!(biomes().any(|o| o == b), "{c:?}: {b:?}");
        }
        assert_eq!(biome_of(Cover::Map(Q::Woods)), Biome::Forest);
        assert_eq!(biome_of(Cover::Mangrove), Biome::Jungle);
        assert_eq!(biome_of(Cover::FreshLava), Biome::Rocky);
    }

    #[test]
    fn its_named_hours_have_the_sun_they_say() {
        for s in SEASONS.map(|s| s.1) {
            for (k, (name, of)) in TIMES.iter().enumerate() {
                let hour = hour_of(k, s);
                let (high, up) = sun(hour, s);
                match of {
                    Some((want, rising)) => assert!((high - want).abs() < 0.01 && up == *rising, "{name} {s:?}: {high}"),
                    None => assert!((high > 15.0) == (*name == "Noon") && (high < -15.0) == (*name == "Midnight"), "{name} {s:?}: {high}"),
                }
            }
        }
    }

    /// Each water asked for is met by the few ways the sound asks the land, on its own side and about as far as it is drawn.
    #[test]
    fn a_water_is_heard_where_it_lies() {
        for own in [Of::Biome, Of::Cover(5)] {
            waters(Small { grass: 0.8, of: own, ..OPEN });
        }
    }
    fn waters(dry: Small) {
        use sound::beds::{Spread, heard, ring, river, shore};
        let of = |s: Small, f: fn(&Patch) -> f32| heard(&ring(&s), Spread::Line(f));
        let sea = of(Small { shore: true, ..dry }, shore);
        // (Its sides keep their places round the ear, and what lies between two is shared by them: the way all of it comes from.)
        let way = |h: &sound::beds::Heard| super::super::map::lean(&h.sides).normalize_or_zero();
        assert!(way(&sea).x > 0.95 && (40.0..90.0).contains(&sea.far), "{sea:?}");
        let brook = of(Small { brook: true, ..dry }, river);
        // (Its bed runs from side to side: two of its four sides share it.)
        let lean = super::super::map::lean(&brook.sides);
        assert!(lean.z > 0.6 && lean.x.abs() < 0.1 && (15.0..45.0).contains(&brook.far), "{brook:?}");
        let pond = of(Small { pond: true, ..dry }, sound::beds::lake);
        assert!(way(&pond).x < -0.5 && way(&pond).z < -0.5 && (15.0..45.0).contains(&pond.far), "{pond:?}");
        let lake = of(Small { lake: true, ..dry }, sound::beds::lake);
        assert!(way(&lake).x < -0.5 && way(&lake).z < -0.5 && (Small { lake: true, ..dry }.still(0.0, 0.0) - Small { pond: true, ..dry }.still(0.0, 0.0)).abs() < 0.2, "{lake:?}");
        let both = Small { brook: true, pond: true, ..dry };
        assert_eq!((of(both, river), of(both, sound::beds::lake)), (brook, pond));
        assert_eq!(of(dry, shore), sound::beds::NONE);
    }

    /// By its cover a place is told as the game's own land is: all it holds the cover's, its waters too; ice in the cold.
    #[test]
    fn a_place_heard_by_its_cover_is_told_as_the_land_is() {
        let woods = 4;
        let place = |by, celsius| set(by, [true, true, true, false], (1.0, celsius), (Some(0.8), 1), (0.0, 6.0));
        let s = place(By::Cover(woods), 16.0);
        let ring = ring(&s.land);
        assert!(ring.all().all(|(p, _)| p.of == Of::Cover(4)), "its waters as well");
        for water in [Water::Sea, Water::Lake] {
            assert!(ring.all().any(|(p, _)| p.water == water), "{water:?}");
        }
        assert!(ring.all().any(|(p, _)| matches!(p.water, Water::River(_)) && p.trees > 0.1), "its brook's banks have trees");
        assert_eq!(s.world.biome, Biome::Forest);
        let winter = place(By::Cover(woods), -10.0);
        assert!(sound::beds::ring(&winter.land).all().all(|(p, _)| p.water == Water::Dry && p.grass == 0.0), "all of it ice and snow");
        // (By a biome, as the game was: no cover named, no ice.)
        let before = place(By::Biome(Biome::Forest), -10.0);
        assert!(sound::beds::ring(&before.land).all().all(|(p, _)| p.of == Of::Biome) && before.land.bed().water == Water::River(CARRIES));
        assert_eq!((before.land.trees, before.land.grass), (0.7, 0.4));
    }

    /// Past its edge it is another cover; the ear taken there has it round itself, the first at its other side.
    #[test]
    fn an_edge_is_crossed_by_walking() {
        let l = Look { beyond: Some(5), ..Look::default() };
        let from = |east: f32| of(&Look { stands: [east, 0.0], ..l }, 1).land;
        let at = |s: Small, east: f32| s.at(east, 0.0).of;
        assert_eq!([at(from(0.0), 0.0), at(from(0.0), -100.0), at(from(-60.0), 0.0), at(from(-60.0), 100.0)], [4, 5, 5, 4].map(Of::Cover));
        assert_eq!([along(0.0, WALK), along(f64::from((WALK[0] - WALK[1]) / PACE), WALK)], WALK);
        assert_eq!((walk(&l), walk(&Look { between: Some(2), ..l })), (WALK, [PAST, -PAST]));
        assert!((along(10.0, WALK) - (WALK[0] - 10.0 * PACE)).abs() < 1e-3 && WALK[0] < SHORE && WALK[1] < EDGE);
        let heard = of(&Look { stands: [-60.0, 0.0], ..l }, 1);
        assert_eq!((heard.listener.at, heard.world.biome), ([-60.0, EAR, 0.0], Biome::Forest));
        assert!(heard.spot.rough < of(&l, 1).spot.rough, "a meadow's wind is freer than a wood's");
    }
}
