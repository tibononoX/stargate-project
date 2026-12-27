//! The lay of the land round the ear, for what is heard (docs/systems/what-is-heard.md): at each place the sound asks (`sound::beds`: sixteen ways, seven
//! distances, and underfoot), its cover, its water with what a river carries, its ice and its lying snow, the ground the boots meet, all asked of the world's
//! own map by the rule the land is drawn by. A few places a frame, those the ear has moved the most from first; none while it stands still.
use rules::light::V3;
use sound::beds::{BARE, DIRS, DISTS, Of, Patch, REACH, Ring, UNDERFOOT, Water, asked, dir_of};
use sound::covers::COVERS as HEARD;
use sound::foley;
use sound::rapids::Run;
use world::moment::Chart;
use world::numbers::covers::{COVERS, Cover};
use world::other_world::Which;
use world::worlds::{Ground, Here, Placed, River, Runs, Squares};

use crate::cold::{Year, iced, snowed, warmth};

/// Places asked a frame; and while some of them never were (one has just come).
const A_FRAME: usize = 2;
const AT_FIRST: usize = 8;
/// A place is asked again once the ear has moved so much of how far it is from it, at least `STEP` m.
const MOVED: f64 = 0.25;
const STEP: f64 = 1.0;
/// A place whose map is not at hand yet is asked again after so many frames.
const AGAIN: u32 = 40;
/// m³/s: what a river carries at which it is heard as the least there is, and as the most.
const FLOWS: [f32; 2] = [0.1, 500.0];
/// Water so deep splashes underfoot, m; so much bare rock, or loose stone, is walked on as that.
const SPLASHES: f64 = 0.03;
const MOSTLY: f32 = 0.5;
/// m of water: over one's ears. So little over a still water's top, or so near a running one, the ground is wet.
const DROWNS: f64 = 1.7;
const EDGE: f64 = 0.15;
const WASHED: f32 = 1.0;
/// °C: snow is slush over the one, creaks under the other.
const THAW: f64 = 1.0;
const FROST: f64 = -9.0;
/// All is asked again once the year has turned by so much (`Year::season`).
const TURNED: f64 = 0.02;

/// A cover's number, as the land's rules have it and as `sound::covers` does.
pub fn number(c: Cover) -> u8 {
    COVERS.iter().position(|o| *o == c).unwrap_or(0) as u8
}
/// How much a river carries, to the ear: 0 a brook one steps over, 1 a great one.
pub fn carried(r: &River) -> f32 {
    ((r.flow() / FLOWS[0]).ln() / (FLOWS[1] / FLOWS[0]).ln()).clamp(0.0, 1.0)
}
/// How a river runs, to the ear, where the world pulls so much (the Earth's 1).
pub fn run(r: &Runs, pull: f32) -> Run {
    Run { froude: r.speed / (9.81 * pull * r.deep.max(0.05)).sqrt(), fall: r.fall }
}
/// What the sound is told of a place, `reach` m of it standing for all the ground near: its cover, its water, ice (`ice`) or not.
pub fn patch(h: &Here, reach: f32, year: Year, ice: bool) -> Patch {
    let still = if h.water <= 0.0 {
        Water::Dry
    } else if h.sea {
        Water::Sea
    } else {
        Water::Lake
    };
    let river = h.river.filter(|r| r.away() <= reach).map(|r| (carried(&r), r.half));
    let p = told(number(h.cover), (river, still), (snowed(h, year), ice), reach);
    Patch { ground: Some(underfoot(h, year, ice)), away: h.river.filter(|_| !ice).map_or(f32::INFINITY, |r| r.away()), over: -h.water as f32, ..p }
}
/// The same of a cover by its number, the river that runs there (how much it carries, half its width, m), its standing water, whether snow lies and its water is ice: ice is silent, and grass under
/// snow. (The Ascended Editor's places are told by it too.)
pub fn told(of: u8, (river, still): (Option<(f32, f32)>, Water), (snow, ice): (bool, bool), reach: f32) -> Patch {
    let c = &HEARD[usize::from(of)];
    let grass = if snow { 0.0 } else { c.grass };
    match river {
        // (Its banks' trees and grass are heard with it: only a river as wide as what the place stands for is water alone.)
        Some((carries, half)) => {
            let land = 1.0 - (2.0 * half / (2.0 * reach).max(1.0)).min(1.0);
            Patch { water: if ice { Water::Dry } else { Water::River(carries) }, trees: c.trees * land, grass: grass * land, of: Of::Cover(of), ..BARE }
        }
        None if still != Water::Dry => Patch { water: if ice { Water::Dry } else { still }, of: Of::Cover(of), ..BARE },
        None => Patch { water: Water::Dry, trees: c.trees, grass, of: Of::Cover(of), ..BARE },
    }
}
/// What the boots meet there: its ice or its water, its bare rock, the snow that lies (hard in a frost, slush in a thaw), its loose stones where they are, else
/// what its cover has, wet at a water's edge.
pub fn underfoot(h: &Here, year: Year, ice: bool) -> foley::Ground {
    use foley::Ground as G;
    if h.water > SPLASHES {
        return if ice {
            G::Ice
        } else if h.water > DROWNS {
            G::Seabed
        } else {
            G::Water
        };
    }
    if h.cliff.max(h.stony) > MOSTLY {
        return G::Rock;
    }
    let ground = HEARD[usize::from(number(h.cover))].ground;
    if snowed(h, year) || ground == G::Snow {
        let c = warmth(h, year);
        return if c > THAW {
            G::Slush
        } else if c < FROST {
            G::HardSnow
        } else {
            G::Snow
        };
    }
    if h.scree.max(h.gravel) > MOSTLY {
        return G::Gravel;
    }
    let wet = h.water > -EDGE || h.river.is_some_and(|r| r.away() < WASHED);
    match ground {
        G::Sand if wet => G::DampSand,
        G::Dirt | G::Grass if wet => G::Mud,
        G::Litter if wet => G::WetLitter,
        _ => ground,
    }
}

/// One place asked: what it was, where the ear was then; or since when its map is waited for.
#[derive(Clone, Copy, Debug)]
struct Place {
    patch: Patch,
    from: Option<V3>,
    waits: u32,
}
const NEVER: Place = Place { patch: Patch { of: Of::Unknown, ..BARE }, from: None, waits: 0 };
const PLACES: usize = 1 + DIRS * DISTS.len();

pub struct Lay {
    /// One's own reader of the ground, once a world is there.
    reader: Option<Ground>,
    of: Option<Which>,
    places: [Place; PLACES],
    ground: Option<foley::Ground>,
    /// How warm it is there now, °C.
    warmth: Option<f32>,
    /// How far its year goes from its mean, °C.
    swing: f32,
    /// How far north it is there, its latitude's sine: its south has the other half's season.
    north: f32,
    /// The season all of it was asked in.
    season: f64,
}
impl Default for Lay {
    fn default() -> Lay {
        Lay { reader: None, of: None, places: [NEVER; PLACES], ground: None, warmth: None, swing: 0.0, north: 0.0, season: 0.0 }
    }
}
/// How far a place is from the ear, and east and north of it, m.
fn off(i: usize) -> (f32, [f32; 2]) {
    if i == 0 {
        return (0.0, [0.0; 2]);
    }
    let (k, j) = ((i - 1) / DISTS.len(), (i - 1) % DISTS.len());
    let d = dir_of(k);
    (DISTS[j], [d.x * DISTS[j], d.z * DISTS[j]])
}
impl Lay {
    /// A frame: the ear over `way`, `high` m over its ground, at a `season` (`Year::season`); a few of its places asked again where it has moved.
    pub fn beat(&mut self, p: &Placed, squares: &Squares, chart: &Chart, (way, high): (V3, f64), season: f64) {
        let which = p.mapped.facts.which;
        if self.of.replace(which) != Some(which) {
            (self.places, self.ground, self.warmth, self.swing) = ([NEVER; PLACES], None, None, 0.0);
        }
        if (season - self.season).abs() > TURNED {
            self.season = season;
            self.places.iter_mut().for_each(|p| p.from = None);
        }
        let year = Year::of(p, season);
        let r = p.globe.radius;
        let [x, z] = chart.flat(way, r);
        for _ in 0..if self.places.iter().any(|p| p.from.is_none() && p.waits == 0) { AT_FIRST } else { A_FRAME } {
            let Some(i) = self.stalest(way, r, high) else { break };
            let (far, [east, north]) = off(i);
            let at = chart.way([x + f64::from(east), z - f64::from(north)], r);
            let reader = self.reader.get_or_insert_with(|| Ground::new(p.mapped.map.size));
            if !reader.hold(p, at, |k| squares.get(k)) {
                self.places[i].waits = AGAIN;
                continue;
            }
            let here = reader.here(p, at);
            let reach = (REACH * far).max(UNDERFOOT);
            // (How it runs, asked only where one runs.)
            let runs = here.river.filter(|r| r.away() <= reach).and_then(|_| reader.runs(p, at));
            let run = runs.map(|r| run(&r, p.mapped.facts.body.gravity as f32));
            // (Its standing water's ice as it is drawn, which holds one up; a brook's by its warmth alone.)
            let ice = if here.water > 0.0 { reader.iced(p, at, year.season as f32) } else { iced(&here, here.water, year) };
            if i == 0 {
                (self.ground, self.warmth, self.swing, self.north) = (Some(underfoot(&here, year, ice)), Some(warmth(&here, year) as f32), here.half, here.north);
            }
            self.places[i] = Place { patch: Patch { run, ..patch(&here, reach, year, ice) }, from: Some(way), waits: 0 };
        }
        self.places.iter_mut().for_each(|p| p.waits = p.waits.saturating_sub(1));
    }
    /// The place the ear has moved the most from, for how far it is; none: all are fresh. From high up all are as far as the ground is.
    fn stalest(&self, way: V3, r: f64, high: f64) -> Option<usize> {
        let stale = |(i, p): (usize, &Place)| {
            let Some(from) = p.from else { return (p.waits == 0).then_some((i, f64::INFINITY)) };
            let moved = r * way.iter().zip(from).map(|(a, b)| (a - b) * (a - b)).sum::<f64>().sqrt();
            let far = f64::from(off(i).0).max(0.5 * high);
            Some((i, moved / (MOVED * far).max(STEP))).filter(|s| s.1 > 1.0)
        };
        // (The nearest first of those never asked.)
        let near = |i: usize| -off(i).0;
        self.places.iter().enumerate().filter_map(stale).max_by(|a, b| a.1.total_cmp(&b.1).then(near(a.0).total_cmp(&near(b.0)))).map(|s| s.0)
    }
    /// What lies so far east and north of the ear, as last asked nearest there; none: not known yet.
    pub fn at(&self, east: f32, north: f32) -> Option<Patch> {
        let p = &self.places[asked(east, north).map_or(0, |(k, j)| 1 + k * DISTS.len() + j)];
        (p.patch.of != Of::Unknown).then_some(p.patch)
    }
    /// All of it, as the sound asks it; what is not known yet, bare.
    pub fn ring(&self) -> Ring {
        Ring { here: self.places[0].patch, out: core::array::from_fn(|k| core::array::from_fn(|j| self.places[1 + k * DISTS.len() + j].patch)) }
    }
    /// The ground under the boots; none: not known yet.
    pub fn underfoot(&self) -> Option<foley::Ground> {
        self.ground
    }
    /// How much low growth stands round one's legs, 0 to 1.
    pub fn grown(&self) -> f32 {
        self.places[0].patch.grass
    }
    /// How warm it is where the ear is, now, °C; none: not known yet.
    pub fn warmth(&self) -> Option<f32> {
        self.warmth
    }
    /// How far the year goes there from its mean, °C; none until the land is asked.
    pub fn swing(&self) -> f32 {
        self.swing
    }
    /// Whether it is in its world's south.
    pub fn south(&self) -> bool {
        self.north < 0.0
    }
    /// In words: what is walked on and grows there, the waters round it (how far, which way from north by east), how many of its places are not known yet.
    pub fn said(&self) -> String {
        let of = |p: &Patch| if let Of::Cover(k) = p.of { HEARD[usize::from(k)].name } else { "nothing known" };
        let waters: Vec<String> = (1..PLACES)
            .filter(|i| self.places[*i].patch.water != Water::Dry)
            .map(|i| {
                let (far, [east, north]) = off(i);
                let white = self.places[i].patch.run.map_or(String::new(), |r| format!(", {:.2} white, falling {:.1} %,", r.white(), 100.0 * r.fall));
                format!("{:?}{white} {far:.0} m at {:.0}°", self.places[i].patch.water, east.atan2(north).to_degrees().rem_euclid(360.0))
            })
            .collect();
        let unknown = self.places.iter().filter(|p| p.patch.of == Of::Unknown).count();
        format!(
            "on {:?}, in {}; its waters: {}; {unknown} of {PLACES} places not known",
            self.ground,
            of(&self.places[0].patch),
            if waters.is_empty() { "none".into() } else { waters.join(", ") }
        )
    }
    /// Whether every place has been asked where the ear is.
    pub fn whole(&self) -> bool {
        self.places.iter().all(|p| p.from.is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::map::covers::QuickBiome as Q;

    const MAY: Year = Year { season: 0.0, snows: true };

    /// What a place is told as, a river so far off its middle and half so wide beside it.
    fn here(cover: Cover, water: f64, river: Option<River>) -> Here {
        Here {
            bed: 0.0,
            water,
            salt: 0.0,
            gravel: 0.0,
            sea: false,
            summer: 18.0,
            rain: 0.8,
            half: 8.0,
            north: 0.7,
            term: 0.0,
            cover,
            slope: 0.0,
            stony: 0.0,
            cliff: 0.0,
            scree: 0.0,
            river,
        }
    }

    #[test]
    fn the_sound_has_the_land_s_covers_in_the_land_s_order() {
        let names: Vec<String> = COVERS.iter().map(|c| crate::hud_land::cover_name(*c).to_lowercase()).collect();
        for (land, heard) in names.iter().zip(HEARD) {
            assert_eq!(*land, heard.name.to_lowercase());
        }
        // (Trees are heard where trees stand, and nowhere else.)
        for (c, heard) in COVERS.iter().zip(HEARD) {
            assert_eq!(c.wooded() > 0.0, heard.trees > 0.0, "{}", heard.name);
        }
    }

    #[test]
    fn a_stream_however_narrow_is_met_from_wherever_it_runs() {
        // (A brook 4 m wide, straight, so far north of the ear, over a wood.)
        for north in [3.0f32, 8.0, 11.0, 20.0, 24.0, 50.0, 55.0, 100.0, 120.0, 250.0, 300.0, 600.0] {
            let met = (0..PLACES).filter(|i| {
                let (far, [_, n]) = off(*i);
                let river = Some(River { off: (n - north).abs(), half: 2.0 });
                matches!(patch(&here(Cover::Map(Q::Woods), -3.0, river), (REACH * far).max(UNDERFOOT), MAY, false).water, Water::River(_))
            });
            assert!(met.count() >= 3, "{north} m north");
        }
    }

    #[test]
    fn what_a_place_is_told_as() {
        let wood = Cover::Map(Q::Woods);
        let dry = patch(&here(wood, -5.0, None), 10.0, MAY, false);
        assert!(dry.water == Water::Dry && dry.trees > 0.5 && dry.of == Of::Cover(number(wood)));
        let brook = patch(&here(wood, -1.0, Some(River { off: 6.0, half: 2.0 })), 10.0, MAY, false);
        assert!(matches!(brook.water, Water::River(f) if f < 0.3) && brook.trees > 0.4, "{brook:?}");
        let great = patch(&here(wood, 4.0, Some(River { off: 6.0, half: 100.0 })), 10.0, MAY, false);
        assert!(matches!(great.water, Water::River(f) if f > 0.8) && great.trees == 0.0, "{great:?}");
        assert_eq!(patch(&here(wood, 2.0, None), 10.0, MAY, false).water, Water::Lake);
        assert_eq!(patch(&Here { sea: true, ..here(wood, 2.0, None) }, 10.0, MAY, false).water, Water::Sea);
        assert_eq!(patch(&here(wood, -1.0, Some(River { off: 60.0, half: 2.0 })), 10.0, MAY, false).water, Water::Dry);
        use foley::Ground as G;
        let meadow = here(Cover::Map(Q::Meadows), -3.0, None);
        for (h, g) in [
            (meadow, G::Grass),
            (Here { stony: 0.8, ..meadow }, G::Rock),
            (Here { cliff: 1.0, ..meadow }, G::Rock),
            (Here { scree: 0.9, ..meadow }, G::Gravel),
            (Here { water: 0.2, ..meadow }, G::Water),
            (here(Cover::Map(Q::BareRock), -3.0, None), G::Rock),
            (here(Cover::Bog, -0.2, None), G::Mud),
            // (Wet at the water's edge; over one's ears, the bottom.)
            (here(Cover::Map(Q::Meadows), -0.1, None), G::Mud),
            (here(Cover::Map(Q::Beach), -0.1, None), G::DampSand),
            (Here { water: 3.0, ..meadow }, G::Seabed),
        ] {
            assert_eq!(underfoot(&h, MAY, false), g);
        }
    }

    #[test]
    fn in_the_cold_its_waters_are_ice_and_silent_and_snow_is_walked_on() {
        use foley::Ground as G;
        // (Its summer 18 °C, its winter 2: in the north; then a colder land, 10 and -20.)
        let brook = Some(River { off: 4.0, half: 2.0 });
        let cold = |water, river| Here { summer: 10.0, half: 15.0, ..here(Cover::Map(Q::Meadows), water, river) };
        let (summer, winter) = (Year { season: 1.0, snows: true }, Year { season: -1.0, snows: true });
        assert!((warmth(&cold(0.0, None), winter) + 20.0).abs() < 1e-6 && (warmth(&cold(0.0, None), summer) - 10.0).abs() < 1e-6);
        assert!(matches!(patch(&cold(-1.0, brook), 10.0, summer, false).water, Water::River(_)));
        let still = patch(&cold(-1.0, brook), 10.0, winter, true);
        assert!(still.water == Water::Dry && still.grass == 0.0, "{still:?}");
        assert_eq!(patch(&cold(2.0, None), 10.0, winter, true).water, Water::Dry);
        assert!(matches!(patch(&here(Cover::Map(Q::Meadows), -1.0, brook), 10.0, winter, false).water, Water::River(_)), "a mild winter's brook runs");
        // (Half a planet away it is summer then.)
        assert!(matches!(patch(&Here { north: -0.7, ..cold(-1.0, brook) }, 10.0, winter, false).water, Water::River(_)));
        for (h, year, g) in [
            (cold(-3.0, None), summer, G::Grass),
            (cold(-3.0, None), winter, G::HardSnow),
            (cold(-3.0, None), Year { snows: false, ..winter }, G::Grass),
            (cold(1.0, None), winter, G::Ice),
            (Here { cliff: 1.0, ..cold(-3.0, None) }, winter, G::Rock),
            // (Where no summer thaws it, all year.)
            (Here { summer: -4.0, half: 5.0, ..cold(1.0, None) }, summer, G::Ice),
        ] {
            assert_eq!(underfoot(&h, year, iced(&h, h.water, year)), g, "{h:?}, {year:?}");
        }
        // (The sea, salt, later than a lake.)
        let shore = |sea, season| iced(&Here { sea, ..cold(3.0, None) }, 3.0, Year { season, snows: true });
        assert!(shore(true, -1.0) && !shore(true, 0.3) && shore(false, 0.3), "{:?}", warmth(&cold(3.0, None), Year { season: 0.3, snows: true }));
    }
}
