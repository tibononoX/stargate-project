//! His flashlight and the jumper's headlight, a frame (`sim::torch`, today's `CameraTrial.tsx` `torchLit`, `headOn`): on or off, where the lamp
//! is and which way its beam goes, told to every program of the scene (the block `Torch_`, `Scene::torch_light`) and to the eye's meter
//! (`Light::carried`). The headlight's in its stead while it is lit: one lamp at a time, as today's.
use forms::jumper::told::{Parked, out_of_ship};
use sim::aboard::lamps::HEADLAMP;
use sim::kit::{Kit, Thing};
use sim::ship::{STANDS, matrix_of};
use sim::torch::{AIM, BRIGHTER, BeamMeter, Lit, NEAR, TORCH, as_sun, beam_of, eased_beam, head_lands, in_its_beam, meets, nearer, numbers, settled, torch_pool};

/// What he carries at the start, his flashlight on or off.
pub fn in_hand(on: bool) -> Kit {
    let mut kit = Kit::default();
    kit.put(Thing::Flashlight, on);
    kit
}
/// His flashlight's beam as it eases (on or off: `Flown::kit`; its key: the player's fifth own, T); the jumper's headlight switched on (lit while its power
/// is, its engine on or off: its lights key at its controls, T), its pool as the eye's meter reads it, ray by ray.
#[derive(Default)]
pub struct Torch {
    pub head: bool,
    beam: Option<[f64; 3]>,
    meter: BeamMeter,
    /// How bright the one lit is where it lands, lux, as the eye has settled to it.
    lands: Option<f64>,
    told: [f32; 20],
}
impl Torch {
    /// The block's numbers as the last frame told them (`sim::torch::numbers`): all nought, none lit.
    pub fn told(&self) -> &[f32; 20] {
        &self.told
    }
}

impl crate::flown::Flown {
    /// Whether a ship's headlight is lit: it is the one at hand's, switched on, its power on.
    pub fn head_lit(&self, craft: sim::craft::Craft) -> bool {
        let own = self.ship.as_ref().is_some_and(|p| p.flying.ship.craft == craft);
        self.posed.and_then(|p| p.ship).map_or(self.torch.head, |l| l.head > 0.0) && own && (self.power.on || self.posed.is_some())
    }
    /// The lamp this frame, `dt` s after the last, from the eye where the frame is drawn from: the block told, the eye's meter told its pool.
    pub(crate) fn torch_beat(&mut self, scene: &mut draw::scene::Scene, queue: &draw::writes::Queue, dt: f64) {
        let (chart, r) = (self.over.under.chart, self.over.radius());
        let [ex, ez] = chart.flat(self.at.up, r);
        let eye = [ex, self.at.y, ez];
        let head = self.ship.as_ref().filter(|s| self.head_lit(s.flying.ship.craft)).map(|s| {
            let b = &s.flying.ship;
            let parked = Parked { at: sim::views::foot_of(b), turn: matrix_of(b.q) };
            let [[x, y, z], way] = (b.craft.spec().headlight)();
            Lit { at: out_of_ship(&parked, [x, y + STANDS, z]), to: out_of_ship(&Parked { at: [0.0; 3], ..parked }, way), seen: 1.0, lamp: HEADLAMP }
        });
        let his = (self.kit.on(Thing::Flashlight) && head.is_none()).then(|| {
            // (On his vest where he is; flying free, at the eye, its beam where it looks.)
            let body = (self.walks || self.seated).then(|| self.walking.person.as_ref().and_then(|p| p.chest(Thing::Flashlight.worn()))).flatten();
            let at = body.unwrap_or(eye);
            let eyes = body.is_none() || self.seated || !self.walking.behind();
            let to = beam_of(at, (eye, self.at.yaw, self.at.pitch), self.walking.facing().unwrap_or(0.0), eyes);
            let to = eased_beam(self.torch.beam, to, dt);
            self.torch.beam = Some(to);
            Lit { at, to, seen: 1.0, lamp: TORCH }
        });
        if his.is_none() {
            self.torch.beam = None;
        }
        // (Its pool on the land before the eye: the headlight's read ray by ray where its beam meets the land, his where it meets the view's middle.)
        let caved = his.as_ref().is_some_and(|h| self.cave_lit(h.at).is_some());
        let (under, squares) = (&mut self.over.under, self.made.squares());
        let mut ground = |x: f64, z: f64| {
            let way = chart.way([x, z], r);
            squares.and_then(|s| under.floor(way, s)).unwrap_or_else(|| under.coarse(way))
        };
        if let Some(h) = &head {
            self.torch.meter.just_lit(&h.lamp, (h.at, h.to), &mut ground);
        }
        let pool = self.torch.meter.pool(head.is_some(), &HEADLAMP, head.map_or(([0.0; 3], [0.0, 0.0, 1.0]), |h| (h.at, h.to)), &mut ground, dt);
        // (Told for an eye used to its light where that lands, `Light::used_to`: his where its middle meets the land, the headlight's by its rays.)
        let lands = match (&head, &his) {
            (Some(h), _) => Some(head_lands(&h.lamp, self.torch.meter.lands())),
            // (In a cave the walls and the floor there: the land is over his head, its light was told for one it falls on at the lamp itself, 8,000 lux, and lit next to nothing: ticket 232.)
            (None, Some(h)) if caved => {
                let ground = std::cell::RefCell::new(&mut ground);
                let met = self.walking.hollows.met(h.at, h.to, AIM, &|x, z| (ground.borrow_mut())(x, z));
                Some(in_its_beam(&h.lamp, met.map_or(AIM, |m| m.0)))
            }
            (None, Some(h)) => Some(in_its_beam(&h.lamp, meets(h.at, h.to, &mut ground))),
            (None, None) => None,
        };
        self.torch.lands = lands.map(|lux| settled(self.torch.lands, lux, dt));
        self.torch.told = match (head.as_ref().or(his.as_ref()), self.torch.lands) {
            (Some(lit), Some(lux)) => {
                let used = self.over.light.used_to(as_sun(&lit.lamp, lux));
                let mut told = numbers(Some(lit), eye, used.open);
                told[BRIGHTER] = used.cd as f32;
                told[NEAR..].copy_from_slice(&nearer(&lit.lamp, lux, used.open / self.over.light.open()[1]));
                told
            }
            _ => numbers(None, eye, 0.0),
        };
        scene.torch_light(queue, &self.torch.told);
        self.over.light.carried = if head.is_some() { pool } else { torch_pool(his.is_some(), &TORCH, AIM) };
    }
}
