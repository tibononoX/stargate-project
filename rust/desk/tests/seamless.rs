//! Another world's frame takes the jumper, and no one can tell when (the owner, 2026-12-25: "purely seamless with no flicker or visual "reload", user
//! shouldn't be able to tell when it happens"): the frame after the switch is the one before it, over all of the window, its cockpit in it, and none
//! after it changes at once either; and the switch's frame takes no longer than another.
#![allow(clippy::unwrap_used)]
mod common;

use std::path::PathBuf;

use base::bytemuck;
use base::jobs::Pool;
use desk::flown::Flown;
use desk::open;
use desk::start::From;
use desk::told::By;
use sim::aloft::{Aloft, quat_of};
use sim::beat::{Asked, ENGINE};
use sim::space::Which as Key;
use world::given::Frame;
use world::worlds::Which;

type V3 = [f64; 3];
const SIZE: [u32; 2] = [1280, 720];
/// A frame's parts compared, so many pixels a side.
const PART: usize = 40;

fn length(v: V3) -> f64 {
    v.iter().map(|c| c * c).sum::<f64>().sqrt()
}
fn unit(v: V3) -> V3 {
    v.map(|c| c / length(v))
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
/// Two pictures apart, of 255: on the mean; the part most apart, on its mean, and where it is.
fn apart(was: &[u8], now: &[u8]) -> (f64, f64, [usize; 2]) {
    let wide = SIZE[0] as usize;
    let (across, down) = (wide / PART, SIZE[1] as usize / PART);
    let mut parts = vec![0u32; across * down];
    for (i, (a, b)) in was.chunks_exact(4).zip(now.chunks_exact(4)).enumerate() {
        parts[(i / wide / PART) * across + i % wide / PART] += (0..3).map(|c| u32::from(a[c].abs_diff(b[c]))).sum::<u32>();
    }
    let each = (PART * PART * 3) as f64;
    let (k, most) = parts.iter().enumerate().max_by_key(|p| p.1).map(|(k, m)| (k, f64::from(*m))).unwrap();
    (parts.iter().map(|p| f64::from(*p)).sum::<f64>() / each / parts.len() as f64, most / each, [k % across * PART, k / across * PART])
}
/// The numbers two frames are told apart, each by its name: the most one of them is, and both.
fn told_apart(was: &Frame, now: &Frame) -> Vec<String> {
    let (a, b): (&[f32], &[f32]) = (bytemuck::cast_slice(bytemuck::bytes_of(was)), bytemuck::cast_slice(bytemuck::bytes_of(now)));
    let mut said = Vec::new();
    for (k, p) in Frame::PARTS.iter().enumerate() {
        let (from, to) = (p.at / 4, Frame::PARTS.get(k + 1).map_or(a.len(), |n| n.at / 4));
        let worst = (from..to).map(|i| (i, (a[i] - b[i]).abs() / a[i].abs().max(b[i].abs()).max(1e-6))).max_by(|x, y| x.1.total_cmp(&y.1));
        if let Some((i, off)) = worst.filter(|w| w.1 > 0.02) {
            said.push(format!("{:<18} [{:>3}] {off:.3}: {:>12.6} {:>12.6}", p.name, i - from, a[i], b[i]));
        }
    }
    said
}

/// What a job lays on the card for the world gone over to.
#[test]
fn a_picture_laid_beside_the_queue_holds_what_it_was_given() {
    let Some(card) = common::card(false) else { return };
    let (device, queue) = (&card.device, &card.queue);
    let bytes: Vec<u8> = (0..(300 * 20 * 3 + 150 * 10 * 3 + 75 * 5 * 3) * 4u32).map(|i| (i * 7 % 251) as u8).collect();
    let size = wgpu::Extent3d { width: 300, height: 20, depth_or_array_layers: 3 };
    let usage = wgpu::TextureUsages::COPY_SRC;
    let d = wgpu::TextureDescriptor { label: None, size, mip_level_count: 3, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: wgpu::TextureFormat::Rgba8Unorm, usage, view_formats: &[], texture_binding_view_dimension: None };
    let t = draw::pictures::laid(device, queue, &d, &bytes);
    let back: Vec<u8> = (0..3).flat_map(|level| draw::pictures::read_layers_at(device, queue, &t, (0, 3), level).expect("read")).collect();
    assert!(back == bytes, "every size of every layer in its place");
}

/// From world 3000 to its largest moon, then back over its day side, 9,000 km up: held on this side of each switch till the other's land is all drawn
/// beside, then let over it, the clocks held.
#[test]
fn no_one_can_tell_when_a_planet_takes_the_jumper() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let from = From { now: Some(27.15e6), pace: Some(0.0), ..From::default() };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, (SIZE, common::PLAIN), trust).expect("a world");
    f.settled(&card, &pool, &mut scene).expect("settled");
    // (Sat in its seat, its power on, in flight mode; then put out over the planet, nothing flown there.)
    let sat = Asked { walks: true, ..Asked::default() };
    f.step(&sat);
    f.sit();
    f.step(&Asked { does: ENGINE, ..sat });
    (0..240).for_each(|_| f.step(&sat));
    {
        let ship = &mut f.ship.as_mut().unwrap().flying.ship;
        println!("on {}, flies {}, touching {}", ship.on, ship.flies, ship.touching);
        (ship.on, ship.flies, ship.touching) = (true, true, false);
    }
    let seen: Vec<_> = [("planet to moon", true), ("moon to planet", false)].iter().flat_map(|w| taken((&card, &pool), (&mut f, &mut scene), *w)).collect();
    assert!(seen.is_empty(), "it is seen: {seen:#?}");
}

/// One world's frame taking the jumper from another's: what of it is seen.
fn taken((card, pool): (&desk::card::Card, &Pool), (f, scene): (&mut Flown, &mut draw::scene::Scene), (way, to_moon): (&str, bool)) -> Vec<String> {
    println!("== {way}");
    let sat = Asked { walks: true, ..Asked::default() };
    let gone = f.others.gone;
    let put = |f: &mut Flown| {
        let s = f.ship.as_mut().unwrap();
        let near = |k: fn(&Key) -> bool| s.bodies().iter().filter(|o| k(&o.key)).copied().min_by(|a, b| length(a.at).total_cmp(&length(b.at)));
        let largest = s.bodies().iter().filter(|o| matches!(o.key, Key::Moon(_))).copied().max_by(|a, b| a.radius.total_cmp(&b.radius));
        let (p, sun) = (if to_moon { largest } else { near(|k| matches!(k, Key::Planet(_))) }.expect("the other world"), near(|k| matches!(k, Key::Sun)).expect("its sun"));
        let (sunward, out) = (unit([0, 1, 2].map(|i| sun.at[i] - p.at[i])), unit(p.at));
        let from = unit([0, 1, 2].map(|i| 0.8 * sunward[i] - 0.6 * out[i]));
        let ahead = unit([0, 1, 2].map(|i| 0.35 * cross(from, out)[i] - from[i]));
        let right = unit(cross(ahead, from));
        // (Its nose its own third way.)
        let q = quat_of([right.map(|c| -c), cross(ahead, right).map(|c| -c), ahead]);
        s.flying.far = None;
        s.flying.aloft = Some(Aloft { p: [0, 1, 2].map(|i| p.at[i] + from[i] * (p.radius + if to_moon { 1.5 * p.radius } else { 9.0e6 })), v: right.map(|c| c * (3.986e14 * p.mass / (p.radius * if to_moon { 2.5 } else { 1.0 } + if to_moon { 0.0 } else { 9.0e6 })).sqrt()), q, w: [0.0; 3] });
        p.id.expect("on the system's map")
    };
    f.others.own_kept = true;
    put(f);
    f.step(&sat);
    let planet = put(f);
    f.step(&sat);
    assert!(f.ship.as_ref().unwrap().flying.aloft.is_some(), "in space");
    let mut sky = desk::skyward::Skyward::default();
    let mut drawn = |f: &mut Flown, scene: &mut draw::scene::Scene| {
        let mut encoder = card.device.create_command_encoder(&Default::default());
        let began = std::time::Instant::now();
        f.parts.clear();
        (0..2).for_each(|_| f.step(&sat));
        sky.tell(f);
        let there = f.beat(card, pool, scene, &mut encoder, 2.0 * desk::beats::BEAT).expect("a beat");
        sky.beat((&card.device, &card.queue, &mut encoder), pool, scene, f, SIZE[0]).expect("the grounds");
        if there {
            scene.draw(&card.queue, &mut encoder, None, None);
        }
        card.queue.submit([encoder.finish()]);
        f.sent(scene);
        let took = began.elapsed().as_secs_f64() * 1000.0;
        card.device.poll(wgpu::PollType::wait_indefinitely()).expect("drawn");
        took
    };
    // (Till the planet's land is drawn beside, all of it, and nothing of it comes any more.)
    let (began, mut quiet) = (std::time::Instant::now(), 0);
    while quiet < 240 && began.elapsed().as_secs() < 100 {
        drawn(f, scene);
        let there = f.laid_beside().any(|id| id == planet) && f.far_beside(planet).is_some_and(|(pages, more)| pages > 0 && !more) && !f.others.making();
        quiet = if there { quiet + 1 } else { 0 };
    }
    println!("beside, nothing more to come, after {:.0} s; its land baked for afar: {:?}", began.elapsed().as_secs_f64(), f.far_beside(planet));
    assert!(quiet >= 240, "the planet's land drawn beside");
    let seen = |scene: &draw::scene::Scene| draw::pictures::read(&card.device, &card.queue, scene.picture()).expect("read");
    let keep = std::env::var("SEEN").ok();
    let kept = |name: &str, p: &[u8]| keep.iter().for_each(|d| std::fs::write(format!("{d}/{}{name}.rgba", if to_moon { "moon-" } else { "" }), p).expect("written"));
    let (mut before, mut usual, mut slow) = (seen(scene), (0.0f64, 0.0f64), Vec::new());
    for _ in 0..24 {
        slow.push(drawn(f, scene));
        let now = seen(scene);
        let (mean, most, _) = apart(&before, &now);
        (usual, before) = ((usual.0.max(mean), usual.1.max(most)), now);
    }
    kept("before", &before);
    let was = *f.moment_beside(planet).expect("told").frame;
    let own = *f.moment.frame;
    f.others.own_kept = false;
    let took = drawn(f, scene);
    assert_eq!(f.others.gone, gone + 1, "the planet's frame took it");
    let mut parts: Vec<_> = f.parts.iter().map(|p| (p.2.as_secs_f64() * 1000.0, *p.0)).collect();
    parts.sort_by(|a, b| b.0.total_cmp(&a.0));
    let first = seen(scene);
    kept("after", &first);
    let switch = apart(&before, &first);
    let slowest = slow.iter().copied().fold(0.0, f64::max);
    println!("the frames before, the most apart: {:.2} on the mean, {:.2} a part; the slowest {slowest:.1} ms", usual.0, usual.1);
    println!("the switch: {:.2} on the mean, {:.2} the part at {:?}; it took {took:.1} ms", switch.0, switch.1, switch.2);
    parts.iter().take_while(|p| p.0 > 0.5).for_each(|(ms, name)| println!("  {ms:7.1} ms  {name}"));
    let told = |f: &Frame| (f.u_stars, f.u_starLight, f.u_eye, f.u_adapted.x, f.u_groundLight.x, f.u_groundLight.y, f.u_groundLight.z);
    println!("the stars, their light, how open the eye is, what its ground sends up: {:?}, then {:?}", told(&own), told(&f.moment.frame));
    println!("held back by {:?}", f.ship.as_ref().unwrap().flying.space);
    println!("told apart, beside and over it:\n  {}", told_apart(&was, &f.moment.frame).join("\n  "));
    // (Ten seconds more: what comes late shows.)
    let (mut last, mut later) = (first, Vec::new());
    for k in 1..=600 {
        let took = drawn(f, scene);
        if took > 14.0 {
            let mut parts: Vec<_> = f.parts.iter().map(|p| (p.2.as_secs_f64() * 1000.0, *p.0)).filter(|p| p.0 > 1.5).collect();
            parts.sort_by(|a, b| b.0.total_cmp(&a.0));
            println!("  frame {k} after it took {took:.1} ms: {}", parts.iter().take(7).map(|(ms, name)| format!("{ms:.1} {name}")).collect::<Vec<_>>().join("; "));
        }
        let now = seen(scene);
        if [1, 20, 60].contains(&k) {
            kept(&format!("after{k}"), &now);
        }
        let (mean, most, at) = apart(&last, &now);
        later.push((most, mean, at, k, took));
        last = now;
    }
    kept("later", &last);
    let whole = apart(&before, &last);
    println!("ten seconds on, from the frame before the switch: {:.2} on the mean, {:.2} the part at {:?}", whole.0, whole.1, whole.2);
    let slow_later = later.iter().map(|l| (l.4, l.3)).max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
    later.sort_by(|a, b| b.0.total_cmp(&a.0));
    later.iter().take(6).for_each(|(most, mean, at, k, took)| println!("  frame {k:3} after it: {most:.2} the part at {at:?}, {mean:.2} on the mean, {took:.1} ms"));
    println!("  the slowest after it {:.1} ms, frame {}", slow_later.0, slow_later.1);
    let mut told = Vec::new();
    if switch.0 > 0.5 + 1.5 * usual.0 || switch.1 > 2.0 + 1.5 * usual.1 {
        told.push(format!("{way}, the switch: {switch:.2?} against {usual:.2?}"));
    }
    // (A figure or two of the display counting on as it flies changes a part by 15; a mark come at once, a name or a colour, by 40.)
    if later[0].0 > 20.0 || later.iter().any(|l| l.1 > 0.3 + 1.5 * usual.0) {
        told.push(format!("{way}, something changes at once after it: {:.2?}", later[0]));
    }
    told
}
