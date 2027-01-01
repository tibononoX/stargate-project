//! The person one plays (`forms::person`, `sim::person`): made of numbers (`forms::person::made`) dressed (`forms::person::worn`), his body walked after the rules' mover
//! each beat (and the rules' mover driven by his legs, as today's), and each frame his bones' places told to the scene, which draws him where
//! the view sees him (not through his own eyes) and casts his shadow.
use std::sync::mpsc::{Receiver, channel};

use draw::bound::made;
use draw::scene::Scene;
use forms::person::made::Looks;
use forms::person::worn::{Picture, Set, UNIFORM, dressed, picture, which};
use forms::person::model::{Model, Triangles};
use sim::aboard::within::Held;
use sim::foot::{Ground, Mover};
use sim::person::body::{Did, Walker, Who, driven, walked, walker_again, walker_at};
use sim::person::holds::{Figure, MAN, Manner, WOMAN};
use sim::person::motion::{Motion, motion_of};

use crate::card::Card;
use crate::flown::Flown;

/// What makes a figure: whose looks (`forms::person::made`); its recorded motion (`web/src/assets/characters`, packed);
/// its manner, and how high its eyes are over its feet as it stands, m (as `her_eyes_are_where_her_head_is` finds them).
struct Made {
    looks: Looks,
    motion: &'static [u8],
    manner: Manner,
    eyes: f64,
}
const HIM: Made = Made { motion: include_bytes!("../../../web/src/assets/characters/motion-man.pack"), manner: MAN, eyes: crate::walking::EYES, looks: forms::person::made::HIM };
const HER: Made = Made { motion: include_bytes!("../../../web/src/assets/characters/motion.pack"), manner: WOMAN, eyes: 1.598, looks: forms::person::made::HER };
fn made_of(who: Figure) -> &'static Made {
    match who {
        Figure::Man => &HIM,
        Figure::Woman => &HER,
    }
}
/// Play in 3D's seed for whoever one plays.
const SEED: u32 = 1;

/// Another figure, being read beside the frames (0.07 s, on a computer with nothing else to do): who, and where it comes.
pub struct Reading {
    pub who: Figure,
    from: Receiver<Result<Personed, String>>,
}
impl Reading {
    pub fn new(who: Figure) -> Reading {
        let (to, from) = channel();
        let read = move || {
            // (Nobody may wait for it any more: another was asked for since.)
            let _ = to.send(Personed::new(who));
        };
        // (A page has no thread for it: read at once.)
        #[cfg(target_arch = "wasm32")]
        read();
        #[cfg(not(target_arch = "wasm32"))]
        if let Err(e) = std::thread::Builder::new().name("another person".into()).spawn(read) {
            println!("the person: {e}");
        }
        Reading { who, from }
    }
    /// It, once it is read; none: not yet. Or why it never will be.
    pub fn there(&self) -> Option<Result<Personed, String>> {
        match self.from.try_recv() {
            Ok(p) => Some(p),
            Err(std::sync::mpsc::TryRecvError::Empty) => None,
            Err(e) => Some(Err(e.to_string())),
        }
    }
}

/// A boot's sole on the ground: its middle, which way it points, how much higher over the ground one end of it is than the other, m.
#[derive(Clone, Copy)]
struct Tread {
    at: [f64; 3],
    heading: f64,
    tilt: f64,
}
/// Of his parts, what his own eyes do not see: they are in the midst of it.
const HEADS: [&str; 4] = ["head", "eyes", "hair", "cap"];
/// A foot's print is no farther from his hips than this, m.
const BY_HIM: f64 = 1.5;
/// A boot is as flat as it was at its flattest within this, m.
const FLAT: f64 = 0.002;

pub struct Personed {
    pub who: Figure,
    /// How high its eyes are over its feet as it stands, m.
    eyes: f64,
    /// Another build or other clothes than those of whom one plays, as an order asked (`driven`): it stays till another order.
    pub(crate) ordered: bool,
    /// Which model it is, for the scene: whose looks, in what.
    whose: u64,
    model: Model,
    motion: Option<Motion>,
    walker: Option<Walker>,
    /// His body before he stood elsewhere: the next one is made in it.
    was: Option<Walker>,
    told: Box<made::Person>,
    /// How much of the sky's light and of the sun's does not come to him, in a cave.
    pub dark: [f32; 2],
    /// Where each foot stands, and where one that left the ground this beat had stood.
    stood: [Option<Tread>; 2],
    left: [Option<Tread>; 2],
    /// From where he is reckoned to the chart (`sim::aboard::within`: he is aboard); none: he is on it. His joints there, in the room they had.
    pub(crate) held: Option<Held>,
    /// Whether he is seen through his own eyes: no hand of his goes before them.
    pub(crate) own_eyes: bool,
    skin: Vec<f32>,
    /// The picture their clothes wear, and whose it is by a number of its own (`Scene::person_wears`).
    picture: Option<Picture>,
    wears: u64,
}
impl Personed {
    /// How many triangles his model is.
    pub fn triangles(&self) -> usize {
        match &self.model.triangles {
            Triangles::Short(t) => t.len() / 3,
            Triangles::Wide(t) => t.len() / 3,
        }
    }
    pub fn new(who: Figure) -> Result<Personed, String> {
        Personed::of(who, &made_of(who).looks, &UNIFORM)
    }
    /// Someone of these looks, wearing this set, who moves as one of the two figures does.
    pub(crate) fn of(who: Figure, looks: &Looks, set: &Set) -> Result<Personed, String> {
        let made = made_of(who);
        let model = dressed(looks, set)?;
        // (Their eyes as much higher than that figure's as their head is.)
        let head = |m: &Model| m.nodes.iter().find(|n| n.name == "leftEye").map_or(0.0, |n| n.at[1]);
        let eyes = if *looks == made.looks { made.eyes } else { made.eyes + head(&model) - head(&dressed(&made.looks, set)?) };
        let whose = {
            use std::hash::{DefaultHasher, Hash, Hasher};
            let mut h = DefaultHasher::new();
            format!("{looks:?}{set:?}").hash(&mut h);
            h.finish()
        };
        let motion = forms::person::pack::unpacked(made.motion).and_then(|m| motion_of(&m));
        Ok(Personed { picture: picture(which(looks)), wears: 1 + which(looks) as u64, who, eyes, ordered: false, whose, model, motion, walker: None, was: None, told: Box::new(base::bytemuck::Zeroable::zeroed()), dark: [0.0; 2], held: None, own_eyes: false, skin: Vec::new(), stood: [None; 2], left: [None; 2] })
    }
    /// Which of its triangles' corners its own eyes see: all but its head's.
    fn own_sees(&self) -> Vec<core::ops::Range<u32>> {
        let seen = self.model.parts.iter().filter(|p| !HEADS.iter().any(|h| p.name.starts_with(h)));
        seen.map(|p| p.from as u32..(p.from + p.count) as u32).fold(Vec::new(), |mut runs: Vec<core::ops::Range<u32>>, r| {
            match runs.last_mut() {
                Some(last) if last.end == r.start => last.end = r.end,
                _ => runs.push(r),
            }
            runs
        })
    }
    /// Where its collar opens at its throat, where it is reckoned: its head left out, one would look down into it.
    #[cfg(test)]
    pub(crate) fn own_throat(&self) -> [f64; 3] {
        let p = &self.walker.as_ref().expect("it stands").pose;
        let b = forms::person::skeleton::bone::NECK;
        let ahead = forms::person::math::turn(p.turns[b], [0.0, 0.0, 0.05]);
        [0, 1, 2].map(|k| p.at[b][k] + ahead[k])
    }
    /// Where each of its corners is now, where it is reckoned, and which of them its own eyes see.
    #[cfg(test)]
    pub(crate) fn own_corners(&self) -> (Vec<[f64; 3]>, Vec<usize>) {
        let at = self.walker.as_ref().map(|w| forms::person::skin::corners_at(&self.model, &w.skin)).unwrap_or_default();
        let of = |i: usize| match &self.model.triangles {
            Triangles::Short(t) => usize::from(t[i]),
            Triangles::Wide(t) => t[i] as usize,
        };
        let mut seen: Vec<usize> = self.own_sees().into_iter().flatten().map(|i| of(i as usize)).collect();
        seen.sort_unstable();
        seen.dedup();
        (at, seen)
    }
    /// What his hands are at now, if they are; how far into it he is, 0 to 1.
    #[cfg(test)]
    pub(crate) fn does(&self) -> Option<&'static sim::person::over::gestures::Gesture> {
        self.walker.as_ref()?.gesture.filter(|g| g.1 > 0.0).map(|g| &sim::person::over::gestures::GESTURES[g.0])
    }
    #[cfg(test)]
    pub(crate) fn hands_in(&self) -> f64 {
        self.walker.as_ref().and_then(|w| w.gesture).map_or(0.0, |(k, t)| sim::person::over::gestures::into_gesture(&sim::person::over::gestures::GESTURES[k], t.max(0.0)))
    }
    /// How high its eyes are over its feet as it stands, m.
    pub fn eyes(&self) -> f64 {
        self.eyes
    }
    /// How tall it is, its boots and its cap on, m.
    pub(crate) fn tall(&self) -> f64 {
        self.model.tall
    }
    /// How large it is, in the average man's size.
    pub fn size(&self) -> f64 {
        self.model.size
    }
    /// In the place of another (`was`), who moved as `m`: standing there from now on, held as they were.
    pub(crate) fn takes_over(&mut self, was: &Personed, m: Option<&Mover>) {
        self.held = was.held;
        if let (Some(_), Some(m)) = (&was.walker, m) {
            let level = |_: f64, _: f64| m.y;
            self.walker = Some(walker_at(m, &Ground { earth: &level, solids: &[], blocks: &[] }, &self.model, made_of(self.who).manner, SEED));
        }
    }
    /// The same one, standing nowhere yet.
    pub fn anew(mut self) -> Personed {
        (self.walker, self.was, self.held) = (None, None, None);
        (self.stood, self.left) = ([None; 2], [None; 2]);
        self
    }
    /// The rules' mover with what his legs do (today's `driven`).
    pub fn drive(&self, m: &Mover) -> Mover {
        self.walker.as_ref().map_or(*m, |w| driven(m, w, &self.model))
    }
    /// His body `dt` s on, after the mover the rules moved.
    pub fn walk(&mut self, m: &Mover, ground: &Ground, dt: f64) {
        let (who, manner) = (Who { model: &self.model, motion: self.motion.as_ref(), jogs: sim::person::recorded::JOGS, own_eyes: self.own_eyes }, made_of(self.who).manner);
        let w = match self.walker.take() {
            Some(w) => walked(w, m, ground, dt, &who),
            None => match self.was.take() {
                Some(was) => walker_again(was, m, ground, &self.model, manner, SEED),
                None => walker_at(m, ground, &self.model, manner, SEED),
            },
        };
        self.walker = Some(w);
        self.treads(ground);
    }
    /// A point of his head where it is now (in the average man standing straight: `sim::bob::EYES`); the same where he is reckoned.
    pub fn head(&self, p: [f64; 3]) -> Option<[f64; 3]> {
        self.own_head(p).map(|p| self.held.map_or(p, |h| h.at(p)))
    }
    pub fn own_head(&self, p: [f64; 3]) -> Option<[f64; 3]> {
        self.walker.as_ref().map(|w| sim::person::body::point_of(w, &self.model, forms::person::skeleton::bone::HEAD, p))
    }
    /// Reckoned from another place, so much further on: nothing of him moves.
    pub(crate) fn shifted(&mut self, by: [f64; 3]) {
        if let Some(w) = &mut self.walker {
            sim::person::body::shifted(w, by);
        }
    }
    /// A point of his upper chest where it is now (in the average man standing straight: his flashlight's, `sim::torch::ON_BODY`).
    pub fn chest(&self, p: [f64; 3]) -> Option<[f64; 3]> {
        let at = self.walker.as_ref().map(|w| sim::person::body::point_of(w, &self.model, forms::person::skeleton::bone::UPPER_CHEST, p))?;
        Some(self.held.map_or(at, |h| h.at(at)))
    }
    /// His outline as he stands now, in the plane of a gate's water (its own frame: to its side, over its ground, m): his limbs, each a line and how thick.
    pub fn outline(&self) -> Option<crate::crossing::Limbs> {
        let (mut limbs, mut thick) = ([[0.0; 4]; draw::through::LIMBS], [0.0; draw::through::LIMBS]);
        for (k, (a, b, r)) in self.limbs()?.into_iter().enumerate() {
            limbs[k] = [a[0], a[1], b[0], b[1]].map(|v| v as f32);
            thick[k] = r as f32;
        }
        Some((limbs, thick))
    }
    /// Where the water's plane cuts him now (`stirring.rs`), in the same frame; his clothes and what he bears a little over his limbs.
    pub fn cut(&self) -> crate::stirring::Cuts {
        self.limbs().map_or([None; draw::through::LIMBS], |all| all.map(|(a, b, r)| crate::stirring::cut(a, b, 1.3 * r)))
    }
    /// His limbs, each from where to where and how thick, m.
    fn limbs(&self) -> Option<[([f64; 3], [f64; 3], f64); draw::through::LIMBS]> {
        use forms::person::skeleton::{Sided as S, bone, reference, sided};
        let w = self.walker.as_ref()?;
        let at = |b: usize| w.pose.at[b];
        let [hx, hy, hz] = reference(bone::HEAD);
        let crown = sim::person::body::point_of(w, &self.model, bone::HEAD, [hx, hy + 0.11, hz]);
        let of = |s: S, side: usize| at(sided(s, side));
        let trunk = [(at(bone::HIPS), at(bone::NECK), 0.135), (at(bone::HEAD), crown, 0.095), (of(S::UpperArm, 0), of(S::UpperArm, 1), 0.08), (of(S::UpperLeg, 0), of(S::UpperLeg, 1), 0.10)];
        let sides = [0, 1].into_iter().flat_map(|k| {
            [(S::UpperArm, S::LowerArm, 0.055), (S::LowerArm, S::Hand, 0.045), (S::Hand, S::Fingertips, 0.04), (S::UpperLeg, S::LowerLeg, 0.085), (S::LowerLeg, S::Foot, 0.06), (S::Foot, S::Toes, 0.05)].map(|(a, b, r)| (of(a, k), of(b, k), r))
        });
        let mut all = trunk.into_iter().chain(sides);
        Some(std::array::from_fn(|_| all.next().map_or(([0.0; 3], [0.0; 3], 0.0), |(a, b, r)| (a, b, r * self.model.size))))
    }
    /// What he did as he last moved, where he is reckoned.
    pub fn did(&self) -> &[Did] {
        self.walker.as_ref().map_or(&[], |w| &w.did[..])
    }
    /// How high the sole under each foot's toes is over what lies there (`stood`), m, his left first; none: that foot is in the air.
    pub fn soles(&self, stood: &dyn Fn(f64, f64) -> f64) -> [Option<f64>; 2] {
        use forms::person::skeleton::{Sided, reference, sided};
        [0, 1].map(|side| {
            let (w, toes) = (self.walker.as_ref().filter(|w| w.feet[side].planted)?, sided(Sided::Toes, side));
            let [x, y, z] = w.pose.at[toes];
            Some(y - reference(toes)[1] * self.model.size - stood(x, z))
        })
    }
    /// Where a planted foot's ball is drawn, x and z where he is reckoned (none: it is in the air); how far that is ahead of its sole's middle, m.
    #[cfg(test)]
    pub fn ball(&self, side: usize) -> Option<[f64; 2]> {
        use forms::person::skeleton::{Sided, sided};
        let [x, _, z] = self.walker.as_ref().filter(|w| w.feet[side].planted)?.pose.at[sided(Sided::Toes, side)];
        Some([x, z])
    }
    #[cfg(test)]
    pub fn ball_ahead(&self) -> f64 {
        use sim::person::feet::BODY;
        (BODY.ball - 0.5 * (BODY.toe - BODY.heel)) * self.model.size
    }
    /// Where a foot that left the ground this very beat had stood, where he is reckoned: the middle of its sole, its ground's height; which way it pointed
    /// (radians). None: it still stands, or was in the air already.
    pub fn left(&self, side: usize) -> Option<([f64; 3], f64)> {
        self.left[side].map(|t| (t.at, t.heading))
    }
    /// Each foot on the ground: where its boot is as it lies flattest there, as drawn (its heel comes down before it and is up again after).
    fn treads(&mut self, ground: &Ground) {
        use forms::person::skeleton::{Sided, reference, sided};
        use sim::person::feet::BODY;
        let Some(w) = &self.walker else { return };
        for side in 0..2 {
            let (f, stood) = (&w.feet[side], self.stood[side].take());
            // (Put elsewhere meanwhile, or told on another chart: no print of a foot that is not near him.)
            let near = |t: &Tread| (t.at[0] - w.pose.at[0][0]).hypot(t.at[2] - w.pose.at[0][2]) < BY_HIM;
            if !f.planted {
                self.left[side] = stood.filter(near);
                continue;
            }
            self.left[side] = None;
            let [ankle, ball] = [Sided::Foot, Sided::Toes].map(|s| w.pose.at[sided(s, side)]);
            // (How far its heel is up, or its toes, over the ground as it slopes there: nothing where it lies on it.)
            let over = |at: [f64; 3], s: Sided| at[1] - (ground.earth)(at[0], at[2]) - reference(sided(s, side))[1] * self.model.size;
            let tilt = (over(ankle, Sided::Foot) - over(ball, Sided::Toes)).abs();
            // (How far on its middle is, of the way from its ankle to its ball.)
            let on = 0.5 * (BODY.toe - BODY.heel) / BODY.ball;
            let [x, z] = [0, 2].map(|k| ankle[k] + on * (ball[k] - ankle[k]));
            let now = Tread { at: [x, f.on.y * self.model.size, z], heading: f.at.heading, tilt };
            // (The last of the beats it lies as flat as it will: it slides a little as it comes down.)
            self.stood[side] = Some(match stood.filter(near) {
                Some(t) if tilt > t.tilt + FLAT => t,
                Some(t) => Tread { tilt: t.tilt.min(tilt), ..now },
                None => now,
            });
        }
    }
    /// How high the ground is that each of his feet was put on, his left first (his steps are kept in the average man's metres).
    pub fn footing(&self) -> Option<[f64; 2]> {
        self.walker.as_ref().map(|w| w.feet.map(|f| f.on.y * self.model.size))
    }
    /// How he stands now, for sitting down from it.
    pub fn standing(&self, at: forms::person::pose::Spot) -> Option<sim::seated::Stood> {
        self.walker.as_ref().map(|w| sim::seated::Stood::of(w, at))
    }
    /// Him set down so far (0 to 1) into a seat from how he stood: his body there.
    pub fn sat(&mut self, from: &sim::seated::Stood, seat: &sim::seated::Seat, t: f64) {
        if let Some(w) = self.walker.take() {
            self.walker = Some(sim::seated::seated(w, &self.model, from, seat, t));
        }
    }
    /// Stood elsewhere: his body made anew there (in what it was, so that it asks for no memory).
    pub fn stood(&mut self) {
        if let Some(w) = self.walker.take() {
            self.was = Some(w);
        }
    }
    /// This frame: his bones' places told to the scene (none: he is not here); reckoned from the eye on the chart; `aboard`: he goes with a ship (told, the smoothing over
    /// frames looks for him where that was) and stands in its light; `shows`: how the view shows him.
    pub fn beat(&mut self, card: &Card, scene: &mut Scene, eye: [f64; 3], (here, aboard): (bool, Option<sim::craft::Craft>), shows: draw::person::Shows) -> Result<(), String> {
        let Some(w) = self.walker.as_ref().filter(|_| here) else {
            scene.person_told(&card.queue, None, shows);
            return Ok(());
        };
        if !scene.person_is(self.whose) {
            let triangles: Vec<u16> = match &self.model.triangles {
                Triangles::Short(t) => t.clone(),
                Triangles::Wide(t) => t.iter().map(|i| *i as u16).collect(),
            };
            if let Some(p) = &self.picture {
                scene.person_wears((&card.device, &card.queue), self.wears, p.side, &p.dots);
            }
            scene.person_put(&card.device, self.whose, &self.model.corners, (&triangles, self.own_sees()))?;
        }
        self.held.unwrap_or(Held::NONE).skin(&w.skin, eye, &mut self.skin);
        draw::person::put(&mut self.told, "u_bones", &self.skin);
        draw::person::put(&mut self.told, "u_from", &self.dark);
        // (Each frame, as the rest: the same one made anew finds the scene has him already.)
        draw::person::put(&mut self.told, "u_dots", &[self.picture.as_ref().map_or(1.0, |p| p.each)]);
        // (Whose light he stands in, as `pass_person` reads it: the world's, the jumper's cabin's, the Tel'tak's rooms'.)
        let lit = match aboard {
            None => 1.0,
            Some(sim::craft::Craft::Jumper) => 2.0,
            Some(sim::craft::Craft::Teltak) => 3.0,
        };
        draw::person::put(&mut self.told, "u_there", &[lit]);
        scene.person_told(&card.queue, Some((&self.told, eye)), shows);
        Ok(())
    }
}

impl Flown {
    /// The person one plays, this frame: where he is, how he is shown and how dark it is there told to the scene.
    pub(crate) fn person_beat(&mut self, (card, scene): (&Card, &mut Scene), s: f64) -> Result<(), String> {
        let (sits, posed) = (self.boarding.as_ref().is_some_and(|b| b.sitting.is_some()), crate::posed::man_posed(self.posed, self.walking.person.as_mut(), s));
        let (eye, here, aboard, behind) = (self.eye_there(), (self.walks || sits || posed) && !self.trip.going(), self.aboard_what().map(|s| s.craft), posed || (self.walking.behind() && !self.seated) || self.chased.is_some());
        let shows = self.walking.shown_to(&self.sight, eye, (behind, !(self.seated || sits || posed || self.chased.is_some()), posed, self.out_of_sight()));
        let dark = self.walking.feet().filter(|_| aboard.is_none()).and_then(|[x, y, z]| self.cave_lit([x, y + 1.0, z])).map_or([0.0; 2], |l| l.map(|v| 1.0 - v as f32));
        if let Some(p) = &mut self.walking.person {
            p.dark = dark;
            p.beat(card, scene, eye, (here, aboard), shows)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whoever one plays, standing at ease: their eyes are as high over their feet as `Made` says, so the view on foot is from their own head.
    #[test]
    fn her_eyes_are_where_her_head_is() {
        for who in [Figure::Man, Figure::Woman] {
            let mut p = Personed::new(who).expect("the person");
            let (m, level) = (Mover::standing([0.0; 3], 0.0), |_: f64, _: f64| 0.0);
            for _ in 0..90 {
                p.walk(&m, &Ground { earth: &level, solids: &[], blocks: &[] }, 1.0 / 60.0);
            }
            let eyes = p.own_head(sim::bob::EYES).expect("a head")[1];
            println!("{who:?}: {:.2} m tall, legs {:.3} of the average man's, eyes at {eyes:.3} m, told {:.3}", p.model.tall, p.size(), p.eyes());
            assert!((eyes - p.eyes()).abs() < 0.03, "{who:?}: {eyes}");
        }
    }

    /// Another asked for while one plays: they come once read, stand where the other stood, their eyes as high as theirs are; asked for again, nobody new.
    #[test]
    fn another_person_comes_where_the_first_stood() {
        let mut w = crate::walking::Walking::default();
        w.stands_at([3.0, 2.0, -4.0], 0.7);
        let level = |_: f64, _: f64| 2.0;
        let (m, ground) = (Mover::standing([3.0, 2.0, -4.0], 0.7), Ground { earth: &level, solids: &[], blocks: &[] });
        w.person.as_mut().expect("him").walk(&m, &ground, 1.0 / 60.0);
        w.plays(Figure::Man);
        assert!(w.comes().is_none(), "him already");
        w.plays(Figure::Woman);
        let from = std::time::Instant::now();
        let higher = loop {
            if let Some(h) = w.comes() {
                break h;
            }
            assert!(from.elapsed().as_secs() < 30, "read by now");
            std::thread::sleep(std::time::Duration::from_millis(5));
        };
        let her = w.person.as_ref().expect("her");
        let head = her.own_head(sim::bob::EYES).expect("she stands there");
        assert!(her.who == Figure::Woman && (higher - (HER.eyes - HIM.eyes)).abs() < 1e-12 && w.eyes() == HER.eyes);
        assert!((head[0] - 3.0).hypot(head[2] + 4.0) < 0.3 && (head[1] - 2.0 - HER.eyes).abs() < 0.05, "{head:?}");
        assert!(w.comes().is_none());
    }
}
