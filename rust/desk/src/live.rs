//! A view's land made by us, from its seed: its world, the pieces its eye sees, all waited for.
use std::time::Duration;
use web_time::Instant;

use base::jobs::{Need, Pool};
use draw::ground::{MOST, SQUARES};
use draw::scene::Scene;
use draw::writes::Writes;
use world::pieces::{Detail, Land, Seen};
use world::worlds::{Eye, Stand, Which, Worlds};

use crate::card::Card;

/// The eye a view was given with: where it is, what it sees.
fn seen(scene: &Scene) -> Seen {
    let (f, see) = (scene.numbers(), scene.sees());
    let three = |v: [f32; 3]| v.map(f64::from);
    let (up, lift) = (three([f.u_up.x, f.u_up.y, f.u_up.z]), f64::from(f.u_lift.y));
    let row = |r: usize| [0, 1, 2, 3].map(|c| f64::from(see[4 * c + r]));
    let sides = [(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0)].map(|(axis, sign)| core::array::from_fn(|k| row(3)[k] + sign * row(axis)[k]));
    // (A pixel's width in the middle, radians: its view's first row is right times the tangent of half its width, turned back.)
    let wide = 1.0 / row(0)[..3].iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-9);
    let pixel = 2.0 * wide / f64::from(scene.size()[0].max(1));
    Seen { up, high: lift / up[1], ground: f.u_terrain.x.into(), axes: f.u_eyeFrame.map(|a| three([a.v.x, a.v.y, a.v.z])), sides, pixel }
}

/// The land of a view made again, wholly: how long it took is told.
pub fn made(card: &Card, pool: &Pool, scene: &mut Scene, which: Which, gate: Stand) -> Result<(), String> {
    let from = Instant::now();
    let mut worlds = Worlds::new(1, SQUARES, pool.threads());
    worlds.saved = crate::saved::built();
    let id = worlds.ask_at(which, gate, Need::Ahead, pool).ok_or("no room for a world")?;
    while !worlds.get(id).is_some_and(|w| w.ready()) {
        worlds.beat(&[], pool);
        std::thread::sleep(Duration::from_millis(1));
    }
    let p = worlds.get(id).and_then(|w| w.placed()).ok_or("no world")?.clone();
    println!("its world in {:.2} s", from.elapsed().as_secs_f64());
    scene.live(&card.device, &card.queue, &p)?;
    let eye = seen(scene);
    let mut land = Land::new(&p, Detail::default());
    let on = Eye { at: p.globe.to_map(eye.up).map(|v| v * (1.0 + eye.high / p.globe.radius)), high: eye.high, reach: 4.2353 };
    let (mut beats, mut made) = (0, 0);
    loop {
        worlds.beat(&[(id, on)], pool);
        let w = worlds.get(id).ok_or("no world")?;
        land.beat(&p, &w.squares, &eye, from.elapsed().as_secs_f64() + 1.0, MOST);
        let mut encoder = card.device.create_command_encoder(&Default::default());
        if !scene.land(&card.queue, &mut encoder, &p, &w.squares, &land) {
            return Err("its programs are not there".into());
        }
        card.queue.send(encoder.finish());
        (beats, made) = (beats + 1, made + land.making.len());
        if land.waiting() == 0 {
            break;
        }
        worlds.also(id, &land.wanted);
        card.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
        if from.elapsed() > Duration::from_secs(60) {
            return Err(format!("{} pieces still wait", land.waiting()));
        }
    }
    println!("its land in {:.2} s: {made} pieces, {beats} beats", from.elapsed().as_secs_f64());
    println!("its pages: {:?}, {} quarters", land.paged(), land.quarters.len());
    let mut d = [0; 24];
    land.quarters.iter().for_each(|q| d[q[3] as usize & 63] += 1);
    println!("its depths {d:?}");
    // (None of them fading in.)
    let w = worlds.get(id).ok_or("no world")?;
    land.beat(&p, &w.squares, &eye, 1e9, MOST);
    let mut encoder = card.device.create_command_encoder(&Default::default());
    scene.land(&card.queue, &mut encoder, &p, &w.squares, &land);
    card.queue.send(encoder.finish());
    Ok(())
}
