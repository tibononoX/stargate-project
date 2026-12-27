//! The parked jumper as one walks to it, aboard it and sits down in it (today's `CameraTrial.tsx` with `jumperHere.ts`, `seated.ts`): its ramp
//! and its door going where the use key last sent them, its lamps as who is near or in it asks, what one walks on in it and what one looks at;
//! sat down in a pilot's seat over `SIT` seconds, then flying it; up from it, standing where one sat.
use forms::jumper::hull::make_jumper;
use forms::jumper::ramp::{EASE, SECONDS, ramp_down, ramp_end};
use forms::jumper::shape::SHAPE;
use forms::jumper::solid::plate::Now;
use forms::jumper::solid::{Floor, ShipSolid, solid_now, solid_of};
use forms::jumper::told::{Look, Parked, out_of_ship};
use sim::aboard::lamps::{LAMPS_ALL, LAMPS_DARK, LampsKept, LampsWay, lamps_asked, lamps_kept, lamps_look, lamps_on, lamps_shown, lamps_soon};
use sim::aboard::used::{ShipPart, Twice, does_to, looked_at, looked_within};
use sim::aboard::{PARKED_LOOK, blocks_near, blocks_near_in, down, floor_at, floors_near, floors_near_in, ship_room};
use sim::foot::Solid;
use sim::seated::{Seat, Stood};
use sim::ship::{Body, STANDS, Way, matrix_of, way_on};

/// So far round him what of it he may meet is gathered, m (today's).
const NEAR: f64 = 2.0;
/// Its ramp rests on ground so much higher at its end than under its hull, or so much lower, m; on lower yet, or on none, as on level ground.
const RESTS: [f64; 2] = [0.5, 0.7];

/// Sitting down: so far set into it (0 to 1), how he stood, where, which place; his eyes in its own frame once he is set down (today's
/// `sitting.eye`): the view from the seat is from them.
pub struct Sitting {
    pub t: f64,
    pub from: Stood,
    pub seat: Seat,
    pub place: usize,
    pub eye: Option<[f64; 3]>,
}
/// What one walks on near it now: floors and steps, what one bumps into, and the floor under a place (filled anew each beat in the room it has).
pub struct ShipGround {
    pub solids: Vec<Solid>,
    pub blocks: Vec<Solid>,
    parked: Parked,
}
/// The jumper as who walks near it or in it meets it, where he is reckoned (`sim::aboard::within`): that, and what stops a camera behind him.
pub struct ShipMet<'a> {
    pub ground: &'a ShipGround,
    pub now: &'a Now,
    solid: &'a ShipSolid,
}
impl ShipMet<'_> {
    pub fn floor(&self, x: f64, z: f64) -> f64 {
        floor_at(walked(self.now, self.solid), &self.ground.parked, x, z)
    }
    /// How far a camera can go back from a place along a way before it meets it, at most `far` (ticket 134: it went through its hull).
    pub fn room(&self, from: [f64; 3], way: [f64; 3], far: f64) -> f64 {
        ship_room(self.solid, &self.now.moving, &self.ground.parked, from, way, far)
    }
}
/// The Tel'tak by the gate as who walks near it meets it (`desk::landed`): what he stands on and bumps into, and what stops a camera behind him.
#[derive(Clone, Copy)]
pub struct HullMet<'a> {
    pub solids: &'a [Solid],
    pub blocks: &'a [Solid],
    pub(crate) by: (&'a forms::teltak::solid::HullSolid, &'a sim::teltak::Doors, &'a sim::teltak::Stands),
}
impl HullMet<'_> {
    pub fn room(&self, from: [f64; 3], way: [f64; 3], far: f64) -> f64 {
        sim::teltak::room(self.by.0, self.by.1, self.by.2, from, way, far)
    }
}
/// What of its floors one walks on: not its tops, the last of them.
fn walked<'a>(now: &'a Now, solid: &ShipSolid) -> &'a [Floor] {
    &now.floors[..now.floors.len() - solid.tops.len()]
}
pub struct Boarding {
    pub solid: ShipSolid,
    pub now: Now,
    ramp: (Way, f64),
    /// Asked for off the ground, it waits to be asked again.
    twice: Twice,
    door: (Way, f64),
    kept: LampsKept,
    lamps: LampsWay,
    pub sitting: Option<Sitting>,
    ground: ShipGround,
    /// The ramp's turn and the door's way what one walks on was made for.
    at: [f64; 2],
}
/// What asking for its ramp again does, as the key hints say it.
pub const SURE_SAYS: &str = "Confirm: lower the ramp";
/// Where it stands, as what one walks on in it reckons: at its foot, turned as it is.
pub fn parked_of(b: &Body) -> Parked {
    Parked { at: sim::views::foot_of(b), turn: matrix_of(b.q) }
}
/// What one walks on in it and bumps into, made from its finest model: some 0.7 s, so made by a thread of the jobs as the run begins.
fn solid_made() -> ShipSolid {
    solid_of(&make_jumper(&SHAPE, 0), STANDS, down())
}
/// That made ahead, kept till it is taken.
pub struct Readied<T = ShipSolid> {
    asked: Option<base::jobs::Asked<T>>,
    made: Option<T>,
    makes: fn() -> T,
}
/// Asked of the jobs as a world is made.
impl From<&base::jobs::Pool> for Readied {
    fn from(pool: &base::jobs::Pool) -> Readied {
        Readied::of(pool, solid_made)
    }
}
impl<T: Send + 'static> Readied<T> {
    pub fn of(pool: &base::jobs::Pool, makes: fn() -> T) -> Readied<T> {
        Readied { asked: Some(pool.ask(base::jobs::Need::Ahead, move |_| makes())), made: None, makes }
    }
    /// Taken once made: none while it is being made; made here if it could not be there, or was taken already.
    pub fn take(&mut self) -> Option<T> {
        self.look();
        if self.asked.is_some() {
            return None;
        }
        Some(self.made.take().unwrap_or_else(self.makes))
    }
    /// Waited for, by whoever waits for all of a world.
    pub fn wait(&mut self) {
        self.look();
        while self.asked.is_some() {
            std::thread::sleep(std::time::Duration::from_millis(1));
            self.look();
        }
    }
    fn look(&mut self) {
        match self.asked.as_mut().map(base::jobs::Asked::take) {
            Some(base::jobs::State::Done(s)) => (self.made, self.asked) = (Some(s), None),
            Some(base::jobs::State::Failed) => self.asked = None,
            Some(base::jobs::State::Waiting) | None => {}
        }
    }
}
impl Default for Boarding {
    fn default() -> Boarding {
        Boarding::with(solid_made())
    }
}
impl Boarding {
    /// As it is parked, what one walks on in it made already.
    pub fn with(solid: ShipSolid) -> Boarding {
        let now = solid_now(&solid, 0.0, 1.0);
        // (As today's parks it: its ramp up, its door open.)
        Boarding {
            solid,
            now,
            ramp: (Way { at: 0.0, speed: 0.0 }, 0.0),
            twice: Twice::default(),
            door: (Way { at: 1.0, speed: 0.0 }, 1.0),
            kept: LampsKept::default(),
            lamps: LAMPS_DARK,
            sitting: None,
            ground: ShipGround { solids: Vec::new(), blocks: Vec::new(), parked: Parked { at: [0.0; 3], turn: [0.0; 9] } },
            at: [0.0, 1.0],
        }
    }
    /// A beat of `dt` s: its ramp and door on their way, its lamps as asked (`feet`: where one's feet are; `seated` in a pilot's seat), what
    /// one walks on in it as they are.
    pub fn beat(&mut self, b: &Body, feet: [f64; 3], seated: bool, dt: f64) {
        self.twice = self.twice.beat(!b.touching, dt);
        self.ramp.0 = way_on(self.ramp.0, self.ramp.1, dt, [SECONDS, EASE]);
        self.door.0 = way_on(self.door.0, self.door.1, dt, forms::jumper::bulkhead::DOORS);
        // (Its engine on, all lit wherever one's feet are, its dashboard too with nobody at it (the owner, 2026-12-27: "leaving the seat should leave the
        // consoles/dashboard lit up"): they went out a moment after it took off, one's feet still where one had stood, ticket 97.)
        self.kept = if b.on {
            LampsKept { lamps: LAMPS_ALL, away: 0.0 }
        } else {
            lamps_kept(self.kept, lamps_asked(self.kept.lamps, &parked_of(b), feet, seated), dt)
        };
        self.lamps = lamps_on(self.lamps, self.kept.lamps, dt);
        // (Made anew only as its ramp or its door moves.)
        let at = [self.solid.down * self.ramp.0.at, self.door.0.at];
        if at != self.at {
            (self.now, self.at) = (solid_now(&self.solid, at[0], at[1]), at);
        }
    }
    /// Whether its ramp, shut, is about to go down.
    pub fn lowers(&self) -> bool {
        self.ramp.1 > 0.0 && self.ramp.0.at == 0.0
    }
    /// Its ramp to rest on the ground there is at its end (`ground`: the land's height on the chart). It went down as far on any ground: the end hung
    /// over ground that falls away from its hull, higher than a step, and one could not walk up it (ticket 99).
    pub fn rests_on(&mut self, b: &Body, mut ground: impl FnMut(f64, f64) -> f64) {
        let parked = parked_of(b);
        // (How far its end is over the ground, where it is the least.)
        let mut over = |turn: f64| {
            let [y, z] = ramp_end(turn);
            [-0.7, 0.0, 0.7].into_iter().fold(f64::INFINITY, |least: f64, x| {
                let [x, y, z] = out_of_ship(&parked, [x, y + STANDS, z]);
                least.min(y - ground(x, z))
            })
        };
        let (mut up, mut on) = (ramp_down(STANDS - RESTS[0]), ramp_down(STANDS + RESTS[1]));
        if over(on) > 0.0 {
            return self.solid.rests(down());
        }
        for _ in 0..12 {
            let mid = 0.5 * (up + on);
            if over(mid) > 0.0 { up = mid } else { on = mid }
        }
        self.solid.rests(on);
    }
    /// How far its ramp is down and its door open now, 0 to 1, each with where it goes.
    pub fn goes(&self) -> [[f64; 2]; 2] {
        [&self.ramp, &self.door].map(|w| [w.0.at, w.1])
    }
    /// What of it is heard: how fast its ramp goes, down over none; how far down it is; its lamps asked for lit, overhead aft and fore, at its sides, its dashboard's.
    pub fn sounds(&self) -> (Way, [bool; 4]) {
        let l = self.kept.lamps;
        (self.ramp.0, [l.aft, l.cockpit, l.sides, l.dash])
    }
    /// What of it one looks at from `eye` along `way`, it standing so (`Flown::looks_in`), within `reach` m of one's eyes, and how far from them.
    pub fn looked(&self, (p, eye, way): (Parked, [f64; 3], [f64; 3]), reach: f64) -> Option<(ShipPart, f64)> {
        looked_within(&self.solid, &self.now, &p, (eye, way, eye), reach)
    }
    /// The ramp asked up or down: down off the ground, only the second time (`waits` after the first).
    pub fn ramp(&mut self, b: &Body) {
        let (twice, goes) = self.twice.asked(self.ramp.1 <= 0.0, !b.touching);
        self.twice = twice;
        if goes {
            self.ramp.1 = if self.ramp.1 > 0.0 { 0.0 } else { 1.0 };
        }
    }
    /// Whether its ramp waits to be asked again before it goes down.
    pub fn waits(&self) -> bool {
        self.twice.waits()
    }
    /// How it is shown now (but its power, its drive and its pods, its body's).
    pub fn look(&self, b: &Body) -> Look {
        let (power, panels) = lamps_look(lamps_shown(self.lamps));
        Look { power, panels: Some(panels), drive: b.drive, pods: b.pods.at, turn: self.solid.down * self.ramp.0.at, door: self.door.0.at, ..PARKED_LOOK }
    }
    /// Its lamps as they are about to be, those asked for lit: those overhead ([cockpit, aft]), its panels ([sides, dash]) (today's `soon`).
    pub fn soon(&self) -> ([f64; 2], [f64; 2]) {
        lamps_look(lamps_soon(self.kept.lamps))
    }
    /// All one walks on in it and all one bumps into, as its ramp and its door are now: for who looks for a way round it, or into it.
    pub fn whole(&self, b: &Body) -> (Vec<Solid>, Vec<Solid>) {
        let (p, all) = (parked_of(b), 2.0 * sim::ship::LONG);
        let at = [p.at[0], p.at[2]];
        (floors_near(&self.now.floors, &p, [0.0; 2], at, all), blocks_near(&self.now.boxes, &p, [0.0; 2], at, all))
    }
    /// The floor of it under a place of the chart where it stands turned off square (`ShipGround::floor`); none there: -∞.
    pub fn floor_at(&self, b: &Body, x: f64, z: f64) -> f64 {
        floor_at(self.floors(), &parked_of(b), x, z)
    }
    /// What of its floors one walks on, in its own frame.
    pub fn floors(&self) -> &[Floor] {
        walked(&self.now, &self.solid)
    }
    /// What one walks on near `at`, it standing so (`parked`: as it is; for who is aboard, as he is reckoned), its floors only where that is square
    /// to the chart.
    pub fn ground(&mut self, parked: Parked, at: [f64; 2]) -> ShipMet<'_> {
        let g = &mut self.ground;
        // (Room for all of it the first time.)
        g.solids.reserve(self.now.floors.len());
        g.blocks.reserve(self.now.boxes.len());
        floors_near_in(&mut g.solids, &self.now.floors, &parked, ([0.0; 2], at), NEAR);
        blocks_near_in(&mut g.blocks, &self.now.boxes, &parked, ([0.0; 2], at), NEAR);
        g.parked = parked;
        ShipMet { ground: &self.ground, now: &self.now, solid: &self.solid }
    }
    /// What the use key would do to what one looks at from `eye` along `way`, as the key hints say it: by where its ramp and its door were last
    /// sent, as today's (ticket 94). None: nothing there.
    pub fn says(&self, (p, eye, way): (Parked, [f64; 3], [f64; 3])) -> Option<&'static str> {
        looked_at(&self.solid, &self.now, &p, eye, way, eye).map(|part| if part == ShipPart::Ramp && self.waits() { SURE_SAYS } else { does_to(part, [self.ramp.1, self.door.1]) })
    }
    /// What the use key does to what one looks at from `eye` along `way`, it standing so: a place sat in (its number), else the ramp or
    /// the door sent the other way; none: nothing there.
    pub fn used(&mut self, b: &Body, (p, eye, way): (Parked, [f64; 3], [f64; 3])) -> Option<usize> {
        match looked_at(&self.solid, &self.now, &p, eye, way, eye)? {
            ShipPart::Place(k) => return Some(k),
            ShipPart::Ramp => self.ramp(b),
            ShipPart::Door => self.door.1 = if self.door.1 > 0.0 { 0.0 } else { 1.0 },
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Off the ground its ramp goes down only as it is asked for twice within four seconds, warned of meanwhile; it comes up at once, and on the ground
    /// goes down at once (the owner, 2026-12-25).
    #[test]
    fn its_ramp_is_asked_for_twice_off_the_ground() {
        let (mut g, mut b) = (Boarding::default(), Body::parked([0.0, 10.0, 0.0], 0.0));
        let on = |g: &mut Boarding, b: &Body, s: f64| (0..(s * 120.0) as usize).for_each(|_| g.beat(b, [f64::NAN; 3], true, 1.0 / 120.0));
        g.ramp(&b);
        assert!(g.goes()[0][1] > 0.0 && !g.waits(), "on the ground, at once");
        g.ramp(&b);
        b.touching = false;
        g.ramp(&b);
        assert!(g.goes()[0][1] == 0.0 && g.waits(), "asked once in the air");
        on(&mut g, &b, 4.1);
        assert!(!g.waits(), "let go of after a while");
        g.ramp(&b);
        assert!(g.goes()[0][1] == 0.0 && g.waits(), "asked anew, once");
        on(&mut g, &b, 1.0);
        g.ramp(&b);
        assert!(g.goes()[0][1] > 0.0 && !g.waits(), "asked again");
        g.ramp(&b);
        assert!(g.goes()[0][1] == 0.0 && !g.waits(), "up at once");
        g.ramp(&b);
        b.touching = true;
        on(&mut g, &b, 0.1);
        assert!(!g.waits(), "landed, it waits for nothing");
    }

    /// Down on ground that falls away from its hull, or climbs, its ramp's end is on it, and what one walks on with it (ticket 99); on level ground, as
    /// today's; over none, as on level.
    #[test]
    fn its_ramp_rests_on_the_ground_there_is() {
        let mut g = Boarding::default();
        let b = Body::parked([0.0, 10.0, 0.0], 0.0);
        let foot = sim::views::foot_of(&b)[1];
        let level = g.solid.deck;
        for (slope, name) in [(0.0, "level"), (0.12, "falling away"), (-0.07, "climbing")] {
            // (Level under its hull; past it, so much down a metre.)
            let ground = |_: f64, z: f64| foot + slope * (z + 0.5 * sim::ship::LONG).min(0.0);
            g.rests_on(&b, ground);
            let ([y, z], deck) = (ramp_end(g.solid.down), g.solid.deck);
            let (off, step) = (foot + STANDS + y - ground(0.0, z), foot + STANDS + deck.top0 - ground(0.0, deck.z0));
            println!("{name}: {:.1} degrees down, its end {off:.4} m over the ground, a step of {step:.3} m on it", g.solid.down.to_degrees());
            assert!(off.abs() < 2e-3 && step > 0.0 && step < sim::foot::STEP, "{name}: {off} m over it, a step of {step} m");
        }
        g.rests_on(&b, |_, _| foot - 50.0);
        assert!((g.solid.down - down()).abs() < 1e-12 && (g.solid.deck.top0 - level.top0).abs() < 1e-9, "over none: {:?} against {level:?}", g.solid.deck);
    }
}
