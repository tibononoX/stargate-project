//! A view of a list (`views.rs`) as if it were alone: its world opened anew, its clock where the start's is, its land's detail grown again, so many frames
//! before it; and what may stand in one: someone on foot, a jumper, the worlds beside, a ride through the gate.
use std::time::Duration;

use base::jobs::Pool;
use draw::scene::Scene;
use sim::beat::Asked;
use world::moment::Over;
use world::worlds::Which;

use crate::card::Card;
use crate::dialled::Dialled;
use crate::flown::Flown;
use crate::resume::{Jumper, jumper_at, named};
use crate::walking::EYES;

/// A frame of play, s.
const BEAT: f64 = 1.0 / 60.0;
/// Steps the jumper is flown for as it is put there, its camera behind it by then; steps one may take to walk into the gate.
const FLOWN: usize = 240;
const WALKS_IN: usize = 600;
/// Steps on foot there: till he has come down on the ground and stands still.
const STOOD: usize = 120;
/// What goes by the frames' own clock, whatever the world's does (the sea's waves, the northern lights, the gate's water), put at this second of it, then
/// so many frames on: how many all was waited for through is another number each time.
const OWN_CLOCK: f64 = 100.0;
const LAST: usize = 120;
/// The share of its detail a land grows from again (`Land::share_from`), where every one has room; how many times it is waited for at the most.
const SHARE: f64 = 0.5;
const GROWS: usize = 12;
/// The shares of its detail a picture's land may have: the first at which it has room for all it wants, in sight and in its shadow. Where room is short, play keeps what
/// it can, which goes by the order things came in: four views of the new light were another picture after another view, by up to 64 of 255 (2026-12-24).
const SHARES: [f64; 10] = [1.0, 0.85, 0.72, 0.61, 0.52, 0.44, 0.37, 0.31, 0.26, 0.22];
/// A world, and those beside it, waited for so long each at the most.
const LONG: Duration = Duration::from_secs(60);

/// A frame as play has it, `s` seconds on: its beat, then its scene drawn (`Flown::frame` alone draws nothing). False: something of it is not there yet.
pub(super) fn drawn(card: &Card, pool: &Pool, f: &mut Flown, scene: &mut Scene, s: f64) -> Result<bool, String> {
    let mut encoder = card.device.create_command_encoder(&Default::default());
    let there = f.beat(card, pool, scene, &mut encoder, s)? && scene.draw(&card.queue, &mut encoder, None, None);
    card.queue.send(encoder.finish());
    f.sent(scene);
    card.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
    if there {
        crate::shown::frame(card, scene);
    }
    Ok(there)
}
/// As if nothing had been seen yet: this world opened in place, the one it is over too, and all of it in (its woods, its pieces of land and their shadow kept
/// from the view before moved a picture by some steps of 255, 2026-12-24); its gate as a start told `dialled` has it; no frame before.
pub(super) fn anew(card: &Card, pool: &Pool, f: &mut Flown, scene: &mut Scene, (world, dialled, now): (Which, Option<f64>, f64)) -> Result<(), String> {
    f.no_trip(scene);
    f.put_at(now);
    // (What the start was told of its light, which goes with the world left.)
    let (lights, reach) = (f.over.light.still.or(Some([OWN_CLOCK; 2])), f.over.suns.reach);
    let crowns = f.over.light.crowns.take().filter(|_| f.crowns_told);
    let from = web_time::Instant::now();
    if !f.open(world, None, pool) {
        return Err(format!("{}: no such world, or no room for it", named(world)));
    }
    crate::shown::anew(card, "first picture");
    while f.loading().is_some() {
        if from.elapsed() > LONG {
            return Err(format!("{}: never made", named(world)));
        }
        f.frame(card, pool, scene, BEAT)?;
        f.opening_told(card);
    }
    crate::open::whole(scene, pool)?;
    (f.over.light.still, f.over.suns.reach, f.dialled) = (lights, reach, dialled);
    f.fires.clear();
    if f.crowns_told {
        f.over.light.crowns = crowns;
    }
    if let Some(g) = &mut f.gated {
        g.dialled = Some(Dialled::new(world.seed, dialled));
    }
    Ok(())
}
/// Put so many of its sun's radii from that sun, if the view asks for it, as an open copy's `near` does.
pub(super) fn by_its_sun(card: &Card, pool: &Pool, (f, scene): (&mut Flown, &mut Scene), radii: Option<f64>) -> Result<(), String> {
    let Some(radii) = radii else { return Ok(()) };
    f.near_its_sun(radii)?;
    f.settled(card, pool, scene).map(|_| ())
}
/// One in the jumper's pilot's seat where the eye was put, flying level the way it looked, looking so far down; or outside it, `far` off.
pub(super) fn boarded(f: &mut Flown, far: f64) {
    let (at, chart) = (f.at, f.over.under.chart);
    let [x, z] = chart.flat(at.up, f.over.radius());
    f.walk();
    let foot = [x, at.y, z];
    jumper_at(f, Jumper { id: sim::craft::ShipId::lent(f.which().seed, Default::default()), up: at.up, chart, at: foot, q: sim::ship::round_up(at.yaw), on: true, flies: true, stands: false }, true);
    if far > 0.0 {
        f.seen_from(far);
    }
    for _ in 0..FLOWN {
        f.step(&Asked { walks: true, head: [0.0, at.pitch], ..Asked::default() });
    }
}
/// On foot where the eye was put, looking the way it looked.
pub(super) fn stood(f: &mut Flown, (cave, turned): (Option<f64>, [f64; 2])) -> Result<(), String> {
    if let Some(far) = cave {
        in_a_cave(f, far)?;
        let [yaw, pitch] = turned.map(f64::to_radians);
        (f.at.yaw, f.at.pitch) = (f.at.yaw + yaw, pitch);
    }
    let still = Asked { walks: true, yaw: f.at.yaw, pitch: f.at.pitch, ..Asked::default() };
    for _ in 0..STOOD {
        f.step(&still);
    }
    Ok(())
}
/// So far in the cave nearest to him, m, his flashlight on: as the order `be "the cave 45"` puts him.
#[cfg(feature = "driven")]
fn in_a_cave(f: &mut Flown, far: f64) -> Result<(), String> {
    f.kit.put(sim::kit::Thing::Flashlight, true);
    match crate::driven::be::be(f, &format!("the cave {far}"), 0) {
        std::task::Poll::Ready(done) => done.map(|_| ()),
        std::task::Poll::Pending => Err("a cave is gone into at once".into()),
    }
}
#[cfg(not(feature = "driven"))]
fn in_a_cave(_: &mut Flown, _: f64) -> Result<(), String> {
    Err("cave= asks for a game that takes orders".into())
}
/// The worlds near told where they are now, by a beat of the jumper's, the eye where it is.
pub(super) fn near_told(f: &mut Flown) {
    f.step(&Asked { walks: f.walks, yaw: f.at.yaw, pitch: f.at.pitch, ..Asked::default() });
}
/// The jumper parked by the gate, before the eye goes elsewhere: the worlds near are told by its beats (`Flown::near_now`).
pub(super) fn parked(card: &Card, pool: &Pool, f: &mut Flown, scene: &mut Scene) -> Result<(), String> {
    f.settled(card, pool, scene)?;
    near_told(f);
    f.ship.is_some().then_some(()).ok_or("no jumper by its gate, whose beats tell the worlds near".into())
}
/// The worlds near enough waited for, their lands drawn beside.
fn beside(card: &Card, pool: &Pool, f: &mut Flown, scene: &mut Scene) -> Result<(), String> {
    let from = web_time::Instant::now();
    f.frame(card, pool, scene, BEAT)?;
    while f.waits_beside() {
        if from.elapsed() > LONG {
            return Err("a world beside never came".into());
        }
        f.frame(card, pool, scene, BEAT)?;
    }
    Ok(())
}
/// The world one is over, and those beside it.
fn overs(f: &mut Flown) -> impl Iterator<Item = &mut Over> {
    std::iter::once(&mut f.over).chain(f.others.ahead.all_mut().map(|a| &mut a.over))
}
/// To what share of their detail the lands are drawn, its own and those beside, added up.
fn shares(f: &mut Flown) -> f64 {
    overs(f).map(|o| o.land.share()).sum()
}
/// The lands made again from nothing for this eye, at the first of `SHARES` with room for all of it: the same, whatever was seen before.
fn from_nothing(card: &Card, pool: &Pool, f: &mut Flown, scene: &mut Scene) -> Result<(), String> {
    let own = overs(f).map(|o| o.land.share()).fold(1.0, f64::min);
    for share in SHARES.into_iter().filter(|s| *s <= own) {
        for o in overs(f) {
            o.land.hold_share(Some(share));
            o.afresh();
        }
        f.settled(card, pool, scene)?;
        // (Those beside first in sight, then in their shadows.)
        beside(card, pool, f, scene)?;
        f.settled(card, pool, scene)?;
        if overs(f).all(|o| o.land.all_there()) {
            return Ok(());
        }
    }
    Err("at no share of its detail has its land room for all it wants: its picture would be another each time".into())
}
/// All of it there: its land's detail grown to what it has room for from one share, then, for a picture, made from nothing (`from_nothing`); its last frames, as
/// many each time, and what its beats before counted put at one number. `timed`: as play has its land, its last frames not drawn, its timing drawing its own (other
/// sessions wait meanwhile).
pub(super) fn held(card: &Card, pool: &Pool, f: &mut Flown, scene: &mut Scene, timed: bool) -> Result<(), String> {
    beside(card, pool, f, scene)?;
    for o in overs(f) {
        o.land.hold_share(None);
        o.land.share_from(SHARE);
    }
    let mut was = shares(f);
    for k in 0.. {
        f.settled(card, pool, scene)?;
        beside(card, pool, f, scene)?;
        let is = shares(f);
        if is == was {
            break;
        }
        if k == GROWS {
            return Err("its land's detail is never still: its picture would be another each time".into());
        }
        was = is;
    }
    if !timed {
        from_nothing(card, pool, f, scene)?;
    }
    let lights = f.over.light.still;
    for o in overs(f) {
        o.told_so_far(OWN_CLOCK);
        o.light.still = lights;
    }
    f.forest.in_order();
    if let Some(g) = &mut f.gated {
        g.afresh();
    }
    // (No frame before, and the first of the places its edges are seen from.)
    let edges = std::mem::take(scene.smoothing()).edges;
    scene.smoothing().edges = edges;
    for _ in 0..LAST {
        if !if timed { f.frame(card, pool, scene, BEAT) } else { drawn(card, pool, f, scene, BEAT) }? {
            return Err("something it is drawn with is not there yet".into());
        }
    }
    Ok(())
}
/// Into the open gate on foot, and so long after, s, the world there held back.
pub(super) fn ridden(card: &Card, pool: &Pool, f: &mut Flown, scene: &mut Scene, s: f64) -> Result<(), String> {
    f.put_by_gate([0.4, 3.0], 0.0);
    (f.at.y, f.landing) = (EYES, Some(EYES));
    f.settled(card, pool, scene)?;
    f.trip.holds = true;
    let ahead = Asked { walks: true, foot: [0.0, -1.0], ..Asked::default() };
    for _ in 0..WALKS_IN {
        f.step(&ahead);
        f.frame(card, pool, scene, BEAT)?;
        if f.trip.going() {
            for _ in 0..(s / BEAT).round() as usize {
                drawn(card, pool, f, scene, BEAT)?;
            }
            return Ok(());
        }
    }
    Err("one never got into the gate: is it open? (dialled=20000)".into())
}
/// The eye carried to its right so fast, m/s, and turned so fast, degrees a second, for a second, each frame of it drawn and no other time gone by; no frame before the first.
#[cfg(feature = "watch")]
pub(crate) fn slid(card: &Card, pool: &Pool, f: &mut Flown, scene: &mut Scene, [by, turns]: [f64; 2]) -> Result<(), String> {
    let own = f.walking.drawn;
    let (from, chart, r) = (f.at, f.over.under.chart, f.over.radius());
    let [x, z] = chart.flat(from.up, r);
    let edges = std::mem::take(scene.smoothing()).edges;
    scene.smoothing().edges = edges;
    for k in 0..=60 {
        let far = by * BEAT * f64::from(k);
        let yaw = from.yaw - (turns * BEAT * f64::from(k)).to_radians();
        f.at = world::moment::At::on_chart(&chart, [x + far * from.yaw.cos(), z - far * from.yaw.sin()], from.y, yaw, from.pitch, r);
        // (On foot the view is his eyes', where he stood last: carried with them, or nothing of it moved.)
        f.walking.drawn = own.map(|_| f.at);
        drawn(card, pool, f, scene, 0.0)?;
    }
    f.walking.drawn = own;
    Ok(())
}
impl Flown {
    /// The eye, flying, on the way from the world's middle to its sun, so many of that sun's radii from its middle. Refused where that is no nearer than the world: past it the
    /// height is under its ground, whose sky has no stars.
    pub(crate) fn near_its_sun(&mut self, radii: f64) -> Result<(), String> {
        let f = self;
        let h = &f.over.light.hour.heavens;
        let across = f.over.light.sky.sun_across(h);
        let (up, y) = (h.sun, h.sun_far - radii * across - f.over.radius());
        if y <= 0.0 {
            return Err(format!("this world is {:.0} of its sun's radii from it: ask for less", h.sun_far / across));
        }
        if f.seated {
            put_flown(f, up, y);
            // (Its nose to the sun, which is over that place.)
            if let Some(p) = f.ship.as_mut() {
                p.flying.ship.q = sim::aloft::quat_of([[1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]]);
            }
            return Ok(());
        }
        if f.walks {
            f.walk();
        }
        f.at = world::moment::At { up, y, yaw: f.at.yaw, pitch: f.at.pitch, roll: 0.0 };
        f.over.follow(&mut f.at);
        Ok(())
    }
}
/// The jumper one sits in put over a place, the way there from the planet's middle, so high over its ground (as its map has it, where its squares are not at hand yet), m: level, its nose and its
/// speed as they were by the chart laid there.
pub(crate) fn put_flown(f: &mut Flown, up: [f64; 3], high: f64) {
    let r = f.over.radius();
    let mut at = world::moment::At { up, y: high, yaw: 0.0, pitch: 0.0, roll: 0.0 };
    f.over.follow(&mut at);
    let bed = f.made.squares().and_then(|s| f.over.under.bed(up, s, f64::INFINITY));
    let under = &f.over.under;
    let ground = bed.unwrap_or_else(|| under.coarse(up)).max(under.sea().unwrap_or(f64::NEG_INFINITY));
    let Some(p) = f.ship.as_mut() else { return };
    let was = p.flying.ship;
    let ([x, z], nose) = (under.chart.flat(up, r), sim::drive::nose_of(was.q));
    let mut b = sim::ship::Body::parked_as(was.craft, [x, ground + high, z], nose[0].atan2(nose[2]));
    (b.on, b.flies, b.drive, b.touching, b.asleep) = (was.on, was.flies, was.drive, false, false);
    b.v = sim::drive::nose_of(b.q).map(|n| n * was.v[0].hypot(was.v[1]).hypot(was.v[2]));
    // (Its flight begun anew: out in space it is kept from the planet's middle, not by its chart.)
    (p.up, p.chart, p.flying) = (up, under.chart, sim::flying::Flying::new(b));
}
