//! The suns as they truly are (world/src/sky/faces.rs): what each one's light is to an eye, what a flare and an eclipse do to it, what is told of their discs.
#![allow(clippy::unwrap_used)]

use base::bytemuck::Zeroable;
use frame::sky_of;
use rules::face::color_of;
use rules::light::air::sun_left;
use rules::light::atmosphere::{sky_exposure, star_color};
use rules::light::star_light::eye_share;
use rules::light::{V3, each, lum};
use rules::stars::StellarKind;
use rules::vec3::{cross3, dot3};
use world::given::Frame;
use world::sky::eye::{Read, Round, Wanted};
use world::sky::faces::Ordered;
use world::sky::given::Seen;
use world::sky::light::SkyLight;
use world::sky::{Eye, Hour, Sky, frame_at};
use world::weather::AtEye;
use world::worlds::{Facts, Which};

#[path = "common/frame.rs"]
#[allow(dead_code)]
mod frame;

const NOW: f64 = 1.765e12;
const SEEN: Seen = Seen { adapt: 1.0, drawn_at: 1.0, stars: 1.0, suns_seen: [1.0; 3], look: None };

/// A gate's world whose suns are so, rise high there and set, its sky, and its noon: many a red sun's world keeps one face to it, its gate in the dark or in
/// the day for good.
fn by_day(is: impl Fn(&Facts) -> bool, hour: &mut Hour) -> (u32, Sky, f64) {
    // (Those that keep one face to it left out before their whole world is made: it never sets there.)
    let there = (5000..9000).filter(|s| Facts::new(Which::gate(*s)).is_some_and(|f| f.env.day.locked.is_none() && is(&f)));
    there
        .map(|s| (s, sky_of(s)))
        .find_map(|(s, sky)| {
            let at = noon(&sky, hour);
            sky.at(at, None, &Eye::GATE, hour);
            let high = hour.heavens.sun[1] > 0.4 && hour.eclipsed == 0.0;
            sky.at(at + sky.env.day.minutes * 30_000.0, None, &Eye::GATE, hour);
            (high && hour.heavens.sun[1] < -0.2).then_some((s, sky, at))
        })
        .unwrap()
}
/// The first gate's world whose suns are so: by the rules alone.
fn first(is: impl Fn(&Facts) -> bool) -> u32 {
    (1..6000).find(|s| Facts::new(Which::gate(*s)).is_some_and(|f| is(&f))).unwrap()
}
fn alone(f: &Facts, kind: StellarKind, kelvin: core::ops::Range<f64>) -> bool {
    let s = &f.system.star;
    !f.system.layout.paired() && s.kind == kind && kelvin.contains(&s.temperature)
}
/// The day's hour the sun is highest, near `NOW`.
fn noon(sky: &Sky, hour: &mut Hour) -> f64 {
    let day = sky.env.day.minutes * 60_000.0;
    let high = |t: f64, hour: &mut Hour| {
        sky.at(t, None, &Eye::GATE, hour);
        hour.heavens.sun[1]
    };
    (0..96).map(|k| NOW + day * f64::from(k) / 96.0).max_by(|a, b| high(*a, hour).total_cmp(&high(*b, hour))).unwrap()
}
/// How wide its sun is in its sky, degrees.
fn wide_of(f: &Facts) -> f64 {
    0.533 * f.system.star.radius * (f.env.star.insolation / f.system.star.luminosity).sqrt()
}
/// How far an eye would open by day if its star's light were all a black body's, as much as it warms: the 2D game's, by what this game shows of it.
fn open_for(sky: &Sky) -> f64 {
    sky_exposure(&sky.env) * 0.55
}
fn off(a: V3, b: V3) -> f64 {
    (0..3).map(|c| (a[c] / b[c] - 1.0).abs()).fold(0.0, f64::max)
}

/// Under a sun like ours nothing changes but by a hair; a red dwarf's light is its own for an eye: less than it warms, its colour its star's; the eye opens for
/// it, and takes most of its red for white.
#[test]
fn a_sun_gives_an_eye_its_own_light() {
    let mut hour = Hour::default();
    let (sunny, sky, at) = by_day(|f| alone(f, StellarKind::Main, 5700.0..5850.0), &mut hour);
    let was = star_color(sky.env.star.temperature).map(|c| c * sky.env.star.insolation);
    let open = open_for(&sky);
    assert!(off(sky.star, was) < 0.05 && (sky.exposure / open - 1.0).abs() < 0.03, "{sunny}: {was:?} {:?}, {open} {}", sky.star, sky.exposure);
    sky.at(at, None, &Eye::GATE, &mut hour);
    let told = sky.give_faces(&hour, &Eye::GATE, &SEEN, None);
    assert!(told.white[3] == 1.0 && told.white[..3].iter().all(|c| (c - 1.0).abs() < 0.03), "{:?}", told.white);
    assert_eq!((told.held, told.sun[0].corona), ([0.0; 4], [0.0; 4]), "no glass for a sun so small, no corona by day");
    assert!(told.glow[0] > 20.0 && told.glow[2] > 20.0, "nor for its sky's glow: {:?}", told.glow);

    let (red, sky, at) = by_day(|f| alone(f, StellarKind::Main, 2700.0..3300.0), &mut hour);
    let warmed = sky.env.star.insolation;
    let was = open_for(&sky);
    let star = sky.system.map.bodies[sky.system.sun()].star.clone().unwrap();
    assert!((lum(sky.star) / (warmed * eye_share(star.temperature)) - 1.0).abs() < 1e-6 && lum(sky.star) < 0.6 * warmed, "{red}: {:?} for {warmed}", sky.star);
    assert!(off(sky.star.map(|c| c / lum(sky.star)), color_of(&star)) < 1e-6);
    assert!(sky.exposure > was, "{} for {was}", sky.exposure);
    sky.at(at, None, &Eye::GATE, &mut hour);
    let told = sky.give_faces(&hour, &Eye::GATE, &SEEN, None);
    let (raw, eased) = (hour.star, each(|c| hour.star[c] * f64::from(told.white[c])));
    assert!((lum(eased) / lum(raw) - 1.0).abs() < 1e-3, "as bright, white or not");
    assert!(raw[0] / raw[2] > 1.4 * eased[0] / eased[2] && eased[0] > eased[2], "less red, still warm: {raw:?} {eased:?}");
}

/// Under an ember, whose light holds no blue, what light there is of another colour stays near its own: a lamp in a cabin, a screen (ticket 190).
#[test]
fn an_embers_day_turns_no_lamp_blue() {
    let (sky, mut hour) = (sky_of(66), Hour::default());
    let at = noon(&sky, &mut hour);
    sky.at(at, None, &Eye::GATE, &mut hour);
    assert!(hour.star[2] < 1e-3 * lum(hour.star), "no blue: {:?}", hour.star);
    let white = sky.give_faces(&hour, &Eye::GATE, &SEEN, None).white;
    println!("{white:?}");
    assert!(white[0] < 1.0 && white[2] < 3.0, "{white:?}");
}

/// Of two suns that light the days together each gives its own; together, what they gave as one was told of both.
#[test]
fn two_suns_give_what_both_do() {
    let seed = first(|f| f.system.layout.paired() && f.system.stars[..2].iter().all(|s| s.kind == StellarKind::Main));
    let (sky, mut hour) = (sky_of(seed), Hour::default());
    let stars = sky.system.map.system.stars.clone();
    sky.at(NOW, None, &Eye::GATE, &mut hour);
    let (first, second) = (lum(hour.star), lum(each(|c| hour.star[c] * hour.suns[0].at_home[c])));
    let all: f64 = stars[..2].iter().map(|s| s.luminosity).sum();
    let of = |k: usize| sky.env.star.insolation * stars[k].luminosity / all * eye_share(stars[k].temperature);
    // (The second is as far as it is just now: some way nearer or farther than its share of the whole says.)
    assert!((first / of(0) - 1.0).abs() < 0.02 && (0.5..2.0).contains(&(second / of(1))), "{seed}: {first} {}, {second} {}", of(0), of(1));
    assert_eq!(hour.faces.len(), hour.suns.len().min(2) + 1);
    // (The one hidden, the sky is still lit by the other: what lights it is told beside its star's light, which an eclipse all but takes away.)
    let mut f: Box<Frame> = Box::new(Frame::zeroed());
    let mut lit = |much: f64| {
        (hour.eclipsed, hour.hides[0]) = (much, much);
        sky.give(&hour, &Eye::GATE, &SEEN, &mut f);
        // (Its land's sky as dark as its sky, and the air before that land: one star for all, as the sky's own pass has it.)
        let star = f64::from(f.u_star.x);
        let near = |a: f64, b: f64| assert!((a - b).abs() <= 1e-6 * hour.star[0], "{much}: {a} {b}");
        near(star, hour.star[0] * hour.left());
        near(star * f64::from(f.u_skyShows), hour.star[0] * hour.left());
        near(star * f64::from(f.u_sunShows), hour.star[0] * (1.0 - much));
        sky.give_own(&hour, &Eye::GATE, &SEEN, &mut f);
        near(f64::from(f.u_star.x), star);
        (star, f.u_bodyLight.iter().map(|b| star * f64::from(b.x)).sum::<f64>())
    };
    let (day, dusk) = (lit(0.0), lit(1.0));
    assert!(dusk.0 < 1e-3 * day.0 && day.1 > 0.0 && (dusk.1 / day.1 - 1.0).abs() < 1e-4, "{seed}: {day:?} {dusk:?}");
}

/// On high ground a sun shines on from under the level: its light comes from there, not from overhead, till it gives none; as bright just after as just before.
#[test]
fn a_sun_under_the_level_lights_a_summit_from_the_level() {
    let mut hour = Hour::default();
    let (_, sky, at) = by_day(|f| alone(f, StellarKind::Main, 5000.0..6500.0) && f.env.atmosphere.pressure > 0.5, &mut hour);
    let table = SkyLight { values: vec![[0.05; 3]; 1024], top: sky.air.top };
    let day = sky.env.day.minutes * 60_000.0;
    let (mut shone, mut went) = (0, false);
    for k in 0..4000 {
        sky.at(at + day * f64::from(k) / 8000.0, None, &Eye::GATE, &mut hour);
        hour.lights.clear();
        let (sun, l) = (hour.sun.at, sky.land_light(&hour, &Eye::GATE, &table, 9000.0, 1.0));
        if sun[1] <= 0.0 && lum(l.direct) > 0.0 {
            assert_eq!(l.from[1], 0.0, "{sun:?}");
            assert!(l.from[0] * sun[0] - l.from[2] * sun[2] > 0.99, "{:?} for a sun at {sun:?}", l.from);
            shone += 1;
        }
        went |= sun[1] < 0.0 && lum(l.direct) == 0.0 && l.from == [0.0, 1.0, 0.0];
    }
    assert!(shone > 0 && went, "{shone} {went}");
}

/// Another sun's dusk ends as slowly as the first's: its light was cut off whole as it came 5.7° under the horizon, down a line across the land seen from space.
#[test]
fn another_suns_dusk_is_never_cut() {
    let (sky, mut hour) = (sky_of(182), Hour::default());
    // (A sky as bright whatever the sun's height: what is left out of it shows.)
    let table = SkyLight { values: vec![[0.05; 3]; 1024], top: sky.air.top };
    let day = sky.env.day.minutes * 60_000.0;
    let mut lit = |k: u32| {
        sky.at(NOW + day * f64::from(k) / 1000.0, None, &Eye::GATE, &mut hour);
        (hour.suns[0].at[1], lum(sky.land_light(&hour, &Eye::GATE, &table, 0.0, 1.0).ambient))
    };
    let (mut last, mut sets) = (lit(0), 0);
    for k in 1..=1000 {
        let now = lit(k);
        if (last.0 > -0.1) != (now.0 > -0.1) {
            assert!((now.1 / last.1 - 1.0).abs() < 0.01, "{last:?} then {now:?}");
            sets += 1;
        }
        last = now;
    }
    assert!(sets >= 2, "it sets and rises: {sets}");
}

/// Under clouds, a second sun's dusk colours the land as the first's does: only the first's did.
#[test]
fn another_suns_dusk_is_seen_under_clouds() {
    let (sky, mut hour) = (sky_of(182), Hour::default());
    let table = SkyLight { values: vec![[0.0; 3]; 1024], top: sky.air.top };
    let day = sky.env.day.minutes * 60_000.0;
    // (The second low, the first too high to light the clouds from beneath or well under the horizon.)
    let time = (0..4000).map(|k| NOW + day * f64::from(k) / 96.0).find(|t| {
        sky.at(*t, None, &Eye::GATE, &mut hour);
        let (first, second) = (hour.sun.at[1], hour.suns[0].at[1]);
        (first > 0.31 || first < -0.12) && (0.02..0.1).contains(&second) && hour.suns[0].hidden == 0.0 && hour.eclipsed == 0.0
    });
    let time = time.expect("its suns go far enough apart");
    let mut gives = |over: f64| {
        sky.at(time, Some(AtEye { over, ..Default::default() }), &Eye::GATE, &mut hour);
        sky.land_light(&hour, &Eye::GATE, &table, 0.0, 1.0).ambient
    };
    let (clear, covered) = (gives(0.0), gives(1.0));
    assert!(covered[0] > clear[0], "{clear:?} then {covered:?}");
}

/// Of two suns that light the days, the lesser has its own way: what is told of it apart is what level ground has of it already, so that only what is
/// turned to it or from it changes. None under one sun.
#[test]
fn the_other_sun_lights_from_its_own_side() {
    // (World 182, whose suns go some 20° apart: nearer than 3° they cast one shadow, and are one light.)
    let seed = 182;
    let (sky, mut hour) = (sky_of(seed), Hour::default());
    let table = SkyLight { values: vec![[0.05; 3]; 1024], top: sky.air.top };
    let day = sky.env.day.minutes * 60_000.0;
    let (l, second) = (0..4000)
        .find_map(|k| {
            sky.at(NOW + day * f64::from(k) / 24.0, None, &Eye::GATE, &mut hour);
            let (first, second) = (hour.sun.at, hour.suns.first()?.at);
            let clear = first[1] > 0.3 && second[1] > 0.3 && hour.eclipsed == 0.0 && hour.suns[0].hidden == 0.0;
            let near = (0..3).map(|c| first[c] * second[c]).sum::<f64>();
            let l = clear.then(|| sky.land_light(&hour, &Eye::GATE, &table, 0.0, 1.0))?;
            if near > 0.9987 {
                assert_eq!(l.beside, [[0.0; 3]; 2], "one light, one shadow");
            }
            (near < 0.98).then_some((l, second))
        })
        .unwrap();
    let [way, light] = l.beside;
    assert!(lum(light) > 0.0 && lum(light) < lum(l.direct), "{seed}: {light:?} beside {:?}", l.direct);
    assert!((way[0] * second[0] + way[1] * second[1] - way[2] * second[2] - 1.0).abs() < 1e-3, "{seed}: {way:?} for {second:?}");
    // (Level ground: the same as when it was all in the sky's light. A slope that faces it has more of it, one turned away none.)
    let more = |n: V3| (0..3).map(|c| way[c] * n[c]).sum::<f64>().max(0.0) - way[1].max(0.0);
    assert!(more([0.0, 1.0, 0.0]).abs() < 1e-12 && more(way) > 0.0 && more(way.map(|c| -c)) < 0.0);
    // (And the sky's light has at least that much, or a slope turned away would be darker than dark.)
    assert!((0..3).all(|c| l.ambient[c] >= light[c] * way[1] * 0.999), "{seed}: {:?} for {light:?}", l.ambient);
    let mut told = sky.give_faces(&hour, &Eye::GATE, &SEEN, None);
    told.lit_beside(&l, true, None);
    assert_eq!((told.beside_to[3], told.beside[3]), (1.0, 1.0));
    assert!(told.beside[1] > 0.0);

    let one = first(|f| alone(f, StellarKind::Main, 5000.0..6500.0));
    let sky = sky_of(one);
    for k in 0..24 {
        sky.at(NOW + day * f64::from(k) / 24.0, None, &Eye::GATE, &mut hour);
        assert_eq!(sky.land_light(&hour, &Eye::GATE, &table, 0.0, 1.0).beside, [[0.0; 3]; 2], "{one}: under one sun");
    }
}

fn opened(sky: &Sky, hour: &Hour) -> Wanted {
    opened_from(sky, hour, &Eye::GATE)
}
fn opened_from(sky: &Sky, hour: &Hour, eye: &Eye) -> Wanted {
    let table = SkyLight { values: vec![[0.05; 3]; 1024], top: sky.air.top };
    let bright = lum(hour.star) * hour.left();
    let read = Read { sky: 0.3 * bright, below: 0.1 * bright };
    sky.wanted(hour, eye, &table, Some(read), &Round { reflects: 0.2, lamps: [0.0; 3], sun_seen: 1.0, look: None, room: None })
}
/// A flare lights the day and the eye does not close for it, or it would not be seen; a great one closes it but the last half. The player's comfort takes it away.
#[test]
fn a_flare_is_seen() {
    let mut hour = Hour::default();
    let (_, mut sky, at) = by_day(|f| alone(f, StellarKind::Main, 2700.0..3300.0), &mut hour);
    let mut with = |adds: f64, rays: f64| {
        sky.rays = rays;
        sky.ordered = (adds > 0.0).then_some(Ordered { adds, at });
        sky.at(at, None, &Eye::GATE, &mut hour);
        let told = sky.give_faces(&hour, &Eye::GATE, &SEEN, None);
        (lum(hour.star), opened(&sky, &hour).open, told)
    };
    let (none, open, _) = with(0.0, 1.0);
    let seen = |(light, wide, _): (f64, f64, world::sky::faces::Told)| light * wide / (none * open);
    let (one, great) = (with(1.0, 1.0), with(20.0, 1.0));
    assert!((one.0 / none - 2.0).abs() < 0.1 && (great.0 / none - 21.0).abs() < 1.0, "{} {}", one.0 / none, great.0 / none);
    assert!((1.7..2.1).contains(&seen(one)) && (1.5..3.0).contains(&seen(great)), "{} {}", seen(one), seen(great));
    let patch = one.2.sun[0];
    assert!(patch.burns[3] == 1.0 && patch.flare[3] > 0.0 && patch.flare[3] < 0.6, "{patch:?}");
    // (Its disc's own light stays what it was: only the patch is brighter.)
    assert!((f64::from(patch.disc[1]) * one.0 / none - f64::from(with(0.0, 1.0).2.sun[0].disc[1])).abs() < 0.15, "{:?}", patch.disc);
    assert_eq!(with(20.0, 0.0).0, with(0.0, 0.0).0, "none of it at no comfort's share");
    // (It stands on the side its world sees, near the edge of that side, wherever on the world the eye is: it was told by the gate's own ways, and
    // stood behind its star seen from elsewhere.)
    sky.rays = 1.0;
    sky.ordered = Some(Ordered { adds: 1.0, at });
    for up in [Eye::GATE.up, [1.0, 0.0, 0.0], [0.0, -0.6, 0.8]] {
        let eye = Eye { up, frame: frame_at(up), ..Eye::GATE };
        sky.at(at, None, &eye, &mut hour);
        let way = sky.give_faces(&hour, &eye, &SEEN, None).sun[0].flare;
        let faces: f64 = (0..3).map(|c| -f64::from(way[c]) * hour.sun.at[c]).sum();
        assert!((faces - (1.0 - 0.86f64.powi(2) - 0.15f64.powi(2)).sqrt()).abs() < 0.01, "from {up:?}: {faces}");
    }
}

/// A small moon before the sun darkens the land under its shadow, not the whole world seen from far off; the sun it hides from the ground is hidden there all the same.
#[test]
fn a_small_moons_shadow_is_no_night() {
    let (mut hour, sky) = (Hour::default(), sky_of(44));
    let mut from = |high: f64| {
        let eye = Eye { y: high, high, aloft: Some(0.0), ..Eye::GATE };
        sky.at(1_798_716_582_000.0, None, &eye, &mut hour);
        (hour.eclipsed, hour.hides[0])
    };
    let [ground, plane, orbit, far] = [0.0, 12_000.0, 1_000_000.0, 15_000_000.0].map(&mut from);
    assert!(ground.0 > 0.9 && plane == ground && ground.1 == ground.0, "{ground:?} {plane:?}");
    assert!(orbit.0 < 0.5 && far.0 == 0.0, "{orbit:?} {far:?}");
}
/// The eye opens to an eclipse from high up as from the ground: the land under it was told as by day, the eye closed to it, and 12 km up all was black.
#[test]
fn an_eclipse_is_seen_from_high_up() {
    let mut hour = Hour::default();
    let (_, sky, at) = by_day(|f| alone(f, StellarKind::Main, 2700.0..3300.0), &mut hour);
    let mut open = |much: f64, high: f64| {
        let eye = Eye { y: high, high, aloft: Some(0.0), ..Eye::GATE };
        sky.at(at, None, &eye, &mut hour);
        (hour.eclipsed, hour.hides[0]) = (much, much);
        opened_from(&sky, &hour, &eye).open
    };
    let (ground, high, day) = (open(1.0, 2.0), open(1.0, 12_000.0), open(0.0, 12_000.0));
    assert!(high > 0.3 * ground && high > 10.0 * day, "{ground} on the ground, {high} from 12 km, {day} there by day");
}
/// A sun wholly hidden leaves its sky a dusk, not a gloomy day, and its corona is told, by degrees once nine tenths of it are hidden.
#[test]
fn an_eclipse_shows_a_corona() {
    let mut hour = Hour::default();
    let (_, sky, at) = by_day(|f| alone(f, StellarKind::Main, 2700.0..3300.0), &mut hour);
    let mut hidden = |much: f64| {
        sky.at(at, None, &Eye::GATE, &mut hour);
        (hour.eclipsed, hour.hides[0]) = (much, much);
        let told = sky.give_faces(&hour, &Eye::GATE, &SEEN, None);
        let light = sky.land_light(&hour, &Eye::GATE, &SkyLight { values: vec![[0.05; 3]; 1024], top: sky.air.top }, 0.0, sky.exposure);
        assert!(told.glow[2] > 20.0 || much > 0.9, "what is lit out there is held in an eclipse alone");
        (hour.left(), told.sun[0], hour.straight(), lum(light.ambient))
    };
    // (Its land has the same dusk as its sky; it was black.)
    let lands = [0.0, 1.0].map(|much| hidden(much).3);
    assert!((8e-5..5e-3).contains(&(lands[1] / lands[0])), "{lands:?}");
    assert!((hidden(1.0).0 - 1e-4).abs() < 1e-12);
    // (Its glare goes with what is seen of it, down to its corona's: with what is left in the sky, it drew a white sun over the moon before it.)
    let glares = [0.0, 0.9, 1.0].map(|much| hidden(much).2);
    assert!(glares[0] == 1.0 && (glares[1] - 0.1).abs() < 1e-9 && glares[2] < 1e-5, "{glares:?}");
    let told = [0.0, 0.9, 0.94, 1.0].map(|much| hidden(much).1);
    let bright = told.map(|t| t.corona[0]);
    assert!(bright[0] == 0.0 && bright[1] == 0.0 && bright[2] > 0.0 && bright[3] > bright[2], "{bright:?}");
    // (Neither it nor its pink edge is seen through the disc's dark glass, which is told by what its disc is shown by.)
    let whole = told[3];
    assert!((whole.north[3] * whole.disc[1] - 1.0).abs() < 1e-3 && whole.corona[1] > 1.0, "{whole:?}");
}

/// From an orbit's night the corona comes before the disc, and the disc by degrees: the world hides its sun as a moon does. Under the air's top it is not asked: its
/// ground's edge does it.
#[test]
fn from_orbit_the_corona_rises_first() {
    let mut hour = Hour::default();
    let (_, sky, at) = by_day(|f| alone(f, StellarKind::Main, 5000.0..6000.0), &mut hour);
    sky.at(at, None, &Eye::GATE, &mut hour);
    let sun = hour.heavens.sun;
    let side = { let v = [sun[1], -sun[0], 0.0]; let l = v.iter().map(|c| c * c).sum::<f64>().sqrt(); v.map(|c| c / l) };
    // (Its way up so far round from right behind the world.)
    let mut from = |round: f64, y: f64| {
        let (s, c) = round.to_radians().sin_cos();
        let up = each(|k| side[k] * s - sun[k] * c);
        let eye = Eye { up, frame: frame_at(up), y, high: y, aloft: Some(1.0) };
        sky.at(at, None, &eye, &mut hour);
        let told = sky.give_faces(&hour, &eye, &SEEN, None);
        // (Its glare is where the sun is seen: over its middle while the world hides the lower part of it.)
        assert!(!(0.02..0.98).contains(&hour.hides[0]) || y < 2e5 || hour.sun.glare[1] > hour.sun.at[1], "{round}");
        (hour.hides[0], told.sun[0].corona[0], hour.straight())
    };
    let steps: Vec<(f64, f32, f64)> = (0..=9000).map(|k| from(f64::from(k) / 100.0, 1e6)).collect();
    assert!(steps[0].0 == 1.0 && steps[0].1 > 0.0, "{:?}", steps[0]);
    let first = steps.iter().position(|s| s.0 < 1.0).unwrap();
    // (All of it over the edge, but pressed flat by the air's rim: whole once that is past, a hundredth from it.)
    let whole = steps.iter().position(|s| s.0 < 0.01).unwrap();
    assert!((20..300).contains(&(whole - first)) && steps[..first].iter().all(|s| s.1 > 0.0) && steps[whole..].iter().all(|s| s.1 == 0.0), "{first} to {whole}");
    let wrong = steps.windows(2).enumerate().find(|(_, w)| !(w[1].0 <= w[0].0 + 1e-9 && w[0].0 - w[1].0 < 0.06 && w[1].2 >= w[0].2 - 1e-9));
    assert!(wrong.is_none(), "by degrees: {wrong:?}, from {first} to {whole}");
    assert_eq!(from(0.0, 90_000.0).0, 0.0);
}

/// A sun's glare is round its disc as its sky's pass draws it, raised by the air as much, by one rule from the ground to orbit.
#[test]
fn the_air_raises_a_sun_and_its_glare_as_much() {
    let mut hour = Hour::default();
    let (_, sky, at) = by_day(|f| alone(f, StellarKind::Main, 5000.0..6000.0) && f.env.atmosphere.pressure > 0.5, &mut hour);
    let mut f = Frame::zeroed();
    let day = sky.env.day.minutes * 60_000.0;
    let mut low = 0;
    for (y, k) in [0.0, 3000.0, 12_000.0, 60_000.0, 1e6].into_iter().flat_map(|y| (0..300).map(move |k| (y, k))) {
        let eye = Eye { y, high: y, aloft: (y > 0.0).then_some(1.0), ..Eye::GATE };
        sky.at(at + day * f64::from(k) / 600.0, None, &eye, &mut hour);
        sky.give(&hour, &eye, &SEEN, &mut f);
        let sine = |v: V3| v[1].clamp(-1.0, 1.0).asin().to_degrees();
        let (there, seen) = (sine(hour.sun.at), sine(hour.sun.glare));
        // (Once it is under the planet's edge none of its glare is left: at midnight it shone red through the ground.)
        let edge = -(sky.radius / (sky.radius + y)).acos().to_degrees();
        assert!(there > edge - 2.0 || f.u_glare[3] * f.u_glare[0] < 1e-6 || hour.hides[0] >= 1.0, "{y} m, {there}: {:?}", f.u_glare);
        if hour.eclipsed > 0.0 || hour.hides[0] > 0.0 || there < -20.0 {
            continue;
        }
        // (From where a pixel is to what it shows, as the sky's pass has it.)
        let shows = seen - sky.bent_down(seen.to_radians(), y).to_degrees();
        assert!((shows - there).abs() < 0.01, "{y} m: at {there}, seen at {seen}, where the sky has {shows}");
        low += i32::from(y == 0.0 && seen - there > 0.3);
    }
    assert!(low > 0, "seen setting");
}

/// Out in space a sun has its own kind's glare in place of the one through air, and no beams (the owner, 2026-12-30: "Each stars should get their dedicated glare"); on the ground
/// it has none of that; in orbit the first of it over the world's edge still has its soft light, less and less as the whole comes up.
#[test]
fn its_own_glare_in_space() {
    let mut hour = Hour::default();
    let (_, sky, at) = by_day(|f| alone(f, StellarKind::Main, 5000.0..6000.0) && f.env.atmosphere.pressure > 0.5, &mut hour);
    let mut f = Frame::zeroed();
    let day = sky.env.day.minutes * 60_000.0;
    for (y, clean) in [(0.0, false), (10_000.0, false), (150_000.0, true), (4e5, true), (1e9, true)] {
        let eye = Eye { y, high: y, aloft: (y > 0.0).then_some(1.0), ..Eye::GATE };
        let (mut up, mut partly) = (0, 0);
        for k in 0..2000 {
            sky.at(at + day * f64::from(k) / 2000.0, None, &eye, &mut hour);
            sky.give(&hour, &eye, &SEEN, &mut f);
            let (glare, beams) = (f.u_glare[0] * f.u_glare[3], sky.shafts(&hour, &eye)[0]);
            let own = sky.give_faces(&hour, &eye, &SEEN, None).sun[0].halo[0][0];
            let shows = sky.seen_past_rim(hour.sun.at[1].clamp(-1.0, 1.0).asin(), hour.sun.radius, y);
            if hour.eclipsed > 0.0 || hour.before > 0.0 {
                continue;
            }
            if shows >= 0.98 && clean {
                assert!(glare == 0.0 && beams == 0.0, "{y} m: {glare}, {beams}");
                // (From so far out as a million km, as from its world.)
                assert!((0.5..3.0).contains(&own) || hour.hides[0] > 0.0, "{y} m: its own {own}");
                up += 1;
            } else if shows >= 0.98 && hour.sun.at[1] > 0.3 {
                assert!(glare > 0.0 && beams > 0.0 && own == 0.0, "{y} m: its glare where there is air");
                up += 1;
            } else if (0.02..0.5).contains(&shows) && y == 4e5 {
                partly += i32::from(glare > 0.0);
            }
        }
        assert!(up > 100, "{y} m: {up}");
        assert!(y != 4e5 || partly > 0, "the first of it, from orbit");
    }
}

/// Its halo in space stays round its own middle while its world hides a part of it, where its glare through air goes to the middle of what is left (seen on 2026-12-30 behind
/// world 15: a glow that stood off its star).
#[test]
fn its_halo_stays_round_its_middle() {
    let mut hour = Hour::default();
    // (No air, which bends its light and so moves it by itself, by 0.6 of its radius at world 66; and no giant to hide it. The eye goes round the world: whether it rises at
    // its gate is nothing here.)
    let bare = |f: &Facts| f.env.atmosphere.pressure < 1e-4 && f.system.giant.is_none() && wide_of(f) > 1.0;
    let sky = sky_of(first(|f| alone(f, StellarKind::BrownDwarf, 0.0..1e9) && bare(f)));
    let at = NOW;
    sky.at(at, None, &Eye::GATE, &mut hour);
    let (mut partly, mut aside) = (0, 0f64);
    let sun = hour.heavens.sun;
    let far = |a: V3, b: V3| (0..3).map(|c| (a[c] - b[c]).powi(2)).sum::<f64>().sqrt();
    for k in 0..4000 {
        // (Round the world, from under its sun to its far side.)
        let a = std::f64::consts::PI * f64::from(k) / 4000.0;
        let side = frame_at(sun)[0];
        let up: V3 = std::array::from_fn(|c| a.cos() * sun[c] + a.sin() * side[c]);
        let eye = Eye { up, frame: frame_at(up), y: 6e6, high: 6e6, aloft: Some(1.0) };
        sky.at(at, None, &eye, &mut hour);
        if !(0.1..0.9).contains(&hour.hides[0]) {
            continue;
        }
        let [x, y, z, _] = sky.give_faces(&hour, &eye, &SEEN, None).sun[0].seen.map(f64::from);
        assert!(far([x, y, z], hour.sun.at) < 0.05 * hour.sun.radius, "{:.2} of it hidden: {:.3} of its radius off", hour.hides[0], far([x, y, z], hour.sun.at) / hour.sun.radius);
        (partly, aside) = (partly + 1, aside.max(far(hour.sun.glare, hour.sun.at) / hour.sun.radius));
    }
    assert!(partly > 5 && aside > 0.2, "{partly} places, the middle of what is left {aside:.2} aside");
}

/// From orbit the sun comes up through the air's rim, before it would if its light went straight, pressed flat: as the whole of its disc has just come it gives a small
/// share of its light, and all of it only once it stands clear of the air (the owner, 2026-12-29: "focus on the sun itself precisely").
#[test]
fn from_orbit_the_sun_comes_as_a_thin_lens() {
    let mut hour = Hour::default();
    let (_, sky, _) = by_day(|f| alone(f, StellarKind::Main, 5000.0..6000.0) && f.env.atmosphere.pressure > 0.5, &mut hour);
    let (y, wide) = (4e5, 0.0047f64);
    let edge = -(sky.radius / (sky.radius + y)).acos();
    let past = |up: f64| sky.seen_past_rim(edge + up.to_radians(), wide, y);
    let first = (-400..0).map(|k| f64::from(k) / 100.0).find(|up| past(*up) > 0.0).expect("it comes before the straight edge");
    let lens = past(first + 2.0 * wide.to_degrees());
    println!("it breaks the edge {first} degrees under the straight one; its disc whole, {lens} of its light");
    assert!(first < -0.6 - wide.to_degrees() && (0.05..0.5).contains(&lens), "{first} {lens}");
    assert!((0..600).map(|k| past(first + f64::from(k) / 100.0)).collect::<Vec<_>>().windows(2).all(|w| w[1] >= w[0] - 1e-6 && w[1] - w[0] < 0.03), "by degrees");
    assert!(past(6.0) > 0.99);
}

/// A wide red sun is never drawn brighter than its dark glass has it, down to the last of it: its spots are seen as it sets.
#[test]
fn a_wide_sun_is_seen_down_to_the_edge() {
    let mut hour = Hour::default();
    let (seed, sky, _) = by_day(|f| alone(f, StellarKind::Main, 2500.0..3100.0) && wide_of(f) > 1.8, &mut hour);
    let day = sky.env.day.minutes * 60_000.0;
    let mut last = 0;
    for k in 0..4000 {
        sky.at(NOW + day * f64::from(k) / 4000.0, None, &Eye::GATE, &mut hour);
        let (up, wide) = (hour.heavens.sun[1], hour.sun.radius);
        // (From a radius under the edge, its top seen, to ten degrees over it.)
        if !(-wide..0.17).contains(&up) || hour.eclipsed > 0.0 {
            continue;
        }
        let all = sky.give_faces(&hour, &Eye::GATE, &SEEN, None);
        // (And the sky's glow round it is held well under it, or it would be as white: its edge was lost in it.)
        assert!(all.glow[0] + all.glow[1] + all.held[0] < 0.6 && all.glow[2] > 20.0, "{:?} {:?}", all.glow, all.held);
        let told = all.sun[0];
        // (As the sky's pass lights it, at a point of it so far over its middle, there where the air shows it.)
        for over in [0.0, 0.5, 1.0] {
            let there = (up + over * wide + 0.0095 * sky.refract * (1.0 - (up / 0.17).min(1.0).powi(2) * (3.0 - 2.0 * (up / 0.17).min(1.0)))).max(0.0047);
            let through = sun_left(&sky.air_everywhere, 0.0, there);
            let seen = lum(each(|c| hour.star[c] * f64::from(told.disc[c]) * through[c])) * sky.exposure / (std::f64::consts::PI * wide * wide);
            assert!(seen < 3.5, "{seed}: {seen}, {} degrees up, {over} of its radius over its middle", up.to_degrees());
            last += 1;
        }
    }
    assert!(last > 60, "{last}");
}

/// From its world a pulsar is a steady point, as it truly is. Some thousand of its radii away its beams are told, its glare is held so that they are seen, and its light swells
/// softly as one goes by: none of that for a player who wants no flares. A magnetar's field is told too; a plain neutron star has none.
#[test]
fn a_dead_star_wakes_from_close() {
    for (kind, beams) in [(StellarKind::Pulsar, 1.0), (StellarKind::Magnetar, 0.3), (StellarKind::NeutronStar, 0.0)] {
        // (Its own: a sky keeps its suns' faces from one moment to the next.)
        let mut hour = Hour::default();
        let Some(seed) = (1..20_000).find(|s| Facts::new(Which::gate(*s)).is_some_and(|f| alone(&f, kind, 0.0..1e9))) else {
            assert!(kind == StellarKind::NeutronStar, "no world of a {kind:?}");
            continue;
        };
        let mut sky = sky_of(seed);
        sky.at(NOW, None, &Eye::GATE, &mut hour);
        let steady = sky.star;
        let told = sky.give_faces(&hour, &Eye::GATE, &SEEN, None);
        assert!(hour.star == steady && told.sun[0].beam[3] == 0.0 && told.sun[0].shape[3] == 4.0, "{kind:?}: from its world");
        // (So many of its radii from it, for ten seconds: how much it swells; the most it does so in a sixtieth of one.)
        let mut near = |radii: f64, rays: f64| {
            sky.rays = rays;
            let mut seen: Vec<f64> = Vec::new();
            let (mut last, mut was) = (None, None);
            for beat in 0..600 {
                let at = NOW + f64::from(beat) * 1000.0 / 60.0 / rules::ephemeris::EARTH_PACE;
                sky.at(at, None, &Eye::GATE, &mut hour);
                let up = hour.heavens.sun;
                let y = hour.heavens.sun_far - radii * sky.sun_across(&hour.heavens) - sky.radius;
                let eye = Eye { up, frame: frame_at(up), y, high: y, aloft: Some(1.0) };
                sky.at(at, None, &eye, &mut hour);
                was = last.replace(sky.give_faces(&hour, &eye, &SEEN, None));
                seen.push(lum(hour.star) / lum(steady));
            }
            let (least, most) = seen.iter().fold((f64::INFINITY, 0f64), |(a, b), s| (a.min(*s), b.max(*s)));
            (last.unwrap(), least, most, seen.windows(2).fold(0f64, |m, w| m.max((w[1] - w[0]).abs())), was.unwrap())
        };
        let (told, least, most, step, before) = near(3000.0, 1.0);
        let its = told.sun[0];
        if beams > 0.0 {
            // (Its matter trails the pole it left: dead.wgsl turns it back about the star's north, so its beams go round that the left-handed way.)
            let way = |b: [f32; 4]| [0, 1, 2].map(|c| f64::from(b[c]));
            let (north, b, was) = (way(its.north), way(its.beam), way(before.sun[0].beam));
            let on = dot3(cross3(north, was), [0, 1, 2].map(|c| b[c] - was[c]));
            assert!(on < 0.0, "{kind:?}: its beams go round the other way, {on}");
            // (Its streams run by seconds of play, twenty a unit: a game's beat apart.)
            let ran = 20.0 * f64::from(its.close[0] - before.sun[0].close[0]);
            assert!((ran - 1.0 / 60.0).abs() < 3e-3, "{kind:?}: {ran} s in a beat");
        }
        println!("{kind:?}, world {seed}: {least} to {most}, {step} a beat; {:?} {:?}, held {}", its.beam, its.turns, told.held[0]);
        assert!((its.turns[0] / 3000.0 - 1.0).abs() < 0.01 && its.turns[1] == beams, "{:?}", its.turns);
        assert!((its.beam[3] > 0.0) == (beams > 0.0) && told.held[0] < 1.0, "{:?} {}", its.beam, told.held[0]);
        assert!(least >= 1.0 && most < 3.0 && step < 0.09 && (kind != StellarKind::Pulsar || most > 1.03), "{kind:?}: {least} to {most}, {step} a beat");
        let (_, least, most, ..) = near(3000.0, 0.0);
        assert!((least - 1.0).abs() < 1e-9 && (most - 1.0).abs() < 1e-9, "with no flares: {least} to {most}");
        assert!(near(2_600_000.0, 1.0).0.sun[0].beam[3] == 0.0, "from too far");
    }
}

/// Flown to from its world down to four of its radii, no star changes by a jump (the owner: "The player really shouldn't notice any abrupt changes"): at every fiftieth nearer, what
/// is told of its disc, as the eye has it, of its glare, its ground, its beams, of what white is and of its light in a cabin is all but what it was.
#[test]
fn no_star_changes_by_a_jump_on_the_way_in() {
    let kinds = [
        (StellarKind::Main, 2500.0..3400.0), (StellarKind::Main, 5500.0..5900.0), (StellarKind::Main, 8000.0..9900.0), (StellarKind::Main, 15_000.0..60_000.0), (StellarKind::Giant, 0.0..1e9),
        (StellarKind::WolfRayet, 0.0..1e9), (StellarKind::WhiteDwarf, 0.0..1e9), (StellarKind::BrownDwarf, 0.0..1e9), (StellarKind::Pulsar, 0.0..1e9), (StellarKind::Magnetar, 0.0..1e9),
    ];
    let mut wrong = Vec::new();
    for (kind, kelvin) in kinds {
        let Some(seed) = (1..6000).find(|s| Facts::new(Which::gate(*s)).is_some_and(|f| alone(&f, kind, kelvin.clone()))) else {
            println!("{kind:?}, {kelvin:?}: no world of it");
            continue;
        };
        let (mut hour, sky) = (Hour::default(), sky_of(seed));
        sky.at(NOW, None, &Eye::GATE, &mut hour);
        let (from, across) = (hour.heavens.sun_far, sky.sun_across(&hour.heavens));
        let mut near = |far: f64| {
            let up = hour.heavens.sun;
            let y = hour.heavens.sun_far - far - sky.radius;
            let eye = Eye { up, frame: frame_at(up), y, high: y, aloft: Some(1.0) };
            sky.at(NOW, None, &eye, &mut hour);
            let (told, face) = (sky.give_faces(&hour, &eye, &SEEN, None), &hour.faces[0]);
            let (s, cast) = (told.sun[0], hour.cast[0].on([1.0; 3]));
            let wide = hour.sun.radius * f64::from(s.shape[1]);
            let light = sky.exposure * lum(hour.star) * hour.sun.light / (std::f64::consts::PI * wide * wide);
            // (What an eye makes of it; what is told by its times by its logarithm.)
            let seen = |v: f64| 1.0 - (-v).exp();
            let times = |v: f32| f64::from(v.max(1e-3)).ln();
            let mut all: Vec<(&str, f64)> = Vec::new();
            if s.shape[3] != 4.0 {
                all.extend((0..3).map(|c| ("disc", seen(light * f64::from(s.disc[c]) * face.face.color[c] / lum(face.face.color)))));
            }
            all.extend((0..3).map(|c| ("glare", seen(1.37 * f64::from(s.halo[0][0] * s.halo[1][c])))));
            all.extend((0..3).flat_map(|c| [("its colour", f64::from(s.halo[1][c])), ("its colour farther out", f64::from(s.halo[2][c])), ("white", f64::from(told.white[c])), ("a cabin", cast[c])]));
            all.extend([("how wide its glare is", times(s.halo[0][1])), ("how white", f64::from(s.halo[1][3])), ("ground", f64::from(s.close[2])), ("fire", f64::from(s.high[3]))]);
            all.push(("beams", if s.beam[3] > 0.0 { f64::from(s.beam[3]) * light * wide * wide / 0.8 } else { 0.0 }));
            all
        };
        // (From a tenth of the way off, past what its world does to it.)
        let steps = ((0.9 * from / (4.0 * across)).ln() / 0.02) as i32;
        let mut most: Vec<(&str, f64, f64)> = Vec::new();
        let mut was = near(0.9 * from);
        for k in 1..=steps {
            let far = 0.9 * from * (-0.02 * f64::from(k)).exp();
            let now = near(far);
            for (a, b) in was.iter().zip(&now) {
                let by = (a.1 - b.1).abs();
                match most.iter_mut().find(|m| m.0 == b.0) {
                    Some(m) if m.1 >= by => {}
                    Some(m) => *m = (b.0, by, far / across),
                    None => most.push((b.0, by, far / across)),
                }
            }
            was = now;
        }
        println!("{kind:?} {kelvin:?}, world {seed}, {steps} steps: {}", most.iter().map(|m| format!("{} {:.4} at {:.0}", m.0, m.1, m.2)).collect::<Vec<_>>().join(", "));
        wrong.extend(most.into_iter().filter(|m| m.1 > 0.02).map(|m| (kind, seed, m)));
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// What a sun lights from close is of the fire it is seen as, and no brighter than its disc: a jumper's cabin was burnt white beside an orange star. From its world, from orbit and
/// from half way, its light is what it was; between, it goes by degrees.
#[test]
fn what_a_near_sun_lights_is_of_its_fire() {
    for (kelvin, red) in [(2500.0..3400.0, 4.0), (5500.0..5900.0, 1.6), (9000.0..20_000.0, 0.0)] {
        let (mut hour, sky) = (Hour::default(), sky_of(first(|f| alone(f, StellarKind::Main, kelvin.clone()))));
        sky.at(NOW, None, &Eye::GATE, &mut hour);
        assert_eq!(hour.cast[0].on([7.0, 8.0, 9.0]), [7.0, 8.0, 9.0], "from its world");
        let mut near = |radii: f64| {
            let up = hour.heavens.sun;
            let y = hour.heavens.sun_far * (1.0 - radii * hour.heavens.sun_radius.sin()) - sky.radius;
            let eye = Eye { up, frame: frame_at(up), y, high: y, aloft: Some(1.0) };
            sky.at(NOW, None, &eye, &mut hour);
            // (An eye open as by day, and one thirty times less.)
            let of = |open: f64| hour.cast[0].on(hour.star.map(|c| c * hour.sun.light * open * sky.exposure / std::f64::consts::PI));
            (of(1.0), of(1.0 / 30.0), hour.cast[0].held)
        };
        let ((bright, dim, _), all) = (near(5.0), (0..60).map(|k| near(3.0 * 1.08f64.powi(k)).2).collect::<Vec<_>>());
        println!("{kelvin:?}: {bright:?}, {dim:?}; {all:.2?}");
        assert!(lum(bright) < 2.41 && lum(dim) <= lum(bright), "{bright:?} {dim:?}");
        assert!(if red > 0.0 { bright[0] / bright[1] > red && bright[1] > bright[2] } else { bright[2] > bright[0] }, "{kelvin:?}: {bright:?}");
        assert!(all[0] == 1.0 && all.windows(2).all(|w| w[1] <= w[0] && w[0] - w[1] < 0.08), "held by degrees: {all:.2?}");
        // (Before its own colour begins to come: halo.rs `WARMS`.)
        let whole = near(500.0).0;
        assert!(off(whole, hour.star.map(|c| c * hour.sun.light * sky.exposure / std::f64::consts::PI)) < 1e-9, "from far");
    }
}

/// A star's own ways, by which what is on it is placed, are square to one another.
#[test]
fn a_suns_own_ways_are_square() {
    // Or a place on it is not where its ground is: its threads were cut along a ring.
    for seed in [3000, 5046, 410, 254, 27] {
        let mut hour = Hour::default();
        sky_of(seed).at(NOW, None, &Eye::GATE, &mut hour);
        for f in &hour.faces {
            let [a, b, c] = f.axes();
            let worst = [dot3(a, b), dot3(b, c), dot3(c, a), dot3(a, a) - 1.0, dot3(b, b) - 1.0, dot3(c, c) - 1.0].map(f64::abs).into_iter().fold(0.0, f64::max);
            assert!(worst < 1e-9, "world {seed}: {worst}");
        }
    }
}
/// What is on a sun is seen to move (the owner, 2026-12-29), and does not flicker: a second of its clock is one of play, its widest patches live some ten seconds, its gas goes some hundredths of
/// its radius in one; a giant's a little slower; and only what boils and is no giant has restless ground.
#[test]
fn a_sun_is_seen_to_move() {
    let told = |seed: u32| {
        let mut hour = Hour::default();
        sky_of(seed).at(NOW, None, &Eye::GATE, &mut hour);
        [NOW, NOW + 1000.0 / rules::ephemeris::EARTH_PACE].map(|time| hour.faces[0].pace(time))
    };
    let [was, then] = told(first(|f| alone(f, StellarKind::Main, 5500.0..6000.0)));
    assert!((f64::from(then[0] - was[0]).rem_euclid(21_600.0) - 1.0).abs() < 0.01, "{was:?}, then {then:?}");
    // (A patch an eighth of its radius wide: `sunLives_`, life.wgsl.)
    let lives = 1.0 / (f64::from(was[1]) * 2f64.powf(0.75));
    assert!((7.0..15.0).contains(&lives) && (0.02..0.05).contains(&was[2]) && (0.25..=1.0).contains(&was[3]), "{lives} s, {was:?}");
    let [giant, _] = told(first(|f| alone(f, StellarKind::Giant, 3000.0..5000.0)));
    assert!(giant[3] == 0.0 && giant[1] < was[1] && giant[1] > 0.4 * was[1] && giant[2] < was[2], "{giant:?}");
}
