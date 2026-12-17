//! The trial's program: a window on the land `draw` draws, or, without one, a picture or the card's times (docs/WEBGPU_PLAN.md, phase 0).
//!
//! From rust/: `cargo run --release -- 1km`. What it may be told:
//! - a view's name (a folder of `worlds/`), 1km if none;
//! - `--vulkan`: by Vulkan, not Direct3D 12; `--fxc`: Direct3D's old compiler, not the new one;
//! - `--unchecked`: the shaders without the checks a page must have; `--salt=7`: their texts changed, so that nothing kept is used; `--one-by-one`: each
//!   made alone, to time it;
//! - `--whole`: the land coloured by one triangle over the window, as the game does it, not by tiles sorted by what they need; `--compute`: the tiles by
//!   compute, its relief too;
//! - `--full`: full screen; `--free`: as many frames as the card can, not the screen's own number;
//! - `--shot=<file>`: the view drawn once, its colours written there, no window; `--time=200`: so many frames timed, no window;
//! - `--size=1280x720`: the picture's size, the view's own if none; `--eye=30,10,0,200,500`: its eye turned right and down, degrees, then carried to its right,
//!   up and ahead, m.

mod card;
mod files;
mod window;

use std::time::Instant;

use draw::land::By;

use card::{Asked, Card};
use files::Folder;

fn told(name: &str) -> Option<String> {
    let start = format!("--{name}=");
    std::env::args().find_map(|a| a.strip_prefix(&start).map(String::from))
}
fn has(name: &str) -> bool {
    std::env::args().any(|a| a == format!("--{name}"))
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let from = Instant::now();
    let view = std::env::args().skip(1).find(|a| !a.starts_with("--")).unwrap_or("1km".into());
    let root = files::root()?;
    let asked = Asked {
        vulkan: has("vulkan"),
        fxc: has("fxc"),
        unchecked: has("unchecked"),
        tiles: if has("compute") {
            By::Compute
        } else if has("whole") {
            By::Window
        } else {
            By::Tiles
        },
        salt: told("salt").and_then(|v| v.parse().ok()),
        one_by_one: has("one-by-one"),
    };
    let size = told("size").and_then(|s| s.split_once('x').and_then(|(w, h)| Some([w.parse().ok()?, h.parse().ok()?])));
    let shaders = Folder(root.join("shaders"));
    let files = Folder(root.join("worlds").join(&view).join("card"));
    if !files.0.join("view.txt").exists() {
        return Err(format!("no view {view}: node rust/tools/writeOut.mjs, then node rust/tools/makeShaders.mjs (docs/WEBGPU_PLAN.md, phase 0)"));
    }
    let shot = told("shot");
    let frames: Option<usize> = told("time").and_then(|v| v.parse().ok());
    if shot.is_none() && frames.is_none() {
        return window::open(asked, shaders, files, &view);
    }
    let card = Card::new(&asked)?;
    println!("{}", card.name);
    let mut land = card.land(&asked, &shaders, &files, wgpu::TextureFormat::Rgba8Unorm)?;
    println!("ready in {:.1} s, its programs made in {:.2} s", from.elapsed().as_secs_f64(), land.took / 1000.0);
    let first = Instant::now();
    card.picture(&mut land)?;
    println!("the first picture drawn and read in {:.2} s", first.elapsed().as_secs_f64());
    for (pass, [read, made]) in &land.made {
        println!("  {:<9} read {read:>6.0} ms, compiled {made:>7.0} ms", pass.name());
    }
    if let Some(size) = size {
        land.resize(&card.device, &card.queue, size)?;
    }
    if let Some(eye) = told("eye") {
        let by: Vec<f32> = eye.split(',').map(|v| v.parse().map_err(|_| format!("--eye={eye}"))).collect::<Result<_, _>>()?;
        let by = |k: usize| by.get(k).copied().unwrap_or(0.0);
        let mut at = draw::camera::Camera::of(&land.view.halves[0].see);
        at.wide = at.wide.min(window::WIDE.to_radians().tan());
        at.yaw -= by(0).to_radians();
        at.pitch += by(1).to_radians();
        at.go(by(2), by(3), by(4));
        land.look(&card.queue, &at);
    }
    let [data, pictures] = land.bytes();
    println!("on the card: the view's data {:.0} MB, the frame's pictures {:.0} MB", data as f64 / 1e6, pictures as f64 / 1e6);
    if let Some(n) = frames {
        let t = card.timed(&mut land, n)?;
        println!("{}", t.told());
    }
    if let Some(to) = shot {
        let picture = card.picture(&mut land)?;
        std::fs::write(&to, picture).map_err(|e| format!("{to}: {e}"))?;
        println!("{to}: {} x {}", land.size()[0], land.size()[1]);
    }
    Ok(())
}
