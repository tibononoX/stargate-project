//! Walking in a cave (docs/rust-plan/27-caves.md, C6): the caves near as they lie on the chart, what the ground is for one in them, the walls and the roof they bump into,
//! and how far one sees past them.
use std::sync::Arc;

use base::sums::length;
use sim::foot::Solid;
use forms::caves::sheets::Cave as Kind;
use world::caves::Site;

type V = [f64; 3];

/// The walls are met as squares so wide, m, those within so much of them; gathered again once they have gone a square.
const SQUARE: f64 = 0.25;
const ROUND: i64 = 6;
/// Under less room than this one cannot stoop: it is wall. A floor so much higher at once is one as well.
const NO_ROOM: f64 = 1.0;
const STEP: f64 = 0.6;
/// A block from so wide on stops them; it is met so wide and stands so high, of its width.
const STOPS: f64 = 0.55;
const ACROSS: f64 = 0.4;
const HIGH: f64 = 0.36;
/// A stone that dripped from so wide on stops them, and is met as so much of its width; one that hangs, only if it comes down to a head's height.
const DRIPS: f64 = 0.12;
const DRIP: f64 = 0.35;
const HEAD: f64 = 2.2;
/// One of so many of its stones lets drops fall, each after so long, s, by its own pace; they are heard from so near, m.
const DRIPPING: usize = 7;
const EVERY: [f64; 2] = [3.0, 17.0];
const HEARD: f64 = 40.0;
/// A view behind them goes on in steps so long, and keeps so far from the rock, m.
const LOOKS: f64 = 0.3;
const OFF: f64 = 0.15;

/// A cave on the chart: its own ways there (its x, its z), and where its mouth's floor is.
struct Hollow {
    site: Arc<Site>,
    right: V,
    back: V,
    at: V,
}
impl Hollow {
    /// How high its floor and its roof are over a place of the chart, if there is room there.
    fn sheets(&self, [x, z]: [f64; 2]) -> Option<[f64; 2]> {
        let (a, b) = (x - self.at[0], z - self.at[2]);
        let cave = &self.site.cave;
        if length([a, b]) > cave.line().long() + 2.0 * cave.widest() {
            return None;
        }
        let h = cave.at([a * self.right[0] + b * self.right[2], a * self.back[0] + b * self.back[2]])?;
        Some([h.floor + self.at[1], h.roof + self.at[1]])
    }
}

/// Those near, and what one in them meets.
#[derive(Default)]
pub(crate) struct Hollows {
    all: Vec<Hollow>,
    /// Whether whoever walks is in one, under its roof or by its mouth.
    within: bool,
    /// Whether that one is limestone.
    lime: bool,
    walls: Vec<Solid>,
    gathered: Option<[i64; 3]>,
}
impl Hollows {
    /// The caves near as they lie on the chart now.
    pub(crate) fn lay(&mut self, near: impl Iterator<Item = (Arc<Site>, [V; 2], V)>) {
        let was = self.all.first().map(|h| (h.at, h.right));
        self.all.clear();
        self.all.extend(near.map(|(site, [right, back], at)| Hollow { site, right, back, at }));
        if self.all.first().map(|h| (h.at, h.right)) != was {
            self.gathered = None;
        }
    }
    fn sheets(&self, p: [f64; 2]) -> Option<[f64; 2]> {
        self.all.iter().find_map(|h| h.sheets(p))
    }
    /// Whoever walks stands there, the land over them so high: in a cave or not.
    pub(crate) fn enters(&mut self, p: [f64; 2], y: f64, land: f64) {
        self.lime = self.all.iter().any(|h| matches!(h.site.cave, Kind::Limestone(_)) && h.sheets(p).is_some());
        self.within = self.sheets(p).is_some_and(|[floor, roof]| land >= floor - 0.1 && y < roof && y > floor - 1.0 && (land < roof || y < land - 0.3));
    }
    /// The ground for one whose feet are at `y`, where the land is so high.
    pub(crate) fn land(&self, p: [f64; 2], y: f64, land: f64) -> f64 {
        if self.all.is_empty() {
            return land;
        }
        match self.sheets(p) {
            // (Open to the sky; or under its roof, one who is under it.)
            Some([floor, roof]) if land > floor && (land < roof || y < roof) => floor,
            Some(_) => land,
            // (In its wall: no ground to be lifted onto.)
            None if self.within && land > y + NO_ROOM => y,
            None => land,
        }
    }
    /// What stops them, as it was gathered.
    pub(crate) fn walls(&self) -> &[Solid] {
        &self.walls
    }
    /// The walls, the roof and the blocks round one who is in one.
    pub(crate) fn gathers(&mut self, [x, z]: [f64; 2], y: f64, land: &dyn Fn(f64, f64) -> f64) {
        if !self.within {
            self.gathered = None;
            self.walls.clear();
            return;
        }
        let here = [x / SQUARE, z / SQUARE, y / SQUARE].map(|v| v.floor() as i64);
        if self.gathered != Some(here) {
            self.gathered = Some(here);
            let mut walls = std::mem::take(&mut self.walls);
            walls.clear();
            for i in here[0] - ROUND..=here[0] + ROUND {
                for j in here[1] - ROUND..=here[1] + ROUND {
                    let [a, b] = [i, j].map(|k| k as f64 * SQUARE);
                    let p = [a + SQUARE / 2.0, b + SQUARE / 2.0];
                    let over = land(p[0], p[1]);
                    let whole = |top: f64| Solid::boxed([a, a + SQUARE], [b, b + SQUARE], top);
                    match self.sheets(p) {
                        None => walls.push(whole(over)),
                        Some([floor, roof]) if over > roof && roof - floor < NO_ROOM => walls.push(whole(over)),
                        Some([floor, _]) if floor > y + STEP => walls.push(whole(floor)),
                        Some([_, roof]) if over > roof => walls.push(Solid { low: Some(roof), ..whole(over) }),
                        Some(_) => {}
                    }
                }
            }
            for h in &self.all {
                for b in h.site.cave.blocks().iter().filter(|b| b.wide > STOPS) {
                    let at = [0, 2].map(|k| h.at[k] + h.right[k] * b.at[0] + h.back[k] * b.at[1]);
                    if length([at[0] - x, at[1] - z]) < 3.0
                        && let Some([floor, _]) = h.sheets(at)
                    {
                        let wide = ACROSS * b.wide;
                        walls.push(Solid::boxed([at[0] - wide, at[0] + wide], [at[1] - wide, at[1] + wide], floor + HIGH * b.wide * b.flat()));
                    }
                }
                for d in h.site.cave.drips().iter().filter(|d| d.wide > DRIPS) {
                    let at = [0, 2].map(|k| h.at[k] + h.right[k] * d.at[0] + h.back[k] * d.at[1]);
                    if length([at[0] - x, at[1] - z]) < 3.0
                        && let Some([floor, roof]) = h.sheets(at)
                    {
                        let round = |wide: f64, top: f64| Solid::boxed([0, 1].map(|k| at[0] + [-wide, wide][k]), [0, 1].map(|k| at[1] + [-wide, wide][k]), top);
                        if d.rises > 0.0 {
                            walls.push(round(DRIP * d.foot, floor + 0.9 * d.rises));
                        }
                        if roof - d.hangs < y + HEAD {
                            walls.push(Solid { low: Some(roof - 0.9 * d.hangs), ..round(DRIP * d.wide, roof) });
                        }
                    }
                }
            }
            self.walls = walls;
        }
    }
    /// Whether the one they are in is limestone.
    pub(crate) fn lime(&self) -> bool {
        self.lime
    }
    /// Whether whoever walks is in one.
    pub(crate) fn within(&self) -> bool {
        self.within
    }
    /// The drops that fall between two moments, s, in the one walked in: where each lands, on the chart, and a number of its own.
    pub(crate) fn drops(&self, [was, now]: [f64; 2], ear: V) -> impl Iterator<Item = (V, u32)> + '_ {
        self.all.iter().filter(|_| self.within).flat_map(move |h| {
            h.site.cave.drips().iter().enumerate().step_by(DRIPPING).filter_map(move |(n, d)| {
                let own = n as f64 * 0.618_034 % 1.0;
                let falls = |t: f64| (t / (EVERY[0] + (EVERY[1] - EVERY[0]) * own) + 7.0 * own).floor();
                if falls(was) == falls(now) {
                    return None;
                }
                let [x, z] = [0, 2].map(|k| h.at[k] + h.right[k] * d.at[0] + h.back[k] * d.at[1]);
                let y = h.sheets([x, z])?[0] + d.rises;
                (length([x - ear[0], y - ear[1], z - ear[2]]) < HEARD).then_some(([x, y, z], (n as u32).wrapping_mul(977) ^ falls(now) as u32))
            })
        })
    }
    /// Where what goes out of one that way meets rock, or the land outside, `far` m at the most: how far, and its way out there. For what is heard, and where his flashlight's light lands.
    pub(crate) fn met(&self, from: V, way: V, far: f64, land: &dyn Fn(f64, f64) -> f64) -> Option<(f64, V)> {
        // (How far a place is from any rock, up or down; less than 0 in it.)
        let clear = |[x, y, z]: V| {
            let over = land(x, z);
            match self.sheets([x, z]) {
                Some([floor, roof]) if over > floor => (y - floor).min(if over < roof { f64::MAX } else { (roof - y).max(y - over) }),
                _ => y - over,
            }
        };
        let at = |t: f64| -> V { core::array::from_fn(|k| from[k] + way[k] * t) };
        let (mut t, mut free) = (LOOKS, 0.0);
        while t < far {
            if clear(at(t)) < 0.0 {
                let (mut a, mut b) = (free, t);
                for _ in 0..5 {
                    let m = (a + b) / 2.0;
                    if clear(at(m)) < 0.0 { b = m } else { a = m }
                }
                // (Its way out by how the room there is falls off; a steep wall's, back the way it came.)
                let p = at(a);
                let by = |k: usize| {
                    let [mut q, mut r] = [p; 2];
                    (q[k], r[k]) = (p[k] + 0.2, p[k] - 0.2);
                    (clear(q) - clear(r)).clamp(-2.0, 2.0)
                };
                let n = [by(0), by(1), by(2)];
                let l = length(n);
                return Some((a, if l > 1e-6 { n.map(|c| c / l) } else { way.map(|c| -c) }));
            }
            free = t;
            t += (0.1 * t).max(LOOKS);
        }
        None
    }
    /// How far one sees behind them, `far` m at the most, before rock.
    pub(crate) fn room(&self, from: V, way: V, far: f64, land: &dyn Fn(f64, f64) -> f64) -> f64 {
        if !self.within {
            return far;
        }
        let clear = |t: f64| {
            let [x, y, z]: V = core::array::from_fn(|k| from[k] + way[k] * t);
            let over = land(x, z);
            match self.sheets([x, z]) {
                Some([floor, roof]) if over > floor => y > floor + OFF && (over < roof || y < roof - OFF || y > over + OFF),
                _ => y > over + OFF,
            }
        };
        let mut t = LOOKS;
        while t < far {
            if !clear(t) {
                return (t - LOOKS).max(0.05);
            }
            t += LOOKS;
        }
        far
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use base::stream::Stream;
    use forms::caves::halls::Halls;
    use forms::caves::sheets::Hollowed;
    use forms::caves::tube::{Mouth, Tube};
    use sim::foot::{Ground, Input, Mover, Pace, STILL, moved};
    use world::caves::Cell;
    use world::moment::Chart;

    /// To the ear a cave answers: from far in it no way is open, and a clap rings there longer than by its mouth; out of it, on open land, nothing rings.
    #[test]
    fn a_cave_rings() {
        let seed = 5;
        // (The land level over it.)
        let over = 1.3 * Tube::high_of(seed, 9.81) + 2.0;
        let tube = Tube::new(seed, 9.81, Mouth::Fallen { deep: over, leans: [0.0; 2] });
        let place = |s: f64| {
            let [x, z] = tube.line.place([s, 0.0]);
            [x, tube.at([x, z]).unwrap().floor + 1.7, z]
        };
        let ears = [place(1.0), place(0.7 * tube.line.long()), [0.0, over + 1.7, -40.0]];
        let site = Arc::new(Site { cell: Cell { face: 0, i: 0, j: 0 }, chart: Chart::default(), high: 0.0, cave: Kind::Lava(tube.clone()) });
        let mut hollows = Hollows::default();
        hollows.lay(std::iter::once((site, [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0]], [0.0; 3])));
        let air = crate::round::air_of(false, 1.0, 10.0, false);
        let [mouth, deep, out] = ears.map(|ear| sound::place::room(&air, &crate::round::InCave { hollows: &hollows, ear, land: &|_, _| over }));
        println!("its tail {:.2} s by its mouth, as loud as {:.3}; {:.2} s, {:.3} far in; {:.2} s, {:.3} outside", mouth.tail, mouth.tail_gain, deep.tail, deep.tail_gain, out.tail, out.tail_gain);
        assert!(deep.tail_gain > 0.3 && deep.tail > 0.6 && deep.tail < 3.0, "{deep:?}");
        assert!(mouth.tail_gain < 0.8 * deep.tail_gain && out.tail_gain < 0.1, "{mouth:?}, {out:?}");
    }

    /// His flashlight's light in a cave lands on its floor and its walls, not at the lamp itself, the land being over his head: told so, it lit next to nothing (ticket 232).
    #[test]
    fn a_light_in_a_cave_lands_on_its_rock() {
        use sim::torch::{AIM, TORCH, in_its_beam, meets};
        let over = 1.3 * Tube::high_of(5, 9.81) + 2.0;
        let tube = Tube::new(5, 9.81, Mouth::Fallen { deep: over, leans: [0.0; 2] });
        let [x, z] = tube.line.place([0.7 * tube.line.long(), 0.0]);
        let lamp = [x, tube.at([x, z]).unwrap().floor + 1.4, z];
        let site = Arc::new(Site { cell: Cell { face: 0, i: 0, j: 0 }, chart: Chart::default(), high: 0.0, cave: Kind::Lava(tube) });
        let mut hollows = Hollows::default();
        hollows.lay(std::iter::once((site, [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0]], [0.0; 3])));
        let down = hollows.met(lamp, [0.0, -1.0, 0.0], AIM, &|_, _| over).unwrap().0;
        assert!((down - 1.4).abs() < 0.1, "{down}");
        assert!(in_its_beam(&TORCH, down) < 0.4 * in_its_beam(&TORCH, meets(lamp, [0.0, -1.0, 0.0], |_, _| over)));
    }

    /// A wet cave drips while one is in it, a few drops a second at the most, each on its floor or on what rose there; none is heard from outside.
    #[test]
    fn a_wet_cave_drips() {
        let cave = Kind::Limestone(Halls::new(5, 9.81, Mouth::Hillside { face: 11.0, aside: 0.0 }, 1.0));
        let long = cave.line().long();
        let mut hollows = Hollows::default();
        let site = Arc::new(Site { cell: Cell { face: 0, i: 0, j: 0 }, chart: Chart::default(), high: 0.0, cave });
        hollows.lay(std::iter::once((site.clone(), [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0]], [0.0; 3])));
        let [x, z] = site.cave.line().place([0.5 * long, 0.0]);
        let ear = [x, site.cave.at([x, z]).unwrap().floor + 1.7, z];
        let heard = |h: &Hollows| (0..3600).flat_map(|k| h.drops([f64::from(k) / 60.0, f64::from(k + 1) / 60.0], ear).collect::<Vec<_>>()).collect::<Vec<_>>();
        assert!(heard(&hollows).is_empty());
        hollows.enters([x, z], ear[1] - 1.7, 20.0);
        let all = heard(&hollows);
        println!("{} drops in a minute, of {} stones", all.len(), site.cave.drips().len());
        assert!((10..240).contains(&all.len()), "{}", all.len());
        for (at, _) in all {
            let h = site.cave.at([at[0], at[2]]).unwrap();
            assert!(at[1] > h.floor - 1e-9 && at[1] < h.roof, "{at:?} {h:?}");
        }
    }

    /// One who walks about a cave at random, runs and jumps, never goes through its walls or its floor, and never stands on the land over it but by its mouth;
    /// one who follows its middle comes to its end, and out again.
    #[test]
    fn one_walks_in_it_and_never_through_it() {
        let mut ends = 0;
        for (seed, lime) in (0..24).flat_map(|seed| [(seed, false), (seed, true)]) {
            let deep = 1.3 * if lime { Halls::high_of(seed) } else { Tube::high_of(seed, 9.81) } + 2.0 + f64::from(seed % 5);
            let mouth = Mouth::Fallen { deep, leans: [0.0; 2] };
            let cave = if lime { Kind::Limestone(Halls::new(seed, 9.81, mouth, 1.0)) } else { Kind::Lava(Tube::new(seed, 9.81, mouth)) };
            let line = cave.line().clone();
            let long = line.long();
            let site = Arc::new(Site { cell: Cell { face: 0, i: 0, j: 0 }, chart: Chart::default(), high: 0.0, cave });
            let mut hollows = Hollows::default();
            hollows.lay(std::iter::once((site.clone(), [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0]], [0.0; 3])));
            // (The land level over it.)
            let land = |_: f64, _: f64| deep;
            let mut random = Stream::new(seed, 5);
            let mut goes = |m: &Mover, input: &Input| {
                hollows.enters([m.x, m.z], m.y, deep);
                hollows.gathers([m.x, m.z], m.y, &land);
                let earth = |x: f64, z: f64| hollows.land([x, z], m.y, deep);
                let m = moved(m, input, &Ground { earth: &earth, solids: &[], blocks: hollows.walls() }, 1.0 / 30.0, 1.0);
                if let Some(h) = site.cave.at([m.x, m.z]) {
                    let on_top = m.y > deep - 0.05;
                    // (He rises onto a ledge by and by.)
                    assert!(on_top || m.y > h.floor - STEP - 0.1, "{seed}: under its floor at {:?} {h:?}", [m.x, m.y, m.z]);
                    assert!(on_top && deep > h.floor || deep < h.roof || m.y + 0.9 < h.roof, "{seed}: in its roof at {:?} {h:?}", [m.x, m.y, m.z]);
                } else {
                    assert!((m.y - deep).abs() < 0.3 || m.y > deep, "{seed}: in its wall at {:?}", [m.x, m.y, m.z]);
                }
                m
            };
            // (In to its end, and out.)
            let mut m = Mover::standing([0.0, deep, -2.0], 0.0);
            let (mut s, mut back, mut beats) = (0.0, false, 0);
            // (Stopped by a block, he steps back and goes by one side of it, then by the other, farther out each time, till he is 3 m past it.)
            let (mut stopped, mut tries, mut backs) = (0.0f64, 0, 0);
            let mut was = [m.x, m.z];
            while beats < 30 * 240 && !(back && s < 0.5) {
                beats += 1;
                let [on, aside] = line.beside([m.x, m.z]);
                if !back && (on > long - 5.0 * site.cave.half_at(on).min(6.0) || on > long - 12.0) {
                    back = true;
                }
                s = on;
                let ahead = if back { -1.5 } else { 1.5 };
                if beats % 30 == 0 {
                    if length([m.x - was[0], m.z - was[1]]) < 0.6 {
                        (stopped, tries, backs) = (on, tries + 1, 15);
                    }
                    was = [m.x, m.z];
                }
                if (on - stopped) * ahead > 4.5 {
                    tries = 0;
                }
                backs = (backs - 1).max(0);
                let side = if tries == 0 { aside * 0.5 } else { f64::from(tries.min(8)) * 0.4 * if tries % 2 == 0 { 1.0 } else { -1.0 } };
                let to = line.place([on + if backs > 0 { -ahead } else { ahead }, side]);
                let l = length([to[0] - m.x, to[1] - m.z]).max(1e-6);
                // (He stoops where the roof is low ahead: upright it stops him.)
                let crouch = site.cave.at(to).is_some_and(|h| h.room() < 2.3);
                m = goes(&m, &Input { x: (to[0] - m.x) / l, z: (to[1] - m.z) / l, pace: Pace::Run, crouch, ..STILL });
            }
            assert!(back, "{seed}: stopped {s:.1} m in of {long:.0}, at {:?}, {:?}", [m.x, m.y, m.z], site.cave.at([m.x, m.z]));
            assert!(s < 0.5 && m.y > deep - 1.0, "{seed}: not out again, {s:.1} m in of {long:.0}, {:.1} under the land, {:.1} aside, {:?}", deep - m.y, line.beside([m.x, m.z])[1], site.cave.at([m.x, m.z]));
            ends += 1;
            // (About it, from some places in it.)
            for _ in 0..6 {
                let at = line.place([random.between(3.0, long - 12.0), 0.0]);
                let Some(h) = site.cave.at(at) else { continue };
                let mut m = Mover::standing([at[0], h.floor, at[1]], 0.0);
                let mut way = 0.0;
                for k in 0..30 * 20 {
                    if k % 25 == 0 {
                        way = random.between(0.0, std::f64::consts::TAU);
                    }
                    m = goes(&m, &Input { x: way.sin(), z: way.cos(), pace: [Pace::Walk, Pace::Run, Pace::Sprint][k / 200], jump: k % 40 < 3, ..STILL });
                }
            }
        }
        assert!(ends == 48);
    }
}
