//! Rapids and falls (world/rules/steps.wgsl; docs/rust-plan/24, RW5), and where the frozen lands' own shapes are (world/rules/forms.wgsl), asked of the rules alone: no world is made.
#![allow(clippy::unwrap_used)]
use base::bytemuck::Zeroable;
use base::num::{F8, I8, M8, V3, V4};
use world::given::{Frame, Lattices, Map_, World_};
use world::ground::{eight, one};

/// How steep a river falls, m/m; its steps' height by their size (`STEP_LEAST_`, `STEP_TIMES_`).
const FALLS: [f32; 6] = [0.004, 0.015, 0.04, 0.09, 0.2, 0.5];
fn high(size: i32) -> f32 {
    0.12 * 3f32.powi(size)
}
/// What its rules read, all of it empty: these ask for none.
struct Nothing(Box<Frame>, Box<World_>, Box<Lattices>, Box<Map_>, [V4<f32>; 1], [u32; 1]);
impl Nothing {
    fn new() -> Nothing {
        Nothing(Box::new(Frame::zeroed()), Box::new(World_::zeroed()), Box::new(Lattices::zeroed()), Box::new(Map_::zeroed()), [V4::all(0.0)], [0])
    }
    fn one(&self) -> one::State<'_> {
        one::State::new(&self.0, &self.1, &self.2, &self.3, &self.4, &self.4, &self.4, &self.5)
    }
}

/// A river whose line falls evenly falls by steps: never up again, never over its line, and with no break; over half of its fall on a fifth of its way, once it is steep.
#[test]
fn water_falls_by_steps_and_never_climbs() {
    let of = Nothing::new();
    let mut s = of.one();
    const BY: f32 = 1e-4;
    for size in 0..5 {
        for (fall, bow) in FALLS.into_iter().flat_map(|f| [(f, 0.0), (f, 0.18)]) {
            let (mut before, mut drops) = (f32::NAN, Vec::new());
            for i in 0..120_000 {
                let at = 11.0 + BY * i as f32;
                let down = s.stepDown_(at, bow, fall, high(size), size);
                let stands = at - down.x;
                assert!(down.x > -1e-4, "over its line by {} at {at}, size {size}, fall {fall}", -down.x);
                if before.is_finite() {
                    let up = stands - before;
                    assert!(up > -2e-5, "it climbs {} on its way down at {at}, size {size}, fall {fall}", -up);
                    assert!(up < 0.15, "a break of {up} at {at}, size {size}, fall {fall}");
                    drops.push(up);
                }
                before = stands;
            }
            drops.sort_by(|a, b| b.total_cmp(a));
            let (all, steep) = (drops.iter().sum::<f32>(), drops[..drops.len() / 5].iter().sum::<f32>());
            assert!((all - 12.0).abs() < 1.6, "it falls {all} for 12 of its line");
            assert!(fall < 0.03 || steep > 0.5 * all, "size {size}, fall {fall}: {steep} of {all} on a fifth of its way");
        }
    }
}

/// None where it hardly falls, the higher the steeper and the wider it is; one step in five of a wide river a true fall, all of them where it runs down a wall, none on gentle ground.
#[test]
fn its_steps_are_as_its_fall_and_its_width() {
    let of = Nothing::new();
    let mut s = of.one();
    assert_eq!(s.stepsOf_(0.001, 10.0).y, 0.0);
    for half in [0.5, 3.0, 20.0] {
        let all: Vec<_> = FALLS.iter().map(|f| s.stepsOf_(*f, half)).collect();
        assert!(all.windows(2).all(|w| w[1].x >= w[0].x && w[1].y >= w[0].y), "half {half}");
        assert!(all.iter().all(|a| (0.12..=25.0).contains(&a.x) && a.y < 0.9));
    }
    let mut falls = |fall: f32| (0..2000).filter(|k| s.stepFace_(*k as f32, 3, fall, 3.0) > 2.5).count();
    let [gentle, steep, wall] = [0.015, 0.08, 0.45].map(&mut falls);
    println!("true falls of 2000 steps: {gentle}, {steep}, {wall}");
    assert!(gentle == 0 && (300..500).contains(&steep) && wall == 2000);
}

/// Eight places at once are answered as each alone.
#[test]
fn eight_places_answer_as_one() {
    let of = Nothing::new();
    let (mut alone, mut all) = (of.one(), eight::State::new(&of.0, &of.1, &of.2, &of.3, &of.4, &of.4, &of.4, &of.5));
    for i in 0..400 {
        let at = |k: usize| 7.0 + 0.013 * i as f32 + 1.7 * k as f32;
        let fall = |k: usize| FALLS[(i + k) % FALLS.len()];
        let got = all.stepDown_(M8::all(true), F8::of(core::array::from_fn(at)), F8::all(0.1), F8::of(core::array::from_fn(fall)), F8::all(high(2)), I8::all(2));
        for k in 0..8 {
            let one = alone.stepDown_(at(k), 0.1, fall(k), high(2), 2);
            assert_eq!([got.x, got.y, got.z].map(|v| v.array()[k].to_bits()), [one.x, one.y, one.z].map(f32::to_bits), "{i}, {k}");
        }
    }
}

/// How much of a frozen plain, a moor, a mire of mounds and a creeping hillside a place is comes and goes by degrees, whatever its year: a plain with summers over 18 °C ended there at once,
/// in a wall up to 11 m high (world 27, 67.67 S 66.91 E: ticket 203).
#[test]
fn a_frozen_land_ends_by_degrees() {
    let mut of = Nothing::new();
    of.1.ownForms_ = 1.0;
    let mut s = of.one();
    const BY: f32 = 0.05;
    let mut most = V4::all(0.0f32);
    for (mean, wets, steep) in (-80..=60).flat_map(|m| [(0.8, 0.0), (1.6, 0.0), (3.0, 0.03)].map(|(w, s)| (0.25 * m as f32, w, s))) {
        let mut last: Option<[f32; 4]> = None;
        for k in 0..800 {
            let summer = mean + BY * k as f32;
            s.formsTold_(mean, summer, wets, 0.25 * steep, steep);
            let now = [s.formsBy_.x, s.formsBy_.y, s.formsBy_.z, s.formsBy_.w];
            most = V4::new(most.x.max(now[0]), most.y.max(now[1]), most.z.max(now[2]), most.w.max(now[3]));
            if let Some(was) = last {
                let jump = (0..4).map(|n| (now[n] - was[n]).abs()).fold(0.0, f32::max);
                assert!(jump < 0.1, "a jump of {jump} at a mean of {mean}, a summer of {summer}, {wets} times its rain");
            }
            last = Some(now);
        }
    }
    assert!(most.x > 0.9 && most.y > 0.9 && most.z > 0.7 && most.w > 0.7, "each is somewhere: {most:?}");
}

/// A badland's ways and a stony desert's washes have no side cut off by a ruler: each was told by the ways that begin in the nine cells round a place alone, and one from farther off, whose side
/// reached over it, was let go of at a cell's edge, in a wall up to 12 m high and a bank 2 m high (ticket 189). Walked a quarter of a metre at a time.
#[test]
fn no_way_s_side_is_cut_off() {
    let mut of = Nothing::new();
    (of.1.ownForms_, of.1.R_) = (1.0, 6.4e6);
    let mut s = of.one();
    let up = V3::new(0.0, 1.0, 0.0);
    s.uphill_ = V3::new(0.02, 0.0, 0.013);
    let (mut bads, mut washes) = (0.0f32, 0.0f32);
    for line in 0..16 {
        let mut last: Option<[f32; 2]> = None;
        for k in 0..4000 {
            let (along, aside) = (0.25 * k as f32 - 500.0, 61.0 * line as f32 - 480.0);
            let q = if line % 2 == 0 { V3::new(along, 0.0, aside) } else { V3::new(aside, 0.0, along) };
            let p = s.sheetAt_(q, up);
            let now = [s.badlands_(q, up, p, 0.05 * line as f32, 0.25).x, s.washes_(q, up, p, 0.25).x];
            if let Some(was) = last {
                (bads, washes) = (bads.max((now[0] - was[0]).abs()), washes.max((now[1] - was[1]).abs()));
            }
            last = Some(now);
        }
    }
    println!("in a quarter of a metre a badland rises by {bads:.2} m at the most, a stony desert by {washes:.2}");
    assert!(bads < 1.2 && washes < 1.2, "a side cut off: {bads:.2} m in a badland, {washes:.2} in a stony desert");
}

/// A stony desert tells no place low and high at once: only a wall of rock and a badland's bare side are, and its beds' edges were painted as those, a pale line along both sides of each
/// (ticket 267). Its beds and its old dark ground are both met on the way.
#[test]
fn a_desert_s_bed_is_never_told_as_a_wall() {
    let mut of = Nothing::new();
    (of.1.ownForms_, of.1.R_) = (1.0, 6.4e6);
    let mut s = of.one();
    let up = V3::new(0.0, 1.0, 0.0);
    s.uphill_ = V3::new(0.02, 0.0, 0.013);
    let (mut beds, mut old, mut both) = (0, 0, 0.0f32);
    for line in 0..16 {
        for k in 0..4000 {
            let q = V3::new(0.25 * k as f32 - 500.0, 0.0, 61.0 * line as f32 - 480.0);
            let p = s.sheetAt_(q, up);
            let told = s.washes_(q, up, p, 0.25);
            beds += i32::from(told.y > 0.4);
            old += i32::from(told.z > 0.4);
            both = both.max(told.y.min(told.z));
        }
    }
    println!("{beds} places in a bed, {old} on old ground, told as both by {both:.3} at the most");
    assert!(beds > 1000 && old > 1000, "{beds} places in a bed, {old} on old ground");
    assert_eq!(both, 0.0, "a bed's edge told as a wall's");
}

/// Right beside a wall of rock a stony desert has no washed ground, whatever mix of low and high its edge comes to there: orange strokes ran along a cliff's foot and top (ticket 236).
/// Away from one, low ground is washed as before.
#[test]
fn no_washed_ground_lies_beside_a_wall() {
    let of = Nothing::new();
    let mut s = of.one();
    let mut washed = |told: V3<f32>, wall: f32| {
        (s.cw9_, s.cw15_, s.cw18_, s.fell_) = (1.0, 0.0, 0.0, 0.0);
        (s.formTold_.x, s.formTold_.y, s.rimOut_, s.besideWall_, s.noWash_) = (told.x, told.y, 0.0, wall, wall);
        s.formed_();
        s.cw15_
    };
    let mut most = 0.0f32;
    for i in 0..=20 {
        for j in 0..=20 {
            let told = V3::new(i as f32 / 20.0, j as f32 / 20.0, 0.0);
            assert_eq!(washed(told, 1.0), 0.0, "washed ground beside a wall, told {told:?}");
            most = most.max(washed(told, 0.0));
        }
    }
    assert!(most > 0.6, "a bed is washed ground: {most:.2} of it at the most");
}

/// A badland by a low coast, its ways drowned: its crests are round under water, though sharp on land, and what stands well over its shore stays as it was. Sharp under water too, they showed through a clear
/// sea as pale wedges with straight edges (ticket 275).
#[test]
fn a_drowned_badland_has_no_sharp_crest_under_water() {
    let mut of = Nothing::new();
    (of.1.ownForms_, of.1.R_) = (1.0, 6.4e6);
    let mut s = of.one();
    let up = V3::new(0.0, 1.0, 0.0);
    s.uphill_ = V3::new(0.02, 0.0, 0.013);
    const STEP: f32 = 0.5;
    const OVER: f32 = 4.0;
    // (How much the land's slope turns in half a metre, at the most, six metres under the water and more: as it is on land, then drowned; and how steeply its bed falls.)
    let (mut dry, mut wet, mut steps, mut dried) = (Vec::new(), Vec::new(), 0.0f32, 0.0f32);
    for line in 0..12 {
        let mut at = |over: f32, k: i32| {
            let q = V3::new(STEP * k as f32 - 300.0, 0.0, 53.0 * line as f32 - 300.0);
            let p = s.sheetAt_(q, up);
            s.badOver_ = over;
            s.badlands_(q, up, p, 0.4, 0.25).x
        };
        let land: Vec<f32> = (0..1200).map(|k| at(10000.0, k)).collect();
        let sea: Vec<f32> = (0..1200).map(|k| at(OVER, k)).collect();
        for (l, w) in land.iter().zip(&sea) {
            assert!(*l < 2.0 - OVER || (l - w).abs() < 1e-3, "two metres over the water it is as it was: {l} m, now {w}");
            // (The notches between its ribs, filled a little at its shore by what the waves wash off.)
            if *w >= -OVER {
                dried = dried.max(-OVER - l);
            }
        }
        let falls = |of: &[f32]| of.windows(2).map(|w| (w[1] - w[0]).abs() / STEP).fold(0.0f32, f32::max);
        steps = steps.max(falls(&sea) - falls(&land));
        for (of, to) in [(&land, &mut dry), (&sea, &mut wet)] {
            to.extend(of.windows(3).filter(|w| w[1] < -OVER - 6.0).map(|w| (w[0] + w[2] - 2.0 * w[1]).min(0.0).abs() / STEP));
        }
    }
    let most = |of: &mut Vec<f32>| {
        of.sort_by(f32::total_cmp);
        of[of.len() * 995 / 1000]
    };
    let (dry, wet) = (most(&mut dry), most(&mut wet));
    println!("a crest's slope turns by {dry:.2} in half a metre on land, by {wet:.2} under water; its bed is steeper by {steps:.2} at the most; dry land where water stood {dried:.2} m deep at the most");
    assert!(dried < 2.0, "its shore moved: dry land where water stood {dried:.2} m deep");
    assert!(steps < 1.0, "a step in its bed, steeper by {steps:.2} than any on land");
    assert!(wet < 0.5 * dry, "sharp under water: {wet:.2}, on land {dry:.2}");
}

/// A sheet of ice cracks open where it lies, never on a mountain's side too steep for it; a glacier does under such sides too, its ice level there. By the relief's own slope alone, ice was
/// painted in patches with toothed edges over a face of rock 50 degrees steep (ticket 278).
#[test]
fn no_crack_opens_in_a_face_of_rock() {
    let mut of = Nothing::new();
    (of.1.glaciers_, of.1.R_) = (1.0, 6.4e6);
    let mut s = of.one();
    let up = V3::new(0.0, 1.0, 0.0);
    // (The deepest met, over a square kilometre.)
    let mut deepest = |slope: f32, thick: f32| {
        s.uphill_ = V3::new(0.5 * slope, 0.0, 0.0);
        s.slopeWay_ = V3::new(0.5 * slope, 0.0, 0.0);
        let mut most = 0.0f32;
        for k in 0..40_000 {
            let q = V3::new(5.0 * (k % 200) as f32, 0.0, 5.0 * (k / 200) as f32);
            most = most.max(s.iceOpens_(q, up, thick, 200.0, -20.0, 0.03, 0.5, 5000.0));
        }
        most
    };
    let (level, face, glacier) = (deepest(0.1, 0.0), deepest(1.2, 0.0), deepest(1.2, 60.0));
    println!("cracks {level:.1} m deep in a level sheet, {face:.1} in a face of rock, {glacier:.1} in a glacier under one");
    assert!(level > 5.0 && glacier > 5.0, "cracks gone: {level:.1} m in a sheet, {glacier:.1} in a glacier");
    assert!(face <= 0.0, "a crack {face:.1} m deep in a face of rock");
}
