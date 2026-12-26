//! The person one plays (`forms::person`, `sim::person`): today's figure read from the game's own files, his body walked after the rules' mover
//! each beat (and the rules' mover driven by his legs, as today's), and each frame his bones' places told to the scene, which draws him where
//! the view sees him (not through his own eyes) and casts his shadow.
use draw::bound::made;
use draw::scene::Scene;
use forms::person::model::{Model, Triangles, read_model};
use sim::aboard::within::Held;
use sim::foot::{Ground, Mover};
use sim::person::body::{Did, Walker, Who, driven, walked, walker_again, walker_at};
use sim::person::motion::{Motion, motion_of};

use crate::card::Card;

/// Today's man: his model and his recorded motion (`web/src/assets/characters`, packed); Play in 3D's seed for him.
const MODEL: &[u8] = include_bytes!("../../../web/src/assets/characters/man.pack");
const MOTION: &[u8] = include_bytes!("../../../web/src/assets/characters/motion-man.pack");
const SEED: u32 = 1;

pub struct Personed {
    model: Model,
    motion: Option<Motion>,
    walker: Option<Walker>,
    /// His body before he stood elsewhere: the next one is made in it.
    was: Option<Walker>,
    told: Box<made::Person>,
    /// From where he is reckoned to the chart (`sim::aboard::within`: he is aboard); none: he is on it. His joints there, in the room they had.
    pub(crate) held: Option<Held>,
    skin: Vec<f32>,
}
impl Personed {
    /// How many triangles his model is.
    pub fn triangles(&self) -> usize {
        match &self.model.triangles {
            Triangles::Short(t) => t.len() / 3,
            Triangles::Wide(t) => t.len() / 3,
        }
    }
    pub fn new() -> Result<Personed, String> {
        let model = read_model(MODEL)?;
        let motion = forms::person::pack::unpacked(MOTION).and_then(|m| motion_of(&m));
        Ok(Personed { model, motion, walker: None, was: None, told: Box::new(base::bytemuck::Zeroable::zeroed()), held: None, skin: Vec::new() })
    }
    /// The same man, standing nowhere yet.
    pub fn anew(mut self) -> Personed {
        (self.walker, self.was, self.held) = (None, None, None);
        self
    }
    /// The rules' mover with what his legs do (today's `driven`).
    pub fn drive(&self, m: &Mover) -> Mover {
        self.walker.as_ref().map_or(*m, |w| driven(m, w, &self.model))
    }
    /// His body `dt` s on, after the mover the rules moved.
    pub fn walk(&mut self, m: &Mover, ground: &Ground, dt: f64) {
        let who = Who { model: &self.model, motion: self.motion.as_ref(), jogs: sim::person::recorded::JOGS };
        let w = match self.walker.take() {
            Some(w) => walked(w, m, ground, dt, &who),
            None => match self.was.take() {
                Some(was) => walker_again(was, m, ground, &self.model, sim::person::holds::MAN, SEED),
                None => walker_at(m, ground, &self.model, sim::person::holds::MAN, SEED),
            },
        };
        self.walker = Some(w);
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
    /// The middle of a planted foot's sole, x and z where he is reckoned, as its hold has it; none: it is in the air.
    #[cfg(test)]
    pub fn planted(&self, side: usize) -> Option<[f64; 2]> {
        use sim::person::feet::BODY;
        let f = self.walker.as_ref().map(|w| &w.feet[side]).filter(|f| f.planted)?;
        let ahead = 0.5 * (BODY.toe - BODY.heel);
        Some([f.on.x + ahead * f.at.heading.sin(), f.on.z + ahead * f.at.heading.cos()].map(|v| v * self.model.size))
    }
    /// Where a foot that has just left the ground stood, where he is reckoned: the middle of its sole (its place is its ankle's), its ground's height; which way
    /// it pointed (radians). None: it stands.
    pub fn left(&self, side: usize) -> Option<([f64; 3], f64)> {
        use sim::person::feet::BODY;
        let foot = &self.walker.as_ref()?.feet[side];
        let from = foot.from.as_ref().filter(|_| !foot.planted)?;
        let (on, ahead) = (&from.ground, 0.5 * (BODY.toe - BODY.heel));
        let at = [on.x + ahead * from.heading.sin(), on.y, on.z + ahead * from.heading.cos()];
        Some((at.map(|v| v * self.model.size), from.heading))
    }
    /// How high the ground is that each of his feet was put on, his left first.
    pub fn footing(&self) -> Option<[f64; 2]> {
        self.walker.as_ref().map(|w| w.feet.map(|f| f.on.y))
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
    /// This frame: his bones' places told to the scene (none: he is not here); reckoned from the eye on the chart; `aboard`: he goes with the jumper (told, the smoothing over
    /// frames looks for him where that was); `seen`: whether the view sees him.
    pub fn beat(&mut self, card: &Card, scene: &mut Scene, eye: [f64; 3], (here, aboard): (bool, bool), seen: bool) -> Result<(), String> {
        let Some(w) = self.walker.as_ref().filter(|_| here) else {
            scene.person_told(&card.queue, None, false);
            return Ok(());
        };
        if !scene.person_has() {
            let triangles: Vec<u16> = match &self.model.triangles {
                Triangles::Short(t) => t.clone(),
                Triangles::Wide(t) => t.iter().map(|i| *i as u16).collect(),
            };
            scene.person_put(&card.device, &self.model.corners, &triangles)?;
        }
        self.held.unwrap_or(Held::NONE).skin(&w.skin, eye, &mut self.skin);
        draw::person::put(&mut self.told, "u_bones", &self.skin);
        draw::person::put(&mut self.told, "u_from", &[0.0, 0.0]);
        draw::person::put(&mut self.told, "u_there", &[if aboard { 2.0 } else { 1.0 }]);
        scene.person_told(&card.queue, Some((&self.told, eye)), seen);
        Ok(())
    }
}
