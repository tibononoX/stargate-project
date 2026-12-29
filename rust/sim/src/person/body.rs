//! A character's body in motion (today's `lib/character/anim/body.ts`): from where the rules put him (`foot`) to where every bone of his model
//! is. His feet step (`feet`), his hips go with them, his trunk and arms too (`holds`); over it all what `over` has
//! (landings, leans, breath, where he looks, what his hands find to do, his pack and her hair that swing); what he does that is heard or leaves a trace comes out as
//! cues (`Did`). Pure: the same moves give the same poses.
//! As Play in 3D asks for him: never climbing (its rules give him no act: today's `acts.ts` is not here), nothing told of the weather, of what
//! he looks at or of reduced motion (today's `scene`, `still`), nothing built to step on but in the ground's height (today's `solids`). His
//! hands are pushed clear of the rocks and walls he stands by (today's `clearOfWalls`, `finish::clear_of_walls`).
mod finish;
mod holds;
mod played;
pub(super) mod steps;

use super::feet::{Foot, Him, Land, even_at, foot_at_home};
use super::footing::Footing;
use super::holds::{Manner, easy_hold};
use super::motion::Motion;
use super::recorded::{Ease, Going, Jogs, Recorded};
use super::over::springs::{Room, Swings, swing_on};
use crate::foot::{Ground, Mover};
use forms::person::math::{Eased, V3, add, eased, scale, sub};
use forms::person::model::Model;
use forms::person::pose::{Hold, Posed, Spot, posed};
use forms::person::skeleton::reference;
use forms::person::skin::skin_into;

/// What a character does that can be heard or leaves something behind (today's `CueKind`, those his body says).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Step,
    Push,
    Scuff,
    Skid,
    Jump,
    Land,
    Cloth,
    Gear,
    Inhale,
    Exhale,
    Effort,
}
impl Cue {
    /// Today's name.
    pub fn name(self) -> &'static str {
        ["step", "push", "scuff", "skid", "jump", "land", "cloth", "gear", "inhale", "exhale", "effort"][self as usize]
    }
}
/// The part of a sole that comes down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Heel,
    Ball,
}
/// Something he did: where (m in the world), how hard, which foot or hand; for how long, s.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Did {
    pub kind: Cue,
    pub at: V3,
    pub force: f64,
    pub side: usize,
    pub part: Option<Part>,
    pub seconds: Option<f64>,
}
impl Did {
    pub(super) fn of(kind: Cue, at: V3, force: f64, side: usize) -> Did {
        Did { kind, at, force, side, part: None, seconds: None }
    }
    pub(super) fn part(self, part: Part) -> Did {
        Did { part: Some(part), ..self }
    }
    pub(super) fn long(self, seconds: f64) -> Did {
        Did { seconds: Some(seconds), ..self }
    }
}

/// What of him follows the rest, each with a speed of its own (today's `FOLLOWS`, in its order): the ways his hips and his shoulders face;
/// crouched, off the ground, his arms then, his knees bent for a jump; leaning ahead and aside; how far over what carries him he still is, and his
/// hips lowered for his feet to reach; which leg his weight is on; where he looks; the weather's and the cold's hold on him (never, here); how
/// much he is on steps (never); the speed his back and arms go at, how much they run, how fully they go; how far his hips still are from where
/// they should be.
pub mod follows {
    pub const TALLER: usize = 0;
    pub const HIPS: usize = 1;
    pub const SHOULDERS: usize = 2;
    pub const LOW: usize = 3;
    pub const AIR: usize = 4;
    pub const WOUND: usize = 5;
    pub const FORWARD: usize = 6;
    pub const ASIDE: usize = 7;
    pub const LIFT: usize = 8;
    pub const SINK: usize = 9;
    pub const ON: usize = 10;
    pub const LEFT: usize = 11;
    pub const UP: usize = 12;
    pub const SHIELD: usize = 13;
    pub const CHILL: usize = 14;
    pub const ARMS: usize = 15;
    pub const STEEP: usize = 16;
    pub const GOES: usize = 17;
    pub const RUN: usize = 18;
    pub const FULL: usize = 19;
    pub const SLIP: [usize; 3] = [20, 21, 22];
    pub const ALL: usize = 23;
}
pub type Follows = [Eased; follows::ALL];

/// Where he was the last time, how fast he went, and what carried him, how high.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Last {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub vx: f64,
    pub vz: f64,
    pub carried: f64,
    pub facing: f64,
}
/// Someone's body (today's `Walker`, without its model). Lengths and speeds in shares of the model's size, but for what `skin`, `pose`, `goes`,
/// `hips_v` and `did` give.
#[derive(Clone, Debug, PartialEq)]
pub struct Walker {
    pub manner: Manner,
    /// Where in his stride he is: 0 his left heel comes down, 0.5 his right; his arms and back, a moment behind when his feet are hurried.
    pub phase: f64,
    pub beat: f64,
    pub moving: bool,
    /// The speed his steps are made for, m/s; how much he hurries them, 0 to 1.
    pub pace: f64,
    pub hurry: f64,
    pub feet: [Foot; 2],
    pub follows: Follows,
    pub last: Last,
    /// His speed's own change, m/s².
    pub ax: f64,
    pub az: f64,
    /// On the way up (1 as he leaves the ground) or down (-1), how far apart his legs are then, his `lead` foot ahead; how long he has fallen, s.
    pub rising: f64,
    pub apart: f64,
    pub lead: usize,
    pub fell: f64,
    pub grounded: bool,
    /// His knees taking a landing: how far down, m, and how fast; a hard one, his hands and back with it, 0 to 1.
    pub dip: f64,
    pub dipping: f64,
    pub hard: f64,
    pub time: f64,
    /// Standing: which leg his weight is going to (1 his left, -1 his right), when he next shifts it; his hands' business (which of
    /// `gestures::GESTURES`) and when it began.
    pub onto: f64,
    pub shift: f64,
    pub gesture: Option<(usize, f64)>,
    /// His hand put out to what he uses; what there is to use that his head turns to, seen from behind him (m, where he is reckoned): told him each beat.
    pub reach: Option<super::over::reaches::Reach>,
    pub heeds: Option<V3>,
    /// How tired he is, 0 to 1; his breath, 0 to 1 round.
    pub tired: f64,
    pub breath: f64,
    pub hold: Hold,
    /// How far each hand is pushed clear of him, from his chest, m.
    pub pushed: [[Eased; 3]; 2],
    /// Walking or running as recorded; what is left of going from one way of moving to another; how his pose was going on.
    pub recorded: Option<Recorded>,
    pub ease: Option<Ease>,
    pub goes: Option<Going>,
    /// How each foot holds the ground; none: his gait has them, and they are there.
    pub footings: [Option<Footing>; 2],
    pub swings: Swings,
    pub random: u32,
    /// Nothing of him moves but his breath.
    pub at_rest: bool,
    pub pose: Posed,
    /// How fast his hips go, m/s in the world.
    pub hips_v: V3,
    /// Every joint of the model, for the card (`forms::person::skin`).
    pub skin: Vec<f32>,
    /// What he did since the last time.
    pub did: Vec<Did>,
    /// Room the next beat of him works in (`springs::dressed`): with it, his skin, swings and cues refilled, a beat asks for no memory.
    pub room: Room,
}
/// Who walks: their model, their recordings (none: by the gait worked out here), from how fast they jog.
#[derive(Clone, Copy)]
pub struct Who<'a> {
    pub model: &'a Model,
    pub motion: Option<&'a Motion>,
    pub jogs: Jogs,
}

/// Him with what his legs do, for the rules (`foot::moved`): it is his feet that move him (today's `driven`).
pub fn driven(m: &Mover, w: &Walker, model: &Model) -> Mover {
    Mover { legs: w.recorded.map(|r| ([r.goes[0] * model.size, r.goes[1] * model.size], w.feet[0].planted || w.feet[1].planted)), ..*m }
}
/// The ground in shares of someone's size.
pub(super) fn land<'a>(ground: &Ground<'a>, size: f64) -> Land<'a> {
    Land { earth: ground.earth, size }
}
/// Someone standing where `at` is (today's `walkerAt`); `seed`: their own numbers' (Play in 3D's: 1).
pub fn walker_at(at: &Mover, ground: &Ground, model: &Model, manner: Manner, seed: u32) -> Walker {
    made_at(at, ground, model, (manner, seed), None)
}
/// `walker_at`, made in what `old` was (someone made anew where they now stand): his lists refilled, so that it asks for no memory.
pub fn walker_again(old: Walker, at: &Mover, ground: &Ground, model: &Model, manner: Manner, seed: u32) -> Walker {
    made_at(at, ground, model, (manner, seed), Some(old))
}
fn made_at(at: &Mover, ground: &Ground, model: &Model, (manner, seed): (Manner, u32), old: Option<Walker>) -> Walker {
    let m = Him::of(at, model.size);
    let g = land(ground, model.size);
    let feet = [0, 1].map(|side| foot_at_home(&m, &g, side, &even_at(manner.apart)));
    let hold = easy_hold(0.0, &manner);
    let pose = posed(model, Spot { x: at.x, y: at.y, z: at.z, facing: at.facing }, &hold, &[feet[0].at, feet[1].at], None, None);
    let (mut swings, mut skin, mut room, mut did) = old.map_or_else(Default::default, |w| (w.swings, w.skin, w.room, w.did));
    did.clear();
    swing_on(model, &pose, (&mut swings, false), 0.0, &mut room.joints);
    let follows = std::array::from_fn(|f| eased(if f == follows::HIPS || f == follows::SHOULDERS { m.facing } else if f == follows::LOW && m.crouched { 1.0 } else { 0.0 }));
    skin_into(model, (&pose.turns, pose.at[0], &swings.turns, pose.points), &mut skin, &mut room.skinning);
    Walker {
        manner,
        phase: 0.0,
        beat: 0.0,
        moving: false,
        pace: 0.0,
        hurry: 0.0,
        feet,
        follows,
        last: Last { x: m.x, y: m.y, z: m.z, vx: m.vx, vz: m.vz, carried: m.y, facing: m.facing },
        ax: 0.0,
        az: 0.0,
        rising: 0.0,
        apart: 0.0,
        lead: 0,
        fell: 0.0,
        grounded: true,
        dip: 0.0,
        dipping: 0.0,
        hard: 0.0,
        time: 0.0,
        onto: 1.0,
        shift: 0.9,
        gesture: None,
        reach: None,
        heeds: None,
        tired: 0.0,
        breath: 0.0,
        hold,
        pushed: [[eased(0.0); 3]; 2],
        recorded: None,
        ease: None,
        goes: None,
        footings: [None, None],
        swings,
        random: (u64::from(seed) * 2_654_435_761) as u32,
        at_rest: true,
        pose,
        hips_v: [0.0; 3],
        skin,
        did,
        room,
    }
}
pub use steps::walked;
/// Him as he is and as he goes, so much further on the chart, m (a model of the average man's size): where he stands told from another place, as he
/// comes aboard a ship that lies on a slope (`aboard::within`).
pub fn shifted(w: &mut Walker, by: V3) {
    let on = |x: &mut f64, y: &mut f64, z: &mut f64| (*x, *y, *z) = (*x + by[0], *y + by[1], *z + by[2]);
    for f in &mut w.feet {
        on(&mut f.at.x, &mut f.at.y, &mut f.at.z);
        for s in [&mut f.on, &mut f.aim] {
            on(&mut s.x, &mut s.y, &mut s.z);
        }
        if let Some(l) = &mut f.from {
            on(&mut l.x, &mut l.y, &mut l.z);
            on(&mut l.ground.x, &mut l.ground.y, &mut l.ground.z);
        }
    }
    for [x, y, z] in w.reach.iter_mut().map(|r| &mut r.touch.at).chain(&mut w.heeds) {
        on(x, y, z);
    }
    on(&mut w.last.x, &mut w.last.y, &mut w.last.z);
    w.last.carried += by[1];
    for f in w.footings.iter_mut().flatten() {
        (f.x, f.z) = (f.x + by[0], f.z + by[2]);
    }
    if let Some(r) = &mut w.recorded {
        (r.x, r.level, r.z) = (r.x + by[0], r.level + by[1], r.z + by[2]);
    }
    for e in &mut w.swings.ends {
        (e.at, e.root) = (add(e.at, by), add(e.root, by));
    }
    for at in &mut w.pose.at {
        *at = add(*at, by);
    }
    for row in w.skin.chunks_exact_mut(12) {
        for k in 0..3 {
            row[k * 4 + 3] += by[k] as f32;
        }
    }
}

/// A point of the average man standing straight, where someone's bone takes it, m in the world (today's `pointOf`).
pub fn point_of(w: &Walker, model: &Model, bone: usize, p: V3) -> V3 {
    let d = scale(sub(p, reference(bone)), model.size);
    let [x, y, z, q] = w.pose.turns[bone];
    let t = [2.0 * (y * d[2] - z * d[1]), 2.0 * (z * d[0] - x * d[2]), 2.0 * (x * d[1] - y * d[0])];
    add(w.pose.at[bone], [d[0] + q * t[0] + y * t[2] - z * t[1], d[1] + q * t[1] + z * t[0] - x * t[2], d[2] + q * t[2] + x * t[1] - y * t[0]])
}
