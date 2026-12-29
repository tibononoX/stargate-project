//! The Ascended Editor's lamp and switches over a world's moment (docs/ascended-editor-plan/02-the-program.md §6, phase A4): what the frame is told
//! of a lamp over the world's light, of its shadows switched off and on, of the hills' shadow and the northern lights left out; and how much the
//! lamps one carries close the eye.
#![allow(clippy::unwrap_used)]

use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use rules::environment::time_at;
use rules::weather::WeatherKind;
use world::moment::{At, Chart, Moment, Over, View, When};
use world::pieces::{Detail, Land};
use world::worlds::{Eye, Stand, Which, Worlds};

/// A frame's three numbers.
macro_rules! three {
    ($v:expr) => {{
        let v = $v;
        [v.x, v.y, v.z].map(f64::from)
    }};
}
/// A world's gate at an hour, its land's pieces chosen and its light's table told as a card would (a flat one): its worlds, its moment over it, where
/// the eye stands (on foot, by the gate) and how it sees.
fn at_the_gate(pool: &Pool, hour: f64) -> (Worlds, Over, At, View, f64) {
    at_the_gate_of(3000, pool, hour)
}
fn at_the_gate_of(seed: u32, pool: &Pool, hour: f64) -> (Worlds, Over, At, View, f64) {
    standing_on((seed, Stand::Drawn), pool, hour)
}
/// The same where one is said to stand.
fn standing_on((seed, stand): (u32, Stand), pool: &Pool, hour: f64) -> (Worlds, Over, At, View, f64) {
    let mut worlds = Worlds::new(1, 128, pool.threads());
    let id = worlds.ask_at(Which::gate(seed), stand, Need::Ahead, pool).unwrap();
    let from = Instant::now();
    while !worlds.get(id).unwrap().ready() {
        worlds.beat(&[], pool);
        std::thread::sleep(Duration::from_millis(1));
        assert!(from.elapsed() < Duration::from_secs(60));
    }
    let p = worlds.get(id).unwrap().placed().unwrap().clone();
    let at = At::on_chart(&Chart::default(), [0.0, 20.0], 1.7, 0.0, 0.0, p.globe.radius);
    let on = Eye { at: p.globe.to_map(at.up).map(|v| v * (1.0 + at.y / p.globe.radius)), high: at.y, reach: 4.2353 };
    while worlds.get(id).unwrap().squares.told().waiting > 0 || worlds.get(id).unwrap().squares.told().ready < 12 {
        worlds.beat(&[(id, on)], pool);
        std::thread::sleep(Duration::from_millis(1));
        assert!(from.elapsed() < Duration::from_secs(60));
    }
    let mut over = Over::new(p.clone(), Land::new(&p, Detail::default())).unwrap();
    over.back.light = Some(rules::light::sky_light::SkyLight { values: vec![[0.05; 3]; 64 * 16], top: 1.0 });
    let v = View { walks: true, wide: 0.6, tall: 0.5625, across: 1280 };
    over.land.beat(&p, &worlds.get(id).unwrap().squares, &over.seen(&at, &v), 0.0, 16);
    let time = time_at(&p.gate.env.day, hour, 0.0, 1_797_000_000_000.0);
    (worlds, over, at, v, time)
}
/// The ground's textures are there by its own world's word, not by that of the world the same frame told before it: its near ground was painted from textures
/// still blank, black for good (ticket 171).
#[test]
fn a_world_opened_after_another_waits_for_its_own_ground() {
    let pool = Pool::for_this_computer();
    let (mut worlds, mut over, at, v, time) = at_the_gate(&pool, 12.0);
    let id = worlds.ask_at(Which::gate(3000), Stand::Drawn, Need::Ahead, &pool).unwrap();
    let when = When { time, played: time, since: 0.05, forced: Some(WeatherKind::Clear) };
    let mut m = Moment::default();
    for (there, on) in [(false, 0.0), (true, 1.0), (false, 0.0)] {
        over.back.ground = there.then(|| core::array::from_fn(|_| Default::default()));
        over.at(&at, &v, &worlds.get(id).unwrap().squares, &when, &mut m);
        assert!(m.frame.u_groundOn == on, "{} for textures there: {there}", m.frame.u_groundOn);
    }
}
/// What the ground sends back into the shade is of a colour of its own: no more nor less of each than its cover's tones, its litter, its rock or its snow
/// have, by whatever season (ticket 102: pure red round Alaris's gate, its woods red in autumn, all that was out of the sun lit by it).
#[test]
fn the_ground_lights_the_shade_by_its_own_colours() {
    let pool = Pool::for_this_computer();
    for seed in [1_700_000_335, 3000] {
        let (mut worlds, mut over, at, v, time) = at_the_gate_of(seed, &pool, 12.0);
        let mut m = Moment::default();
        let id = worlds.ask_at(Which::gate(seed), Stand::Drawn, Need::Ahead, &pool).unwrap();
        over.at(&at, &v, &worlds.get(id).unwrap().squares, &When { time, played: time, since: 0.05, forced: Some(WeatherKind::Clear) }, &mut m);
        let here = over.under.here(at.up);
        let k = world::numbers::covers::COVERS.iter().position(|c| *c == here.cover).unwrap();
        let (around, colors, tones) = (three!(m.frame.u_around), &over.light.sky.colors, m.frame.u_tones);
        println!("{seed}: {:?}, {:.1} °C half its swing, north {:.2}: {around:.3?} sent back", here.cover, here.half, here.north);
        for c in 0..3 {
            let its = [0, 32].into_iter().flat_map(|half| (0..3).map(move |t| (half + k) * 3 + t)).map(|i| f64::from([tones[i].v.x, tones[i].v.y, tones[i].v.z][c]));
            let (least, most) = its.chain([colors.floor[c], colors.rock[c]]).fold((1.0, 0.0), |(a, b): (f64, f64), t| (a.min(t), b.max(t)));
            let [least, most] = [least, most].map(rules::light::reflects);
            assert!(around[c] > least - 1e-3 && around[c] < most + 1e-3, "{seed}, colour {c}: {:.3} sent back, its ground's from {least:.3} to {most:.3}", around[c]);
        }
    }
}

/// A beat of it, `since` s after the last, the weather held clear; what the frame was told.
fn beat(worlds: &mut Worlds, over: &mut Over, (at, v, time): (&At, &View, f64), m: &mut Moment) {
    // (Asked again, the world already there: its own.)
    let id = worlds.ask_at(Which::gate(3000), Stand::Drawn, Need::Ahead, &Pool::for_this_computer()).unwrap();
    over.suns.on = over.light.casts();
    over.at(at, v, &worlds.get(id).unwrap().squares, &When { time, played: time, since: 0.05, forced: Some(WeatherKind::Clear) }, m);
}

/// A lamp lights the land as told (the Ascended Editor's, A4): from its way, a unit long, its colour times its strength as strong as the eye is
/// open; its sky's light its own share of it; at night as by day, the eye opening to it.
#[test]
fn a_lamp_lights_as_told() {
    use world::moment::{LAMP_SKY, Lamp};
    let pool = Pool::for_this_computer();
    let (mut worlds, mut over, at, v, noon) = at_the_gate(&pool, 13.0);
    let mut m = Moment::default();
    let lamp = Lamp { way: [1.0, 1.0, 0.0], colour: [1.0, 0.5, 0.25], strength: 2.0, sky: true, shadows: false };
    over.light.lamp = Some(lamp);
    for _ in 0..60 {
        beat(&mut worlds, &mut over, (&at, &v, noon), &mut m);
    }
    let (to, direct, ambient) = (three!(m.frame.u_sunTo), three!(m.frame.u_direct), three!(m.frame.u_ambient));
    let half = std::f64::consts::FRAC_1_SQRT_2;
    assert!((to[0] - half).abs() < 1e-5 && (to[1] - half).abs() < 1e-5 && to[2].abs() < 1e-5, "its way: {to:?}");
    assert!((direct[1] / direct[0] - 0.5).abs() < 1e-4 && (direct[2] / direct[0] - 0.25).abs() < 1e-4, "its colour: {direct:?}");
    assert!((ambient[0] / direct[0] - LAMP_SKY).abs() < 1e-4, "its sky's light, its own: {ambient:?} against {direct:?}");
    // (Twice as strong, twice as much at the same opening of the eye; which then closes some.)
    let (by_day, open) = (direct[0], m.opened);
    over.light.lamp = Some(Lamp { strength: 4.0, ..lamp });
    beat(&mut worlds, &mut over, (&at, &v, noon), &mut m);
    let twice = f64::from(m.frame.u_direct.x) / m.opened / (by_day / open);
    assert!((twice - 2.0).abs() < 0.01, "twice at the same opening: {twice}");
    // (At midnight, the eye settled to it: as bright on the land as by day, within a half.)
    let (mut worlds, mut over, at, v, night) = at_the_gate(&pool, 1.0);
    over.light.lamp = Some(lamp);
    for _ in 0..400 {
        beat(&mut worlds, &mut over, (&at, &v, night), &mut m);
    }
    let at_night = f64::from(m.frame.u_direct.x);
    println!("its direct light, red: {by_day:.4} by day, {at_night:.4} at night");
    assert!(at_night > 0.5 * by_day && at_night < 2.0 * by_day, "at night as by day: {at_night} against {by_day}");
}

/// The lamps one carries close the eye only some of the way at night, never to less than half how open it is without them: their light outside
/// the beam stays seen (`Light::carried`, `CARRIED`; the owner, 2026-12-22). A headlight's pool, a hundredth of the Sun's, closed it four
/// hundred times all the way.
#[test]
fn the_lamps_one_carries_close_the_eye_a_little() {
    use world::moment::CARRIED;
    let pool = Pool::for_this_computer();
    let (mut worlds, mut over, at, v, night) = at_the_gate(&pool, 1.0);
    let mut m = Moment::default();
    // (Its sky's picture read as a card reads it at night: without, the eye goes by the sun's height alone.)
    over.back.read = Some(world::sky::eye::Read { sky: 1e-6, below: 1e-6 });
    let mut settled = |over: &mut Over, m: &mut Moment| {
        for _ in 0..400 {
            beat(&mut worlds, over, (&at, &v, night), m);
        }
        m.opened
    };
    let dark = settled(&mut over, &mut m);
    over.light.carried = [0.01; 3];
    let lit = settled(&mut over, &mut m);
    over.light.carried = [1e-7; 3];
    let faint = settled(&mut over, &mut m);
    over.light.carried = [1.0; 3];
    let sunlit = settled(&mut over, &mut m);
    println!("the eye at night {dark:.4e}, with a headlight's pool {lit:.4e}, a faint lamp {faint:.4e}, one as bright as the Sun {sunlit:.4e}");
    assert!(lit < dark && lit > dark / CARRIED.1, "some of the way: {lit} against {dark}");
    assert!(faint <= dark && faint > lit, "a faint lamp less: {faint}");
    // (Not quite by half: an eye used to the Sun alone is open a little under a sixteenth of one used to that night.)
    assert!((0.999..1.02).contains(&(sunlit * CARRIED.1 / dark)), "at most by half: {sunlit} against {dark}");
}

/// A lamp with shadows has the hills' shadow and the sun's maps drawn from its way, not the sun's.
#[test]
fn a_lamp_casts_its_own_shadows() {
    use world::moment::Lamp;
    let pool = Pool::for_this_computer();
    let (mut worlds, mut over, at, v, time) = at_the_gate(&pool, 13.0);
    let mut m = Moment::default();
    beat(&mut worlds, &mut over, (&at, &v, time), &mut m);
    let sun = three!(m.frame.u_sunTo);
    let way = [-sun[0], sun[1], -sun[2]];
    over.light.lamp = Some(Lamp { way, colour: [1.0; 3], strength: 1.0, sky: false, shadows: true });
    beat(&mut worlds, &mut over, (&at, &v, time), &mut m);
    let near = over.suns.draws[0].as_ref().expect("its near map drawn again, its way turned");
    // (The light's way is the map's third row, backwards: `seen_by`.)
    let back = [near.see[2], near.see[6], near.see[10]].map(|c| -f64::from(c) * near.deep);
    let n = (back.iter().map(|c| c * c).sum::<f64>()).sqrt();
    let to = three!(m.frame.u_sunTo);
    assert!((0..3).all(|k| (back[k] / n - to[k]).abs() < 1e-3), "its map seen from its way {to:?}: {back:?}");
    assert!(m.frame.u_shaded >= 1.0, "its shadows read");
}

/// A lamp without shadows has neither the sun's maps nor the hills' shadow read, nor drawn.
#[test]
fn a_lamp_without_shadows_reads_no_map() {
    use world::moment::Lamp;
    let pool = Pool::for_this_computer();
    let (mut worlds, mut over, at, v, time) = at_the_gate(&pool, 13.0);
    let mut m = Moment::default();
    beat(&mut worlds, &mut over, (&at, &v, time), &mut m);
    assert!(m.frame.u_shaded >= 1.0, "the sun's shadows read first");
    over.light.lamp = Some(Lamp { way: [0.0, 1.0, 0.0], colour: [1.0; 3], strength: 1.0, sky: true, shadows: false });
    for _ in 0..3 {
        beat(&mut worlds, &mut over, (&at, &v, time), &mut m);
        assert!(m.frame.u_shaded == 0.0 && m.frame.u_landShaded == 0.0, "none read");
        assert!(over.suns.draws.iter().all(Option::is_none), "none drawn");
    }
}

/// Under a lamp the sky keeps its sun: its own pass is told the world's light, and its disc where it is.
#[test]
fn the_sky_keeps_its_sun_under_a_lamp() {
    use world::moment::Lamp;
    let pool = Pool::for_this_computer();
    let (mut worlds, mut over, at, v, time) = at_the_gate(&pool, 13.0);
    let mut m = Moment::default();
    beat(&mut worlds, &mut over, (&at, &v, time), &mut m);
    let (sky, disc, open) = ((three!(m.sky.u_sunTo), three!(m.sky.u_direct)), m.sun, m.opened);
    over.light.lamp = Some(Lamp { way: [1.0, 0.3, 0.0], colour: [0.2, 0.4, 1.0], strength: 3.0, sky: true, shadows: false });
    beat(&mut worlds, &mut over, (&at, &v, time), &mut m);
    assert!(three!(m.frame.u_sunTo) != sky.0, "the land lit by the lamp");
    assert_eq!(three!(m.sky.u_sunTo), sky.0, "the sky's sun's way");
    // (As strong, at the eye's opening, which the lamp closed some.)
    let direct = three!(m.sky.u_direct).map(|c| c / m.opened * open);
    assert!((0..3).all(|k| (direct[k] - sky.1[k]).abs() <= 1e-3 * sky.1[k].abs().max(1e-6)), "the sky's sun's light: {direct:?} against {:?}", sky.1);
    assert_eq!(m.sun, disc, "its disc");
}

/// Shadows switched off in a run are gone at once, not frozen as they were (the sun's maps once read stayed read), and come back when on; the hills'
/// shadow and the northern lights likewise.
#[test]
fn shadows_switched_off_are_gone() {
    let pool = Pool::for_this_computer();
    let (mut worlds, mut over, at, v, time) = at_the_gate(&pool, 13.0);
    let mut m = Moment::default();
    beat(&mut worlds, &mut over, (&at, &v, time), &mut m);
    assert!(m.frame.u_shaded >= 1.0);
    over.suns.on = false;
    let id = worlds.ask_at(Which::gate(3000), Stand::Drawn, Need::Ahead, &pool).unwrap();
    over.at(&at, &v, &worlds.get(id).unwrap().squares, &When { time, played: time, since: 0.05, forced: Some(WeatherKind::Clear) }, &mut m);
    assert!(m.frame.u_shaded == 0.0, "gone");
    beat(&mut worlds, &mut over, (&at, &v, time), &mut m);
    assert!(m.frame.u_shaded >= 1.0 && over.suns.draws[0].is_some(), "back, its near map drawn again");
    over.light.no_hills = true;
    over.light.no_northern = true;
    beat(&mut worlds, &mut over, (&at, &v, time), &mut m);
    assert!(m.frame.u_landShaded == 0.0 && m.frame.u_auroraOn.x == 0.0 && m.frame.u_auroraOn.y == 0.0, "the hills' shadow and the northern lights left out");
}

/// Under a lamp too the eye opens to the room it is in, as much as it sees of it (the jumper's cabin, in the Ascended Editor's Model Viewer).
#[test]
fn a_room_opens_the_eye_under_a_lamp_too() {
    use world::moment::Lamp;
    use world::sky::eye::Room;
    let pool = Pool::for_this_computer();
    let (mut worlds, mut over, at, v, noon) = at_the_gate(&pool, 13.0);
    let mut m = Moment::default();
    let mut opened = |lamp: Option<Lamp>, share: f64| {
        over.light.lamp = lamp;
        over.light.room = Some(Room { share, opens: share, lux: 60.0, day: 0.0, lighting: false });
        for _ in 0..300 {
            beat(&mut worlds, &mut over, (&at, &v, noon), &mut m);
        }
        m.opened
    };
    let lamp = Some(Lamp { way: [1.0, 1.0, 0.0], colour: [1.0; 3], strength: 1.0, sky: true, shadows: false });
    let (inside, under_it, outside) = (opened(None, 1.0), opened(lamp, 1.0), opened(lamp, 0.0));
    assert!((under_it / inside - 1.0).abs() < 0.02, "all it sees, the room: {under_it} under a lamp, {inside} without");
    assert!(outside < 0.5 * inside, "none of it seen, the lamp's: {outside} against {inside}");
}

/// Looking out of a room by a window, the eye opens little for the dark in it, and closes for its lamps as in any (the owner, 2026-12-28: a jumper's land by day was
/// white from its seat, but in flight).
#[test]
fn by_a_window_the_eye_is_used_to_the_day() {
    use world::sky::eye::Room;
    let pool = Pool::for_this_computer();
    let (mut worlds, mut over, at, v, noon) = at_the_gate(&pool, 13.0);
    let mut m = Moment::default();
    over.back.read = Some(world::sky::eye::Read { sky: 0.3, below: 0.3 });
    let mut opened = |share: f64, opens: f64, lux: f64| {
        over.light.room = Some(Room { share, opens, lux, day: 0.0, lighting: false });
        for _ in 0..300 {
            beat(&mut worlds, &mut over, (&at, &v, noon), &mut m);
        }
        m.opened
    };
    let (out, dark, window) = (opened(0.0, 0.0, 60.0), opened(1.0, 1.0, 60.0), opened(1.0, 0.2, 60.0));
    assert!(((window / out).ln() / (dark / out).ln() - 0.2).abs() < 0.02, "a fifth of the way: {out} outside, {dark} in the dark, {window} by its window");
    let (lit, seen_from) = (opened(1.0, 1.0, 2e6), opened(1.0, 0.2, 2e6));
    assert!(lit < out && (seen_from / lit - 1.0).abs() < 0.02, "its lamps brighter than the day: {lit}, {seen_from} by its window");
}

/// The gate's light, his flashlight and the headlight are told for an eye used to them by night: lit ground some of the way to white, near it at the most, and its
/// colours kept; by day and with nothing lit, to the bit as all light is (`Light::used_to`; ticket 139, the owner, 2026-12-24).
#[test]
fn a_lamp_on_snow_by_night_is_told_for_snow() {
    let pool = Pool::for_this_computer();
    // (Its own place, no gate's: those move, and one came to stand where the sun is up all night in summer, ticket 210. Here every night is dark.)
    let there = (3000, Stand::Landing([52.0, 100.0]));
    let (mut worlds, mut over, at, v, _) = standing_on(there, &pool, 1.0);
    let mut m = Moment::default();
    let id = worlds.ask_at(Which::gate(there.0), there.1, Need::Ahead, &pool).unwrap();
    over.back.light = Some(rules::light::sky_light::SkyLight { values: vec![[0.0; 3]; 64 * 16], top: 1.0 });
    let (mut least, mut most) = (f64::MAX, 0.0f64);
    for month in 0..12 {
        let time = time_at(&over.place().gate.env.day, 1.0, 0.0, 1_797_000_000_000.0 + f64::from(month) * 30.4 * 86_400_000.0);
        let mut was = over.light.gives_back();
        for n in 0..240 {
            let when = When { time, played: time, since: 0.05, forced: Some(WeatherKind::Clear) };
            over.at(&at, &v, &worlds.get(id).unwrap().squares, &when, &mut m);
            let now = over.light.gives_back();
            assert!((month == 0 && n == 0) || (now / was).max(was / now) < 1.4, "it jumped from {was} to {now}");
            was = now;
        }
        assert!(m.sun[1] <= 0.0, "a night with its sun up: {:?}", m.sun);
        let used = over.light.used_to([800.0 / rules::light::SUN_CD; 3]);
        let seen = was * 800.0 / rules::light::SUN_CD / std::f64::consts::PI * used.open;
        println!("month {month}: the land gives back {was:.3}, in the beam 3 m off {seen:.2} of white");
        (least, most) = (least.min(was), most.max(was));
        assert!(seen > 0.04 && seen < 2.5, "lost, or white: {seen}");
    }
    assert!(least < 0.3 && most > 0.85, "grass or needles in summer, snow in winter: {least} to {most}");
}
#[test]
fn a_lamp_by_night_is_seen_by_an_eye_used_to_it() {
    let pool = Pool::for_this_computer();
    let sun = rules::light::SUN_CD;
    for hour in [12.0, 1.0] {
        let (mut worlds, mut over, at, v, time) = at_the_gate(&pool, hour);
        let mut m = Moment::default();
        let read = if hour == 1.0 { 1e-6 } else { 0.3 };
        over.back.read = Some(world::sky::eye::Read { sky: read, below: read });
        if hour == 1.0 {
            // (No light from its sky: the table's flat one gives a twentieth of the Sun's at any hour.)
            over.back.light = Some(rules::light::sky_light::SkyLight { values: vec![[0.0; 3]; 64 * 16], top: 1.0 });
        }
        for _ in 0..400 {
            beat(&mut worlds, &mut over, (&at, &v, time), &mut m);
        }
        let (open, pale) = (over.light.open()[1], over.light.gives_back());
        // (As bright on the land round it as the picture is told, a 1 two thirds of white; and its true cd/m².)
        let seen = |lux: f64, open: f64| pale * lux / sun / std::f64::consts::PI * open;
        println!("the land gives back {pale:.3}");
        let none = over.light.used_to([0.0; 3]);
        assert!(none.open.to_bits() == open.to_bits() && none.cd == 0.0, "nothing lit: {none:?}, the eye {open}");
        for lux in [10.0, 66.0, 400.0, 2000.0] {
            let used = over.light.used_to([lux / sun; 3]);
            println!("at {hour} h, {lux} lux: {:.3} of white, {:.3} by the eye as it is", seen(lux, used.open), seen(lux, open));
            if hour == 12.0 {
                assert!(used.open.to_bits() == open.to_bits() && used.cd == 0.0, "by day, as all light: {used:?}, the eye {open}");
            } else {
                let is = seen(lux, used.open);
                assert!(is > 0.02 && is < if lux < 1000.0 { 1.0 } else { 1.5 } && (lux < 50.0 || seen(lux, open) > 1.5), "by night, {lux} lux: {is}");
                let cd = 0.2 * lux / sun / std::f64::consts::PI * (used.open * sun / open + used.cd / 0.2 * used.open);
                assert!((cd / (0.2 * lux / std::f64::consts::PI) - 1.0).abs() < 1e-6, "its true brightness: {cd} cd/m²");
            }
        }
    }
}
