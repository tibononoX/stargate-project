//! What the eye sees this beat, asked by everything drawn into the view before it is told to the card (the owner's rule, 2026-12-13 and 2026-12-21:
//! what the player cannot see is not drawn): a ball of the chart is shown if it is in the view and not wholly behind the land or thick woods.
//!
//! What hides is the ground itself, read on the processor where the far trees' tiles are made (`world::woods::Woods::lows`, every patch of 90 m within
//! the trees' 6.5 km), and the thick woods standing on it (`afield.rs`): put into a skyline round the eye once a beat, the nearest first
//! (`sim::skyline`), before the gate, the jumper, the person, the trees, what lies among them and the grass are listed. Not a picture of the frame's
//! depth: the lists are made on the processor before the frame is drawn, and last frame's depth would hide what has just come into the view. On the safe
//! side throughout: what hides as low as the land drawn may be (its points far apart far off: LOOSE), the planet falling away under it; what is hidden as
//! high as it may be. What is seen through (the event horizon, the jumper's glass, water) hides nothing.
use sim::skyline::Skyline;
use world::moment::{At, Chart};
use world::pieces::Seen;

type V3 = [f64; 3];
/// How much lower or higher the land drawn may be than its ground, in shares of how far apart its points are there (today's glWoods.ts `LOOSE`).
const LOOSE: f64 = 0.4;

/// How far out of the view what hides is still put in, m: past it, what stands across the view's edge is drawn though it is hidden.
const ROOM: f64 = 200.0;

pub struct Sight {
    /// The eye on the chart, the view's sides (`Seen`) by the chart's own ways, each a metre long: a ball's place from the eye along one, and that side's own
    /// number, is how far in it is, m; none: nothing is looked at (nothing shown).
    eye: V3,
    sides: [[f64; 4]; 4],
    looked: bool,
    /// Whether this one view is waited for (`Flown::one_view`): what stands far off that it cannot hold is made after.
    pub alone: bool,
    skyline: Skyline,
    /// For each metre off the eye, how much the land drawn may be off its ground, m; the planet's radius, m.
    loose: f64,
    radius: f64,
    /// What hides, this beat, before it is put in the nearest first: how far it is, then x and z off the eye, how wide round, how high over the eye.
    standing: Vec<(f64, [f64; 4])>,
    /// Which of those are how far off, by `RING`: where each ring's begin in `order`.
    rings: Vec<u32>,
    order: Vec<u32>,
}
/// What hides is put in by rings so wide, m: the order within one matters little (what ends farther is never taken to end nearer), and sorted one by one
/// it took as long as all the rest.
const RING: f64 = 16.0;
/// So many rings: past the last, all as one.
const RINGS: usize = 512;
impl Default for Sight {
    fn default() -> Sight {
        Sight { eye: [0.0; 3], sides: [[0.0; 4]; 4], looked: false, alone: false, skyline: Skyline::default(), loose: 0.0, radius: 1.0, standing: Vec::with_capacity(1 << 15), rings: vec![0; RINGS + 1], order: Vec::with_capacity(1 << 15) }
    }
}
impl Sight {
    /// A beat's look: from `at` on `chart`, its view `seen`; `apart`, how far apart the land's points are drawn for each metre off the eye
    /// (`Land::apart`); `radius`, the planet's; `alone`, as kept. Nothing hides till what does is put in (`stands`) and risen (`rise`).
    pub fn look(&mut self, at: &At, chart: &Chart, seen: &Seen, apart: f64, (radius, alone): (f64, bool)) {
        let [x, z] = chart.flat(at.up, radius);
        let (f, a) = (chart.frame(at.up), seen.axes);
        self.eye = [x, at.y, z];
        self.sides = seen.sides.map(|s| {
            let long = (s[0] * s[0] + s[1] * s[1] + s[2] * s[2]).sqrt();
            // (A side with no way of its own is one all is in, or nothing.)
            let by = if long > 0.0 { 1.0 / long } else { 1.0 };
            let along = |j: usize| (0..3).map(|m| s[m] * (0..3).map(|k| a[m][k] * f[j][k]).sum::<f64>()).sum::<f64>() * by;
            [along(0), along(1), along(2), s[3] * by]
        });
        (self.loose, self.radius, self.looked, self.alone) = (LOOSE * apart, radius, true, alone);
        self.skyline.clear();
        self.standing.clear();
    }
    /// What stands at (x, z) on the chart, whole `half` m round it, nowhere under `high` m over the gate's ground: it hides what is farther.
    pub fn stands(&mut self, [x, z]: [f64; 2], half: f64, high: f64) {
        let (dx, dz) = (x - self.eye[0], z - self.eye[2]);
        let far = dx.hypot(dz) + half;
        // (As low as it may be drawn: the planet falling away under it as far off as it reaches, the land drawn lower.)
        let low = high - self.eye[1] - far * far / (2.0 * self.radius) - self.loose * far;
        self.standing.push((far - half, [dx, dz, half, low]));
    }
    /// Whether what stands in a ball of the chart may hide something in the view: what is out of the view on all its ways hides nothing there but what is
    /// out of it too. With some room all round, for what is seen at the view's edge is asked a little past it.
    pub fn hides_from(&self, c: V3, r: f64) -> bool {
        self.in_view(c, r + ROOM)
    }
    /// The eye is under the land, in a cave: what stands on it hides nothing seen out of the mouth.
    pub fn from_under(&mut self) {
        self.standing.clear();
    }
    /// All that hides put in, the nearest first: from now on it is asked.
    pub fn rise(&mut self) {
        let ring = |off: f64| ((off / RING).max(0.0) as usize).min(RINGS - 1);
        self.rings.fill(0);
        for (off, _) in &self.standing {
            self.rings[ring(*off) + 1] += 1;
        }
        for k in 0..RINGS {
            self.rings[k + 1] += self.rings[k];
        }
        self.order.clear();
        self.order.resize(self.standing.len(), 0);
        for (k, (off, _)) in self.standing.iter().enumerate() {
            let next = &mut self.rings[ring(*off)];
            self.order[*next as usize] = k as u32;
            *next += 1;
        }
        for k in &self.order {
            let [x, z, half, high] = self.standing[*k as usize].1;
            self.skyline.stands(x, z, half, high);
        }
    }
    /// Whether a ball of the chart is in the view.
    pub fn in_view(&self, c: V3, r: f64) -> bool {
        if !self.looked {
            return false;
        }
        let e = self.eye;
        let [x, y, z]: V3 = core::array::from_fn(|k| c[k] - e[k]);
        self.sides.iter().all(|s| s[0] * x + s[1] * y + s[2] * z + s[3] >= -r)
    }
    /// Whether a ball of the chart is wholly behind the land or thick woods: taken as high as the land drawn may lift it, and as not falling away.
    pub fn hidden(&self, c: V3, r: f64) -> bool {
        self.in_view(c, r) && !self.shows(c, r)
    }
    /// Whether ground about that way of the eye may be in the view, its own height not known yet: `flat`, how far across the chart it is (m); as high as that
    /// under the eye, or a third of the way there higher or lower; `r`, how far round its middle it goes.
    pub fn may_see(&self, [x, z]: [f64; 2], ground: f64, flat: f64, r: f64) -> bool {
        self.in_view([x, ground, z], r + 0.35 * flat)
    }
    /// Whether something `r` m round a place on the chart, nothing of it made yet, may be in the view: its ground's height not known, as much over the eye
    /// or under it as it is far off, and a thousand metres more.
    pub fn may_hold(&self, [x, z]: [f64; 2], r: f64) -> bool {
        let (dx, dz) = (x - self.eye[0], z - self.eye[2]);
        let high = dx.hypot(dz) + 1000.0;
        !self.looked || self.sides.iter().all(|s| s[0] * dx + s[2] * dz + s[3] >= -(r + ROOM + s[1].abs() * high))
    }
    /// Whether a ball of the chart is seen: in the view, and not hidden. What is drawn into the view asks it.
    pub fn shows(&self, c: V3, r: f64) -> bool {
        self.shows_under(c, r, c[1] + r)
    }
    /// The same of a ball none of which is higher than `top`, m over the gate's ground: a tile of trees or of things, wide and low.
    pub fn shows_under(&self, c: V3, r: f64, top: f64) -> bool {
        let e = self.eye;
        let (dx, dy, dz) = (c[0] - e[0], c[1] - e[1], c[2] - e[2]);
        self.in_view(c, r) && !self.skyline.behind(dx, dz, r, top - e[1] + self.loose * dx.hypot(dy).hypot(dz))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sight() -> Sight {
        let mut s = Sight::default();
        // (Level at the gate, 2 m up, looking all round: no side.)
        let at = At { up: [0.0, 1.0, 0.0], y: 2.0, yaw: 0.0, pitch: 0.0, roll: 0.0 };
        let id = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let seen = Seen { up: at.up, high: 2.0, ground: 0.0, axes: id, sides: [[0.0, 0.0, 0.0, 1.0]; 4], pixel: 1e-3 };
        s.look(&at, &Chart::default(), &seen, 0.0156, (6.4e6, false));
        s
    }

    /// A rise of ground 300 m off hides what is low behind it, not what stands over it, beside it or before it; nothing before it is risen.
    #[test]
    fn the_land_hides_what_is_behind_it() {
        let mut s = sight();
        s.stands([300.0, 0.0], 45.0, 12.0);
        assert!(!s.hidden([900.0, 3.0, 0.0], 4.0), "not risen yet");
        s.rise();
        assert!(s.hidden([900.0, 3.0, 0.0], 4.0));
        assert!(!s.hidden([900.0, 60.0, 0.0], 4.0));
        assert!(!s.hidden([0.0, 3.0, 900.0], 4.0));
        assert!(!s.hidden([150.0, 3.0, 0.0], 4.0));
        assert!(s.shows([0.0, 3.0, 900.0], 4.0) && !s.shows([900.0, 3.0, 0.0], 4.0));
    }

    /// Looking along x, 45° to each side: what stands behind the eye is not waited for, what is before it or round it is, and all of it looking at one's feet.
    #[test]
    fn what_cannot_be_in_the_view_is_known_before_it_is_made() {
        let (mut s, a) = (sight(), std::f64::consts::FRAC_1_SQRT_2);
        s.sides = [[a, 0.0, a, 0.0], [a, 0.0, -a, 0.0], [a, a, 0.0, 0.0], [a, -a, 0.0, 0.0]];
        assert!(s.may_hold([5000.0, 0.0], 250.0) && s.may_hold([3000.0, 3400.0], 250.0) && s.may_hold([-200.0, 0.0], 250.0));
        assert!(!s.may_hold([-3000.0, 0.0], 250.0) && !s.may_hold([500.0, 5000.0], 250.0));
        s.sides = [[a, -a, 0.0, 0.0], [-a, -a, 0.0, 0.0], [0.0, -a, a, 0.0], [0.0, -a, -a, 0.0]];
        assert!(s.may_hold([-3000.0, 0.0], 250.0) && s.may_hold([0.0, 5000.0], 250.0));
    }

    /// Every program the frame draws into the view of what stands on the land, and who lists what it draws: the line by which it asks the sight.
    const ASKS: &[(&[&str], &str, &str)] = &[
        (&["gate_early", "gate", "gateLines", "dhd_early", "dhd", "sheetdeep", "sheet", "lay"], include_str!("stands.rs"), "let in_view = self.sight.shows(BALL.0, BALL.1);"),
        (&["imprint"], include_str!("crossing.rs"), "in_view: self.sight.shows(BALL.0, BALL.1),"),
        (&["person"], include_str!("walking/eyes.rs"), "sight.shows([f[0], f[1] + 0.9, f[2]], 1.3)"),
        (&["ship_early", "ship", "shipGlass", "shipGlow"], include_str!("jumpered.rs"), "self.sight.shows(parked.at, craft.numbers().reach).then_some(&eye)"),
        (&["stones", "sown_early", "sown", "under"], include_str!("lying.rs"), "if off > far * far || !sight.shows(middle, now.radius * size) "),
        (&["sownFar", "stoneFar"], include_str!("specked.rs"), "h.near && sight.shows_under(h.now(h.middle), h.radius, h.top)"),
        (&["cave", "caveLid", "caveHole"], include_str!("caved.rs"), "let seen = self.sight.shows(middle, c.round);"),
        (&["blades"], include_str!("turfed.rs"), "if !grows(patch) || !sight.shows([middle[0] + by[0], f64::from(patch[3]), middle[1] + by[1]], 4.2) {"),
        (&["cards"], include_str!("meadowed.rs"), "sight.shows([round[0] + by[0], round[1], round[2] + by[1]], round[3])"),
        (&["trees_early", "trees"], include_str!("forest.rs"), "if off > most || !sight.shows(middle, m.radius * SHAPED * t.size) {"),
        (&["afar", "dotted", "dots"], include_str!("afield.rs"), "h.spot.near && sight.shows_under(h.spot.now(h.spot.middle), h.spot.radius, h.spot.top)"),
    ];
    /// The land, which leaves out its own pieces out of the view and past the planet's horizon (`world::pieces`), the sky and how much of its sun's
    /// disc is seen (`sunseen`, one small square where the sun is), another world's land laid in from its own scene, whose land leaves out its own
    /// pieces the same way (`others`), and what is made of the picture (its sun's light through what stands, `rays`; its clouds from high up, one pass over it by its depth, `clouds`).
    /// The place behind a gate's water is all the eye sees, or nothing of it is drawn (`draw::through`).
    const NOT_ON_THE_LAND: &[&str] = &["beyond", "beyondHim", "air", "clouds", "cloudCast", "cloudMarch", "cloudKept", "pack", "cavePack", "coarse", "sort", "mark", "wallsKept", "walls", "colour", "bed", "water_early", "near", "water", "water_laid", "sky", "over", "smooth", "keep", "show", "sunseen", "others", "rays", "tone", "onland", "outlined", "sped", "hud"];

    /// What the player cannot see is not drawn (the owner's rule; today's `web/test/culling.test.ts`): every renderer asks the sight of what it draws,
    /// the sight is risen before any of them lists, and the trees' cut-out leaves are drawn depth first, then lit once a pixel. A program new in the frame
    /// fails here till it is said how it asks.
    #[test]
    fn every_renderer_asks_the_sight() {
        let list = include_str!("../../draw/src/list.rs");
        let frame = list.split("pub const FRAME: &[Pass] = &[").nth(1).and_then(|f| f.split("\n];").next()).expect("the frame's passes");
        let mut programs = Vec::new();
        for line in frame.lines().filter(|l| !l.trim_start().starts_with("//")) {
            for open in line.match_indices("&[\"").map(|(k, _)| k + 2) {
                let names = &line[open..open + line[open..].find(']').expect("a list's end")];
                programs.extend(names.split(',').map(|n| n.trim().trim_matches('"')).filter(|n| !n.is_empty()));
            }
        }
        assert!(programs.contains(&"trees") && programs.contains(&"blades"), "{programs:?}");
        for p in programs.iter().filter(|p| !NOT_ON_THE_LAND.contains(p)) {
            let Some((_, source, line)) = ASKS.iter().find(|a| a.0.contains(p)) else { panic!("{p}: a program new in the frame; what it draws asks the sight (sight.rs) and is named here") };
            assert!(source.contains(line), "{p}: its source asks the sight no longer: {line}");
        }
        // (The sight risen before anything is listed: the gate, the jumper, the person, the trees.)
        let flown = include_str!("flown.rs");
        let at = |s: &str| flown.find(s).unwrap_or_else(|| panic!("flown.rs: {s}"));
        assert!(at("self.forest.occlude(&mut self.sight, &self.over.under.chart, r);") < at("self.sight.rise();"));
        for later in ["f.gate_beat(", "f.ships_beat(", "self.person_beat(", "self.forest.beat("] {
            assert!(at("self.sight.rise();") < at(later), "{later} before the sight is risen");
        }
        assert!(include_str!("forest.rs").contains("self.afield.occlude(sight, chart, radius);"));
        // (Another world beside drawn only in view: its scene runs every pass of a frame.)
        assert!(include_str!("beside.rs").contains("let shown = in_view(&self.at, (&chart, r), (n.b.at, r_there + RELIEF.max(a.over.light.sky.air.top)), wide);"));
        // (And only in the part of the window it takes.)
        assert!(include_str!("beside.rs").contains("else { part_of(&b.at, (r + b.at.y, reach), half, size) });"));
        // (The trees' and the world's own plants' depth alone first, then lit where theirs is the nearest.)
        let (early, lit) = (frame.find("drawn(\"early\", &[\"gate_early\", \"dhd_early\", \"ship_early\", \"trees_early\", \"sown_early\"], &[Res::FarAir], &[], Some((Res::Depth, Deep::On)))"), frame.find("drawn(\"trees\", &[\"trees\", \"sown\"], &[Res::FarAir], &[(Res::Colour, false)], Some((Res::Depth, Deep::Read)))"));
        assert!(early.zip(lit).is_some_and(|(e, l)| e < l), "the trees' depth first, then their light");
    }
}
