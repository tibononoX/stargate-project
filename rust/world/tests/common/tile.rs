use base::bytemuck::Zeroable;
use base::num::{V2, V4};
use today::Value;
use world::given::Tile_;

fn real(v: &Value) -> f32 {
    v.as_f64().or_else(|| v.as_str().and_then(|s| s.parse().ok())).unwrap() as f32
}
fn reals(v: &Value) -> Vec<f32> {
    v.as_array().unwrap().iter().map(real).collect()
}
pub fn four(v: &[f32]) -> V4<f32> {
    V4::new(v[0], v[1], v[2], v[3])
}
fn wholes(v: &Value) -> Vec<i32> {
    reals(v).iter().map(|v| *v as i32).collect()
}

/// A tile's numbers as the answers tell them, by the rule's names.
pub fn numbers(v: &Value) -> Tile_ {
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
