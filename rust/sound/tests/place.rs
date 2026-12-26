use std::sync::Arc;

use base::glam::Vec3;
use sound::clips::Clips;
use sound::ears::{Ears, HEADS};
use sound::foley::{Hit, HitKind};
use sound::made::Gen;
use sound::mixer::{HERE, Mixer, Order, Placing};
use sound::place::{Air, Around, EARTH, Met, NO_AIR, Nothing, Stuff, UNHEARD, room, way};
use sound::render::{channel, level, render};

/// Shapes to cast at: a level ground, walls up to a height, boxes (from outside or round the ear), upright trunks, a roof of leaves.
#[derive(Default)]
struct Shapes {
    ground: Option<(f32, Stuff)>,
    walls: Vec<(f32, f32, f32)>,
    boxes: Vec<(Vec3, Vec3, Stuff, bool)>,
    trunks: Vec<(f32, f32, f32)>,
    leaves: Option<f32>,
}
impl Around for Shapes {
    fn ray(&self, o: Vec3, d: Vec3, far: f32) -> Option<Met> {
        let mut best: Option<Met> = None;
        let mut keep = |t: f32, normal: Vec3, stuff: Stuff| {
            if t > 1e-3 && t <= far && best.is_none_or(|b| t < b.far) {
                best = Some(Met { far: t, normal, stuff });
            }
        };
        if let Some((y, s)) = self.ground
            && d.y < 0.0
        {
            keep((y - o.y) / d.y, Vec3::Y, s);
        }
        if let Some(y) = self.leaves
            && d.y > 0.0
        {
            keep((y - o.y) / d.y, -Vec3::Y, Stuff::Leaves);
        }
        for (x, n, top) in &self.walls {
            if d.x * n < 0.0 {
                let t = (x - o.x) / d.x;
                if o.y + d.y * t < *top {
                    keep(t, Vec3::X * *n, Stuff::Rock);
                }
            }
        }
        for (lo, hi, s, inside) in &self.boxes {
            let t1 = (*lo - o) / d;
            let t2 = (*hi - o) / d;
            let (near, farv) = (t1.min(t2), t1.max(t2));
            let (tn, tf) = (near.max_element(), farv.min_element());
            if tn <= tf {
                let t = if *inside { tf } else { tn };
                let p = o + d * t;
                let n = if (p.x - lo.x).abs() < 1e-3 || (p.x - hi.x).abs() < 1e-3 {
                    Vec3::X
                } else if (p.y - lo.y).abs() < 1e-3 || (p.y - hi.y).abs() < 1e-3 {
                    Vec3::Y
                } else {
                    Vec3::Z
                };
                keep(t, n, *s);
            }
        }
        for (x, z, r) in &self.trunks {
            let (ox, oz) = (o.x - x, o.z - z);
            let a = d.x * d.x + d.z * d.z;
            let b = 2.0 * (ox * d.x + oz * d.z);
            let c = ox * ox + oz * oz - r * r;
            let disc = b * b - 4.0 * a * c;
            if a > 1e-6 && disc > 0.0 {
                let t = (-b - disc.sqrt()) / (2.0 * a);
                let p = o + d * t;
                keep(t, Vec3::new(p.x - x, 0.0, p.z - z).normalize_or(Vec3::X), Stuff::Trunk);
            }
        }
        best
    }
}
fn valley() -> Shapes {
    Shapes { ground: Some((-1.7, Stuff::Grass)), walls: vec![(110.0, -1.0, 80.0), (-150.0, 1.0, 80.0)], ..Shapes::default() }
}
fn wood() -> Shapes {
    let mut trunks = Vec::new();
    for i in -12..=12 {
        for j in -12..=12 {
            let (x, z) = (i as f32 * 5.0 + 1.3 * ((i * j) % 3) as f32, j as f32 * 5.0 + 1.1 * ((i + j) % 2) as f32);
            if x * x + z * z > 4.0 {
                trunks.push((x, z, 0.3));
            }
        }
    }
    Shapes { ground: Some((-1.7, Stuff::Soil)), trunks, leaves: Some(9.0), ..Shapes::default() }
}
fn cockpit() -> Shapes {
    Shapes { boxes: vec![(Vec3::new(-1.2, -1.0, -3.0), Vec3::new(1.2, 0.8, 1.5), Stuff::Cabin, true)], ..Shapes::default() }
}

#[test]
fn eyes_shut_a_valley_a_wood_and_a_cockpit_are_told_apart() {
    let (v, w, c) = (room(&EARTH, &valley()), room(&EARTH, &wood()), room(&EARTH, &cockpit()));
    let last = |r: &sound::echoes::Room| r.taps[..r.n].iter().map(|t| t.late).fold(0.0, f32::max);
    let early = |r: &sound::echoes::Room| r.taps[..r.n].iter().filter(|t| t.late < 0.05).count();
    println!(
        "valley {:.2} s ×{:.2} last {:.2}; wood {:.2} s ×{:.2} early {}; cockpit {:.2} s ×{:.2}",
        v.tail,
        v.tail_gain,
        last(&v),
        w.tail,
        w.tail_gain,
        early(&w),
        c.tail,
        c.tail_gain
    );
    // A cockpit: shut all round, short, close, strong.
    assert!(c.tail < 0.5 && c.tail_gain > 0.3 && last(&c) < 0.02);
    // A valley: open above, its walls' echoes come back late.
    assert!(last(&v) > 0.5 && v.tail_gain < 0.15);
    // A wood: many echoes close by from its trunks, duller than the cockpit's metal.
    assert!(early(&w) >= 6 && w.bright < c.bright && last(&w) < 0.5);
    // And heard so, through the mixer: a key's echoes alone.
    let late = |shapes: &Shapes| {
        let mut m = Mixer::new(Ears::Headphones(HEADS[1]), sound::RATE, Arc::new(Clips::default()));
        m.order(Order::Room(room(&EARTH, shapes)));
        m.order(Order::Start(0, Gen::Hit(Hit::new(HitKind::Clunk, 1, sound::RATE)), Placing { send: 1.0, ..HERE }));
        let x = channel(&render(&mut m, 1.5, |_, _| {}), 2, 0);
        let at = |a: f32, b: f32| level(&x[(a * sound::RATE) as usize..(b * sound::RATE) as usize]);
        (at(0.0, 0.2), at(0.55, 1.0))
    };
    let (cv, cw, cc) = (late(&valley()), late(&wood()), late(&cockpit()));
    println!("rendered (first, late): valley {cv:?} wood {cw:?} cockpit {cc:?}");
    assert!(cv.1 > cc.1 + 6.0 && cv.1 > cw.1, "the valley's walls answer late");
    assert!(cc.0 > cv.0 && cc.0 > cw.0, "the cockpit rings close");
}

#[test]
fn behind_a_ridge_a_sound_comes_over_the_top_duller_and_quieter() {
    let ridge = Shapes { ground: Some((-1.7, Stuff::Soil)), boxes: vec![(Vec3::new(-50.0, -1.7, 28.0), Vec3::new(50.0, 7.0, 34.0), Stuff::Rock, false)], ..Shapes::default() };
    let at = Vec3::new(0.0, 0.0, 60.0);
    let (open, hid) = (way(at, 90.0, 0.0, &EARTH, &Nothing), way(at, 90.0, 0.0, &EARTH, &ridge));
    assert!(hid.spl < open.spl - 6.0 && hid.cut < 4000.0 && hid.dir.y > 0.1, "{open:?} {hid:?}");
    // Half hidden by a trunk: duller and quieter, not cut.
    let trunk = Shapes { trunks: vec![(0.6, 10.0, 0.4)], ..Shapes::default() };
    let half = way(Vec3::new(0.0, 0.0, 20.0), 90.0, 0.0, &EARTH, &trunk);
    let clear = way(Vec3::new(0.0, 0.0, 20.0), 90.0, 0.0, &EARTH, &Nothing);
    assert!(half.hidden > 0.0 && half.hidden < 1.0 && half.spl < clear.spl && half.spl > clear.spl - 6.0, "{half:?}");
}

#[test]
fn no_sound_goes_without_air_and_thin_air_is_quiet_and_dull() {
    let at = Vec3::new(3.0, 0.0, 4.0);
    assert_eq!(way(at, 90.0, 0.0, &NO_AIR, &Nothing).spl, UNHEARD);
    let mars = Air { density: 0.02, speed: 240.0, celsius: -60.0, damp: 0.0, under_water: false };
    let (e, m) = (way(at, 90.0, 0.0, &EARTH, &Nothing), way(at, 90.0, 0.0, &mars, &Nothing));
    assert!(e.spl - m.spl > 15.0, "{} {}", e.spl, m.spl);
    // (Far off, the damp air has taken the highs.)
    assert!(EARTH.keeps(1000.0) < 6000.0 && EARTH.keeps(10.0) > 15000.0);
    // (Late by the way: a third of a second over 100 m.)
    assert!((way(Vec3::Z * 100.0, 90.0, 0.0, &EARTH, &Nothing).late - 0.29).abs() < 0.01);
    // And under the sea, what is in the air above is faint and dull.
    let wet = Air { under_water: true, ..EARTH };
    assert!(way(at, 90.0, 0.0, &wet, &Nothing).cut <= 500.0);
    // A room with no air sends nothing back.
    let r = room(&NO_AIR, &cockpit());
    assert!(r.n == 0 && r.tail_gain == 0.0);
    let mut m = Mixer::new(Ears::Headphones(HEADS[1]), sound::RATE, Arc::new(Clips::default()));
    // (Through one's own body alone.)
    m.order(Order::Start(0, Gen::Take(sound::treads::tread(sound::foley::Ground::Rock, sound::treads::Act::Heel, 1, sound::RATE)), Placing { body: 1.0, ..HERE }));
    let x = channel(&render(&mut m, 0.5, |_, _| {}), 2, 0);
    assert!(level(&x) > -60.0, "one's steps heard through the body");
}
