//! Somebody dressed from skin to pack, layer by layer: each let fall on those under it.
use std::time::Instant;

use crate::body::{Body, Far};
use crate::drape::{Drape, outs};
use crate::measured::Measured;
use crate::sewn::{Pattern, Sewn};
use crate::sheet::{Fine, Sheet, Stuff};
use crate::uniform::{self, Light, triangles};
use crate::v::{P, Q, add_k, scale};
use crate::{boots, cap, gear, jacket, trousers, vest};

/// How far apart the cloth's places are, from the first sewing to the last folds, m, and how long each falls, s.
const EACH: [(f32, f32); 3] = [(0.016, 1.6), (0.008, 0.8), (0.0045, 0.35)];
/// How far apart the light mesh's corners are, m.
const LIGHT: f32 = 0.021;

/// `level`: how high up its fronts and backs they are kept level while they are drawn together.
pub fn fallen(name: &str, pattern: &Pattern, on: &[(&Far, f32)], finest: f32, level: f32) -> Sewn {
    let mut was: Option<Sewn> = None;
    for (k, (each, long)) in EACH.into_iter().enumerate().filter(|(k, e)| *k == 0 || e.0 >= finest * 0.99) {
        let from = Instant::now();
        let mut now = Sewn::of(pattern, each, was.as_ref(), &|_| Vec::new());
        let mut cloth = Drape::of(&now, each, on.iter().map(|(f, off)| (*f, off + each * 0.2)).collect());
        if k == 0 {
            // (Drawn together, then let fall.)
            cloth.rub = 0.02;
            for p in now.panels.iter().filter(|p| p.name.starts_with("back") || p.name.starts_with("front")) {
                for (q, i) in p.flat.at.iter().zip(&p.of) {
                    cloth.level[*i as usize] |= q[1] < level;
                }
            }
            cloth.run(0.7, 0.0, 12.0);
            cloth.level.fill(false);
            // (And their lower edges while they begin to fall, or a stiff one turns in under itself.)
            for p in now.panels.iter().filter(|_| level.is_finite()).filter(|p| p.name.starts_with("back") || p.name.starts_with("front")) {
                for (q, i) in p.flat.at.iter().zip(&p.of) {
                    cloth.level[*i as usize] |= q[1] < 0.05;
                }
            }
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
    // (The collar stands over it.)
    for i in s.panels.iter().filter(|p| ["collar", "cuff left", "cuff right"].contains(&p.name)).flat_map(|p| &p.of) {
        cloth.free[*i as usize] = true;
    }
    for i in s.panels.iter().filter(|p| ["back", "front left", "front right"].contains(&p.name)).flat_map(|p| &p.of) {
        cloth.loose[*i as usize] = true;
    }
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
        let legs = s.spawn(|| fallen("trousers", &trousers::pattern(b, m), &[(&b.far, 0.002)], finest, f32::INFINITY));
        let over = s.spawn(|| fallen("vest", &vest::pattern(b, m, &c.vest), &[(&b.far, 0.019)], finest.max(0.008), c.vest.under - 0.02));
        let coat = fallen("jacket", &jacket::pattern(b, m, &c.jacket), &[(&b.far, 0.004)], finest, c.jacket.under - 0.02);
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
    let mut light: [Light; 4] = std::array::from_fn(|k| Light::of(&patterns[k], &fine[k], LIGHT, &|_| Vec::new()));
    // (The light jacket kept under the light vest: evened, one can come through the other.)
    let vest = (light[VEST].sewn.at.clone(), triangles(&light[VEST].sewn));
    let over = gear::Worn(vec![(&vest.0, &vest.1)]);
    let shell = Far::shell(&vest.0, &outs(&vest.0, &vest.1), &vest.1);
    let Light { sewn, out } = &mut light[UNDER];
    let collar: std::collections::HashSet<u32> = sewn.panels.iter().filter(|p| p.name == "collar").flat_map(|p| p.of.iter().copied()).collect();
    let trunk: std::collections::HashSet<u32> = sewn.panels.iter().filter(|p| ["back", "front left", "front right"].contains(&p.name)).flat_map(|p| p.of.iter().copied()).collect();
    for (i, (p, n)) in sewn.at.iter_mut().zip(out).enumerate().filter(|(i, _)| !collar.contains(&(*i as u32))) {
        let on_trunk = trunk.contains(&(i as u32));
        // (Its trunk by the nearest of the vest, whichever way its folds look; then along its own way out.)
        let (d, way) = shell.at(*p);
        if on_trunk && d > -0.006 && d < 0.07 {
            *p = add_k(*p, way, -d - 0.006);
        }
        let far = if on_trunk { 0.07 } else { 0.012 };
        let (within, without) = (over.out(*p, scale(*n, -1.0), far), over.out(*p, *n, 0.035));
        if within > 0.0 {
            *p = add_k(*p, *n, -within - 0.006);
        } else if without > 0.0 && without < 0.006 {
            *p = add_k(*p, *n, without - 0.006);
        }
    }
    // (Its cuffs a little off his wrists: the bone there is higher than a light cuff goes round.)
    for one in [JACKET, UNDER] {
        let Light { sewn, out } = &mut light[one];
        let cuffs: std::collections::HashSet<u32> = sewn.panels.iter().filter(|p| p.name.starts_with("cuff")).flat_map(|p| p.of.iter().copied()).collect();
        for i in cuffs {
            sewn.at[i as usize] = add_k(sewn.at[i as usize], out[i as usize], 0.003);
        }
    }
    Ready { fine, light }
}
/// The jacket's band, among its sheets.
const BAND: usize = 7;
/// What of the jacket the vest covers for good is left out: its trunk, all but a hand's breadth in from the vest's own edges.
fn unseen(jacket: &mut [Sheet], pattern: &Pattern, vest: &Sewn) {
    let triangles = triangles(vest);
    let edges: Vec<P> = vest.panels.iter().zip(&pattern.pieces).flat_map(|(p, piece)| p.flat.sides.iter().zip(&piece.sides).filter(|(_, s)| s.name == "hem" || s.name == "neck" || s.name.starts_with("hole")).flat_map(|(line, _)| line.iter().map(|i| vest.at[p.of[*i as usize] as usize]))).collect();
    let last = jacket.len() - 1;
    let shell = Far::shell(&vest.at, &outs(&vest.at, &triangles), &triangles);
    // (By the nearest of the vest: where that is its edge, the place is beside it, not under it.)
    let under = |p: P, most: f32| {
        let d = shell.at(p).0;
        let edge = edges.iter().map(|e| crate::v::length(crate::v::sub(*e, p))).fold(f32::INFINITY, f32::min);
        d > -0.07 && d < most && edge > d.abs() + 0.014 && edge > 0.028
    };
    for (k, s) in jacket.iter_mut().enumerate() {
        // (Of its sleeves, only what is well within.)
        let most = match k {
            0..3 => 0.012,
            3..5 => -0.004,
            k if uniform::ON_FRONTS.contains(&k) || k == last => 0.012,
            _ => continue,
        };
        let gone: Vec<bool> = s.at.iter().map(|p| under(*p, most)).collect();
        s.flat.triangles.retain(|t| !t.iter().all(|i| gone[*i as usize]));
    }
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
        all.push(uniform::lining(&fine[k], &light[k]));
        all.push(uniform::zip("jacket", &fine[k], &light[k], [0.0, c.jacket.neck[1] - c.jacket.drop - c.jacket.open]));
        all
    };
    let (alone, mut under) = (jacket(JACKET), jacket(UNDER));
    unseen(&mut under, &patterns[VEST], &light[VEST].sewn);
    let mut all = uniform::sheets("trousers", &patterns[TROUSERS], &fine[TROUSERS], &light[TROUSERS], uniform::trouser_sews, |_| (Stuff::Cotton, uniform::OLIVE), uniform::on_trousers([&c.legs[0], &c.legs[1]], s), 20);
    let vest = &fine[VEST];
    let on = move |ahead: bool, q: Q| vest.even(if !ahead { 0 } else if q[0] >= 0.0 { 1 } else { 2 }, q, 0.045);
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
        let belt = m.belted() + 0.02 * s;
        // (The belt goes round the trousers and the jacket's band: the cloth over it hangs over the belt.)
        let round = gear::Worn([(b.at.as_slice(), b.triangles.as_slice())].into_iter().chain(all.iter().filter(|s| s.of == "trousers").chain([&under[BAND]]).map(|s| (s.at.as_slice(), s.flat.triangles.as_slice()))).collect());
        more.extend(gear::belt(&round, m, belt));
        more.extend(gear::holster(&worn, m, belt));
        more.extend(gear::device(&worn, m));
    }
    all.extend(more);
    Sheets { jacket: alone, under, rest: all }
}
