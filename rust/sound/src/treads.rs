//! A boot on each ground, live (the web game's `foleySounds.ts`, whose figures these are, but that no step is heard twice): the weight coming down, a dull thud,
//! rubber over a heavy foot; then what is under it giving way as the load comes on: grains sliding (sand), stones turning over (gravel), stems and leaves
//! breaking, snow packing (cold, its grains bond and tear apart: it creaks), water thrown aside. Loose ground is all in the second, hard ground in the first.
use crate::foley::Ground;
use crate::grains::{Each, Shape, Shower, Take};

/// What a boot does: a walk's heel, then its ball; a run's one strike; the toes leaving; a foot turning; a skid; both feet landing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Heel,
    Ball,
    Run,
    Push,
    Scuff,
    Skid,
    Land,
}
pub const ACTS: [Act; 7] = [Act::Heel, Act::Ball, Act::Run, Act::Push, Act::Scuff, Act::Skid, Act::Land];
/// How long the load takes to come on, s; what it shakes loose; its blow, how sharp its edge; dragged or not; how long it is heard, s.
#[derive(Clone, Copy)]
struct Load {
    span: f32,
    weight: f32,
    blow: f32,
    edge: f32,
    drag: bool,
    long: f32,
}
impl Act {
    fn load(self) -> Load {
        let l = |span, weight, blow, edge, drag, long| Load { span, weight, blow, edge, drag, long };
        match self {
            Act::Heel => l(0.1, 1.0, 1.0, 1.0, false, 0.42),
            Act::Ball => l(0.15, 0.9, 0.4, 0.45, false, 0.44),
            Act::Run => l(0.13, 1.5, 1.5, 1.0, false, 0.52),
            Act::Push => l(0.1, 0.5, 0.0, 0.2, true, 0.22),
            Act::Scuff => l(0.34, 0.9, 0.0, 0.2, true, 0.5),
            Act::Skid => l(0.95, 2.2, 0.5, 0.5, true, 1.15),
            Act::Land => l(0.17, 2.3, 2.2, 1.0, false, 0.85),
        }
    }
    /// How loud it is at the same force as a heel coming down, dB.
    pub fn loud(self) -> f32 {
        [0.0, -3.5, 0.0, -9.0, -7.0, -3.0, 1.0][self as usize]
    }
}
/// How loud a walk's step on each is, dB against one on packed soil: moss hardly, gravel and a steel floor the most.
pub fn loud(on: Ground) -> f32 {
    use Ground::*;
    match on {
        Moss | Pale => -7.0,
        Sand => -4.0,
        Ash => -3.0,
        Grass | DampSand => -2.0,
        WetLitter => -1.0,
        Dirt | Snow | Seabed => 0.0,
        Slush | Mud | Stone => 1.0,
        Rock | Wood => 1.5,
        Ice | HardSnow => 2.0,
        Salt => 2.5,
        Litter | Crystal => 3.0,
        Water | Metal => 3.5,
        Gravel => 4.0,
    }
}
/// What brings each to one level (its loudest twentieth of a second, as the ear weighs it), dB, by `ACTS`: measured (`each_ground_and_act_is_as_loud`).
const EVEN: [[f32; ACTS.len()]; crate::foley::GROUNDS.len()] = [
    [-3.3, 0.1, -6.0, -1.3, -3.4, -5.6, -9.4],
    [-2.2, 2.7, -5.7, 3.7, 0.6, -2.9, -9.0],
    [-1.5, 1.3, -4.0, 1.4, -1.6, -3.8, -7.6],
    [-2.1, 6.7, -5.2, 0.5, -3.3, -6.7, -9.2],
    [-7.5, -7.6, -9.6, -7.5, -10.5, -14.0, -11.1],
    [-3.6, -3.2, -5.4, -3.8, -6.6, -10.6, -8.4],
    [-2.4, 7.2, -6.0, 3.8, 0.7, -2.4, -9.8],
    [-5.5, -3.9, -8.2, -4.3, -8.6, -11.6, -10.8],
    [-8.0, -7.5, -10.7, -3.4, -5.9, -10.4, -12.2],
    [-7.0, 3.3, -10.5, 5.3, 2.0, -1.0, -13.6],
    [-2.9, 6.2, -6.4, 5.7, 1.6, -0.5, -10.0],
    [-0.7, 1.6, -3.6, 0.5, 1.4, 0.9, -7.7],
    [1.8, 6.8, -1.3, 7.3, 4.1, 0.5, -6.0],
    [-0.4, -0.4, -2.5, 0.4, -3.0, -6.8, -6.3],
    [-1.7, 1.4, -4.2, 5.5, -0.3, -3.1, -8.8],
    [-2.5, 4.6, -6.0, 2.7, -0.2, -3.3, -9.9],
    [-2.5, 1.1, -5.9, 1.1, -3.1, -6.4, -9.3],
    [-2.7, -0.1, -5.7, 1.9, -3.5, -6.9, -8.9],
    [-2.8, -3.3, -5.0, -1.2, -4.9, -8.2, -7.5],
    [-4.4, -3.9, -6.4, -3.6, -7.7, -11.9, -8.7],
    [-2.6, 6.1, -6.0, 5.1, 1.0, -1.9, -9.7],
    [-0.4, 2.8, -3.4, 3.4, 2.7, 2.6, -7.4],
    [1.8, 8.4, -1.5, 9.3, 6.0, 2.5, -6.2],
];

/// Notes, how many cycles each lasts, its share.
type Modes = &'static [(f32, f32, f32)];
/// A steel plate's; a wooden floor's.
const PLATE: Modes = &[(214.0, 10.7, 0.8), (467.0, 30.0, 1.0), (905.0, 59.0, 0.7), (1480.0, 81.0, 0.45), (2290.0, 103.0, 0.3), (3650.0, 109.0, 0.16)];
const PLANKS: Modes = &[(128.0, 3.0, 1.0), (243.0, 3.5, 0.8), (415.0, 4.0, 0.5), (730.0, 5.0, 0.25)];

struct Foot<'a> {
    t: &'a mut Take,
    act: Act,
    at: f32,
    l: Load,
}
impl Foot<'_> {
    fn shape(&self) -> Shape {
        if self.act == Act::Skid {
            Shape::Skid
        } else if self.l.drag {
            Shape::Drag
        } else {
            Shape::Load
        }
    }
    /// The blow: the boot's mass stopped by what gives little or much (Hz, how many cycles).
    fn thud(&mut self, hz: f32, level: f32, cycles: f32) {
        if self.l.blow == 0.0 {
            return;
        }
        let struck = hz * self.t.between(0.88, 1.13) * if self.l.blow > 2.0 { 0.8 } else { 1.0 };
        let (level, twice) = (0.5 * level * self.l.blow * self.t.between(0.85, 1.1), self.t.between(1.8, 2.2));
        self.t.knock(self.at, level, &[(struck, cycles, 1.0), (struck * twice, 0.8 * cycles, 0.4)]);
        // (Flesh, sock and rubber: no edge to it, a short soft breath of noise.)
        self.t.burst(self.at, 0.9 * level, 0.009, [40.0, 4.5 * hz], 0.003);
        // (The sole giving, and the ground under it: from some 200 to 700 Hz, where real boots were measured the loudest and this one had a hole.)
        let gives = 0.017 * self.t.between(0.8, 1.25);
        self.t.burst(self.at + 0.001, 5.5 * level, gives, [1.8 * hz, 7.0 * hz], 0.004);
    }
    /// What was moved comes to rest: a real step is a tenth of a second and more in dying, never cut off with its blow.
    fn settles(&mut self, g: Ground) {
        use Ground::*;
        let (level, edges, rough) = match g {
            Sand | Ash => (0.34, [900.0, 4800.0], 0.35),
            DampSand | Dirt => (0.3, [320.0, 2200.0], 0.7),
            Snow | HardSnow => (0.42, [260.0, 1900.0], 0.8),
            Mud | Slush => (0.32, [350.0, 3200.0], 1.0),
            Moss => (0.2, [180.0, 1100.0], 0.4),
            Grass | Litter | WetLitter => (0.28, [500.0, 6000.0], 0.8),
            Gravel | Salt | Crystal => (0.26, [900.0, 4500.0], 1.0),
            Rock | Stone | Ice | Metal | Wood => (0.16, [300.0, 2000.0], 0.8),
            // (What is under the water, and behind a gate's, has its own; a splash its spray.)
            Water | Seabed | Pale => return,
        };
        let (from, long) = (self.at + 0.35 * self.l.span, self.t.between(0.24, 0.34));
        let level = level * self.l.weight.sqrt() * self.t.between(0.6, 1.3);
        let grain = self.t.between(35.0, 90.0);
        self.t.rub((from, long), 1.41 * level, edges, Shape::Falls(1.9), (rough, grain));
        // (And a few last grains, stones or stems of it, late and faint.)
        let each = match g {
            Gravel | Salt => Each::Stone([1100.0, 4200.0]),
            Crystal => Each::Chip([2600.0, 7000.0]),
            Grass | Litter | WetLitter | Rock | Stone | Sand | Dirt | Ash => Each::Burst([0.0005, 0.002], 700.0, [2600.0, 6500.0], 0.0003),
            _ => return,
        };
        let n = self.t.between(2.0, 7.0);
        self.t.shower(Shower { each, n, level: 0.45, from: self.at + self.l.span, over: 0.2, early: 1.3, shape: Shape::Falls(1.2), steady: false });
    }
    /// What breaks or turns over as the load comes on: `n` at full weight.
    fn grains(&mut self, n: f32, level: f32, each: Each) {
        let n = n * self.l.weight * self.t.between(0.8, 1.2);
        let early = if self.l.drag { 1.0 } else { 1.5 };
        self.t.shower(Shower { each, n, level, from: self.at, over: self.l.span, early, shape: self.shape(), steady: false });
    }
    /// Too many grains to tell apart: a rub of them, between two edges; `longer` than the load.
    fn hush(&mut self, level: f32, edges: [f32; 2], how: (f32, f32), longer: f32) {
        let level = level * self.l.weight.sqrt() * self.t.between(0.85, 1.15);
        let long = self.l.span * if self.l.drag { 1.05 } else { 1.1 * longer } * self.t.between(0.87, 1.13);
        let edges = [edges[0] * self.t.between(0.9, 1.1), edges[1] * self.t.between(0.88, 1.1)];
        // (Two of the web's, one to each side: here as loud from one place.)
        self.t.rub((self.at, long), 1.41 * level, edges, self.shape(), how);
    }
    /// Rubber on something hard: its dull tock, at the ground's own pitches; the sole following the heel down, a few softer touches.
    fn tock(&mut self, level: f32, hz: f32, cycles: f32, high: f32) {
        let a = level * self.l.blow * self.l.edge;
        if a == 0.0 {
            return;
        }
        self.t.burst(self.at, 2.0 * a, 0.0034, [350.0, high], 0.0005);
        let (struck, second, third) = (hz * self.t.between(0.9, 1.1), self.t.between(1.7, 1.95), self.t.between(2.6, 3.1));
        self.t.knock(self.at, 0.8 * a, &[(struck, 1.5 * cycles, 1.0), (struck * second, 1.3 * cycles, 0.5), (struck * third, 1.1 * cycles, 0.22)]);
        let touch = Each::Burst([0.0035, 0.0045], 250.0, [0.6 * high, 0.65 * high], 0.0015);
        self.t.shower(Shower { each: touch, n: 4.0, level: 0.5 * a, from: self.at + 0.012, over: 0.06, early: 1.0, shape: Shape::Falls(1.0), steady: true });
        self.t.rub((self.at + 0.006, 0.075), 0.32 * a, [400.0, 0.7 * high], Shape::Falls(1.2), (0.7, 170.0));
    }
    /// Grit under the sole.
    fn grit(&mut self, n: f32, level: f32, [low, high]: [f32; 2]) {
        self.grains(n, 3.0 * level, Each::Burst([0.0003, 0.0012], low, [0.6 * high, high], 0.0002));
    }
    /// Dry grass and leaves, stems, crusts: one thing snapping or tearing after another.
    fn snaps(&mut self, n: f32, level: f32, low: f32, high: [f32; 2], tau: [f32; 2]) {
        self.grains(n, 3.4 * level, Each::Burst(tau, low, high, 0.0002));
    }
    /// It rings: its notes, each strike somewhere else along it.
    fn ring(&mut self, level: f32, modes: Modes) {
        let a = level * (self.l.blow * (0.35 + 0.65 * self.l.edge)).max(0.12);
        for (hz, cycles, share) in modes {
            let (k, on, lasts) = (self.t.between(0.93, 1.08), self.t.between(0.25, 1.0), self.t.between(0.5, 1.1));
            self.t.knock(self.at, 1.1 * a * share * on, &[(hz * k, cycles * lasts, 1.0)]);
        }
    }
    /// It sticks and slips: a creak of so many little jerks a second, faster and faster, for a share of the load.
    fn creak(&mut self, late: f32, long: f32, level: f32, a_second: f32, modes: [(f32, f32, f32); 3]) {
        let (from, over) = (self.at + late * self.l.span, long * self.l.span);
        self.t.shower(Shower { each: Each::Jerk(modes), n: a_second * over, level, from, over, early: 0.8, shape: Shape::Hill, steady: true });
    }
    fn on(&mut self, g: Ground) {
        use Ground::*;
        match g {
            Sand | DampSand | Dirt | Ash | Mud | Snow | HardSnow | Slush | Moss | Seabed | Pale => self.on_soft(g),
            Grass | Litter | WetLitter | Gravel | Salt | Crystal | Water => self.on_loose(g),
            Rock | Stone | Ice | Metal | Wood => self.on_hard(g),
        }
        if !self.l.drag {
            self.settles(g);
        }
    }
    fn on_soft(&mut self, g: Ground) {
        let l = self.l;
        match g {
            // Dry sand: hardly a blow, the grains sliding out from under the boot.
            Ground::Sand => {
                self.thud(72.0, 0.8, 0.9);
                self.hush(1.5, [1900.0, 7000.0], (0.3, 300.0), 1.9);
                self.hush(0.7, [350.0, 1200.0], (0.3, 120.0), 1.3);
                self.grit(20.0, 0.12, [2500.0, 9000.0]);
            }
            // Wet, packed firm: a short dull crunch.
            Ground::DampSand => {
                self.thud(88.0, 1.5, 0.9);
                self.hush(1.1, [450.0, 1700.0], (0.6, 150.0), 1.1);
                self.grit(18.0, 0.2, [1200.0, 5000.0]);
            }
            // Ash and cinders: a puff of powder, light glassy clinkers crushed.
            Ground::Ash => {
                self.thud(66.0, 0.7, 0.7);
                self.hush(1.2, [350.0, 1700.0], (0.25, 90.0), 2.0);
                self.grains(22.0, 0.3, Each::Stone([3000.0, 7500.0]));
            }
            // A flat wet smack, air squeezed out; the boot pulled out with a suck.
            Ground::Mud => {
                self.thud(92.0, 1.5, 0.9);
                if l.blow > 0.0 {
                    self.t.burst(self.at, 1.2 * l.blow * l.edge, 0.012, [250.0, 2200.0], 0.002);
                }
                self.hush(1.1, [320.0, 1900.0], (1.0, 42.0), 1.6);
                self.hush(0.35, [1500.0, 4200.0], (1.0, 60.0), 1.6);
                self.grains(15.0, 0.6, Each::Bubble([0.0016, 0.0045], 0.12, 4.0));
                if matches!(self.act, Act::Push | Act::Scuff) {
                    self.t.rub((self.at, 0.12), 0.9, [330.0, 900.0], Shape::Swing(0.8), (0.8, 70.0));
                    self.t.burst(self.at + 0.115, 0.9, 0.003, [500.0, 3200.0], 0.0008);
                }
            }
            // Near freezing: packed down, a soft deep crump.
            Ground::Snow => {
                self.thud(68.0, 0.9, 0.7);
                self.hush(1.7, [260.0, 1100.0], (0.7, 70.0), 1.9);
                self.hush(0.65, [1200.0, 3600.0], (0.9, 130.0), 1.7);
                self.snaps(26.0, 0.22, 800.0, [2200.0, 5500.0], [0.0006, 0.0022]);
            }
            // In a hard frost: its bonds tearing as it packs, a dry creak climbing under the weight.
            Ground::HardSnow => {
                self.thud(74.0, 0.8, 0.7);
                self.hush(0.5, [450.0, 2400.0], (0.95, 120.0), 1.6);
                self.hush(0.2, [2600.0, 7500.0], (0.9, 200.0), 1.5);
                for _ in 0..2 {
                    let (late, long) = (self.t.between(0.05, 0.45), self.t.between(0.5, 0.95));
                    let (a_second, body, over) = (self.t.scaled([150.0, 300.0]), self.t.scaled([760.0, 1250.0]), self.t.between(2.1, 2.6));
                    self.creak(late, long, 0.5 * l.weight.sqrt(), a_second, [(body, 1.7, 1.0), (body * over, 2.2, 0.6), (body * 4.3, 2.5, 0.25)]);
                }
            }
            Ground::Slush => {
                self.thud(84.0, 1.0, 0.9);
                self.hush(1.2, [350.0, 1800.0], (0.95, 55.0), 1.6);
                self.hush(0.5, [1800.0, 5200.0], (0.9, 80.0), 1.5);
                self.grains(18.0, 0.4, Each::Bubble([0.0007, 0.0022], 0.1, 2.5));
                self.spray(6.0, 0.14, 0.12);
            }
            Ground::Moss => {
                self.thud(70.0, 1.1, 0.7);
                self.hush(0.9, [160.0, 700.0], (0.3, 60.0), 1.7);
                self.hush(0.18, [1200.0, 3600.0], (0.5, 90.0), 1.2);
            }
            // Behind a gate's water: a boot let down on nothing hard, a soft low give, the pale air put aside and closing again.
            Ground::Pale => {
                self.thud(62.0, 1.3, 0.5);
                self.hush(1.0, [140.0, 520.0], (0.2, 40.0), 2.6);
                self.hush(0.14, [900.0, 2400.0], (0.3, 60.0), 3.2);
            }
            // Under the water: a soft thump, the sand heaved up and slowly falling.
            Ground::Seabed => {
                self.thud(62.0, 1.6, 0.8);
                self.t.rub((self.at + 0.01, (2.0 * l.span).min(0.9)), 1.0, [130.0, 900.0], Shape::Hill, (0.5, 45.0));
                self.grains(16.0, 0.6, Each::Burst([0.003, 0.005], 300.0, [900.0, 1200.0], 0.002));
            }
            _ => {
                self.thud(98.0, 1.4, 1.1);
                self.hush(0.8, [280.0, 1300.0], (0.6, 110.0), 1.3);
                self.grains(16.0, 0.72, Each::Burst([0.0008, 0.003], 500.0, [1800.0, 5500.0], 0.0002));
            }
        }
    }
    fn on_loose(&mut self, g: Ground) {
        let l = self.l;
        match g {
            // The blades swishing aside and pressed down, a stem or two giving.
            Ground::Grass => {
                self.thud(82.0, 1.3, 0.9);
                let n = self.t.between(4.0, 8.0) / l.weight;
                self.grains(n, 1.6, Each::Burst([0.012, 0.035], 2400.0, [5000.0, 9500.0], 0.014));
                self.hush(0.45, [350.0, 1300.0], (0.5, 90.0), 1.2);
                self.hush(0.5, [2300.0, 7500.0], (0.55, 210.0), 1.5);
                self.snaps(9.0, 0.28, 1500.0, [4000.0, 9000.0], [0.0004, 0.0018]);
            }
            // Dry leaves: curled edges cracking, whole leaves torn and rustled; what was stirred settling back.
            Ground::Litter => {
                self.thud(84.0, 0.9, 0.9);
                self.snaps(85.0, 0.6, 1000.0, [3500.0, 11_000.0], [0.0003, 0.0026]);
                self.grains(12.0, 1.3, Each::Burst([0.004, 0.015], 1200.0, [4500.0, 9000.0], 0.005));
                if !l.drag {
                    let (n, from) = (self.t.between(4.0, 10.0), self.at + l.span);
                    self.t.shower(Shower {
                        each: Each::Burst([0.0004, 0.0016], 1800.0, [7000.0, 8000.0], 0.0002),
                        n,
                        level: 0.9,
                        from,
                        over: 0.12,
                        early: 1.0,
                        shape: Shape::Falls(1.0),
                        steady: false,
                    });
                }
            }
            Ground::WetLitter => {
                self.thud(88.0, 1.4, 0.9);
                self.hush(1.0, [300.0, 1500.0], (0.8, 60.0), 1.2);
                self.snaps(20.0, 0.35, 400.0, [1500.0, 4200.0], [0.001, 0.005]);
            }
            // Stones turning over and grinding together.
            Ground::Gravel => {
                self.thud(90.0, 1.0, 0.9);
                self.grains(46.0, 0.8, Each::Stone([1400.0, 5200.0]));
                self.grains(8.0, 1.0, Each::Stone([700.0, 1700.0]));
                self.hush(0.45, [900.0, 3200.0], (1.0, 110.0), 1.2);
            }
            // A salt crust: it holds, then breaks in plates, and crumbles.
            Ground::Salt => {
                self.thud(96.0, 1.0, 0.9);
                self.tock(0.35, 760.0, 1.2, 5000.0);
                self.grains(2.0, 3.0, Each::Stone([900.0, 2100.0]));
                self.snaps(55.0, 0.42, 2200.0, [5500.0, 12_000.0], [0.0003, 0.0013]);
                self.hush(0.2, [2000.0, 6500.0], (1.0, 160.0), 1.3);
            }
            // Glass hard, its chips ringing as they break and scatter.
            Ground::Crystal => {
                self.thud(128.0, 0.85, 1.4);
                self.tock(0.6, 1150.0, 2.2, 6000.0);
                self.grains(26.0, 0.5, Each::Chip([2600.0, 9000.0]));
                self.hush(if l.drag { 0.3 } else { 0.12 }, [2500.0, 9000.0], (0.95, 280.0), 1.0);
            }
            // To the ankles: the slap, the hollow closing on its bubbles, the spray falling back.
            _ => {
                let big = l.weight.sqrt();
                self.thud(105.0, 0.7, 0.9);
                if l.drag {
                    self.t.rub((self.at, (1.5 * l.span).min(1.1)), 0.9 * big, [500.0, 3800.0], Shape::Hill, (0.8, 60.0));
                } else {
                    self.t.burst(self.at, 1.6 * l.edge * big, 0.014 * big, [350.0, 4200.0], 0.003);
                    self.t.rub((self.at + 0.01, 0.2 * big), 1.7 * big, [700.0, 4200.0], Shape::Falls(1.6), (0.95, 60.0));
                }
                // (Low and torn, none a clear note.)
                let n = 22.0 * l.weight;
                self.t.shower(Shower {
                    each: Each::Bubble([0.0011, 0.0045], 0.1, 2.8),
                    n,
                    level: 1.3,
                    from: self.at + 0.012,
                    over: 0.13,
                    early: 1.4,
                    shape: Shape::Load,
                    steady: false,
                });
                self.spray(22.0, 0.42 * big, 0.3);
            }
        }
    }
    fn on_hard(&mut self, g: Ground) {
        let drag = self.l.drag;
        match g {
            // Thick dense stone, laid: the gate's platform; a little worn grit on it.
            Ground::Stone => {
                self.thud(112.0, 1.35, 1.8);
                self.tock(0.7, 430.0, 1.1, 2900.0);
                self.hush(if drag { 0.45 } else { 0.08 }, [800.0, 4200.0], (0.85, 240.0), 1.0);
                self.grit(9.0, 0.25, [2200.0, 9500.0]);
            }
            // A tight knock in the thickness of it, frost crushed, a hair crack running off now and then.
            Ground::Ice => {
                self.thud(135.0, 0.9, 1.6);
                self.tock(0.7, 980.0, 2.0, 5200.0);
                self.grit(30.0, 0.35, [3000.0, 11_000.0]);
                if drag {
                    self.hush(0.4, [1800.0, 8000.0], (0.6, 300.0), 1.0);
                } else if self.t.noise.share() < 0.3 {
                    let hz = self.t.scaled([1800.0, 3400.0]);
                    self.creak(0.3, 0.5, 0.12, 420.0, [(hz, 3.0, 1.0), (hz * 1.6, 3.0, 0.3), (hz * 2.3, 3.0, 0.1)]);
                }
                if self.l.blow > 1.0 && self.t.noise.share() < 0.5 {
                    let hz = self.t.between(210.0, 340.0);
                    self.t.knock(self.at + 0.01, 0.25, &[(hz, 6.0, 1.0)]);
                }
            }
            // Plates over a hollow deck.
            Ground::Metal => {
                self.thud(64.0, 1.2, 1.6);
                self.thud(92.0, 1.2, 1.4);
                self.tock(0.55, 840.0, 1.5, 4600.0);
                self.ring(0.5, PLATE);
                if drag {
                    self.hush(0.35, [1200.0, 5600.0], (0.7, 320.0), 1.0);
                }
            }
            Ground::Wood => {
                self.thud(84.0, 1.5, 1.6);
                self.tock(0.5, 420.0, 1.6, 2600.0);
                self.ring(0.6, PLANKS);
                self.hush(if drag { 0.5 } else { 0.08 }, [500.0, 2600.0], (0.7, 200.0), 1.0);
            }
            _ => {
                self.thud(125.0, 1.1, 1.5);
                self.tock(0.75, 520.0, 1.1, 3400.0);
                self.hush(if drag { 0.8 } else { 0.16 }, [1100.0, 4200.0], (0.95, 180.0), 1.0);
                self.grit(20.0, 0.3, [2200.0, 9500.0]);
            }
        }
    }
    /// Thrown up, falling back over so long, s.
    fn spray(&mut self, n: f32, level: f32, over: f32) {
        let n = n * self.l.weight;
        self.t.shower(Shower { each: Each::Spray, n, level: 3.0 * level, from: self.at + 0.03, over, early: 1.4, shape: Shape::Falls(0.7), steady: false });
    }
}
/// The highs a rubber sole leaves of its blow on each, Hz: on rock a real one has next to nothing over some 3 kHz.
fn keeps(on: Ground) -> f32 {
    use Ground::*;
    match on {
        Rock | Stone | Wood | Moss | Pale | Seabed => 3200.0,
        Dirt | DampSand | WetLitter | Mud => 4500.0,
        Metal | Snow | HardSnow | Slush => 6500.0,
        Ice | Gravel | Ash => 8000.0,
        _ => 20_000.0,
    }
}
/// What rings, or falls back, goes on longer.
fn lasts(on: Ground) -> f32 {
    match on {
        Ground::Metal => 1.7,
        Ground::Crystal => 1.5,
        Ground::Water => 1.6,
        Ground::Litter => 1.2,
        _ => 1.0,
    }
}
/// A boot on a ground, one of its acts: never twice the same.
pub fn tread(on: Ground, act: Act, seed: u32, rate: f32) -> Take {
    let l = act.load();
    let mut t = Take::new(seed, l.long * lasts(on), rate);
    let (at, level) = (0.003, crate::dsp::gain(EVEN[on as usize][act as usize]));
    if act == Act::Land {
        // (Two boots, never quite together, heavier on one: one load, and the other's blow after it.)
        let second = at + t.between(0.012, 0.042);
        Foot { t: &mut t, act, at, l: Load { weight: 1.7, ..l } }.on(on);
        Foot { t: &mut t, act, at: second, l: Load { blow: 0.75 * l.blow, ..l } }.thud(96.0, 1.2, 1.2);
    } else {
        Foot { t: &mut t, act, at, l }.on(on);
    }
    t.heard(level, keeps(on), 0.0)
}
