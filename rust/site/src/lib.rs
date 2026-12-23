//! The game in a page (docs/systems/the-page.md): what `page/index.html` calls. Its sound's clips handed over first, then the game started on its
//! canvas as `desk` starts a window, told as the page's address tells it (`?world=3000&hour=10`: `--world=3000 --hour=10`).
#![cfg(target_arch = "wasm32")]
mod memory;

use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::{Arc, LazyLock, Mutex};

use base::held::held;
use base::jobs::{Life, Pool};
use desk::card::Card;
use desk::packed::Packs;
use desk::reports::Reports;
use desk::told::Told;
use desk::web::{Page, said};
use sound::clips::{Clips, decode};
use wasm_bindgen::prelude::*;

/// The world a page opens on, unless its address names one.
const WORLD: &str = "--world=3000";
#[global_allocator]
static MEMORY: memory::Memory = memory::Memory;
/// Had at once as the page opens, bytes: over half of what a world takes there (1.9 GB, 2026-12-23).
const ROOM: usize = 1 << 30;

/// What the page hands over before the game starts.
#[wasm_bindgen]
#[derive(Default)]
pub struct Starting {
    clips: Clips,
    pool: Option<Pool>,
}

/// The lives of its jobs' threads, till a Worker takes each (`live`): the memory they share is all that the page and they have in common.
static LIVES: Mutex<Vec<Life>> = Mutex::new(Vec::new());
/// A Worker's: one of them lived, to the game's end.
#[wasm_bindgen]
pub fn live() {
    let life = held(&LIVES).ok().and_then(|mut l| l.pop());
    if let Some(life) = life {
        life();
    }
}

/// What was made of the worlds, kept by the browser (`page/kept.js`).
static PACKS: LazyLock<Arc<Packs>> = LazyLock::new(Arc::default);
/// So many bytes written at a time at the most, but one larger.
const WRITTEN: usize = 8 << 20;
/// Something to be written at the end of a world's pack.
#[wasm_bindgen]
pub struct ToKeep {
    name: String,
    bytes: Vec<u8>,
}
#[wasm_bindgen]
impl ToKeep {
    pub fn name(&self) -> String {
        self.name.clone()
    }
    pub fn bytes(self) -> Vec<u8> {
        self.bytes
    }
}
#[wasm_bindgen]
pub fn to_keep() -> Option<ToKeep> {
    PACKS.taken(WRITTEN).map(|(name, bytes)| ToKeep { name, bytes })
}
/// The packs of the worlds made since the last time, by name, the last one last.
#[wasm_bindgen]
pub fn worlds_made() -> Vec<String> {
    PACKS.asked()
}

#[wasm_bindgen]
impl Starting {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Starting {
        memory::room(ROOM);
        Starting::default()
    }
    /// One of today's clips: its name under `web/src/assets/sounds` without `.mp3`, its bytes.
    pub fn clip(&mut self, name: String, mp3: &[u8]) {
        match decode(mp3) {
            Ok((pcm, rate)) => self.clips.add(name, pcm, rate),
            Err(e) => said(&format!("sound: {name}: {e}")),
        }
    }
    /// A world's pack as it was kept: how much of it is whole, where what comes next is to be written.
    pub fn had(&mut self, name: &str, bytes: Vec<u8>) -> usize {
        PACKS.had(name, bytes)
    }
    /// Its jobs' threads, on a computer that runs so many at once: how many Workers are to call `live` before the game starts. None, if it was built
    /// without them (tools/web.ps1): its jobs are then done by the page's own thread.
    pub fn hands(&mut self, at_once: usize) -> usize {
        if !cfg!(target_feature = "atomics") {
            return 0;
        }
        let [always, more] = Pool::in_a_page(at_once);
        let (pool, lives) = Pool::lives(always, more);
        self.pool = Some(pool);
        let many = lives.len();
        // (The last is taken first: those that always work.)
        if let Ok(mut all) = held(&LIVES) {
            all.extend(lives.into_iter().rev());
        }
        many
    }
}

/// The game started on `canvas`, told by `args` as desk is on its command line.
#[wasm_bindgen]
pub async fn start(starting: Starting, mut args: Vec<String>, canvas: web_sys::HtmlCanvasElement) -> Result<(), JsValue> {
    if !args.iter().any(|a| a.starts_with("--world=")) {
        args.push(WORLD.into());
    }
    let began = web_time::Instant::now();
    let told = Told::of(args.into_iter())?;
    let reports = Reports::start(&PathBuf::from("logs"), &told);
    let was = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        said(&format!("the game stopped: {p}"));
        was(p);
    }));
    let _ = desk::web::KEEPER.set(PACKS.keeper());
    let card = Card::for_canvas(canvas.clone()).await?;
    let page = Page { canvas, card: RefCell::new(Some(card)), clips: RefCell::new(Some(starting.clips)) };
    let pool = starting.pool.unwrap_or_else(Pool::for_this_computer);
    let opened = desk::window::Opened { told, root: PathBuf::from("."), folder: PathBuf::new(), pool, reports, began };
    desk::window::open(opened, page)?;
    Ok(())
}
