use base::stream::Stream;
use sound::calls::{Chorus, ChorusKind, Phrase, SongKind, call_of};
use sound::clips::{Clips, loudest};
use sound::craft::Engine;
use sound::foley::{GROUNDS, Hit, HitKind};
use sound::treads::{ACTS, Act, tread};
use sound::worn::{Breath, brush, cloth, gear};
use sound::made::*;
use sound::{BLOCK, RATE};

/// The jumper's, made as recordings are.
fn jumper() -> &'static Clips {
    static MADE: std::sync::OnceLock<Clips> = std::sync::OnceLock::new();
    MADE.get_or_init(|| Clips::default().made())
}
fn made(mut g: Gen, s: f32) -> Vec<f32> {
    let clips = jumper();
    let mut out = vec![0.0; (s * RATE) as usize / BLOCK * BLOCK];
    for b in out.chunks_mut(BLOCK) {
        g.fill(b, clips, RATE);
    }
    out
}
fn all() -> Vec<(String, Gen, f32)> {
    let mut v: Vec<(String, Gen, f32)> = vec![
        ("wind 6".into(), Gen::Wind(Wind::new(1, 6.0)), 10.0),
        ("wind 20".into(), Gen::Wind(Wind::new(1, 20.0)), 10.0),
        ("leaves 8".into(), Gen::Leaves(Leaves::new(2, 8.0, RATE)), 10.0),
        ("sea".into(), Gen::Sea(Sea::new(3, 9.0, RATE)), 10.0),
        ("surf".into(), Gen::Surf(Surf::new(4, 8.0, 0.7)), 10.0),
        ("river".into(), Gen::River(River::new(5, 0.6, RATE)), 10.0),
        ("bees".into(), Gen::Drone(Drone::new(DroneKind::Bees(220.0), 6, RATE)), 5.0),
        ("bladders".into(), Gen::Drone(Drone::new(DroneKind::Bladders([40.0, 60.0, 90.0, 0.0, 0.0]), 6, RATE)), 10.0),
        (
            "pipes".into(),
            Gen::Drone({
                let mut d = Drone::new(DroneKind::Pipes([200.0, 260.0, 330.0, 0.0, 0.0], 25.0), 6, RATE);
                d.wind = 15.0;
                d
            }),
            10.0,
        ),
        (
            "engine".into(),
            Gen::Engine({
                let mut e = Engine::new(jumper(), 0, false, 7, RATE);
                e.strain = 1.0;
                e.press = 1.0;
                e
            }),
            5.0,
        ),
    ];
    for k in
        [ChorusKind::Crickets, ChorusKind::Katydids, ChorusKind::Cicadas, ChorusKind::Grasshoppers, ChorusKind::Frogs, ChorusKind::Clicks, ChorusKind::Ticks, ChorusKind::Glass]
    {
        let c = call_of(k, &mut Stream::new(9, 1));
        v.push((format!("{k:?}"), Gen::Chorus(Chorus::new(c, 6, 9, RATE)), 12.0));
    }
    use SongKind::*;
    for (k, p) in [
        (Whistle, 2500.0),
        (Trill, 4000.0),
        (Warble, 3000.0),
        (Chirps, 4000.0),
        (Coo, 500.0),
        (Caw, 700.0),
        (Hoot, 400.0),
        (Churr, 1000.0),
        (Cry, 900.0),
        (Pipe, 2500.0),
        (Howl, 400.0),
        (Roar, 150.0),
        (Whoop, 350.0),
        (Bugle, 1000.0),
        (Bellow, 80.0),
        (Creak, 20.0),
        (Rattle, 50.0),
        (Clicks, 8.0),
        (Puff, 800.0),
        (Sigh, 500.0),
        (Scrape, 3000.0),
        (Grunt, 40.0),
        (Knock, 10.0),
        (Moan, 40.0),
        (Bat, 8000.0),
    ] {
        v.push((format!("{k:?}"), Gen::Phrase(Phrase::new(k, p, 3)), 13.0));
    }
    v.push(("behind the water".into(), Gen::Beyond(sound::beyond::Beyond::new(5)), 4.0));
    for g in GROUNDS {
        v.push((format!("step {g:?}"), Gen::Take(tread(g, Act::Heel, 1, RATE)), 0.5));
    }
    v.push(("a drop".into(), Gen::Take(sound::events::drop_of(1, RATE)), 0.4));
    v.extend([("cloth", cloth(1, RATE)), ("gear", gear(2, RATE)), ("a leg through grass", brush(1, RATE))].map(|(n, t)| (n.to_string(), Gen::Take(t), 0.5)));
    v.extend([(true, true), (false, true), (true, false), (false, false)].map(|way| (format!("breath {way:?}"), Gen::Breath(Breath::new(way, 1.2, 1)), 1.4)));
    for k in [HitKind::Key, HitKind::Beep(1000.0, 0.2), HitKind::Clunk] {
        v.push((format!("{k:?}"), Gen::Hit(Hit::new(k, 1, RATE)), 1.5));
    }
    v
}

#[test]
fn each_made_sound_is_kept_near_the_nominal_level() {
    let mut wrong = Vec::new();
    for (name, g, s) in all() {
        let x = made(g, s);
        let l = loudest(&x, RATE);
        let peak = x.iter().fold(0.0f32, |a, b| a.max(b.abs()));
        println!("{name:>14} {l:6.1} dBFS  peak {peak:.2}");
        // (A step's blow is short and stands far over the rest of it; the jumper's drive at its fullest is all power.)
        let step = name.starts_with("step");
        if !(l > if step { -23.0 } else { -21.0 } && l < -4.0) || peak > if step { 2.6 } else { 1.6 } || x.iter().any(|v| !v.is_finite()) {
            wrong.push(format!("{name}: {l:.1} dBFS, peak {peak:.2}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Its loudest twentieth of a second, about as the ear weighs it (26 dB off at 63 Hz, 16 at 125, 7 at 250), dBFS.
fn heard_as(x: &[f32]) -> f32 {
    let k = 1.0 - (-std::f32::consts::TAU * 280.0 / RATE).exp();
    let (mut a, mut b) = (0.0, 0.0);
    let y: Vec<f32> = x.iter().map(|x| {
        a += k * (x - a);
        let once = x - a;
        b += k * (once - b);
        once - b
    }).collect();
    let n = (0.05 * RATE) as usize;
    let most = y.windows(n).step_by(n / 5).map(|w| w.iter().map(|v| v * v).sum::<f32>()).fold(0.0, f32::max);
    sound::dsp::db((most / n as f32).sqrt())
}
/// Where a boot's sounds are kept, by that.
const BOOTS: f32 = -20.0;
#[test]
fn each_ground_and_act_is_as_loud() {
    let mut wrong = Vec::new();
    for g in GROUNDS {
        let off = ACTS.map(|act| {
            let all: Vec<f32> = (0..12).map(|seed| heard_as(&made(Gen::Take(tread(g, act, 31 * seed + 1, RATE)), 1.2))).collect();
            BOOTS - sound::dsp::db((all.iter().map(|d| 10f32.powf(d / 10.0)).sum::<f32>() / 12.0).sqrt())
        });
        println!("    [{}],", off.map(|d| format!("{d:.1}")).join(", "));
        if off.iter().any(|d| d.abs() > 1.5) {
            wrong.push(g);
        }
    }
    for (n, t) in [("cloth", (0..12).map(|s| cloth(s, RATE)).collect::<Vec<_>>()), ("gear", (0..12).map(|s| gear(s, RATE)).collect()), ("grass", (0..12).map(|s| brush(s, RATE)).collect())] {
        println!("{n}: {:?}", t.into_iter().map(|t| heard_as(&made(Gen::Take(t), 0.6)).round()).collect::<Vec<_>>());
    }
    println!("breaths: {:?}", [(true, true), (false, true), (true, false), (false, false)].map(|w| heard_as(&made(Gen::Breath(Breath::new(w, 1.2, 1)), 1.4)).round()));
    println!("a source: {} bytes", std::mem::size_of::<Gen>());
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn no_step_is_heard_twice_alike_and_each_begins_and_ends_with_no_click() {
    for g in GROUNDS {
        for act in ACTS {
            let one = |seed| {
                let t = tread(g, act, seed, RATE);
                let long = t.length();
                (made(Gen::Take(t), long + 0.05), long)
            };
            let ((a, long), (b, _)) = (one(1), one(2));
            assert!(a.iter().zip(&b).any(|(x, y)| (x - y).abs() > 0.02), "{g:?} {act:?}: the same twice");
            let end = (long * RATE) as usize;
            assert!(a[0].abs() < 1e-3 && a[end - 40..end].iter().all(|v| v.abs() < 0.02) && a[end + BLOCK..].iter().all(|v| *v == 0.0), "{g:?} {act:?}");
        }
    }
}
#[test]
fn hard_ground_is_struck_and_loose_ground_gives_way() {
    // (How much of a heel's sound over 1 kHz comes after its first 30 ms.)
    let after = |g| {
        let n = (0.03 * RATE) as usize;
        let of = |x: &[f32]| x.windows(2).map(|w| (w[1] - w[0]).powi(2)).sum::<f32>();
        (0..8).map(|s| made(Gen::Take(tread(g, Act::Heel, s, RATE)), 0.4)).map(|x| of(&x[n..]) / of(&x)).sum::<f32>() / 8.0
    };
    use sound::foley::Ground::*;
    let (hard, loose) = ([Rock, Stone, Ice].map(after), [Sand, Gravel, Litter, Snow].map(after));
    println!("after the first 30 ms: rock, stone, ice {hard:.2?}; sand, gravel, leaves, snow {loose:.2?}");
    assert!(hard.iter().all(|h| loose.iter().all(|l| h < l)), "{hard:?} {loose:?}");
}
