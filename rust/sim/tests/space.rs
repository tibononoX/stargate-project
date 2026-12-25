//! The space rules against today's (`spaceRules.jsonl`, `tools/today/answers/space.ts`): the air's limit, the bodies and going fast between
//! them, space mode, what is seen of the sun, what the jumper is kept out of, the moons that carry it and their ground's turning; 200 cases each
//! by the same seeded chance, asked in the same order. Where today's answers are not at hand, nothing is held.
#![allow(clippy::unwrap_used)]
use base::stream::Stream;
use base::sums::length;
use rules::environment::{Atmosphere, Gases};
use sim::air::{air_limit, air_of, air_over, density_at, pressure_at, space_from};
use sim::aloft::Aloft;
use sim::drive as j;
use sim::ship::{Flight, Q, V3};
use sim::space::{self as s, Body, Which};

/// The jumper's numbers as today's game has them: straight at a body 7 s, ours quicker since 2026-12-24 (`space::WELL_TIME`).
const FLIGHT: Flight = Flight { nears: 7.0, ..sim::ship::FLIGHT.stiff() };
struct Chance(Stream);
impl Chance {
    fn r(&mut self) -> f64 {
        self.0.share()
    }
    fn s(&mut self, k: f64) -> f64 {
        (self.0.share() * 2.0 - 1.0) * k
    }
    fn v(&mut self, k: f64) -> V3 {
        [self.s(k), self.s(k), self.s(k)]
    }
    fn u(&mut self) -> V3 {
        let a = self.v(1.0);
        a.map(|c| c / length(a))
    }
    fn q(&mut self) -> Q {
        let a = [self.s(1.0), self.s(1.0), self.s(1.0), self.s(1.0)];
        a.map(|c| c / length(a))
    }
}
fn flag(b: bool) -> f64 {
    f64::from(u8::from(b))
}
fn plus(a: V3, b: V3, k: f64) -> V3 {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}

fn airs(c: &mut Chance) -> Vec<f64> {
    let pressure = if c.r() < 0.1 { 0.001 } else { c.r() * 3.0 };
    let gases = Gases { n2: c.r(), o2: c.r(), ar: c.r() * 0.1, co2: c.r(), ch4: c.r() * 0.1, h2o: c.r() * 0.1, so2: c.r() * 0.1 };
    let atmosphere = Atmosphere { pressure, gases, dust: 0.0, haze: 0.0, clouds: 0.0 };
    let celsius = c.s(200.0);
    let scale = if c.r() < 0.1 { 0.0 } else { c.r() * 20.0 };
    let air = air_of(&atmosphere, celsius, scale);
    let (a, altitude) = (air.as_ref(), c.r() * 2e5);
    let from = space_from(a, c.r() * 8000.0, c.s(9000.0));
    let limit = air_limit(a, altitude);
    vec![flag(air.is_some()), air.map_or(0.0, |a| a.sea), air.map_or(0.0, |a| a.hpa), air.map_or(0.0, |a| a.scale), air.map_or(0.0, |a| a.sound), density_at(a, altitude), air_over(a, altitude), pressure_at(a, altitude), from, if limit.is_finite() { limit } else { -1.0 }]
}
fn bodies(c: &mut Chance) -> Vec<Body> {
    let mut bodies = vec![Body { key: Which::Home, id: None, at: [0.0; 3], radius: 6e6, mass: 1.0, sphere: 1e9 }, Body { key: Which::Sun, id: None, at: c.v(1.5e11), radius: 7e8, mass: 3e5, sphere: f64::INFINITY }];
    for k in 0..2 {
        bodies.push(Body { key: Which::Planet(k), id: None, at: c.v(3e11), radius: 1e6 + c.r() * 7e7, mass: 0.1 + c.r() * 300.0, sphere: c.r() * 5e10 });
    }
    for k in 0..2 {
        bodies.push(Body { key: Which::Moon(k), id: None, at: c.v(4e8), radius: 1e4 + c.r() * 2e6, mass: 1e-6 + c.r() * 0.02, sphere: 0.0 });
    }
    let by = bodies[2].at;
    bodies.push(Body { key: Which::PlanetMoon(0, 0), id: None, at: [by[0] + c.s(1e9), by[1] + c.s(1e9), by[2] + c.s(1e9)], radius: 5e5, mass: 0.001, sphere: 0.0 });
    bodies
}
/// A case's numbers, in today's order.
fn case(c: &mut Chance, k: usize) -> [Vec<f64>; 6] {
    let dt = 1.0 / 120.0;
    let airs = airs(c);
    let bodies = bodies(c);
    let index = |b: Option<&Body>| b.map_or(-1.0, |b| bodies.iter().position(|o| o.key == b.key).unwrap() as f64);
    let near = bodies[(c.r() * 7.0).floor() as usize];
    let off = if c.r() < 0.5 { c.v(near.radius * 8.0) } else { c.v(9e11) };
    let (at, ahead) = (plus(near.at, off, 1.0), c.u());
    let one = bodies[(c.r() * 7.0).floor() as usize];
    let (most, by) = s::most_at(&bodies, at, ahead, FLIGHT.nears);
    let speed = c.r() * 1e6;
    let mut rules = vec![s::moon_sphere(&bodies[4], &bodies), s::moon_sphere(&bodies[6], &bodies), index(s::frame_of(&bodies, at)), flag(s::is_far(at, 6e6, false)), flag(s::is_far(off, near.radius, true)), s::reach_of(&bodies)];
    rules.extend(s::within_reach(&bodies, at));
    rules.extend(s::within_reach(&bodies, at.map(|v| v * 9.0)));
    rules.extend([s::edge_of(&one), index(s::within_edge(&bodies, at)), s::held_for(&one), s::allowed_by(&one, at, ahead, FLIGHT.nears), most, index(by), s::cruised(speed, c.r() * 1e6, dt), s::cruised(speed, speed * 2.0, dt)]);

    let up = c.u();
    let axes = j::level_frame(c.u());
    let spin = c.v(1e-4);
    let a = Aloft { p: c.v(8e6), v: c.v(3000.0), q: c.q(), w: c.v(1.0) };
    let far = j::far_of(&a, &axes, spin);
    let back = j::aloft_of_far(&far.a, &axes, spin);
    let moved = j::rebased(&far, Which::Planet(0), c.v(1e9), c.v(1e9), &axes);
    let top = if c.r() < 0.1 { 0.0 } else { c.r() * 2e5 };
    let height = c.r() * 4e5;
    let own = j::own_most(top, &FLIGHT);
    let hands = j::hands_at(top, own, &FLIGHT);
    let meets = |b: &Body| if b.key == Which::Home { j::Meets { top: 1e5, helps: j::helps_from(0.0, 6e6), ground: 100.0, own: j::own_most(1e5, &FLIGHT), held: s::held_for(b) } } else { j::Meets { top: 2e4, helps: j::helps_from(0.0, b.radius), ground: 0.0, own: j::own_most(0.0, &FLIGHT), held: s::held_for(b) } };
    let (reach, _) = j::space_most(&bodies, at, ahead, &meets, &FLIGHT);
    let (drive, to, share) = (c.r() * 1e5, c.r() * 1e5, c.r());
    let pull = j::pull_of(&one, 9.81, 6e6);
    let mut modes: Vec<f64> = j::level_frame(up).concat();
    modes.extend(pull);
    for l in [&far.a, &back] {
        modes.extend(l.p.iter().chain(&l.v).chain(&l.q).chain(&l.w));
    }
    modes.extend(moved.a.p);
    modes.extend([j::space_share(height, top), own, hands, j::climb_most(c.r() * 3e5, top, hands), j::closes_at(c.s(1.2), top, hands, &FLIGHT), f64::NAN, f64::NAN]);
    let throttle = c.s(1.2);
    let to_go = j::drive_to(throttle, reach, c.s(4000.0), share);
    modes.push(if to_go >= 0.0 { f64::NAN } else { -1.0 });
    let own_now = c.s(3000.0);
    let on = j::driven_on(drive, to, own_now, [reach, j::grows_in(&bodies, at)], (c.r() < 0.5).then_some(&one), dt);
    modes.push(if (on - drive) * (to - drive) >= 0.0 { f64::NAN } else { -1.0 });
    let (own_now, share_now, down, closes) = (c.s(3000.0), c.r() * 1.1, c.s(1.0), c.r() * 3000.0);
    modes.push(j::handed_over(own_now, drive, share_now, down, closes));
    modes.extend(j::nose_of(a.q));

    let sun_at = c.v(1.5e11);
    let others: Vec<j::Ball> = (0..3).map(|_| j::Ball { at: c.v(2e8), radius: 1e5 + c.r() * 3e7, v: Some(c.v(2000.0)) }).collect();
    let p = if c.r() < 0.3 { [others[0].at[0] + c.s(1e5), others[0].at[1] + c.s(1e5), others[0].at[2] + c.s(1e5)] } else { c.v(3e8) };
    let kept = j::kept_out(p, a.v, &others);
    let moons: Vec<j::Moon> = others
        .iter()
        .enumerate()
        .map(|(i, o)| {
            let moved = c.v(50.0);
            let (mass, from, planet) = (1e-4 + c.r() * 0.02, 1e8 + c.r() * 4e8, 0.5 + c.r() * 300.0);
            j::Moon { key: Which::Moon(i as u8), at: o.at, v: o.v.unwrap(), moved, radius: o.radius, mass: 0.01, reach: j::moon_reach(o.radius, mass, from, planet) }
        })
        .collect();
    let carry = j::carry_of(p, &moons);
    let matching = j::moon_matching(carry.as_ref(), p, a.v, 1.0);
    let round: Vec<(V3, f64)> = others.iter().map(|o| (o.at, o.radius)).collect();
    let beside: Vec<(V3, f64)> = others.iter().map(|o| (plus(p, o.at, 1.0), o.radius)).collect();
    let mut seen = vec![j::sun_shown(p, (sun_at, 7e8), &round), j::sun_shown(p, (plus(p, others[1].at, 600.0), 7e8), &beside)];
    seen.extend(kept.0.iter().chain(&kept.1));
    seen.push(flag(kept.2));
    seen.extend(moons.iter().map(|m| m.reach));
    seen.extend([carry.map_or(-1.0, |c| moons.iter().position(|m| m.key == c.key).unwrap() as f64), carry.map_or(0.0, |c| c.share), carry.map_or(0.0, |c| c.mu)]);
    seen.extend(j::carried_by(carry.as_ref()).iter().chain(&j::carried_v(carry.as_ref())));
    seen.extend([matching.map_or(-1.0, |m| m.0), matching.map_or(-2.0, |m| m.1.unwrap_or(-1.0))]);

    let (d, radius) = (c.r() * 1e7, 1e5 + c.r() * 2e6);
    let was = j::ground_frame_of(axes[2], axes[0]);
    let turn = (c.u(), c.s(0.01));
    let now = was.map(|row| j::turned_about(row, turn.0, turn.1));
    let found = j::ground_turn(&was, &now, c.r());
    let with = j::turned_with(&a, others[0].at, turn);
    let centre = c.v(1e7);
    let (rate, share_spun) = (c.r() * 1e-3, c.r() * 1.1);
    let matched = j::spin_matching(a.p, a.v, (centre, radius), (turn.0, rate), share_spun, 1.0);
    let moved_by = j::moved_by(&a, c.v(1000.0), spin);
    let mut turning = vec![j::spin_share(d, radius)];
    turning.extend(j::stars_way(a.p, spin, 6e6).iter().chain(&moved_by.p).chain(&moved_by.v));
    turning.extend(j::squared(a.v, j::nose_of(a.q), c.v(300.0), dt));
    turning.extend(was.concat());
    turning.extend(found.0);
    turning.push(found.1);
    turning.extend(with.p.iter().chain(&with.v).chain(&with.q));
    turning.extend([matched.map_or(-1.0, |m| m.0), matched.map_or(-2.0, |m| m.1.unwrap_or(-1.0))]);
    let nears = nears(c, (&bodies, at, ahead, &one), k);
    [airs, rules, modes, seen, turning, nears]
}
/// The worlds near and wanted, the bodies as worlds of the system's map.
fn nears(c: &mut Chance, (bodies, at, ahead, one): (&[Body], V3, V3, &Body), k: usize) -> Vec<f64> {
    use sim::near::{HeldAs, May, Near, Own, Stage, Wanted, detail_px, stage_of, worlds_near, worlds_wanted};
    let worlds: Vec<Body> = bodies.iter().enumerate().map(|(i, b)| Body { id: (i >= 2).then_some(i as u32), ..*b }).collect();
    let own = Own { moon: (c.r() < 0.5).then_some(5), round: (c.r() < 0.5).then_some(Which::Planet(0)), sphere: c.r() * 2e9 };
    let target = (c.r() < 0.2).then_some(4);
    let mut near: Vec<Near> = Vec::with_capacity(16);
    worlds_near(at, ahead, &own, &worlds, &May { land: &|i| i == 0 || k.is_multiple_of(3), big_as: 2e5, least: 0.0, per_radian: 1000.0, target }, &mut near);
    // (Picked first, then told, as today's list is drawn.)
    let picked: Vec<u32> = worlds.iter().filter_map(|b| b.id).filter(|_| c.r() < 0.6).collect();
    let held: Vec<HeldAs> = picked.into_iter().map(|id| HeldAs { id, whole: c.r() < 0.5, scene: c.r() < 0.5 }).collect();
    let mut wanted = Wanted::default();
    worlds_wanted(&near, &held, &mut wanted);
    let off = c.r() * 1e9;
    let mut out = vec![near.len() as f64];
    for i in 0..5 {
        match near.get(i) {
            Some(n) => out.extend([f64::from(n.id), n.near, n.over, n.share, n.heading, n.px, flag(n.aimed) + 2.0 * flag(n.make) + 4.0 * flag(n.done) + 8.0 * flag(n.takes)]),
            None => out.extend([-1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
        }
    }
    let pad = |ids: &[u32], n: usize| (0..n).map(|i| ids.get(i).map_or(-1.0, |id| f64::from(*id))).collect::<Vec<_>>();
    out.push(wanted.make.map_or(-1.0, f64::from));
    out.extend(pad(&wanted.scenes, 2));
    out.extend(pad(&wanted.leave, 5));
    let stage = [Stage::Dot, Stage::Disc, Stage::Ball, Stage::Land].iter().position(|s| *s == stage_of(one.radius, off, 1000.0, sim::near::RELIEF)).unwrap();
    out.extend([detail_px(one.radius, off, 1000.0, sim::near::RELIEF), stage as f64]);
    out
}

#[test]
fn the_space_rules_are_today_s() {
    let Some(all) = today::lines("spaceRules.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let mut c = Chance(Stream::new(31, 9));
    let (mut worst, mut wrong) = (0f64, Vec::new());
    for (k, line) in all.iter().enumerate() {
        // (NaN: a rule of its own by now, that one: what its drive allows and how it grows, since 2026-12-25.)
        for (name, ours) in ["airs", "rules", "modes", "seen", "turning", "nears"].iter().zip(case(&mut c, k)) {
            let today: Vec<f64> = line[*name].as_array().unwrap().iter().map(|v| v.as_f64().or_else(|| (v == "-0").then_some(-0.0)).unwrap()).collect();
            assert_eq!(today.len(), ours.len(), "{name}");
            for (i, (a, b)) in today.iter().zip(&ours).enumerate() {
                if b.is_nan() {
                    continue;
                }
                let off = (a - b).abs() / a.abs().max(1.0);
                worst = worst.max(off);
                if off > 1e-11 && wrong.len() < 12 {
                    wrong.push(format!("case {k}, {name}[{i}]: today {a}, ours {b}"));
                }
            }
        }
    }
    println!("200 cases of each: {worst:e} off at the most");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A small moon close to its planet, its sphere of pull under its own radius (12.2 km round, 30,800 km out, some 28 km): its frame takes the ship
/// within so many of its radii as one is told, never at none.
#[test]
fn a_small_moon_s_frame_takes_the_ship() {
    use sim::near::{May, Near, Own, worlds_near};
    let planet = Body { key: Which::Planet(0), id: Some(1), at: [0.0, -3.08e7, 0.0], radius: 6.4e6, mass: 6e24, sphere: 0.0 };
    let moon = Body { key: Which::PlanetMoon(0, 0), id: Some(2), at: [0.0; 3], radius: 12_200.0, mass: 1.5e16, sphere: 0.0 };
    let bodies = [planet, moon];
    let own = Own { moon: None, round: None, sphere: 1e12 };
    let near = |from: f64, least: f64| {
        let mut out: Vec<Near> = Vec::with_capacity(4);
        worlds_near([from, 0.0, 0.0], [-1.0, 0.0, 0.0], &own, &bodies, &May { land: &|_| false, big_as: 0.0, least, per_radian: 1000.0, target: None }, &mut out);
        out.into_iter().find(|n| n.id == 2).unwrap()
    };
    assert!(near(5.0 * 12_200.0, 0.0).over < 3.0 && !near(5.0 * 12_200.0, 0.0).takes);
    assert!(near(5.0 * 12_200.0, 6.0).takes && !near(7.0 * 12_200.0, 6.0).takes);
}
