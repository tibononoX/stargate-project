//! Somebody dressed from skin to pack, layer by layer: each let fall on those under it.
use std::time::Instant;

use crate::body::{Body, Far};
use crate::drape::{Drape, outs};
use crate::measured::Measured;
use crate::sewn::{Pattern, Sewn};
use crate::sheet::{Fine, Sheet, Stuff};
use crate::uniform::{self, Light, triangles};
use crate::v::{P, Q};
use crate::{boots, cap, gear, jacket, trousers, vest};

/// How far apart the cloth's places are, from the first sewing to the last folds, m, and how long each falls, s.
const EACH: [(f32, f32); 3] = [(0.016, 1.6), (0.008, 0.8), (0.0045, 0.35)];
/// How far apart the light mesh's corners are, m.
const LIGHT: f32 = 0.021;

pub fn fallen(name: &str, pattern: &Pattern, on: &[(&Far, f32)], finest: f32) -> Sewn {
    let mut was: Option<Sewn> = None;
    for (k, (each, long)) in EACH.into_iter().enumerate().filter(|(k, e)| *k == 0 || e.0 >= finest * 0.99) {
        let from = Instant::now();
        let mut now = Sewn::of(pattern, each, was.as_ref(), &|_| Vec::new());
        let mut cloth = Drape::of(&now, each, on.iter().map(|(f, off)| (*f, off + each * 0.2)).collect());
        if k == 0 {
            // (Drawn together, then let fall.)
            cloth.rub = 0.02;
            cloth.run(0.7, 0.0, 12.0);
            cloth.run(0.6, 3.0, 6.0);
            cloth.rub = 0.3;
        }
        cloth.run(long, if k == 2 { 5.0 } else { 9.81 }, 5.0);
        println!("{name}: {} places {:.1} mm apart in {:.1?}; its sides off by {:.2} %", now.at.len(), each * 1000.0, from.elapsed(), cloth.strained() * 100.0);
        now.at = cloth.at;
        was = Some(now);
    }
    was.expect("a cloth")
}
/// A sewn garment drawn in by what is worn over it.
fn pressed(name: &str, mut s: Sewn, each: f32, on: &[(&Far, f32)], under: &Far) -> Sewn {
    let from = Instant::now();
    let mut cloth = Drape::of(&s, each, on.iter().map(|(f, off)| (*f, off + each * 0.2)).collect());
    cloth.under = Some((under, 0.004));
    cloth.run(0.45, 6.0, 8.0);
    println!("{name}, pressed, in {:.1?}; its sides off by {:.2} %", from.elapsed(), cloth.strained() * 100.0);
    s.at = cloth.at;
    s
}
pub struct Cloths {
    pub trousers: Sewn,
    pub vest: Sewn,
    /// The jacket worn alone, and under the vest.
    pub jacket: Sewn,
    pub under: Sewn,
}
pub struct Cuts {
    pub jacket: jacket::Cut,
    pub vest: vest::Cut,
    pub legs: [trousers::Half; 2],
    pub measured: Measured,
}
pub fn cloths(b: &Body, c: &Cuts, finest: f32) -> Cloths {
    let m = &c.measured;
    std::thread::scope(|s| {
        let legs = s.spawn(|| fallen("trousers", &trousers::pattern(b, m), &[(&b.far, 0.002)], finest));
        let over = s.spawn(|| fallen("vest", &vest::pattern(b, m, &c.vest), &[(&b.far, 0.019)], finest.max(0.008)));
        let coat = fallen("jacket", &jacket::pattern(b, m, &c.jacket), &[(&b.far, 0.004)], finest);
        let vest = over.join().expect("the vest");
        let t = triangles(&vest);
        let shell = Far::shell(&vest.at, &outs(&vest.at, &t), &t);
        let again = Sewn { at: coat.at.clone(), panels: coat.panels.iter().map(crate::sewn::Panel::again).collect() };
        let each = EACH.iter().map(|e| e.0).filter(|e| *e >= finest * 0.99).fold(1.0, f32::min);
        let under = pressed("jacket", again, each, &[(&b.far, 0.003)], &shell);
        Cloths { trousers: legs.join().expect("the trousers"), vest, jacket: coat, under }
    })
}
/// The four sewn garments, fine and light, ready for sheets to be cut from them.
pub struct Ready<'a> {
    pub fine: [Fine<'a>; 4],
    pub light: [Light; 4],
}
/// Which of `Ready`'s is which.
pub const TROUSERS: usize = 0;
pub const VEST: usize = 1;
pub const JACKET: usize = 2;
pub const UNDER: usize = 3;
pub fn patterns<'a>(b: &'a Body, c: &'a Cuts) -> [Pattern<'a>; 4] {
    let m = &c.measured;
    [trousers::pattern(b, m), vest::pattern(b, m, &c.vest), jacket::pattern(b, m, &c.jacket), jacket::pattern(b, m, &c.jacket)]
}
pub fn ready<'a>(patterns: &[Pattern; 4], cloths: [&'a Sewn; 4], out: &'a [Vec<P>; 4]) -> Ready<'a> {
    let fine: [Fine<'a>; 4] = std::array::from_fn(|k| Fine::of(cloths[k], &out[k]));
    let light = std::array::from_fn(|k| Light::of(&patterns[k], &fine[k], LIGHT, &|_| Vec::new()));
    Ready { fine, light }
}
/// Every sheet of what he wears.
pub struct Sheets<'a> {
    /// The jacket worn alone, then under the vest: the same sheets, elsewhere.
    pub jacket: Vec<Sheet<'a>>,
    pub under: Vec<Sheet<'a>>,
    /// The rest, the vest on.
    pub rest: Vec<Sheet<'a>>,
}
/// `hair`: its places, for the cap.
pub fn sheets<'a>(b: &'a Body, c: &'a Cuts, patterns: &[Pattern; 4], r: &'a Ready<'a>, hair: &[P]) -> Sheets<'a> {
    let (m, s) = (&c.measured, c.measured.size);
    let (fine, light) = (&r.fine, &r.light);
    let jacket = |k: usize| {
        let mut all = uniform::sheets("jacket", &patterns[k], &fine[k], &light[k], uniform::jacket_sews, uniform::jacket_stuff, uniform::on_jacket(&c.jacket, s), 50);
        all.push(uniform::zip("jacket", &fine[k], &light[k], [0.0, c.jacket.neck[1] - c.jacket.drop - c.jacket.open]));
        all
    };
    let (alone, under) = (jacket(JACKET), jacket(UNDER));
    let mut all = uniform::sheets("trousers", &patterns[TROUSERS], &fine[TROUSERS], &light[TROUSERS], uniform::trouser_sews, |_| (Stuff::Cotton, uniform::OLIVE), uniform::on_trousers([&c.legs[0], &c.legs[1]], s), 20);
    let vest = &fine[VEST];
    let on = move |ahead: bool, q: Q| vest.even(if !ahead { 0 } else if q[0] >= 0.0 { 1 } else { 2 }, q, 0.02);
    all.extend(uniform::sheets("vest", &patterns[VEST], vest, &light[VEST], uniform::vest_sews, |_| (Stuff::Nylon, gear::NYLON), Vec::new(), 80));
    all.push(uniform::zip("vest", vest, &light[VEST], [0.0, c.vest.neck[1] - c.vest.drop]));
    all.extend(gear::on_the_vest(on, c.vest.neck[1], s));
    for left in [true, false] {
        all.extend(boots::boot(b, m, left));
    }
    all.extend(cap::cap(&uniform::head(b, hair), b.joint("leftEye")[1] + 0.042 * s, uniform::OLIVE));
    all.push(uniform::shirt(b, m));
    let mut more = Vec::new();
    {
        let mut worn: Vec<(&[P], &[[u32; 3]])> = vec![(&b.at, &b.triangles)];
        worn.extend(under.iter().chain(&all).filter(|s| ["trousers", "jacket", "vest"].contains(&s.of)).map(|s| (s.at.as_slice(), s.flat.triangles.as_slice())));
        let worn = gear::Worn(worn);
        let belt = m.waist - 0.02 * s;
        more.extend(gear::belt(&worn, m, belt));
        more.extend(gear::holster(&worn, m, belt));
        more.extend(gear::device(&worn, m));
        more.extend(gear::pack(|q| on(false, q), &worn, m, c.vest.neck[1], uniform::OLIVE));
    }
    all.extend(more);
    Sheets { jacket: alone, under, rest: all }
}
