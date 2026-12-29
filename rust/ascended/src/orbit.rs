//! The eye of a viewer's own view (docs/ascended-editor-plan/01-the-tree-viewer.md, its view): round a spot of the world's ground, as the web's
//! tree maker turns round its trees. The left button held over the view and the mouse moved turn it round and up; the right button held
//! slides its spot over the ground, the ground following the mouse (the owner, 2026-12-22: "holding right click allows you to pan the view like
//! WASD does"); the wheel brings it nearer or farther; W A S D move the spot over the ground, the arrows turn. It follows what is asked a little behind (sticky, not rigid).
use std::collections::HashSet;
use std::time::Instant;

use rules::vec3::{cross3, dot3, sub3, unit3};
use winit::keyboard::KeyCode;
use world::moment::gate_foot::GateFoot;
use world::moment::{At, Chart};

use crate::view::View;

/// As near and as far as it goes, m; as low and as high as it looks down from, radians.
const FAR: [f64; 2] = [2.0, 1000.0];
const LIFT: [f64; 2] = [-0.6, 1.45];
/// The eye never lower over its own ground, m: one standing.
const EYE: f64 = 1.6;
/// The least the spot is slid by, as from so far off, m.
const LEAST: f64 = 4.0;
/// Round what is small (`Orbit::close`: a mushroom, a stone): as near as it goes, never lower over its ground, the least slid by, m.
const CLOSE: [f64; 3] = [0.25, 0.05, 0.0];
/// How fast it follows what is asked, a second; radians a pixel moved; the spot's pace, its distance a second; the arrows', radians a second.
const FOLLOW: f64 = 12.0;
const TURN: f64 = 0.005;
const PACE: f64 = 0.8;
const ARROWS: f64 = 1.2;
/// The spot slid by a pixel the mouse moves, as a share of how far off the eye is: about what a pixel spans there.
const SLID: f64 = 0.0012;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aim {
    /// The spot looked at on the orbit's chart (the gate's, or one laid where it was sent: `Orbit::sent`), m; how high over its ground; round it
    /// (0: from its south), radians; how far down one looks; how far off.
    pub at: [f64; 2],
    pub high: f64,
    pub round: f64,
    pub lift: f64,
    pub far: f64,
}

/// Round a model alone (the Model Viewer's): how near and how far, m, how low and how high, radians; how high its foot is over the gate's ground, m;
/// the eye's least height over its ground, m (none: none is drawn, seen from under too). What slides the spot over the ground slides it up and down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Alone {
    pub far: [f64; 2],
    pub lift: [f64; 2],
    pub foot: f64,
    pub over: Option<f64>,
}

pub struct Orbit {
    pub alone: Option<Alone>,
    /// Round what is small: let nearer and lower than round a tree (`CLOSE`).
    pub close: bool,
    /// What is asked, and where the eye is on its way to it.
    pub asked: Aim,
    now: Aim,
    /// The left button held over the view: the mouse turns it; the right: the mouse slides its spot.
    pub turning: bool,
    pub panning: bool,
    held: HashSet<KeyCode>,
    /// The chart its spot is on: the gate's, or one laid at a place far off (the Nature Viewer's grass, where a kind grows), on which a few
    /// metres are as they are on the ground; never the gate's chart stretched thousands of km away.
    chart: Chart,
    reader: Option<GateFoot>,
    /// The ground under the spot, m over the gate's ground, as last read.
    ground: f64,
    /// How far the spot it looks at is straight ahead of the eye, m, as it was last put (`crate::bounded`).
    pub ahead: f64,
    /// Where it was framed (a patch's middle, where a kind grows), on its chart: the eye slid or turned leaves it (the owner, 2026-12-22: "The
    /// actual displayed circled should stay on the tree/patch whatever, shouldn't follow the camera"); and how far it is from the spot, m,
    /// ahead and to the right, as last put.
    pub middle: [f64; 2],
    pub off: [f64; 2],
    /// The eye as it was last put: on its chart, its height m over the gate's ground; how far it is turned and looks down, radians.
    eye: ([f64; 3], [f64; 2]),
    last: Instant,
}

impl Orbit {
    pub fn new(asked: Aim) -> Orbit {
        Orbit {
            alone: None,
            close: false,
            asked,
            now: asked,
            turning: false,
            panning: false,
            held: HashSet::new(),
            chart: Chart::default(),
            reader: None,
            ground: 0.0,
            ahead: asked.far,
            middle: asked.at,
            off: [0.0; 2],
            eye: ([0.0; 3], [0.0; 2]),
            last: Instant::now(),
        }
    }
    /// Where it is asked to be at once, not followed (a shot, a test): where it was framed kept.
    pub fn arrived(&mut self) {
        self.now = self.asked;
    }
    /// The spot, and the eye with it, so much higher at once, m: what is looked at went up.
    pub fn raised(&mut self, by: f64) {
        (self.asked.high, self.now.high) = (self.asked.high + by, self.now.high + by);
    }
    /// Gone to at once, not followed: a new spot.
    pub fn jump(&mut self, to: Aim) {
        (self.asked, self.now, self.middle) = (to, to, to.at);
    }
    /// Sent to a place of the planet (`way`, its unit way from its middle) at once, its spot there: on a chart laid there, its axes the gate's
    /// carried there.
    pub fn sent(&mut self, way: [f64; 3], to: Aim) {
        let way = unit3(way);
        let right = Chart::default().frame(way)[0];
        let back = unit3(cross3(right, way));
        self.chart = Chart { turn: [cross3(way, back), way, back], at_gate: false };
        self.jump(to);
    }
    /// Back on the gate's chart, for a spot given on it (the trees' patches): at once if it was far off.
    pub fn home(&mut self, to: Aim) {
        if self.chart == Chart::default() {
            (self.asked, self.middle) = (to, to.at);
        } else {
            self.chart = Chart::default();
            self.jump(to);
        }
    }
    /// Whether its spot is far off, on a chart laid there (`sent`), not the gate's.
    pub fn away(&self) -> bool {
        self.chart != Chart::default()
    }
    /// Where it was framed, as a place of the planet: its unit way from the planet's middle.
    pub fn middle_way(&self, radius: f64) -> [f64; 3] {
        self.chart.way(self.middle, radius)
    }
    /// Where it is asked to look, degrees to the right and up, and how much a pixel of the mouse, right and down, turns each.
    pub fn facing(&self) -> ([f64; 2], [f64; 2]) {
        ([-self.asked.round, -self.asked.lift].map(f64::to_degrees), [TURN, -TURN].map(f64::to_degrees))
    }
    pub fn turn(&mut self, [x, y]: [f64; 2]) {
        self.asked.round -= x * TURN;
        self.asked.lift = self.lifted(y * TURN);
    }
    fn lifted(&self, by: f64) -> f64 {
        let [low, high] = self.alone.map_or(LIFT, |a| a.lift);
        (self.asked.lift + by).clamp(low, high)
    }
    /// The spot slid so many m ahead (up, round a model alone) and to the right.
    fn slid(&mut self, ahead: f64, right: f64) {
        let (s, c) = self.asked.round.sin_cos();
        let ahead = if self.alone.is_some() {
            self.asked.high += ahead;
            0.0
        } else {
            ahead
        };
        self.asked.at[0] += -s * ahead + c * right;
        self.asked.at[1] += -c * ahead - s * right;
    }
    /// How far off the spot is, as what slides it goes by.
    fn away_by(&self) -> f64 {
        if self.alone.is_some() { self.asked.far } else { self.asked.far.max(if self.close { CLOSE[2] } else { LEAST }) }
    }
    /// The mouse moved with the right button held, px: the spot slid over the ground as W A S D move it, the ground under the mouse following
    /// it (as far as a pixel spans that far off).
    pub fn pan(&mut self, [x, y]: [f64; 2]) {
        let k = SLID * self.away_by();
        self.slid(y * k, -x * k);
    }
    pub fn wheel(&mut self, lines: f32) {
        let [near, most] = self.alone.map_or([if self.close { CLOSE[0] } else { FAR[0] }, FAR[1]], |a| a.far);
        self.asked.far = (self.asked.far * 0.88f64.powf(f64::from(lines))).clamp(near, most);
    }
    /// A key down or up: whether it is one of the orbit's.
    pub fn key(&mut self, key: KeyCode, down: bool) -> bool {
        use KeyCode as K;
        if !matches!(key, K::KeyW | K::KeyA | K::KeyS | K::KeyD | K::ArrowLeft | K::ArrowRight | K::ArrowUp | K::ArrowDown | K::Equal | K::Minus | K::NumpadAdd | K::NumpadSubtract)
        {
            return false;
        }
        if down && self.held.insert(key) && matches!(key, K::Equal | K::NumpadAdd | K::Minus | K::NumpadSubtract) {
            self.wheel(if matches!(key, K::Equal | K::NumpadAdd) { 2.0 } else { -2.0 });
        }
        if !down {
            self.held.remove(&key);
        }
        true
    }
    pub fn let_go(&mut self) {
        self.held.clear();
        (self.turning, self.panning) = (false, false);
    }

    /// A place near by on its chart, its height m over the gate's ground, as the eye last put sees it: to the right and up, over how far ahead it is
    /// (none: behind it).
    pub fn seen(&self, at: [f64; 3]) -> Option<[f64; 2]> {
        let (from, [round, lift]) = self.eye;
        let ((s, c), (ls, lc)) = (round.sin_cos(), lift.sin_cos());
        let to = sub3(at, from);
        let ahead = -dot3(to, [s * lc, ls, c * lc]);
        (ahead > 0.05).then(|| [dot3(to, [c, 0.0, -s]) / ahead, dot3(to, [-s * ls, lc, -c * ls]) / ahead])
    }

    /// The eye put where the orbit has it this frame: the keys held moved, what is asked followed, never under the ground.
    pub fn place(&mut self, flown: &mut desk::flown::Flown) {
        let dt = self.last.elapsed().as_secs_f64().min(0.1);
        self.last = Instant::now();
        let on = |k: KeyCode| f64::from(u8::from(self.held.contains(&k)));
        use KeyCode as K;
        let (ahead, right) = (on(K::KeyW) - on(K::KeyS), on(K::KeyD) - on(K::KeyA));
        let step = PACE * self.away_by() * dt;
        let (round, lift) = (on(K::ArrowLeft) - on(K::ArrowRight), on(K::ArrowUp) - on(K::ArrowDown));
        self.slid(ahead * step, right * step);
        self.asked.round += round * ARROWS * dt;
        self.asked.lift = self.lifted(lift * ARROWS * dt);
        let k = 1.0 - (-FOLLOW * dt).exp();
        let (a, n) = (self.asked, &mut self.now);
        let ease = |from: f64, to: f64| from + (to - from) * k;
        n.at = [ease(n.at[0], a.at[0]), ease(n.at[1], a.at[1])];
        (n.high, n.round, n.lift) = (ease(n.high, a.high), ease(n.round, a.round), ease(n.lift, a.lift));
        n.far = (n.far.ln() + (a.far.ln() - n.far.ln()) * k).exp();
        let n = *n;
        let (chart, radius) = (self.chart, flown.over.place().globe.radius);
        // (The ground read on the gate's chart, where its reader has it.)
        let gate = |p: [f64; 2]| if chart == Chart::default() { p } else { Chart::default().flat(chart.way(p, radius), radius) };
        let reader = self.reader.get_or_insert_with(|| GateFoot::new(flown.over.place()));
        if let Some(g) = crate::stood::land_at(flown, reader, gate(n.at)) {
            self.ground = g;
        }
        self.ground = self.alone.map_or(self.ground, |a| a.foot);
        let middle = [n.at[0], self.ground + n.high, n.at[1]];
        let (s, c) = n.round.sin_cos();
        let (ls, lc) = n.lift.sin_cos();
        let [x, z] = [middle[0] + s * lc * n.far, middle[2] + c * lc * n.far];
        let mut y = middle[1] + ls * n.far;
        flown.lowest = if self.close { CLOSE[1] } else { desk::walking::EYES };
        let mut pitch = n.lift;
        if let Some(over) = self.alone.map_or(Some(if self.close { CLOSE[1] } else { EYE }), |a| a.over)
            && let Some(under) = crate::stood::land_at(flown, reader, gate([x, z]))
            && y < under + over
        {
            y = under + over;
            pitch = (y - middle[1]).atan2(lc * n.far);
        }
        self.ahead = (lc * n.far).hypot(y - middle[1]);
        let d = [self.middle[0] - n.at[0], self.middle[1] - n.at[1]];
        let (s, c) = n.round.sin_cos();
        self.off = [-s * d[0] - c * d[1], c * d[0] - s * d[1]];
        self.eye = ([x, y, z], [n.round, pitch]);
        let eye = chart.way([x, z], radius);
        flown.at = At::on_chart(&chart, [x, z], y, toward(&flown.over.under.chart, eye, chart.way(n.at, radius)), pitch, radius);
    }
}

/// The turn that looks from `eye` to `spot` (unit ways from the planet's middle), as `At::yaw` is read: on `chart`'s frame there (the world's,
/// which the eye's turn is told on). On the chart the orbit's spot is on, the turn round it.
fn toward(chart: &Chart, eye: [f64; 3], spot: [f64; 3]) -> f64 {
    let [right, _, back] = chart.frame(eye);
    let to = sub3(spot, eye);
    (-dot3(to, right)).atan2(-dot3(to, back))
}

impl View {
    /// Whether the view is a viewer's, turned round a spot.
    pub fn orbits(&self) -> bool {
        self.orbit.is_some()
    }
}
