//! The water worked out as it runs near the eye (draw/src/ran.rs), held to what is known of real water: it stays still where nothing moves it, none is made or lost, a front that breaks
//! runs as fast and stands as high as it should, the sea's own waves come in whole and nothing goes back.
mod common;

use draw::ran::asked;
use world::moment::Chart;
use world::moment::ran::{APART, Ask, SIDE};
use world::moment::waves::{self, Body, Raising, Swell, Waves};

const PULL: f64 = 9.81;
const STEP: f64 = 0.02;
/// How far a point is from the middle, m, along one side.
fn off(k: usize) -> f64 {
    (k as f64 + 0.5 - SIDE as f64 / 2.0) * APART
}
/// One value a point, by where it lies, m. (Its first point is the chart's nought: the lists hold it as it lies.)
fn all<T>(of: impl Fn(f64, f64) -> T) -> Vec<T> {
    (0..SIDE * SIDE).map(|k| of(off(k % SIDE), off(k / SIDE))).collect()
}
/// All of it the net's own, nothing lost but at its rim.
fn ask(steps: u32) -> Ask {
    let middle = (SIDE as f64 / 2.0 * APART) as f32;
    let mut ask = Ask { first: [0, 0, 0, 0], eye: [middle; 4], stood: [0.0, 0.0, 0.0, 1.0], comes: [1.0, 0.0, 50.0, 60.0], steps: [steps, 0, 0, 0], ..Default::default() };
    ask.stepped(STEP, PULL);
    ask.loses = [0.0; 4];
    ask
}
fn calm() -> (waves::Ask, waves::Told) {
    Default::default()
}

/// Ten minutes over a bed of hollows and islets: not a millimetre.
#[test]
fn still_water_stays_still() {
    let Some(card) = common::card(false) else { return };
    let beds = all(|x, z| [(1.2 + 2.2 * (x / 7.0).sin() * (z / 11.0).cos() + 0.4 * (x * 1.7 + z).sin()) as f32, 0.0]);
    let water: Vec<[f32; 4]> = beds.iter().map(|b| [b[0].clamp(0.0, 4.0), 0.0, 0.0, 0.0]).collect();
    let (mut most, mut swiftest) = (0.0f32, 0.0f32);
    let mut run = |_: usize, now: Vec<[f32; 4]>| {
        for (a, b) in now.iter().zip(&water) {
            most = most.max((a[0] - b[0]).abs());
            swiftest = swiftest.max(a[1].abs().max(a[2].abs()));
        }
    };
    asked(&card.device, &card.queue, &beds, &water, (0..300).map(|_| (ask(100), calm(), None)), 100, &mut run).expect("asked");
    println!("{} mm off at the most, {} mm/s", 1000.0 * most, 1000.0 * swiftest);
    assert!(most < 0.001 && swiftest < 0.001, "{most} m, {swiftest} m/s");
}

/// A heap of water let go over a rough bed: as much of it after, and it lies down.
#[test]
fn no_water_is_made_or_lost() {
    let Some(card) = common::card(false) else { return };
    let beds = all(|x, z| [(1.5 + 0.5 * (x / 5.0).sin() * (z / 4.0).cos() - 2.0 * (-((x - 25.0).powi(2) + z * z) / 60.0).exp()) as f32, 0.0]);
    let still: Vec<f32> = beds.iter().map(|b| b[0].max(0.0)).collect();
    let water: Vec<[f32; 4]> = still.iter().zip(all(|x, z| 2.0 * (-(x * x + z * z) / 50.0).exp())).map(|(s, more)| [s + more as f32, 0.0, 0.0, 0.0]).collect();
    let much = |w: &[[f32; 4]]| w.iter().zip(&still).map(|(w, s)| f64::from(w[0] - s)).sum::<f64>();
    let begun = much(&water);
    let mut told = Vec::new();
    asked(&card.device, &card.queue, &beds, &water, (0..10).map(|_| (ask(50), calm(), None)), 2, |_, now| {
        assert!(now.iter().all(|w| w[0] >= 0.0 && w[0].is_finite()), "none under nought");
        told.push((much(&now) / begun, now.iter().zip(&still).map(|(w, s)| w[0] - s).fold(0.0, f32::max)));
    })
    .expect("asked");
    println!("how much of it there is, how high it stands: {told:.5?}");
    assert!(told.iter().all(|(much, _)| (much - 1.0).abs() < 1e-3), "{told:?}");
    assert!(told[4].1 < 0.4, "it lies down");
}

/// A dam that goes at once, over water that stands lower: the front runs as fast, and the water behind it stands as high, as Stoker worked out (1957).
#[test]
fn a_front_runs_as_a_real_one() {
    let Some(card) = common::card(false) else { return };
    let (high, low) = (2.0f64, 0.5f64);
    let beds = all(|_, _| [1.0f32, 0.0]);
    let water = all(|x, _| [if x < 0.0 { high } else { low } as f32, 0.0, 0.0, 0.0]);
    // How high it stands between: what the falling water brings is what the front takes on.
    let speeds = |m: f64| (2.0 * ((PULL * high).sqrt() - (PULL * m).sqrt()), (m - low) * (PULL * (m + low) / (2.0 * m * low)).sqrt());
    let (mut a, mut b) = (low, high);
    for _ in 0..60 {
        let m = 0.5 * (a + b);
        let (falls, front) = speeds(m);
        if falls > front { a = m } else { b = m }
    }
    let (between, runs) = (a, speeds(a).0 * a / (a - low));
    let s = 8.0;
    asked(&card.device, &card.queue, &beds, &water, (0..4).map(|_| (ask(100), calm(), None)), 4, |_, now| {
        let row = &now[SIDE / 2 * SIDE..][..SIDE];
        let front = (0..SIDE).rev().find(|k| off(*k) < 90.0 && f64::from(row[*k][0]) > 0.5 * (between + low)).map(off).expect("a front");
        let stands = f64::from(row[SIDE / 2 + (0.6 * runs * s / APART) as usize][0]);
        let over = (0..SIDE).filter(|k| off(*k).abs() < 80.0).map(|k| f64::from(row[k][0])).skip(SIDE / 4).fold(0.0, f64::max);
        println!("the front {front:.2} m off for {:.2}, {stands:.3} m behind it for {between:.3}, {over:.3} at the most", runs * s);
        assert!((front / (runs * s) - 1.0).abs() < 0.04 && (stands / between - 1.0).abs() < 0.03);
    })
    .expect("asked");
}

fn sea(time: f64) -> Waves {
    let raising = Raising { wind: 5.0, to: [1.0, 0.0, 0.0], storm: [0.0; 3], sea: 2e5, lake: 900.0, on_lake: 0.0, swell: Swell { to: [1.0, 0.0, 0.0], long: 60.0, high: 0.4 } };
    let chart = Chart::default();
    Waves::told_outright(raising, Body { radius: 6e6, pull: PULL, push: 1.0, seed: 3 }, &chart, chart.way([0.0; 2], 6e6), time)
}
/// A reef's edge, as steep as a roof and aslant of its points: the waves come in over it with no teeth. (Handed over by depth alone, within a point or two, it was all teeth.)
#[test]
fn a_reef_s_edge_has_no_teeth() {
    let Some(card) = common::card(false) else { return };
    let (c, s) = (0.35f64.cos(), 0.35f64.sin());
    let beds = all(|x, z| [(1.0 - (x * c + z * s)).clamp(0.9, 12.0) as f32, 0.0]);
    let water: Vec<[f32; 4]> = beds.iter().map(|b| [b[0].clamp(0.0, 4.0), 0.0, 0.0, 0.0]).collect();
    let teeth = |wide: bool| {
        let mut asks = ask(5);
        asks.joined(sea(100.0).high_there());
        if !wide {
            asks.loses[2] = 0.0;
        }
        let waves = |k: usize| {
            let w = sea(100.0 + k as f64 * 5.0 * STEP);
            (w.ask, w.told)
        };
        let (mut rough, mut high, mut sum) = (0.0, 0.0, 0.0);
        asked(&card.device, &card.queue, &beds, &water, (0..400).map(|k| (asks, waves(k), None)), 20, |k, now| {
            if k < 100 {
                return;
            }
            let over = |x: usize, z: usize| f64::from(now[z * SIDE + x][0]) - f64::from(water[z * SIDE + x][0]);
            for z in SIDE / 2 - 80..SIDE / 2 + 80 {
                for x in (0..SIDE).filter(|x| (-4.0..2.0).contains(&(off(*x) * c + off(z) * s))) {
                    // (What goes up and down from one point to the next along the edge, beside all that stands there.)
                    rough += (over(x, z - 1) - 2.0 * over(x, z) + over(x, z + 1)).powi(2) / 16.0;
                    high += over(x, z).powi(2);
                    sum += 1.0;
                }
            }
        })
        .expect("asked");
        ((rough / sum).sqrt(), (high / sum).sqrt())
    };
    let ([was, high_was], [is, high]) = (<[f64; 2]>::from(teeth(false)), <[f64; 2]>::from(teeth(true)));
    println!("teeth of {:.1} mm on waves of {:.0} by depth alone, {:.1} on {:.0} as it is", 1000.0 * was, 1000.0 * high_was, 1000.0 * is, 1000.0 * high);
    assert!(is / high < 0.02 && is < 0.5 * was, "{is} on {high}, {was} on {high_was}");
}

/// A hill by the sea, whose land comes coarse at first: one slope from the sea to its top, its sea told as high as it. None of it is poured out there, and as the finer comes the sea lies still
/// at its foot; told so by land that is not known to be coarse, it runs up no higher than a wave could. (A hill by world 3000's shore lay under water, 2027-01-01.)
#[test]
fn land_that_comes_finer_is_not_flooded() {
    let Some(card) = common::card(false) else { return };
    let ground = |x: f64| (0.25 * (x - 20.0)).clamp(-6.0, 15.0);
    let above = |coarse: bool, known: bool| -> Vec<[f32; 4]> {
        let off = |k: usize| 2.0 * (k as f64 + 0.5) - 768.0;
        let high = |x: f64| if coarse { ((x + 40.0) / 8.0).clamp(0.0, 15.0) } else { ground(x).max(0.0) };
        (0..768 * 768).map(|k| [-ground(off(k % 768)), high(off(k % 768)) + (-ground(off(k % 768))).min(0.0), 1.0, if coarse && known { -290.0 } else { 290.0 }].map(|v| v as f32)).collect()
    };
    let none = (vec![[-1e6f32, 0.0]; SIDE * SIDE], vec![[0.0f32; 4]; SIDE * SIDE]);
    let tall = 0.5;
    let ends = |known: bool| {
        let (coarse, fine) = (above(true, known), above(false, known));
        let mut asks = ask(5);
        asks.joined(tall);
        asks.stood[2] = 1.0;
        let frames = (0..150).map(|k| (asks, calm(), Some(if k < 50 { coarse.clone() } else { fine.clone() })));
        let (mut highest, mut moved) = (f64::MIN, 0.0f64);
        asked(&card.device, &card.queue, &none.0, &none.1, frames, 75, |_, now| {
            for (k, w) in now.iter().enumerate().filter(|(k, _)| off(k % SIDE).abs() < 90.0 && off(k / SIDE).abs() < 90.0) {
                let (much, x) = (f64::from(w[0]), off(k % SIDE));
                if much > 0.01 {
                    highest = highest.max(ground(x));
                }
                moved = moved.max((much - (-ground(x)).clamp(0.0, 4.0)).abs());
            }
        })
        .expect("asked");
        (highest, moved)
    };
    let (is, would) = (ends(true), ends(false));
    println!("wet to {:.2} m up, {:.3} m off its level at the most; the coarse land not known for it, {:.2} and {:.2}", is.0, is.1, would.0, would.1);
    assert!(is.0 < 0.0 && is.1 < 0.03, "{is:?}");
    assert!(would.0 > 0.0 && would.0 < 1.0 + 2.5 * tall + 0.1, "{would:?}");
}

/// The sea's waves over a bed that rises to a beach, handed over where the game does: they then stand as high as they should in water so deep (Green 1838; no higher than breaking lets
/// them, Thornton and Guza 1983), little goes back to the deep, and they run up the sand and down again.
#[test]
fn the_sea_s_waves_come_in() {
    let Some(card) = common::card(false) else { return };
    // One in twenty five, its still edge 60 m to the right.
    let deep = |x: f64| (60.0 - x) / 25.0;
    let beds = all(|x, _| [deep(x) as f32, 0.0]);
    let water: Vec<[f32; 4]> = beds.iter().map(|b| [b[0].clamp(0.0, 4.0), 0.0, 0.0, 0.0]).collect();
    let mut asks = ask(5);
    let waves = |k: usize| {
        let w = sea(100.0 + k as f64 * 5.0 * STEP);
        (w.ask, w.told)
    };
    let tall = sea(100.0).high_there();
    asks.joined(tall);
    let [near, far] = [asks.comes[2], asks.comes[3]].map(f64::from);
    // (Its rows of the middle, from 40 s on: how far from its level it stands on the mean of squares, by how deep it lies; how far up it runs.)
    let mut sums = vec![[0.0f64; 5]; SIDE];
    let mut edges: Vec<Vec<f64>> = vec![Vec::new(); 10];
    asked(&card.device, &card.queue, &beds, &water, (0..1500).map(|k| (asks, waves(k), None)), 5, |k, now| {
        assert!(now.iter().all(|w| w.iter().all(|v| v.is_finite())), "a number at {k}");
        if k < 400 {
            return;
        }
        let w = sea(100.0 + k as f64 * 5.0 * STEP);
        // (Those long enough for its points; not all of the moments, it is long to sum.)
        let strong: Vec<_> = if k % 50 == 4 { w.strongest(3000).into_iter().filter(|w| w.picture < 2).collect() } else { Vec::new() };
        for x in (0..SIDE).step_by(16).filter(|_| !strong.is_empty()) {
            let r = w.high(&strong, [off(x), 0.0], false);
            sums[x][3] += r * r;
            sums[x][4] += 1.0;
        }
        for (row, z) in (SIDE / 2 - 60..SIDE / 2 + 60).step_by(12).enumerate() {
            for (x, sum) in sums.iter_mut().enumerate() {
                let lies = deep(off(x)).min(4.0);
                if lies > 0.0 {
                    let high = f64::from(now[z * SIDE + x][0]) - lies;
                    (sum[0], sum[1], sum[2]) = (sum[0] + high, sum[1] + high * high, sum[2] + 1.0);
                }
            }
            edges[row].push(-deep((0..SIDE).rev().find(|x| now[z * SIDE + x][0] > 0.01).map_or(-100.0, off)));
        }
    })
    .expect("asked");
    let spread = |from: f64, to: f64| {
        let of: Vec<_> = (0..SIDE).filter(|k| off(*k) > -95.0 && (from..to).contains(&deep(off(*k)))).map(|k| sums[k][1] / sums[k][2] - (sums[k][0] / sums[k][2]).powi(2)).collect();
        4.0 * (of.iter().sum::<f64>() / of.len().max(1) as f64).sqrt()
    };
    for x in (0..SIDE).step_by(16) {
        let s = sums[x];
        println!("{:7.1} m, {:5.2} deep: level {:.3}, waves {:.2}, the ruled ones {:.2}", off(x), deep(off(x)), s[0] / s[2], 4.0 * (s[1] / s[2] - (s[0] / s[2]).powi(2)).max(0.0).sqrt(), 4.0 * (s[3] / s[4]).sqrt());
    }
    // (How high each wave runs, each time it is over the mean: the law below is of those, one in fifty higher.)
    let mut tops: Vec<f64> = Vec::new();
    for row in &edges {
        let mean = row.iter().sum::<f64>() / row.len() as f64;
        tops.extend(row.split(|e| *e <= mean).filter(|run| !run.is_empty()).map(|run| run.iter().copied().fold(f64::MIN, f64::max)));
    }
    tops.sort_by(f64::total_cmp);
    let (low, up) = (edges.iter().flatten().copied().fold(f64::MAX, f64::min), tops[(tops.len() - 1) * 49 / 50]);
    println!("waves {tall:.2} m high in the deep; what goes back there {:.2}; by 1.5 m of water {:.2}, 1.1 {:.2}, 0.8 {:.2}, 0.5 {:.2}, 0.25 {:.2}; the edge from {low:.2} to {up:.2} m up", spread(3.2, 4.0), spread(1.4, 1.6), spread(1.0, 1.2), spread(0.7, 0.9), spread(0.45, 0.55), spread(0.2, 0.3));
    // (As high as those ruled there on the whole, some 20 m either side of where they are handed over.)
    let ruled = 4.0 * ((200..320).step_by(8).filter(|k| k % 16 == 0).map(|k| sums[k][3] / sums[k][4]).sum::<f64>() / 8.0).sqrt();
    let should = (ruled * (far / near).powf(0.25)).min(0.6 * near);
    let come = spread(0.85 * near, near);
    println!("handed over from {far:.2} to {near:.2} m deep: {ruled:.2} m high before, {come:.2} after for {should:.2}; {} waves ran up", tops.len());
    assert!((0.7..1.35).contains(&(come / should)), "{come} of {should} m");
    assert!(spread(3.2, 4.0) < 0.4 * tall, "little goes back");
    // (Stockdale and others 2006: the highest runs, by the beach, the waves and how long they are.)
    let long = 60.0f64;
    let beach = 1.0 / 25.0;
    let runs = 1.1 * (0.35 * beach * (ruled * long).sqrt() + 0.5 * (ruled * long * (0.563 * beach * beach + 0.004)).sqrt());
    println!("the highest runs {up:.2} m up, {runs:.2} by the measured law");
    assert!((0.4..1.6).contains(&(up / runs)));
}
