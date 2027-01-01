// (The game as a player has it opens no console beside its window: `desk::away`.)
#![cfg_attr(not(feature = "watch"), windows_subsystem = "windows")]
use std::path::{Path, PathBuf};
use std::sync::Arc;
use web_time::Instant;

use base::jobs::Pool;
use desk::away::{self, AWAY};
use desk::card::Card;
use desk::files::{Folder, root};
use desk::reports::Reports;
use desk::told::{By, HELP, Told};
use desk::{bench, fly, live, open, shot, weigh, window};
use draw::given::Given;
use draw::scene::Scene;
use packet::{Eye, Packet};

/// The colours as the game's own are written out.
const PLAIN: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

fn main() {
    let began = Instant::now();
    #[cfg(feature = "driven")]
    if let Some(all) = desk::told::reads(std::env::args()) {
        std::process::exit(i32::from(!all));
    }
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let (mut first, mut own_world) = (None, None);
    let mut alone = None;
    if AWAY {
        let own = root().unwrap_or_default();
        // (A picture or a timing asked of it keeps nothing.)
        if Told::of(args.clone().into_iter()).is_ok_and(|t| t.window() && t.drive.is_none() && !t.help) {
            alone = away::alone(&own);
            if alone.is_none() {
                return away::open_already();
            }
        }
        let well = Reports::ended_well(&own.join("logs"));
        args = away::told(args, well, || {
            let save = away::save(&own);
            away::first_world(&save, well).inspect(|s| own_world = Some(*s)).unwrap_or_else(|| first.insert(away::First::new(save)).seed())
        });
    }
    let told = Told::of(args.into_iter()).and_then(|t| Ok((root()?, Told { from: desk::start::From { first, own: own_world, ..t.from }, ..t })));
    let (root, t) = match told {
        Ok(told) if told.1.help => {
            println!("{HELP}");
            #[cfg(feature = "watch")]
            println!("\nOrders (--drive), {}", desk::driven::HELP);
            return;
        }
        Ok(told) => told,
        Err(e) => {
            eprintln!("{e}");
            if AWAY {
                away::stopped(&e, &root().unwrap_or_default());
            }
            std::process::exit(1);
        }
    };
    // (A picture or a timing is asked for by who reads what it prints; a driven copy too.)
    let played = AWAY && t.window() && t.drive.is_none();
    let reports = Reports::start(&t.logs.as_ref().map_or_else(|| root.join("logs"), PathBuf::from), &t);
    let ran = if played {
        // (A panic too: the hook has written its report, and the window would only be gone.)
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(t, root, &reports, began))).unwrap_or_else(|_| Err("Something went wrong in it.".into()))
    } else {
        run(t, root, &reports, began)
    };
    match ran {
        Ok(()) => reports.ended(),
        Err(e) => {
            reports.failed(&e);
            // (Its window may stay up for long: another may begin meanwhile.)
            drop(alone);
            eprintln!("{e}");
            if played {
                away::stopped(&e, reports.folder());
            }
            std::process::exit(1);
        }
    }
}

fn run(mut t: Told, root: PathBuf, reports: &Arc<Reports>, began: Instant) -> Result<(), String> {
    desk::resume::started(&mut t, &root);
    if let Some(to) = &t.shaders {
        let card = Card::new(t.by)?;
        return desk::kept::laid(&card, &Pool::for_this_computer(), &open::trust(&card, t.by, &desk::files::cache(&root)), to.as_ref());
    }
    if t.warm && t.world.is_some() {
        return shot::warmed(&t, &root, reports);
    }
    if t.world.is_some() && !t.window() {
        return shot::whole(&t, &root, PLAIN, reports, began);
    }
    let folder = root.join("worlds").join(&t.view).join("card");
    if t.world.is_none() && !folder.join("view.txt").exists() {
        return Err(format!("no view {}: rust/docs/recipes/a-view-of-today.md", t.view));
    }
    let pool = Pool::for_this_computer();
    if t.window() {
        return window::open(window::Opened { told: t, root, folder, late: base::late::Late::of(&pool), pool, reports: reports.clone(), began }, window::Page);
    }
    let card = Card::new(t.by)?;
    println!("{}", card.name);
    reports.card(&card);
    let mut scene = open::opened(&card, &pool, Given::read(&Folder(folder))?, PLAIN, open::trust(&card, t.by, &desk::files::cache(&root)))?;
    scene.smoothing().edges = t.edges.unwrap_or_default();
    scene.much_told(t.glow, t.squeeze);
    reports.watch(&mut scene);
    if let Some(size) = t.size {
        scene.resize(&card.device, &card.queue, size)?;
    }
    if let Some(which) = t.live {
        live::made(&card, &pool, &mut scene, which, t.from.gate)?;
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
            return lost((t.by, &desk::files::cache(&root)), &card, &pool, scene, &picture);
        }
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

fn lost((by, cache): (By, &Path), card: &Card, pool: &Pool, scene: Scene, before: &[u8]) -> Result<(), String> {
    card.lose();
    println!("lost: {}", card.lost());
    let from = Instant::now();
    let card = Card::new(by)?;
    let mut scene = scene.again(&card.device, &card.queue, pool, (PLAIN, open::trust(&card, by, cache)))?;
    open::waited(&mut scene, pool)?;
    let after = bench::picture(&card, &mut scene)?;
    let other = before.iter().zip(&after).filter(|(a, b)| a != b).count();
    println!("all made again in {:.2} s; {other} of its {} numbers are others", from.elapsed().as_secs_f64(), after.len());
    if other > 0 { Err("not the same picture".into()) } else { Ok(()) }
}
