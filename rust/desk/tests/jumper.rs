//! The puddle jumper in the program: parked by the gate of a world made from its seed, sat in, powered, lifted, flown; what is asked of it kept
//! and played again; up through the air into space.
#![allow(clippy::unwrap_used)]
mod common;

use std::path::PathBuf;

use base::jobs::Pool;
use common::shared::on_3000;
use desk::flown::Flown;
use desk::open;
use desk::start::From;
use desk::told::By;
use sim::beat::{Asked, MODE, ENGINE};
use world::worlds::Which;

/// By the gate of world 3000 at ten, the clock held at the beginning of time: how the tests of its flight begin.
fn at_ten() -> From {
    From { hour: Some(10.0), now: Some(0.0), ..From::default() }
}

/// So too, on a world of its own, for what is held to the last bit: on one flown over by other tests, a flight played again ended 0.01 mm off (2026-12-31).
fn on_its_own(test: impl FnOnce(&desk::card::Card, &Pool, &mut Flown, &mut draw::scene::Scene)) {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let window = (([320, 180], common::PLAIN), open::trust(&card, By::default(), &PathBuf::from("../cache")));
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &at_ten(), window.0, window.1).expect("a world");
    test(&card, &pool, &mut f, &mut scene);
}

/// Sat in, powered, lifted, put in flight mode and flown up and round: it climbs, banks, and the eye
/// goes with it from its seat; left, one stands up in it. All of it kept and played again ends at the same place to the bit.
#[test]
fn the_jumper_is_sat_in_flown_and_left() {
    on_its_own(|card, pool, f, scene| {
        f.settled(card, pool, scene).expect("settled");
        let on_foot = Asked { walks: true, pace: 1, ..Asked::default() };
        let ([x, _], _) = sim::craft::Craft::Jumper.numbers().spot;
        f.step(&on_foot);
        let ship = f.vessel(sim::craft::Craft::Jumper).expect("it is parked by the gate").0.flying.ship;
        // (It settles onto the slope as it is set down: some millimetres off its spot.)
        assert!(ship.asleep && !ship.on && (ship.at[0] - x).abs() < 0.05 && ship.at[1].abs() < 30.0, "{ship:?}");
        assert!(f.on_the_land(), "on foot by it");
        // (Sat in its pilot's seat at once: walking aboard to it is `person.rs`'s.)
        f.sit();
        f.keep();
        let sat = Asked { walks: true, ..Asked::default() };
        f.step(&Asked { does: ENGINE, ..sat });
        // (The view from its seat as high as his eyes are when his body is set down there, 1.33 m over its floor: it was 0.83, the owner's
        // play-through, 2026-12-21: "Sitting on pilot seat puts your view way too low".)
        let b = f.ship.as_ref().unwrap().flying.ship;
        // (Up along its own upright: it leans with the ground it rests on.)
        let [x, z] = f.over.under.chart.flat(f.at.up, f.over.radius());
        let over = forms::jumper::told::into_ship(&desk::boarding::parked_of(&b), [x, f.at.y, z], false)[1] - sim::ship::STANDS - forms::jumper::cabin::floor();
        println!("the eye from its pilot's seat {over:.3} m over its floor");
        assert!((over - 1.331).abs() < 0.01, "the eye from its pilot's seat {over:.2} m over its floor");
        for k in 0..900 {
            f.step(&Asked { fly: [0.0, 0.0, 1.0, 0.0, 0.0, 0.0], does: if k == 800 { MODE } else { 0 }, ..sat });
        }
        let b = f.ship.as_ref().unwrap().flying.ship;
        assert!(b.on && b.flies && !b.touching && b.at[1] - ship.at[1] > 7.0, "powered, lifted, in flight mode: {b:?}");
        // (Steered up and round, not its stick held for so long: held so, it went over onto its back and down to the land, and was as high at the end as it
        // happened to come off it, 2026-12-24.)
        let nose = sim::views::ways_in(f.ship.as_ref().unwrap().flying.ship.q)[2];
        let began = nose[0].atan2(nose[2]);
        for k in 0..3600 {
            let [yaw, pitch, roll] = steered(f, climbing(f, 0.5, began + 0.0006 * f64::from(k.min(1800))), false);
            f.step(&Asked { fly: [0.0, 0.0, 0.0, yaw, pitch, if (1200..1500).contains(&k) { 0.2 } else { roll }], throttle: 0.5, head: [0.2, -0.1], ..sat });
        }
        let (b, eye) = (f.ship.as_ref().unwrap().flying.ship, f.at);
        println!("after half a minute: {:.0} m up, {:.0} m/s, the eye rolled {:.2}", b.at[1], (b.v[0] * b.v[0] + b.v[1] * b.v[1] + b.v[2] * b.v[2]).sqrt(), eye.roll);
        assert!(b.at[1] > 500.0 && (eye.y - b.at[1]).abs() < 3.0 && eye.roll.abs() > 0.01, "it climbed, the eye with it, banked: {b:?} {eye:?}");
        f.step(&Asked { does: sim::beat::LEAVE, ..sat });
        assert!(!f.seated && f.walks && f.at.roll == 0.0);
        assert!(!f.on_the_land(), "up from its seat in flight, the world is seen as from the seat");
        let (kept, first) = (f.kept(), (f.ship.as_ref().unwrap().flying.ship, f.at));
        // (Begun again on the same world, as a run begins.)
        f.begun_as(&at_ten(), card, scene);
        f.settled(card, pool, scene).expect("settled");
        let again = f;
        again.step(&on_foot);
        again.sit();
        again.play(&kept);
        let b = again.ship.as_ref().unwrap().flying.ship;
        assert_eq!((b.at.map(f64::to_bits), b.q.map(f64::to_bits), again.at.up.map(f64::to_bits)), (first.0.at.map(f64::to_bits), first.0.q.map(f64::to_bits), first.1.up.map(f64::to_bits)), "played again, it ends elsewhere");
    });
}

/// Nose held straight up at full throttle, never on the ground again: through the air, kept from the planet's middle where space begins, in space
/// mode by itself, out past thirty radii among the stars; its sky's bodies told as play meets them.
#[test]
fn it_flies_up_into_space() {
    on_3000(at_ten(), [320, 180], |card, pool, f, scene| {
        f.settled(card, pool, scene).expect("settled");
        let sat = Asked { walks: true, ..Asked::default() };
        f.step(&sat);
        f.sit();
        f.step(&Asked { does: ENGINE, ..sat });
        for k in 0..900 {
            f.step(&Asked { fly: [0.0, 0.0, 1.0, 0.0, 0.0, 0.0], does: if k == 800 { MODE } else { 0 }, ..sat });
        }
        // (Steered up, not its stick pulled for so long: 700 beats of it turned the nose over onto its back and down into the land, so that it flew up
        // or not by how it bounced there, 2026-12-22.)
        let up = f.at.up;
        let (mut stages, mut most) = ([None; 3], 0f64);
        for k in 0..30_000 {
            let [yaw, pitch, roll] = steered(f, up, false);
            f.step(&Asked { fly: [0.0, 0.0, 0.0, yaw, pitch, roll], throttle: 1.0, ..sat });
            let s = f.ship.as_ref().unwrap();
            let fl = &s.flying;
            assert!(!fl.ship.touching, "beat {k}: on the ground again: {:?}", fl.ship);
            most = most.max(fl.drive);
            for (stage, there) in stages.iter_mut().zip([fl.aloft.is_some(), fl.space.is_some(), fl.far.is_some()]) {
                *stage = stage.or(there.then_some(k));
            }
            assert!(f.at.y.is_finite() && f.at.up.iter().all(|c| c.is_finite()), "beat {k}: {:?}", f.at);
            if fl.far.is_some() {
                break;
            }
        }
        let s = f.ship.as_ref().unwrap();
        let said: Vec<String> = s.bodies().iter().map(|b| format!("{:?} {:.3e} m off, {:.0} km across", b.key, (b.at[0] * b.at[0] + b.at[1] * b.at[1] + b.at[2] * b.at[2]).sqrt(), b.radius / 500.0)).collect();
        println!("kept from its middle at beat {:?}, space mode at {:?}, among the stars at {:?}; its drive {:.2e} m/s at the most; {:.3e} m up\n{}", stages[0], stages[1], stages[2], most, f.at.y, said.join("\n"));
        assert!(stages.iter().all(Option::is_some) && most > 1e5, "{stages:?}");
        assert!(f.at.y > 29.0 * f.over.radius(), "the eye went with it");
    });
}

/// Its pilot's view and its hull from outside, up at night from the gate (ticket 97: the cabin was black in space, its lit panels too, and its hull). In
/// its planet's shadow its panels show; out in the sun its cabin and its panels do, and its hull from the side the sun is on.
#[test]
fn its_cabin_and_its_hull_show_in_space() {
    let from = From { hour: Some(23.0), now: Some(0.0), ..From::default() };
    on_3000(from, [640, 360], |card, pool, f, scene| {
        f.settled(card, pool, scene).expect("settled");
        let sat = Asked { walks: true, ..Asked::default() };
        f.step(&sat);
        f.sit();
        f.step(&Asked { does: ENGINE, ..sat });
        // (How many pixels of a hundred are lit, over 24 of 255; how bright its lit panel is in the view's lower right corner, of 255; and written to look at,
        // where asked.)
        let mut shown = |f: &mut Flown, name: &str| {
            f.settled(card, pool, scene).expect("settled");
            // (As many as its edges are smoothed over, and some.)
            for _ in 0..16 {
                let mut encoder = card.device.create_command_encoder(&Default::default());
                assert!(scene.draw(&card.queue, &mut encoder, None, None), "a program is missing");
                card.queue.submit([encoder.finish()]);
            }
            let picture = draw::pictures::read(&card.device, &card.queue, scene.picture()).expect("read");
            if let Some(to) = std::env::var_os("STARGATE_LOOK") {
                std::fs::write(PathBuf::from(to).join(format!("{name}.rgba")), &picture).expect("written");
            }
            let lit = picture.chunks(4).filter(|p| p[..3].iter().any(|&c| c > 24)).count();
            let share = 100.0 * lit as f64 / (picture.len() / 4) as f64;
            let panel = (0..40 * 180).map(|k| 4 * ((k / 180) * 640 + 460 + k % 180)).map(|p| f64::from(*picture[p..p + 3].iter().max().unwrap())).sum::<f64>() / 7200.0;
            println!("{name}: {share:.2} % lit, its panel {panel:.2}, {:.0} km up, sun {:.2}", f.at.y / 1000.0, common::sun_of(f));
            (share, panel)
        };
        for k in 0..900 {
            f.step(&Asked { fly: [0.0, 0.0, 1.0, 0.0, 0.0, 0.0], does: if k == 800 { MODE } else { 0 }, ..sat });
        }
        let (_, by_night) = shown(f, "night");
        let up = f.at.up;
        let climb = |f: &mut Flown, till: &dyn Fn(&Flown) -> bool| {
            for _ in 0..30_000 {
                if till(f) {
                    return;
                }
                let [yaw, pitch, roll] = steered(f, up, false);
                f.step(&Asked { fly: [0.0, 0.0, 0.0, yaw, pitch, roll], throttle: 1.0, ..sat });
            }
            panic!("not there: {:.0} m up", f.at.y);
        };
        climb(f, &|f| f.at.y > 130_000.0);
        assert!(common::sun_of(f) < 0.01, "in its shadow");
        let (lamps, dark) = shown(f, "shadow");
        climb(f, &|f| common::sun_of(f) > 0.99 && f.at.y > 130_000.0);
        let (bright, sunlit) = shown(f, "sun");
        // (From outside, a quarter turn further round it each time.)
        f.step(&Asked { does: sim::beat::VIEW, throttle: 1.0, ..sat });
        let hull: Vec<f64> = (0..4).map(|k| {
            let head = [f64::from(k) * std::f64::consts::FRAC_PI_2 + 1e-3, 0.0];
            for _ in 0..30 {
                f.step(&Asked { head, throttle: 1.0, ..sat });
            }
            shown(f, &format!("outside{k}")).0
        }).collect();
        assert!(by_night > 40.0 && dark > 40.0, "its panel in the shadow: {dark:.2} of 255, {by_night:.2} in a flight by night");
        // (Against its shadow: how much of it the sun lights goes by the side it comes from, 3.8 to 6.9 % more as it is rolled right round, and black it is none.)
        assert!(bright > lamps + 2.5 && sunlit > 40.0, "its cabin in the sun: {bright:.2} % lit, {lamps:.2} in the shadow, its panel {sunlit:.2} of 255");
        assert!(hull.iter().copied().fold(0.0, f64::max) > 1.0, "its hull: {hull:.2?} % lit");
    });
}

/// A way that climbs so much (the sine of it) over the land where it is, so far round, radians (the land's frame).
fn climbing(f: &Flown, up: f64, round: f64) -> [f64; 3] {
    let (chart, b) = (&f.over.under.chart, &f.ship.as_ref().unwrap().flying.ship);
    let frame = chart.frame(chart.way([b.at[0], b.at[2]], f.over.radius()));
    let flat = (1.0 - up * up).sqrt();
    [0, 1, 2].map(|k| flat * round.sin() * frame[0][k] + up * frame[1][k] + flat * round.cos() * frame[2][k])
}

/// A hand that steers its nose at a way (the land's frame), wings level if asked: what it asks of the jumper's turns.
fn steered(f: &Flown, to: [f64; 3], level: bool) -> [f64; 3] {
    let fl = &f.ship.as_ref().unwrap().flying;
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let (q, d, up) = match fl.aloft {
        Some(a) => (a.q, to, a.p),
        None => {
            let frame = f.over.under.chart.frame(f.over.under.chart.way([fl.ship.at[0], fl.ship.at[2]], f.over.radius()));
            (fl.ship.q, [dot(frame[0], to), dot(frame[1], to), dot(frame[2], to)], [0.0, 1.0, 0.0])
        }
    };
    let (r, long) = (sim::ship::matrix_of(q), dot(up, up).sqrt());
    let (d, up) = (sim::ship::into(&r, d), sim::ship::into(&r, up.map(|c| c / long)));
    [(-2.0 * d[0].atan2(d[2])).clamp(-1.0, 1.0), (2.0 * d[1].atan2(d[0].hypot(d[2]))).clamp(-1.0, 1.0), if level { (-2.0 * up[0]).clamp(-1.0, 1.0) } else { 0.0 }]
}

/// A flight from a gate's world to one of its moons, as far as it was flown: whether it landed; what its pictures told.
struct Flight {
    f: Flown,
    landed: bool,
    seen: Watch,
}

/// What a flight's pictures tell: its land drawn beside one's own in so many beats, how much each such frame differed from the one before (of
/// 255, a pixel's colour on the mean), and the first frame after the switch from the last before it; how many pixels of that last frame were lit.
/// After the switch: the frames in view and those with the world left drawn beside, till its ball stood for it; then that frame against the one
/// before, and the frames' steps after the switch.
#[derive(Default)]
struct Watch {
    beside: usize,
    last: Option<Vec<u8>>,
    steps: Vec<f64>,
    switch: Option<f64>,
    shown: usize,
    after: (usize, usize),
    to_ball: Option<f64>,
    later: Vec<f64>,
    /// Over the pixels lit in either: the frame the ball stood for it in against the one before, and the frame before that against its own;
    /// the mean and the most, of 255.
    lit_off: [(f64, u8); 2],
    lit_was: (f64, u8),
    /// Each beat's time, ms (the beat, the grounds, the draw, sent; the card not waited for); the world beside made whole: how long that took,
    /// and the beat it was in, ms.
    beats: Vec<f64>,
    slowest: String,
    whole: Option<(f64, f64)>,
    /// The pages of its land baked for afar the world left had before the switch, and has beside after it.
    far: Option<(usize, usize)>,
    /// How far the eye is open in the switch's frame, by the one before it.
    eye: Option<f64>,
}

impl Watch {
    /// How long a beat took, ms: the slowest one's parts kept, and the one another world was made whole in.
    fn took(&mut self, f: &Flown, took: f64) {
        if self.beats.iter().all(|b| *b < took) {
            let mut parts: Vec<_> = f.parts.iter().map(|p| (p.2.as_secs_f64() * 1000.0, *p.0)).collect();
            parts.sort_by(|a, b| b.0.total_cmp(&a.0));
            self.slowest = parts.iter().take(3).map(|(ms, name)| format!("{name} {ms:.1}")).collect::<Vec<_>>().join(", ");
        }
        self.beats.push(took);
        if let Some(p) = f.parts.iter().find(|p| *p.0 == desk::ahead::WHOLE) {
            self.whole = Some((p.2.as_secs_f64() * 1000.0, took));
        }
    }
    /// A frame drawn (`gone`: the switches before its beat; `down`: the flight comes down on the moon, nothing watched after the switch).
    fn drawn(&mut self, f: &Flown, card: &desk::card::Card, scene: &draw::scene::Scene, gone: u32, down: bool) {
        // (From its first beat on: it was nowhere then, a frame of 200 ms.)
        assert!(f.eyes_beside().all(|at| at.up.iter().all(|v| v.is_finite()) && at.y.is_finite()), "an eye over a world beside is nowhere");
        let (switched, after) = (gone == 0 && f.others.gone == 1, gone == 1 && !down);
        // (After the switch, while the world left is drawn beside, the frames it is in view; once it is not, its ball stands for it.)
        let ball = after && self.to_ball.is_none() && !f.drawn_beside() && !f.beside_unseen() && self.after.1 > 0;
        if after && self.to_ball.is_none() && !ball {
            self.after = (self.after.0 + usize::from(!f.beside_unseen()), self.after.1 + usize::from(f.drawn_beside()));
        }
        if !(f.drawn_beside() || switched || after) {
            return;
        }
        let now = draw::pictures::read(&card.device, &card.queue, scene.picture()).expect("read");
        let off = self.last.as_ref().map(|was: &Vec<u8>| was.iter().zip(&now).map(|(a, b)| f64::from(a.abs_diff(*b))).sum::<f64>() / now.len() as f64);
        match (switched, off) {
            (true, Some(d)) => self.switch = Some(d),
            (false, Some(d)) if gone == 0 && f.drawn_beside() => self.steps.push(d),
            (false, Some(d)) if ball => {
                self.to_ball = Some(d);
                self.lit_off = [self.last.as_ref().map_or((0.0, 0), |was| common::lit_off(was, &now)), self.lit_was];

            }
            (false, Some(d)) if after => {
                self.later.push(d);
                self.lit_was = self.last.as_ref().map_or((0.0, 0), |was| common::lit_off(was, &now));
            }
            _ => {}
        }
        self.beside += usize::from(f.drawn_beside() && gone == 0);
        if switched {
            // (How much of the last picture before is lit ground: the moon's, there only as its own scene drew it.)
            self.shown = self.last.as_ref().map_or(0, |was| was.chunks(4).filter(|p| p[..3].iter().map(|&c| u32::from(c)).sum::<u32>() > 3 * 64).count());
        }
        self.last = (!switched).then_some(now);
    }
}

fn length(v: [f64; 3]) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

/// Its programs' texts changed, none kept by the card used (`COLD=1`): as on a player's first start after an update.
fn cold() -> Option<u32> {
    std::env::var_os("COLD").map(|_| std::process::id())
}
/// While another world is being made, a beat as long as the player's: the flight, run faster, would be there before its programs, which take what
/// they take (ticket 34: some seconds on a first start). So too, for two minutes in all (`left`, s), while it is made and its land is not laid in yet: its
/// squares are jobs of the pool's, which a busy computer has late (ticket 224: the moon was come to before its land).
fn in_its_time(f: &Flown, began: std::time::Instant, left: &mut f64) {
    let waits = *left > 0.0 && f.others.gone == 0 && f.scenes_beside().next().is_some() && !f.drawn_beside();
    if f.others.making() || waits {
        let rest = std::time::Duration::from_secs_f64(8.0 / 120.0).saturating_sub(began.elapsed());
        std::thread::sleep(rest);
        *left -= rest.as_secs_f64();
    }
}

/// Whether another world is being made still, for an eye that waits there: its beats go on, its world's clock does not. All its programs made anew after a shader's change
/// take some minutes on a busy computer: cut short by the test's end, none of them was ever kept, and it failed again each time (2026-12-27).
fn made_yet(f: &Flown, from: std::time::Instant) -> bool {
    let makes = f.others.making() && from.elapsed().as_secs() < 600;
    if makes {
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    makes
}

/// Whether the ball of the planet left has had its time: the jobs that make it ready take theirs whatever the frames take, so that past the frames that are enough on a computer left alone, it is
/// by the clock, from when it was turned away from.
/// Looked at till its ball's ground is there, which is asked for in view alone: a busy computer had it turned away from before, for ever.
fn is_late(f: &Flown, after: &mut usize, turned: &mut std::time::Instant) -> bool {
    if *after < 960 || f.balls_there() || turned.elapsed().as_secs() > 120 {
        *after += 1;
    } else {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let after = *after;
    if after < 960 {
        *turned = std::time::Instant::now();
    } else if after > 4800 {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    after > 4800 && turned.elapsed() > std::time::Duration::from_secs(120)
}
/// From the gate's world up into space, to its biggest moon or its smallest (`smallest`); its frame takes the jumper, which comes down and lands
/// on it (`down`; else so many beats after the switch it ends).
fn to_a_moon(card: &desk::card::Card, pool: &Pool, seed: u32, smallest: bool, down: bool) -> Flight {
    let from = From { hour: Some(10.0), now: Some(0.0), ..From::default() };
    let trust = open::trust(card, By { salt: cold(), ..By::default() }, &PathBuf::from("../cache"));
    let (mut f, mut scene) = Flown::new(card, pool, Which::gate(seed), &from, ([320, 180], common::PLAIN), trust).expect("a world");
    // (To a small moon, the land alone, no tree and no jumper drawn: its pictures compare the land and the sky.)
    f.bare = smallest;
    f.settled(card, pool, &mut scene).expect("settled");
    let sat = seated(&mut f);
    let (began, mut landed, mut said) = (std::time::Instant::now(), false, Vec::new());
    let (mut seen, mut sky, mut after, mut lit, mut turned) = (Watch::default(), desk::skyward::Skyward::default(), 0, false, began);
    let (mut waits, mut held) = (120.0, std::time::Duration::from_secs(120));
    for k in 0..90_000usize {
        let (turn, mut near) = (std::time::Instant::now(), false);
        let s = f.ship.as_ref().unwrap();
        let (b, fl, r) = (s.flying.ship, &s.flying, f.over.radius());
        let at = fl.aloft.map_or_else(|| f.over.under.chart.way([b.at[0], b.at[2]], r).map(|c| c * (r + b.at[1])), |a| a.p);
        let high = (at[0] * at[0] + at[1] * at[1] + at[2] * at[2]).sqrt() - r;
        let up = at.map(|c| c / (r + high));
        let ahead = [up[1] * 0.9 - up[2] * 0.1, up[2] * 0.3 - up[0] * 0.9, up[0] * 0.1 - up[1] * 0.3];
        let kept = if fl.far.is_some() { "among the stars" } else if fl.aloft.is_some() { "from its middle" } else { "on the chart" };
        let (mut a, over) = (sat, s.high);
        if f.others.gone == 0 {
            // (Up, into flight mode, then at the moon.)
            let moons = s.bodies().iter().filter(|o| matches!(o.key, sim::space::Which::Moon(_)));
            let moon = if smallest { moons.min_by(|x, y| x.radius.total_cmp(&y.radius)) } else { moons.max_by(|x, y| x.radius.total_cmp(&y.radius)) }.copied();
            match moon.filter(|_| b.flies) {
                Some(m) => {
                    // (Straight up till clear of its world, then at the moon. A small one from its sunlit side, first at a place twelve of its
                    // radii sunward of it, then at it; neared slowly, its world made ahead meanwhile: a full throttle is at it before.)
                    let sun = s.bodies().iter().find(|o| o.key == sim::space::Which::Sun).map_or(m.at, |o| o.at);
                    let sunward = [sun[0] - m.at[0], sun[1] - m.at[1], sun[2] - m.at[2]];
                    let aim = if smallest && !lit { [0, 1, 2].map(|i| m.at[i] + 12.0 * m.radius * sunward[i] / length(sunward)) } else { m.at };
                    let at_it = [aim[0] - at[0], aim[1] - at[1], aim[2] - at[2]];
                    lit |= smallest && length(at_it) < 2.0 * m.radius;
                    let to = if high < 1.5 * r { up } else { at_it };
                    let off = length([m.at[0] - at[0], m.at[1] - at[1], m.at[2] - at[2]]).min(length(at_it));
                    let [yaw, pitch, roll] = steered(&f, to, false);
                    near = smallest && off < 30.0 * m.radius;
                    (a.fly, a.throttle) = ([0.0, 0.0, 0.0, yaw, pitch, roll], if near { 0.02 } else { 1.0 });
                }
                None => (a.fly[2], a.does) = (1.0, if high > 12.0 && !b.flies { MODE } else { 0 }),
            }
        } else if !down {
            // (After it, round to the planet left, which is drawn beside whenever it is in view, from the first frame.)
            if is_late(&f, &mut after, &mut turned) || (after > 960 && seen.to_ball.is_some()) {
                break;
            }
            // (Then away from it: out of the view, its ball stands for it.)
            a.fly = round_to_the_planet_left(&f, at, after > 960).map_or(a.fly, |[yaw, pitch, roll]| [0.0, 0.0, 0.0, yaw, pitch, roll]);
        } else if b.flies && s.high.is_none_or(|h| h > 150.0) {
            // (Down at its middle; from three kilometres, along its ground and sinking, wings level.)
            let far = s.high.is_none_or(|h| h > 3000.0);
            let to = if far { up.map(|c| -c) } else { [0, 1, 2].map(|i| ahead[i] - 0.4 * up[i]) };
            let [yaw, pitch, roll] = steered(&f, to, !far);
            (a.fly, a.throttle) = ([0.0, 0.0, 0.0, yaw, pitch, roll], if far { 1.0 } else { 0.0 });
        } else {
            let [yaw, pitch, roll] = steered(&f, ahead, true);
            (a.fly, a.does) = ([0.0, 0.0, -1.0, yaw, pitch, roll], if b.flies { MODE } else { 0 });
            if b.touching && b.on {
                landed = true;
                break;
            }
        }
        // (By the small moon it holds still till that one's land is laid in, two minutes at the most: a busy computer had it come to before, ticket 297.)
        let holds = near && !held.is_zero() && f.scenes_beside().next().is_some() && !f.drawn_beside();
        if !holds {
            f.step(&a);
        }
        if k % 8 == 0 {
            // (A beat as the window has it: the sky told the grounds kept, the world's beat, then the grounds the sky asks for made.)
            let (gone, timed) = (f.others.gone, std::time::Instant::now());
            let (left, far, open) = (f.over.light.sky.system.me as u32, f.over.land.afar.pages(), f.over.light.open()[1]);
            let mut encoder = card.device.create_command_encoder(&Default::default());
            sky.tell(&mut f);
            let there = f.beat(card, pool, &mut scene, &mut encoder, 8.0 / 120.0).expect("a beat");
            sky.beat((&card.device, &card.queue, &mut encoder), pool, &mut scene, &f, 320).expect("the grounds");
            if there {
                scene.draw(&card.queue, &mut encoder, None, None);
            }
            card.queue.submit([encoder.finish()]);
            f.sent(&mut scene);
            card.device.poll(wgpu::PollType::Poll).expect("drawn");
            let took = timed.elapsed().as_secs_f64() * 1000.0;
            seen.took(&f, took);
            in_its_time(&f, timed, &mut waits);
            if gone < f.others.gone {
                seen.far = f.far_beside(left).map(|(kept, _)| (far, kept));
                seen.eye = Some(f.over.light.open()[1] / open);
            }
            seen.drawn(&f, card, &scene, gone, down);
        }
        if holds {
            held = held.saturating_sub(turn.elapsed());
        }
        if k % 6000 == 0 {
            said.push(format!("{:4.0} s: {:.3e} m up ({:.0?} over the ground), on {:?}, {}", k as f64 / 120.0, high, over, f.over.place().mapped.facts.which.body, kept));
        }
    }
    println!("{}\nin {:.0} s of the clock", said.join("\n"), began.elapsed().as_secs_f64());
    let tail = &seen.steps[seen.steps.len().saturating_sub(8)..];
    let w = &seen;
    println!("its land drawn beside in {} beats, the last frames off the one before by {tail:.2?} of 255; the switch's {:.2?}; {} pixels lit", w.beside, w.switch, w.shown);
    let mut sorted = w.beats.clone();
    sorted.sort_by(f64::total_cmp);
    let (median, slowest) = (sorted.get(sorted.len() / 2).copied().unwrap_or(0.0), sorted.last().copied().unwrap_or(0.0));
    println!("the world beside made whole in {:.1?} ms, the beat it was in {:.1?} ms; the beats' median {median:.1} ms, the slowest {slowest:.1} ({})", w.whole.map(|w| w.0), w.whole.map(|w| w.1), w.slowest);
    println!("after it, the world left drawn beside in {} frames of the {} it was in view, then its ball by {:.2?} (the frames after the switch {:.2?}); over the lit pixels, that frame {:.2?}, the one before {:.2?}", w.after.1, w.after.0, w.to_ball, w.later, w.lit_off[0], w.lit_off[1]);
    Flight { f, landed, seen }
}

/// Sat in the jumper's seat, its power on: what is asked of the controls then.
fn seated(f: &mut Flown) -> Asked {
    let sat = Asked { walks: true, ..Asked::default() };
    f.step(&sat);
    f.sit();
    f.step(&Asked { does: ENGINE, ..sat });
    sat
}

/// The way round to the planet left, after the switch, or away from it: one's own is the moon now (`Home`), it the nearest of the others.
fn round_to_the_planet_left(f: &Flown, at: [f64; 3], away: bool) -> Option<[f64; 3]> {
    let off = |o: &sim::space::Body| length([0, 1, 2].map(|i| o.at[i] - at[i]));
    let planets = f.ship.as_ref()?.bodies().iter().filter(|o| matches!(o.key, sim::space::Which::Planet(_)));
    let p = planets.min_by(|x, y| off(x).total_cmp(&off(y)))?;
    Some(steered(f, [0, 1, 2].map(|i| if away { at[i] - p.at[i] } else { p.at[i] - at[i] }), false))
}

/// The phase's measure, in the program: from the gate's world up into space, to its biggest moon, whose own world is made ahead as it is
/// neared; its frame takes the jumper, which comes down and lands on it.
#[test]
fn it_flies_to_a_moon_and_lands_on_it() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let Flight { f, landed, .. } = to_a_moon(&card, &pool, 3000, false, true);
    let b = f.ship.as_ref().unwrap().flying.ship;
    assert_eq!(f.others.gone, 1, "its moon's frame took it once");
    assert!(matches!(f.over.place().mapped.facts.which.body, world::other_world::Body::Moon(_)), "on its moon");
    assert!(f.gated.is_none(), "its planet's gate and DHD are not told there (ticket 118)");
    assert!(landed && b.touching, "landed: {b:?}");
    // (Its scene, drawn beside first without the pages of its relief, had them before any was wanted.)
    assert_eq!(f.pages_missed(), 0, "pages wanted before its scene held them");
}

/// Phase 9a, step 4: a small moon's land (seed 107's smallest, 180 km) drawn beside the planet's by its own scene, made ahead, from the same
/// eye, its ball left out of the sky; its frame takes the jumper and that scene is the one drawn: the frame after the switch differs from the
/// one before no more than the frames before it did from one another (the seamless-travel rule: no pop). Then the planet left, with its air,
/// is drawn beside the moon's whenever it is in view, the eye turned round to it after the switch (out of view it is not drawn); the eye turned
/// away again, its ball stands for it, its relief under half a pixel and its ground baked (the owner, 2026-12-22).
#[test]
fn a_small_moon_s_land_is_drawn_beside_and_taken_over_unchanged() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let Flight { f, seen: Watch { beside, steps, switch, shown, after, to_ball, far, eye, .. }, .. } = to_a_moon(&card, &pool, 107, true, false);
    assert_eq!(f.others.gone, 1, "its moon's frame took it once");
    // (The planet left, with its air, drawn beside the moon's by the scene that drew it till then: from the first frame after.)
    assert!(after.0 > 4 && after.1 == after.0, "the world left drawn beside in {} frames of {}", after.1, after.0);
    assert!(to_ball.is_some(), "its ball stood for it once out of the view");
    // (Its land baked for afar goes over with it: the planet left looks as it did, none of it baked again.)
    let (had, kept) = far.expect("the world left beside");
    println!("the world left had {had} pages baked for afar, {kept} beside after");
    assert!(had > 0 && kept >= had, "{had} pages, {kept} after the switch");
    assert!(beside > 8, "its land was drawn beside: {beside} beats");
    // (Some 40 pixels across at the switch, 1,250 lit: without its land laid in, a few stars.)
    assert!(shown > 400, "the moon seen before the switch: {shown} pixels lit");
    let switch = switch.expect("drawn beside till the switch");
    let most = steps.iter().rev().take(8).copied().fold(0.0, f64::max);
    assert!(switch <= 1.5 * most + 0.5, "the switch {switch:.2} against the last frames' {most:.2}");
    // (The eye goes over as open as it was: else all that is near it, the cockpit, went brighter or darker at once.)
    assert!(eye.is_some_and(|by| (0.9..1.1).contains(&by)), "the eye open {eye:?} times what it was at the switch");
    // (Its scene and the planet's left, each drawn beside without the pages of its relief, held them before any was wanted.)
    assert_eq!(f.pages_missed(), 0, "pages wanted before its scene held them");
}


/// The eye put at a place (m, from its world's middle, in its land's frame) looking along a way.
fn look_from(f: &mut Flown, p: [f64; 3], ahead: [f64; 3]) {
    let far = length(p);
    let up = p.map(|c| c / far);
    let frame = f.over.under.chart.frame(up);
    let local = |v: [f64; 3]| [0, 1, 2].map(|k| (0..3).map(|i| v[i] * frame[k][i]).sum::<f64>());
    let a = ahead.map(|c| c / length(ahead));
    let right = [a[1] * up[2] - a[2] * up[1], a[2] * up[0] - a[0] * up[2], a[0] * up[1] - a[1] * up[0]];
    let [yaw, pitch, roll] = sim::views::eye_turn(local(a), local(right.map(|c| c / length(right))));
    (f.at.up, f.at.y, f.at.yaw, f.at.pitch, f.at.roll) = (up, far - f.over.radius(), yaw, pitch, roll);
}

/// Phase 9a a: several worlds drawn beside at once (the owner, 2026-12-22: "we'll very rarely have more than 3 planets in the same sky"). Seed
/// 107's middle moon (479 km) and its smallest (180 km) lined up with their planet (the system's clock at 7.55 h, 27.18e6 ms), the eye free, no
/// jumper sat in: first 1,500 km within the middle moon, looking at it outward, its relief seen; then as far within the small one, looking the
/// same way, the middle moon behind it, 35,000 km off, its relief no longer seen but drawn beside still, as it never left the view. Both lands
/// laid in at once, each by its own scene, the small moon's in front where they meet (the nearest pixel by pixel).
#[test]
fn two_worlds_are_drawn_beside_at_once() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let from = From { now: Some(27.15e6), ..From::default() };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(107), &from, ([320, 180], common::PLAIN), trust).expect("a world");
    f.bare = true;
    f.settled(&card, &pool, &mut scene).expect("settled");
    f.step(&Asked { walks: true, ..Asked::default() });
    f.stays_by_its_world();
    let (middle, small) = (13, 12);
    let (mut sky, mut two, mut first) = (desk::skyward::Skyward::default(), 0, None);
    let (from, mut k) = (std::time::Instant::now(), 0usize);
    // (By the clock too, as `a_card_lost_near_a_moon_is_met`: laid in late, the first left the second no steps, ticket 224.)
    while k < 24_000 || from.elapsed().as_secs() < 240 {
        let makes = made_yet(&f, from);
        if !makes {
            f.step(&Asked::default());
            k += 1;
        }
        let s = f.ship.as_ref().unwrap();
        let find = |id: u32| s.bodies().iter().find(|o| o.id == Some(id)).copied().unwrap();
        let laid: Vec<u32> = f.laid_beside().collect();
        // (Within the middle moon till its land is laid in, and some; then within the small one.)
        first = first.or((laid.contains(&middle)).then_some(k));
        let m = find(if first.is_some_and(|j| k > j + 240) { small } else { middle });
        let out = m.at.map(|c| c / length(m.at));
        // (A hair aside of its middle: straight up, no way is its right, and nothing is drawn.)
        look_from(&mut f, [0, 1, 2].map(|i| m.at[i] - out[i] * (m.radius + 1.5e6)), [out[0], out[1] + 0.02, out[2]]);
        if makes || k % 8 == 0 {
            let mut encoder = card.device.create_command_encoder(&Default::default());
            sky.tell(&mut f);
            let there = f.beat(&card, &pool, &mut scene, &mut encoder, 8.0 / 120.0).expect("a beat");
            sky.beat((&card.device, &card.queue, &mut encoder), &pool, &mut scene, &f, 320).expect("the grounds");
            if there {
                scene.draw(&card.queue, &mut encoder, None, None);
            }
            card.queue.submit([encoder.finish()]);
            f.sent(&mut scene);
            card.device.poll(wgpu::PollType::Poll).expect("drawn");
            let laid: Vec<u32> = f.laid_beside().collect();
            two += usize::from(laid.contains(&middle) && laid.contains(&small));
            if two > 60 {
                break;
            }
        }
    }
    println!("{:.0} s: the middle moon laid in at step {first:?}; both at once in {two} beats", from.elapsed().as_secs_f64());
    assert!(two > 8, "both laid in at once: {two} beats");
}

/// The card lost while a moon's land is drawn beside its planet's, by a scene of its own (ticket 151): that scene goes with the card, another is made on
/// the next, and the moon is seen there again as it was. Seed 107's middle moon, looked at from 1,500 km.
#[test]
fn a_card_lost_near_a_moon_is_met() {
    let (Some(first), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let trust = |c: &desk::card::Card| open::trust(c, By::default(), &PathBuf::from("../cache"));
    let from = From { now: Some(27.15e6), ..From::default() };
    let (mut f, mut scene) = Flown::new(&first, &pool, Which::gate(107), &from, ([320, 180], common::PLAIN), trust(&first)).expect("a world");
    f.bare = true;
    f.settled(&first, &pool, &mut scene).expect("settled");
    f.step(&Asked { walks: true, ..Asked::default() });
    f.stays_by_its_world();
    // (Till the moon's land has been laid in for so many beats: that frame.)
    let near = |f: &mut Flown, card: &desk::card::Card, scene: &mut draw::scene::Scene| -> Vec<u8> {
        let (mut sky, mut laid) = (desk::skyward::Skyward::default(), 0);
        let (from, mut k) = (std::time::Instant::now(), 0usize);
        // (By the clock too: what makes its land takes its time whatever the beats take, and on a busy computer they had all gone by before it.)
        while k < 12_000 || from.elapsed().as_secs() < 90 {
            let makes = made_yet(f, from);
            if !makes {
                f.step(&Asked::default());
                k += 1;
            }
            let m = f.ship.as_ref().unwrap().bodies().iter().find(|o| o.id == Some(13)).copied().unwrap();
            let out = m.at.map(|c| c / length(m.at));
            // (A hair aside of its middle: straight up, no way is its right, and nothing is drawn.)
            look_from(f, [0, 1, 2].map(|i| m.at[i] - out[i] * (m.radius + 1.5e6)), [out[0], out[1] + 0.02, out[2]]);
            if !makes && k % 8 != 0 {
                continue;
            }
            let mut encoder = card.device.create_command_encoder(&Default::default());
            sky.tell(f);
            let there = f.beat(card, &pool, scene, &mut encoder, 8.0 / 120.0).expect("a beat");
            sky.beat((&card.device, &card.queue, &mut encoder), &pool, scene, f, 320).expect("the grounds");
            if there {
                scene.draw(&card.queue, &mut encoder, None, None);
            }
            card.queue.submit([encoder.finish()]);
            f.sent(scene);
            card.device.poll(wgpu::PollType::Poll).expect("drawn");
            // (Its clock stands while programs are made, and with it the eye that opens to the dark: seen once it goes again.)
            laid += usize::from(!makes && there && f.laid_beside().any(|id| id == 13));
            if laid > 120 {
                return draw::pictures::read(&card.device, &card.queue, scene.picture()).expect("read");
            }
        }
        panic!("the moon's land was never laid in");
    };
    let was = near(&mut f, &first, &mut scene);
    first.lose();
    assert!(first.lost() && f.drawn_beside());
    let next = common::card(false).expect("the card again");
    let mut scene = f.again(&next, &pool, ([320, 180], common::PLAIN), trust(&next)).expect("all made again");
    let now = near(&mut f, &next, &mut scene);
    let lit = was.chunks(4).filter(|p| p[..3].iter().map(|&c| u32::from(c)).sum::<u32>() > 3 * 16).count();
    let (off, _) = common::lit_off(&was, &now);
    println!("{lit} pixels lit; off by {off:.2} of 255 over them");
    // (Its lit side a crescent from there, some 700 pixels; a sky alone, a few stars.)
    assert!(lit > 400 && off < 6.0, "{lit} pixels lit, {off:.2} of 255 off");
}

/// A world beside is drawn only in its part of the window (`beside::part_of`): the same picture as over all of it, wherever in the window it is.
/// World 3000, with air, from 9,000 km over it on its moon's side, in the middle, then to each side, partly out of the window.
#[test]
fn a_world_beside_is_the_same_in_its_part_of_the_window() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let from = From { now: Some(27.15e6), ..From::default() };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let moon = Which::named(3000, "planet-3000-3-moon-3").expect("its moon");
    let (mut f, mut scene) = Flown::new(&card, &pool, moon, &from, ([1280, 720], common::PLAIN), trust).expect("a world");
    f.bare = true;
    f.settled(&card, &pool, &mut scene).expect("settled");
    f.step(&Asked { walks: true, ..Asked::default() });
    f.stays_by_its_world();
    let mut sky = desk::skyward::Skyward::default();
    // (So many beats, looking so far aside of its middle, across and up: how many had its land laid in, and the last one's picture.)
    let mut seen = |f: &mut Flown, beats: usize, [across, up]: [f64; 2]| {
        let mut laid = 0;
        for _ in 0..beats {
            f.step(&Asked::default());
            let airy = |id: u32| f.over.light.hour.planets.iter().any(|p| p.reach > 1.0 && p.body == Some(id as usize));
            let bodies = f.ship.as_ref().unwrap().bodies().iter().filter(|o| o.id.is_some_and(airy));
            let m = *bodies.min_by(|a, b| length(a.at).total_cmp(&length(b.at))).expect("one with air");
            let out = m.at.map(|c| c / length(m.at));
            let one = [out[2], 0.0, -out[0]].map(|c| c / out[0].hypot(out[2]));
            let two = [out[1] * one[2], out[2] * one[0] - out[0] * one[2], -out[1] * one[0]];
            look_from(f, [0, 1, 2].map(|i| m.at[i] - out[i] * (m.radius + 9.0e6)), [0, 1, 2].map(|i| out[i] + across * one[i] + up * two[i]));
            let mut encoder = card.device.create_command_encoder(&Default::default());
            sky.tell(f);
            let there = f.beat(&card, &pool, &mut scene, &mut encoder, 8.0 / 120.0).expect("a beat");
            sky.beat((&card.device, &card.queue, &mut encoder), &pool, &mut scene, f, 1280).expect("the grounds");
            if there {
                scene.draw(&card.queue, &mut encoder, None, None);
            }
            card.queue.submit([encoder.finish()]);
            f.sent(&mut scene);
            card.device.poll(wgpu::PollType::wait_indefinitely()).expect("drawn");
            laid += usize::from(f.laid_beside().next().is_some());
        }
        (laid, draw::pictures::read(&card.device, &card.queue, scene.picture()).expect("read"))
    };
    // (Its relief is seen from there in a window so large: its land, no longer its ball; its far land baked, as from its own orbit.)
    let far = |f: &Flown| f.laid_beside().filter_map(|id| f.far_beside(id)).find(|far| far.0 > 0);
    for _ in 0..200 {
        if seen(&mut f, 32, [0.02, 0.02]).0 == 32 && far(&f).is_some_and(|(_, more)| !more) {
            break;
        }
    }
    seen(&mut f, 240, [0.02, 0.02]);
    let (pages, more) = far(&f).expect("its land baked for afar");
    println!("its land baked for afar in {pages} pages");
    assert!(pages > 20 && !more, "{pages} pages, more to come: {more}");
    for way in [[0.02, 0.02], [0.4, 0.0], [-0.4, 0.0], [0.0, 0.4], [0.0, -0.4], [0.6, 0.4]] {
        f.others.whole_window = true;
        let (_, whole) = seen(&mut f, 24, way);
        f.others.whole_window = false;
        let (laid, part) = seen(&mut f, 24, way);
        let lit = whole.chunks(4).filter(|p| p[..3].iter().map(|&c| u32::from(c)).sum::<u32>() > 3 * 16).count();
        let (mean, most) = common::lit_off(&whole, &part);
        println!("aside by {way:?}: {lit} pixels lit, {mean:.2} of 255 apart on the mean, {most} at most");
        assert!(laid == 24 && lit > 20_000, "{way:?}: its land laid in for {laid} beats, {lit} pixels lit");
        assert!(mean < 1.0, "{way:?}: {mean:.2} apart");
    }
}

/// What a scene beside takes, a world's (its place on the system's map) seen from so far over its ground, the eye within it looking outward,
/// in a window so large: on the card, ms, pass by pass, its frames 120 to 240 after it is first laid in, by its own clock; and the card's memory
/// it was given, bytes, when it was opened (none, where it was made ahead before it was looked at) and since (the allocator's own count, the beats another
/// scene was opened left out).
fn beside_cost(card: &desk::card::Card, pool: &Pool, size: [u32; 2], (home, target, over): (Which, Option<u32>, f64)) -> (Vec<(&'static str, f64)>, [i64; 2]) {
    let from = From { now: Some(27.15e6), ..From::default() };
    let trust = open::trust(card, By::default(), &PathBuf::from("../cache"));
    let (mut f, mut scene) = Flown::new(card, pool, home, &from, (size, common::PLAIN), trust).expect("a world");
    f.bare = true;
    // (Over all of the window, to compare: `WHOLE=1`.)
    f.others.whole_window = std::env::var_os("WHOLE").is_some();
    f.settled(card, pool, &mut scene).expect("settled");
    f.step(&Asked { walks: true, ..Asked::default() });
    f.stays_by_its_world();
    // (None named: the nearest with air.)
    let airy = |id: u32| f.over.light.hour.planets.iter().any(|p| p.reach > 1.0 && p.body == Some(id as usize));
    let bodies = f.ship.as_ref().unwrap().bodies().iter().filter(|o| o.id.is_some_and(airy));
    let target = target.or_else(|| bodies.min_by(|a, b| length(a.at).total_cmp(&length(b.at))).and_then(|o| o.id)).expect("one with air");
    let bytes = || card.device.generate_allocator_report().map_or(0, |r| r.total_allocated_bytes as i64);
    let (mut sky, mut laid, mut passes, mut memory) = (desk::skyward::Skyward::default(), 0, Vec::<(&'static str, f64)>::new(), [0i64; 2]);
    let mut was = bytes();
    for k in 0..40_000usize {
        f.step(&Asked::default());
        let s = f.ship.as_ref().unwrap();
        let m = s.bodies().iter().find(|o| o.id == Some(target)).copied().unwrap();
        let out = m.at.map(|c| c / length(m.at));
        // (A hair aside of its middle: straight up, no way is its right.)
        look_from(&mut f, [0, 1, 2].map(|i| m.at[i] - out[i] * (m.radius + over)), [out[0], out[1] + 0.02, out[2]]);
        if k % 8 != 0 {
            continue;
        }
        let held = f.scenes_beside().collect::<Vec<_>>();
        let mut encoder = card.device.create_command_encoder(&Default::default());
        sky.tell(&mut f);
        let there = f.beat(card, pool, &mut scene, &mut encoder, 8.0 / 120.0).expect("a beat");
        sky.beat((&card.device, &card.queue, &mut encoder), pool, &mut scene, &f, size[0]).expect("the grounds");
        if there {
            scene.draw(&card.queue, &mut encoder, None, None);
        }
        card.queue.submit([encoder.finish()]);
        f.sent(&mut scene);
        card.device.poll(wgpu::PollType::wait_indefinitely()).expect("drawn");
        let (now, opened) = (f.scenes_beside().collect::<Vec<_>>(), bytes() - was);
        was += opened;
        // (Its own opening, and what came since while it alone was held as it was: what a job's thread made between two beats too.)
        if !held.contains(&target) && now.contains(&target) {
            memory[0] += opened;
        } else if now.contains(&target) && now == held && laid <= 240 {
            memory[1] += opened;
        }
        laid += usize::from(f.laid_beside().any(|l| l == target));
        // (Timed once its land is baked for afar, not while it comes.)
        if laid == 120 && k < 30_000 && f.far_beside(target).is_some_and(|(_, more)| more) {
            laid = 119;
        }
        if (120..240).contains(&laid) && let Some(p) = f.beside_passes(target) {
            for (name, ms) in p {
                match passes.iter_mut().find(|q| q.0 == *name) {
                    Some(q) => q.1 += ms / 120.0,
                    None => passes.push((name, ms / 120.0)),
                }
            }
        }
        if laid >= 240 {
            break;
        }
    }
    println!("{:?} pages of its land baked for afar", f.far_beside(target));
    println!("{size:?}, the world {target} from {:.0} km: laid in {laid} beats; on the card {:.3} ms ({}); its memory {:.1} MB opened, {:.1} MB since", over / 1e3, passes.iter().map(|p| p.1).sum::<f64>(), passes.iter().map(|(n, ms)| format!("{n} {ms:.3}")).collect::<Vec<_>>().join(", "), memory[0] as f64 / 1e6, memory[1] as f64 / 1e6);
    (passes, memory)
}

/// What a scene beside takes, seed 107's small moon from 1,500 km, its middle moon from 3,000 km and world 3000, with air, from 9,000 km over it in its
/// moon's sky, at 1600 x 900 and 2560 x 1440 (phase 9a a, the owner, 2026-12-22: "make it cheap"): told, not held to a figure; only that its clock and the allocator were read.
#[test]
#[ignore = "a timing"]
fn what_a_scene_beside_takes() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    for size in [[1600, 900], [2560, 1440]] {
        let moon = Which::named(3000, "planet-3000-3-moon-3").expect("its moon");
        for world in [(Which::gate(107), Some(12), 1.5e6), (Which::gate(107), Some(13), 3.0e6), (moon, None, 9.0e6)] {
            let (passes, memory) = beside_cost(&card, &pool, size, world);
            assert!(!passes.is_empty() && memory != [0; 2], "{size:?}: its clock and the allocator read");
        }
    }
}
