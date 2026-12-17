use std::time::Instant;

use base::bytemuck;
use base::jobs::Pool;
use desk::card::Card;
use desk::files::{Folder, root};
use desk::told::{By, HELP, Told};
use desk::{bench, flown, fly, live, open, tour, weigh, window};
use draw::given::Given;
use draw::scene::Scene;
use packet::{Eye, Packet};
use world::moment::Crowns;

/// The colours as the game's own are written out.
const PLAIN: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

fn main() {
    if let Err(e) = Told::of(std::env::args().skip(1)).and_then(run) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run(t: Told) -> Result<(), String> {
    if t.help {
        println!("{HELP}");
        return Ok(());
    }
    let root = root()?;
    if t.world.is_some() && !t.window() {
        return whole(&t, &root);
    }
    let folder = root.join("worlds").join(&t.view).join("card");
    if t.world.is_none() && !folder.join("view.txt").exists() {
        return Err(format!("no view {}: rust/docs/recipes/a-view-of-today.md", t.view));
    }
    let pool = Pool::for_this_computer();
    if t.window() {
        return window::open(window::Opened { told: t, root, folder, pool });
    }
    let card = Card::new(t.by)?;
    println!("{}", card.name);
    let mut scene = open::opened(&card, &pool, Given::read(&Folder(folder))?, PLAIN, open::trust(&card, t.by, &root.join("cache")))?;
    if let Some(size) = t.size {
        scene.resize(&card.device, &card.queue, size)?;
    }
    if let Some(which) = t.live {
        live::made(&card, &pool, &mut scene, which)?;
    }
    if let Some(by) = &t.eye {
        let eye = turned(scene.first_eye(), by);
        scene.look(&card.queue, &Packet { eye });
    }
    let [data, pictures] = scene.bytes();
    println!("on the card: the view's data {:.0} MB, the frame's pictures {:.0} MB", data as f64 / 1e6, pictures as f64 / 1e6);
    if let Some(name) = &t.weigh {
        return weigh::weighed(&card, &pool, &mut scene, name);
    }
    if let Some(n) = t.time {
        println!("{}", bench::timed(&card, &mut scene, n)?.told());
    }
    if let Some(to) = &t.shot {
        let picture = bench::picture(&card, &mut scene)?;
        std::fs::write(to, &picture).map_err(|e| format!("{to}: {e}"))?;
        println!("{to}: {} x {}", scene.size()[0], scene.size()[1]);
        if t.lose {
            return lost(t.by, &card, &pool, scene, &picture);
        }
    }
    Ok(())
}

/// A world of ours, whole, drawn once or timed.
fn whole(t: &Told, root: &std::path::Path) -> Result<(), String> {
    let (pool, card) = (Pool::for_this_computer(), Card::new(t.by)?);
    println!("{}", card.name);
    let which = t.world.ok_or("no world")?;
    let window = (t.size.unwrap_or([2560, 1440]), PLAIN);
    let (mut flown, mut scene) = flown::Flown::new(&card, &pool, which, &t.from, window, open::trust(&card, t.by, &root.join("cache")))?;
    if let Some(view) = &t.crowns {
        let data = std::fs::read(root.join("worlds").join(view).join("card/frame.bin")).map_err(|e| format!("{view}: {e}"))?;
        let f = bytemuck::try_pod_read_unaligned(&data).map_err(|_| format!("{view}: laid out for other shaders: node tools/today/cards.mjs"))?;
        flown.over.crowns = Some(Crowns(Box::new(f)));
    }
    flown.over.still = t.lights;
    flown.settled(&card, &pool, &mut scene)?;
    if let Some(n) = t.time {
        println!("{}", bench::timed(&card, &mut scene, n)?.told());
    }
    if let Some(s) = t.tour {
        println!("{}", tour::flown(&card, &pool, &mut flown, &mut scene, s, t.shot.as_deref().map(|to| (to, 8)))?);
        return Ok(());
    }
    if let Some(to) = &t.shot {
        std::fs::write(to, bench::picture(&card, &mut scene)?).map_err(|e| format!("{to}: {e}"))?;
        // (What it was told, for tools/today/told.mjs.)
        std::fs::write(format!("{to}.frame"), bytemuck::bytes_of(&*flown.moment.frame)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn turned(mut eye: Eye, by: &[f32]) -> Eye {
    let by = |k: usize| by.get(k).copied().unwrap_or(0.0);
    eye.wide = eye.wide.min(fly::WIDE.to_radians().tan());
    eye.yaw -= by(0).to_radians();
    eye.pitch += by(1).to_radians();
    draw::eye::go(&mut eye, by(2), by(3), by(4));
    eye
}

fn lost(by: By, card: &Card, pool: &Pool, scene: Scene, before: &[u8]) -> Result<(), String> {
    card.lose();
    println!("lost: {}", card.lost());
    let from = Instant::now();
    let card = Card::new(by)?;
    let mut scene = scene.again(&card.device, &card.queue, pool, PLAIN)?;
    open::waited(&mut scene)?;
    let after = bench::picture(&card, &mut scene)?;
    let other = before.iter().zip(&after).filter(|(a, b)| a != b).count();
    println!("all made again in {:.2} s; {other} of its {} numbers are others", from.elapsed().as_secs_f64(), after.len());
    if other > 0 { Err("not the same picture".into()) } else { Ok(()) }
}
