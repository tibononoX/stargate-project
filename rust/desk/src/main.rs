mod bench;
mod card;
mod files;
mod fly;
#[cfg(feature = "watch")]
mod watch;
mod window;

use std::sync::OnceLock;
use std::time::Instant;

use base::jobs::Pool;
use draw::given::Given;
use draw::programs::Trust;
use draw::scene::Scene;
use packet::{Eye, Packet};

use card::{Asked, Card};
use files::Folder;

const TOLD: &str = "cargo run --release -p desk -- [a view, a folder of worlds/: 1km if none] [told]
  --vulkan          by Vulkan, not Direct3D 12
  --fxc             by Direct3D's old compiler
  --unchecked       the shaders without the checks a page must have
  --full, --free    full screen; as many frames as the card can
  --shot=<file>     the view drawn once, its colours written there, no window
  --time=200        so many frames timed, no window
  --lose            with --shot: the card lost on purpose after a picture, and all made again
  --salt=7          the shaders' texts changed, so that nothing kept is used
  --size=1280x720   the picture's size
  --eye=30,10,0,200,500   turned right and down, degrees, then carried right, up and ahead, m";

fn told(name: &str) -> Option<String> {
    let start = format!("--{name}=");
    std::env::args().find_map(|a| a.strip_prefix(&start).map(String::from))
}
fn has(name: &str) -> bool {
    std::env::args().any(|a| a.strip_prefix("--") == Some(name))
}

/// The computer's clock, ns from the program's start, never 0.
fn clock() -> u64 {
    static FROM: OnceLock<Instant> = OnceLock::new();
    FROM.get_or_init(Instant::now).elapsed().as_nanos() as u64 + 1
}

fn main() {
    clock();
    if has("help") {
        return println!("{TOLD}");
    }
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let view = std::env::args().skip(1).find(|a| !a.starts_with("--")).unwrap_or("1km".into());
    let root = files::root()?;
    let asked = Asked { vulkan: has("vulkan"), fxc: has("fxc") };
    let folder = root.join("worlds").join(&view).join("card");
    if !folder.join("view.txt").exists() {
        return Err(format!("no view {view}: rust/docs/recipes/a-view-of-today.md"));
    }
    let pool = Pool::for_this_computer();
    let (shot, frames) = (told("shot"), told("time").and_then(|v| v.parse().ok()));
    if shot.is_none() && frames.is_none() {
        return window::open(window::Opened { asked, root, folder, view, pool });
    }
    let card = Card::new(asked)?;
    println!("{}", card.name);
    let mut scene = opened(&card, &pool, &Folder(folder), wgpu::TextureFormat::Rgba8Unorm)?;
    let size = told("size").and_then(|s| s.split_once('x').and_then(|(w, h)| Some([w.parse().ok()?, h.parse().ok()?])));
    if let Some(size) = size {
        scene.resize(&card.device, &card.queue, size)?;
    }
    if let Some(by) = told("eye") {
        let eye = turned(scene.first_eye(), &by)?;
        scene.look(&card.queue, &Packet { eye });
    }
    let [data, pictures] = scene.bytes();
    println!("on the card: the view's data {:.0} MB, the frame's pictures {:.0} MB", data as f64 / 1e6, pictures as f64 / 1e6);
    if let Some(n) = frames {
        println!("{}", bench::timed(&card, &mut scene, n)?.told());
    }
    if let Some(to) = shot {
        let picture = bench::picture(&card, &mut scene)?;
        std::fs::write(&to, &picture).map_err(|e| format!("{to}: {e}"))?;
        println!("{to}: {} x {}", scene.size()[0], scene.size()[1]);
        if has("lose") {
            return lost(asked, &card, &pool, scene, &picture);
        }
    }
    Ok(())
}

/// The view with all its programs, waited for.
fn opened(card: &Card, pool: &Pool, files: &Folder, screen: wgpu::TextureFormat) -> Result<Scene, String> {
    let from = Instant::now();
    let given = Given::read(files)?;
    let read = from.elapsed();
    let trust = Trust { unchecked: has("unchecked"), salt: told("salt").and_then(|v| v.parse().ok()) };
    let mut scene = Scene::new(&card.device, &card.queue, pool, given, screen, trust)?;
    waited(&mut scene)?;
    println!("its files read in {:.2} s; ready in {:.2} s", read.as_secs_f64(), from.elapsed().as_secs_f64());
    for s in &scene.programs.slots {
        println!("  {:<18} {:>6.0} ms", s.program.name, s.took as f64 / 1e6);
    }
    Ok(scene)
}

fn waited(scene: &mut Scene) -> Result<(), String> {
    loop {
        let (_, wrong) = scene.programs.take();
        if !wrong.is_empty() {
            return Err(wrong.join("\n"));
        }
        if !scene.programs.waiting() {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
}

fn turned(mut eye: Eye, by: &str) -> Result<Eye, String> {
    let by: Vec<f32> = by.split(',').map(|v| v.parse().map_err(|_| format!("--eye={by}"))).collect::<Result<_, _>>()?;
    let by = |k: usize| by.get(k).copied().unwrap_or(0.0);
    eye.wide = eye.wide.min(fly::WIDE.to_radians().tan());
    eye.yaw -= by(0).to_radians();
    eye.pitch += by(1).to_radians();
    draw::eye::go(&mut eye, by(2), by(3), by(4));
    Ok(eye)
}

fn lost(asked: Asked, card: &Card, pool: &Pool, scene: Scene, before: &[u8]) -> Result<(), String> {
    card.lose();
    println!("lost: {}", card.lost());
    let from = Instant::now();
    let card = Card::new(asked)?;
    let mut scene = scene.again(&card.device, &card.queue, pool, wgpu::TextureFormat::Rgba8Unorm)?;
    waited(&mut scene)?;
    let after = bench::picture(&card, &mut scene)?;
    let other = before.iter().zip(&after).filter(|(a, b)| a != b).count();
    println!("all made again in {:.2} s; {other} of its {} numbers are others", from.elapsed().as_secs_f64(), after.len());
    if other > 0 { Err("not the same picture".into()) } else { Ok(()) }
}
