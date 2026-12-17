//! A finer level's tile against today's, from today's own lists (tools/today/answers/tiles.ts): one cell at a time and eight, and how long.
#![allow(clippy::unwrap_used)]

use std::time::Instant;

use base::bytemuck::Zeroable;
use base::num::{F8, I8, M8, V2, V4, Wide};
use today::{Value, list, value};
use world::given::Tile_;
use world::tile::{eight, one};

const SIDE: usize = 66;
const CELLS: usize = SIDE * SIDE;

fn real(v: &Value) -> f32 {
    v.as_f64().or_else(|| v.as_str().and_then(|s| s.parse().ok())).unwrap() as f32
}
fn reals(v: &Value) -> Vec<f32> {
    v.as_array().unwrap().iter().map(real).collect()
}
fn four(v: &[f32]) -> V4<f32> {
    V4::new(v[0], v[1], v[2], v[3])
}
fn wholes(v: &Value) -> Vec<i32> {
    reals(v).iter().map(|v| *v as i32).collect()
}

fn numbers(v: &Value) -> Tile_ {
    let mut t = Tile_::zeroed();
    let at = wholes(&v["tile"]);
    t.tile = V4::new(at[0], at[1], at[2], at[3]);
    (t.standing, t.sunward) = (four(&reals(&v["standing"])), four(&reals(&v["sunward"])));
    for (k, (a, s)) in v["plateAt"].as_array().unwrap().iter().zip(v["plateSpin"].as_array().unwrap()).enumerate() {
        (t.plateAt[k], t.plateSpin[k]) = (four(&reals(a)), four(&reals(s)));
    }
    for (l, rects) in v["rects"].as_array().unwrap().iter().enumerate() {
        for (k, r) in rects.as_array().unwrap().iter().enumerate() {
            let r = wholes(r);
            t.rects[3 * l + k] = V4::new(r[0], r[1], r[2], r[3]);
            t.rectsAt[3 * l + k] = V4::new(r[4], r[5], 0, 0);
        }
    }
    for (k, f) in wholes(&v["finer"]).into_iter().enumerate() {
        t.finer[k].x = f;
    }
    let g = wholes(&v["districtG"]);
    t.districtG = V4::new(g[0], g[1], g[2], 0);
    let two = |n: &str| V2::new(wholes(&v[n])[0], wholes(&v[n])[1]);
    (t.volcanoes, t.fans, t.mouths) = (two("volcanoes"), two("fans"), two("mouths"));
    let ice = reals(&v["ice"]);
    t.ice = V2::new(ice[0], ice[1]);
    macro_rules! told { ($f:ident: $($n:ident)*) => { $(t.$n = $f(&v[stringify!($n)]) as _;)* } }
    told!(real: G radiusKm cellM cellRad step faceSide peak lapse level spread tropics lastJet spin);
    told!(real: size saltN own plates streams domesG beside);
    t
}

/// Land, water, and the three rivers beside, a cell after another.
type Made = [Vec<[f32; 4]>; 5];

fn by_one(t: &Tile_, planes: &[V4<f32>], lists: &[V4<f32>], summers: &[f32]) -> Made {
    let mut s = one::State::new(t, planes, lists, summers);
    let mut out: Made = Default::default();
    for k in 0..CELLS {
        s.tileCell((k % SIDE) as i32, (k / SIDE) as i32);
        for (o, v) in out.iter_mut().zip([s.land_, s.water_, s.beside_[0], s.beside_[1], s.beside_[2]]) {
            o.push([v.x, v.y, v.z, v.w]);
        }
    }
    out
}

fn by_eight(t: &Tile_, planes: &[V4<f32>], lists: &[V4<f32>], summers: &[f32]) -> Made {
    let mut s = eight::State::new(t, planes, lists, summers);
    let mut out: Made = core::array::from_fn(|_| vec![[0.0; 4]; CELLS]);
    for b in 0..SIDE {
        for a in (0..SIDE).step_by(8) {
            let lanes = (SIDE - a).min(8);
            s.tileCell(M8::of(core::array::from_fn(|k| k < lanes)), i32::lanes(|k| (a + k.min(lanes - 1)) as i32) as I8, b as i32);
            for (o, v) in out.iter_mut().zip([s.land_, s.water_, s.beside_[0], s.beside_[1], s.beside_[2]]) {
                let parts = [v.x, v.y, v.z, v.w].map(F8::array);
                for k in 0..lanes {
                    o[b * SIDE + a + k] = parts.map(|p| p[k]);
                }
            }
        }
    }
    out
}

/// What each number is, how far apart is a little, and how many cells of a hundred may be further: today's card against today's processor is held so too.
const NAMES: [(&str, f32); 8] = [("height, m", 1.0), ("warmth", 0.15), ("rain", 0.01), ("mountains", 0.01), ("surface, m", 1.0), ("river", 0.01), ("salt", 0.01), ("gravel", 0.01)];

#[test]
fn a_tile_is_today_s_by_one_and_by_eight() {
    let Some(folder) = today::folder() else { return println!("today's answers are not here") };
    let (mut took, mut tiles, mut over, mut most, mut sum) = ([0.0; 2], 0, [0usize; 8], [0f32; 8], [0f64; 8]);
    let mut beside = [0usize; 3];
    for seed in [3000, 114, 41, 6, 86, 161, 107, 66] {
        let planes: Vec<V4<f32>> = list::<[f32; 4]>(&format!("maps/{seed}/planes.f32")).unwrap().iter().map(|v| four(v)).collect();
        let summers: Vec<f32> = list(&format!("maps/{seed}/plan.summers.f32")).unwrap();
        for e in std::fs::read_dir(folder.join(format!("maps/{seed}"))).unwrap().flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let Some(tile) = name.strip_suffix(".numbers.json") else { continue };
            let at = format!("maps/{seed}/{tile}");
            let t = numbers(&value(&format!("{at}.numbers.json")).unwrap());
            let lists: Vec<V4<f32>> = list::<[f32; 4]>(&format!("{at}.lists.f32")).unwrap().iter().map(|v| four(v)).collect();
            let (land, water): (Vec<[f32; 4]>, Vec<[f32; 4]>) = (list(&format!("{at}.land.f32")).unwrap(), list(&format!("{at}.water.f32")).unwrap());
            let from = Instant::now();
            let a = by_one(&t, &planes, &lists, &summers);
            took[0] += from.elapsed().as_secs_f64();
            let from = Instant::now();
            let b = by_eight(&t, &planes, &lists, &summers);
            took[1] += from.elapsed().as_secs_f64();
            tiles += 1;
            assert!(a.iter().flatten().flatten().map(|v| v.to_bits()).eq(b.iter().flatten().flatten().map(|v| v.to_bits())), "{at}: eight are not as one");
            let mut here = [0usize; 8];
            for c in 0..CELLS {
                for k in 0..8 {
                    let (was, is) = if k < 4 { (land[c][k], a[0][c][k]) } else { (water[c][k - 4], a[1][c][k - 4]) };
                    let d = (was - is).abs();
                    here[k] += usize::from(!(d <= NAMES[k].1));
                    most[k] = most[k].max(d);
                    sum[k] += f64::from(d);
                }
            }
            // (The rivers beside: how far off, as wide, as deep, by the same number. Four numbers a cell, after the water seen.)
            for c in 0..CELLS {
                for r in 0..3 {
                    let (was, is) = (water[(r + 1) * CELLS + c], a[2 + r][c]);
                    beside[0] += 1;
                    beside[1] += usize::from((was[0] - is[0]).abs() > 1.0 || was[3] != is[3]);
                    beside[2] += usize::from((was[1] / 128.0).floor() != (is[1] / 128.0).floor() || (was[2] / 64.0 - is[2] / 64.0).abs() > 8.0);
                }
            }
            (0..8).for_each(|k| over[k] += here[k]);
            if here[0] * 200 > CELLS {
                println!("{at}: {here:?} cells off");
            }
        }
    }
    let cells = (tiles * CELLS) as f64;
    println!("{tiles} tiles; a tile by one {:.1} ms, by eight {:.1} ms", took[0] * 1000.0 / tiles as f64, took[1] * 1000.0 / tiles as f64);
    for (k, (name, little)) in NAMES.iter().enumerate() {
        println!("  {name}: {:.1e} on average, {:.1e} at most, {:.3} % over {little}", sum[k] / cells, most[k], 100.0 * over[k] as f64 / cells);
    }
    println!("  rivers beside: {} of {} elsewhere, {} of another width or bed", beside[1], beside[0], beside[2]);
    assert!(beside[1] * 500 < beside[0] && beside[2] * 500 < beside[0], "rivers beside");
    for (k, (name, _)) in NAMES.iter().enumerate() {
        assert!((over[k] as f64) < 0.005 * cells, "{name}: {} cells off", over[k]);
    }
}
