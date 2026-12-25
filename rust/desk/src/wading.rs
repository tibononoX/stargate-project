//! One taken through the open gate's water to any moment of it, as a viewer asks (the Ascended Editor's Wormhole Viewer): in, from before it till the
//! wormhole takes one, or out, till one stands outside and one's outline has closed. By the game's own walk (`beats.rs`, `crossing.rs`), beat by beat from where it
//! begins, so that a moment gone to is the one walked to. The gate is shown open, nothing dialled; the eye is one's own, the camera's behind one, or put
//! anywhere by hand. The game never asks it (`Flown::wading`: none).
use draw::scene::Scene;
use draw::through::Look;
use sim::beat::Asked as Beat;
use sim::gating::Wormhole;
use sim::passing::{STEPS_OUT, steps_out, takes};
use sim::rig::View;
use sim::vortex::{Kind, Passage};
use world::moment::{At, Chart};
use world::other_world::Body;
use world::worlds::Which;

use crate::beats::BEAT;
use crate::crossing::{CLOSES, Crossing, Seen};
use crate::dialled::Dialled;
use crate::flown::Flown;
use crate::gated::{BALL, Doing};
use crate::walking::{EYES, Stands};

/// So far before the water one sets out to go in, m: the camera behind one is seen to come after.
const FROM: f64 = 4.0;
/// No way takes longer, s.
const MOST: f64 = 8.0;
/// The gate has been open so long, ms: its water calm.
const OPEN: f64 = 60_000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    In,
    Out,
}
/// An eye put by hand, in the gate's frame: to its side, over its ground, before it, m; how far round it looks (0: at the gate, from before it) and down, radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stood {
    pub at: [f64; 3],
    pub yaw: f64,
    pub pitch: f64,
}
/// What is asked: which way, how long since one set out, s; how one is seen, and turned how far from straight ahead (round, down); an eye put by hand in its
/// stead; how the place behind the water looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Asked {
    pub way: Way,
    pub s: f64,
    pub view: View,
    pub turned: [f64; 2],
    pub eye: Option<Stood>,
    pub look: Look,
}
impl Asked {
    fn beats(&self) -> u32 {
        (self.s.clamp(0.0, MOST) / BEAT).round() as u32
    }
    /// The same but for its moment and how the place looks.
    pub fn same(&self, o: &Asked) -> bool {
        (self.way, self.view, self.turned, self.eye) == (o.way, o.view, o.turned, o.eye)
    }
}
/// How long a way takes: in, till the wormhole takes one; out, till one stands and the outline has closed; when the eye goes through the water. s.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Long {
    pub all: f64,
    pub water: f64,
}
/// What the last frame was drawn by, how far before the water one was then (past it: below 0), m, and the eye.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Waded {
    pub asked: Asked,
    pub body: f64,
    pub eye: Stood,
}

/// How far one has gone: so many beats; at which of them one's body, then the eye, went through the water; whether it takes one, or one stands outside.
#[derive(Clone, Copy, Default)]
struct Walked {
    beats: u32,
    body: Option<u32>,
    eye: Option<u32>,
    there: bool,
}
/// How one was before: put back so, once no viewer asks any more.
struct Kept {
    which: Which,
    chart: Chart,
    at: At,
    walks: bool,
    seated: bool,
    stands: Stands,
}
pub struct Wading {
    asked: Asked,
    kept: Kept,
    walked: Walked,
    /// Each way's, by this view.
    long: Option<(View, [Long; 2])>,
    drawn: Option<Waded>,
}

/// The gate's water open and calm, all its chevrons lit.
pub(crate) fn open(doing: &mut Doing, dialled: &mut Dialled, now: f64) {
    (doing.lit, doing.lock_lit) = (6, true);
    if let Some(m) = &mut dialled.moves {
        m.wormhole = Some(Wormhole { passage: Passage { kind: Kind::Opening, at: now - OPEN }, disc: true, ready: true, vortex: None });
    }
}

impl Flown {
    /// Whether this world has a gate one may be taken through.
    pub fn has_gate(&self) -> bool {
        self.over.place().mapped.facts.which.body == Body::Gate
    }
    /// Taken there from now on, the next frame.
    pub fn wade(&mut self, asked: Asked) {
        match &mut self.wading {
            Some(w) => w.asked = asked,
            None => {
                let kept = Kept { which: self.which(), chart: self.over.under.chart, at: self.at, walks: self.walks, seated: self.seated, stands: self.walking.stands() };
                self.wading = Some(Box::new(Wading { asked, kept, walked: Walked::default(), long: None, drawn: None }));
            }
        }
    }
    /// What the last frame was drawn by; none: not there yet, or not asked.
    pub fn waded(&self) -> Option<&Waded> {
        self.wading.as_ref()?.drawn.as_ref()
    }
    /// How long each way takes, in and out, seen so; none: not gone through yet.
    pub fn wade_long(&self, view: View) -> Option<[Long; 2]> {
        self.wading.as_ref()?.long.filter(|l| l.0 == view).map(|l| l.1)
    }
    /// Whether a viewer has one there: nothing of it is heard.
    pub fn is_waded(&self) -> bool {
        self.wading.is_some()
    }
    /// No viewer asks it any more: one is where one was, and the gate as its machine has it.
    pub fn ashore(&mut self) {
        let Some(k) = self.wading.take().map(|w| w.kept) else { return };
        self.crossing = Crossing::default();
        self.trip.before = None;
        self.gated.iter_mut().for_each(|g| g.horizon.calmed());
        (self.walks, self.seated) = (k.walks, k.seated);
        self.walking.anew();
        // (Another world opened meanwhile put one where it begins.)
        if k.which == self.which() {
            self.charted(k.chart);
            self.at = k.at;
            self.walking.stands_so(k.stands);
        }
    }
    /// The land told on this chart from now on.
    fn charted(&mut self, chart: Chart) {
        let (up, r) = (self.at.up, self.over.radius());
        let was = self.over.under.chart.flat(up, r);
        self.over.under.chart = chart;
        let now = chart.flat(up, r);
        self.over.suns.moved([now[0] - was[0], now[1] - was[1]]);
    }

    /// A frame of it, in the stead of a trip's: one brought to the moment asked.
    pub(crate) fn wades(&mut self, scene: &mut Scene) {
        if self.trip.covers() {
            self.no_trip(scene);
        }
        let Some(mut w) = self.wading.take() else { return };
        w.drawn = self.brought_to(&mut w);
        self.wading = Some(w);
    }
    fn brought_to(&mut self, w: &mut Wading) -> Option<Waded> {
        let (a, now) = (w.asked, self.when.played);
        // (Between no two beats: it is drawn where one was brought.)
        self.paced.between.last = None;
        (self.walks, self.seated) = (true, false);
        let g = self.gated.as_mut()?;
        open(&mut g.doing, g.dialled.as_mut().filter(|d| d.moves.is_some())?, now);
        if w.long.is_none_or(|l| l.0 != a.view) {
            let straight = Asked { turned: [0.0; 2], eye: None, ..a };
            w.long = Some((a.view, [self.long(&Asked { way: Way::In, ..straight })?, self.long(&Asked { way: Way::Out, ..straight })?]));
            w.drawn = None;
        }
        if !w.drawn.is_some_and(|d| d.asked.same(&a)) || w.walked.beats > a.beats() {
            self.sets_out(&a)?;
            w.walked = Walked::default();
        }
        let from = w.walked.beats;
        while w.walked.beats < a.beats() {
            self.wades_a_beat(&a, &mut w.walked);
        }
        // (The ripple as old as it would be, had one walked there.)
        if let (Some(g), Some(since)) = (&mut self.gated, w.walked.body.filter(|b| *b > from).map(|b| w.walked.beats - b)) {
            g.horizon.touched_ago(f64::from(since) * BEAT * 1000.0);
        }
        Some(Waded { asked: a, body: self.by_gate()?[1], eye: self.eye_by_hand(&a) })
    }
    /// How long a way takes, gone through to its end.
    fn long(&mut self, a: &Asked) -> Option<Long> {
        self.sets_out(a)?;
        let mut w = Walked::default();
        while !w.there && f64::from(w.beats) * BEAT < MOST {
            self.wades_a_beat(a, &mut w);
        }
        let s = |b: Option<u32>| f64::from(b.unwrap_or(w.beats)) * BEAT;
        let closed = if a.way == Way::Out { s(w.body) + CLOSES } else { 0.0 };
        Some(Long { all: s(None).max(closed), water: s(w.eye) })
    }
    /// Stood where that way begins; none: its ground is still to come.
    fn sets_out(&mut self, a: &Asked) -> Option<()> {
        let z = if a.way == Way::In { FROM } else { STEPS_OUT.from };
        self.charted(Chart::default());
        self.put_by_gate([0.0, z], straight(a.way));
        self.at.y = self.over.under.floor(self.at.up, self.made.squares()?)? + EYES;
        self.walking.view = a.view;
        self.crossing = Crossing::default();
        if a.way == Way::Out {
            self.crossing.arrives();
        }
        self.gated.iter_mut().for_each(|g| g.horizon.calmed());
        Some(())
    }
    /// A beat of it: straight on along the gate's own way, whichever way one looks, as fast as a player goes in, or as one is led out.
    fn wades_a_beat(&mut self, a: &Asked, w: &mut Walked) {
        (self.at.yaw, self.at.pitch) = (straight(a.way) + a.turned[0], a.turned[1]);
        let before = self.by_gate().map(|at| at[1]);
        let since = f64::from(w.beats + 1) * BEAT;
        let goes = a.way == Way::In || before.is_some_and(|z| steps_out(z, since));
        let on = if a.way == Way::In { 1.0 } else { -1.0 };
        let foot = if goes { [on * self.at.yaw.sin(), -on * self.at.yaw.cos()] } else { [0.0; 2] };
        self.afoot(&Beat { walks: true, yaw: self.at.yaw, pitch: self.at.pitch, foot, pace: u8::from(a.way == Way::In), ..Beat::default() });
        let (at, within) = (self.by_gate(), self.crossing.within);
        self.crosses(at, before, true);
        // (Coming out, nothing leads one further in: `led_way`.)
        if a.way == Way::In {
            self.crossing.leads_on(at);
        }
        w.beats += 1;
        if within != self.crossing.within {
            w.body.get_or_insert(w.beats);
        }
        let eye = self.eye_by_hand(a);
        if (eye.at[2] < 0.0) == (a.way == Way::In) {
            w.eye.get_or_insert(w.beats);
        }
        w.there = if a.way == Way::In { at.is_some_and(|at| takes(eye.at[2], at[1])) } else { !goes };
        let mut c = std::mem::take(&mut self.crossing);
        if let Some(seen) = self.water_seen(eye.at) {
            c.told(&seen, BEAT);
        }
        self.crossing = c;
    }
    /// The eye it is seen from, in the gate's frame.
    fn eye_by_hand(&self, a: &Asked) -> Stood {
        let own = || {
            let at = self.eye_on_foot().unwrap_or(self.at);
            let [x, z] = self.over.under.chart.flat(at.up, self.over.radius());
            Stood { at: [x, at.y, z], yaw: at.yaw, pitch: at.pitch }
        };
        a.eye.unwrap_or_else(own)
    }
    /// The same for the frame: none, the eye on foot's own.
    pub(crate) fn eye_put(&self) -> Option<At> {
        let Stood { at: [x, y, z], yaw, pitch } = self.wading.as_ref()?.asked.eye?;
        Some(At::on_chart(&self.over.under.chart, [x, z], y, yaw, pitch, self.over.radius()))
    }
    fn water_seen(&self, eye: [f64; 3]) -> Option<Seen> {
        let water = Some(self.gated.as_ref()?.horizon.centre());
        let own = self.walking.feet().map(|[x, y, z]| [x, y + EYES, z]);
        Some(Seen { water, own, eye, in_view: self.sight.shows(BALL.0, BALL.1), map: false, hidden: false })
    }
    /// Told to the card as it stands, the place as it is asked to look: the eye is where the frame is drawn from.
    pub(crate) fn wade_told(&self, c: &mut Crossing, scene: &mut Scene, queue: &wgpu::Queue) {
        let [x, z] = self.over.under.chart.flat(self.at.up, self.over.radius());
        let (Some(w), Some(seen)) = (&self.wading, self.water_seen([x, self.at.y, z])) else { return };
        let (mut told, shown) = c.told(&seen, 0.0);
        told.look = w.asked.look;
        scene.through_told(queue, &told, shown);
    }
}
/// Which way one faces, straight ahead.
fn straight(way: Way) -> f64 {
    if way == Way::In { 0.0 } else { core::f64::consts::PI }
}
