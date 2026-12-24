use base::stream::Stream;
use sound::calls::{Chorus, ChorusKind, Phrase, SongKind, call_of};
use sound::clips::{Clips, loudest};
use sound::craft::Engine;
use sound::foley::{GROUNDS, Hit, HitKind};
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
    for g in GROUNDS {
        v.push((format!("step {g:?}"), Gen::Hit(Hit::new(HitKind::Step(g, 0.5), 1, RATE)), 0.5));
    }
    for k in [HitKind::Cloth, HitKind::Gear, HitKind::Breath(true, 1.2), HitKind::Key, HitKind::Beep(1000.0, 0.2), HitKind::Clunk] {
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
        if !(l > -21.0 && l < -5.0) || peak > 1.6 || x.iter().any(|v| !v.is_finite()) {
            wrong.push(format!("{name}: {l:.1} dBFS, peak {peak:.2}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
