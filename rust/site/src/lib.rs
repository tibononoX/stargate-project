//! The game in a page (docs/systems/the-page.md): what `page/index.html` calls. Its sound's clips handed over first, then the game started on its
//! canvas as `desk` starts a window, told as the page's address tells it (`?world=3000&hour=10`: `--world=3000 --hour=10`).
#![cfg(target_arch = "wasm32")]

use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::Arc;

use base::jobs::{Pool, found, left};
use base::memory;
use desk::card::Card;
use desk::packed::Packs;
use desk::reports::Reports;
use desk::start::By;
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
    packs: Arc<Packs>,
}

/// A Worker's: the life left for it (`Starting::hands`) lived, to the game's end.
#[wasm_bindgen]
pub fn live(at: usize) {
    found(at)();
}

/// What is made of the worlds, for the browser to keep (`page/kept.js`).
#[wasm_bindgen]
pub struct Making(Arc<Packs>);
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
impl Making {
    pub fn to_keep(&self) -> Option<ToKeep> {
        self.0.taken(WRITTEN).map(|(name, bytes)| ToKeep { name, bytes })
    }
    /// The packs of the worlds made since the last time, by name, the last one last.
    pub fn worlds(&self) -> Vec<String> {
        self.0.asked()
    }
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
        self.packs.had(name, bytes)
    }
    pub fn making(&self) -> Making {
        Making(self.packs.clone())
    }
    /// Its jobs' threads, on a computer that runs so many at once: a life for each, `live`d by a Worker of its own before the game starts. None, if it was
    /// built without them (tools/web.ps1): its jobs are then done by the page's own thread.
    pub fn hands(&mut self, at_once: usize) -> Vec<usize> {
        if !cfg!(target_feature = "atomics") {
            return Vec::new();
        }
        let [always, more] = Pool::in_a_page(at_once);
        let (pool, lives) = Pool::lives(always, more);
        self.pool = Some(pool);
        lives.into_iter().map(left).collect()
    }
}

/// The game started on `canvas`, told by `args` as desk is on its command line.
#[wasm_bindgen]
pub async fn start(starting: Starting, mut args: Vec<String>, canvas: web_sys::HtmlCanvasElement) -> Result<(), JsValue> {
    if !args.iter().any(|a| a.starts_with("--world=")) {
        args.push(WORLD.into());
    }
    let began = web_time::Instant::now();
    let mut told = Told::of(args.into_iter())?;
    told.from.by = Some(By(starting.packs.keeper()));
    let reports = Reports::start(&PathBuf::from("logs"), &told);
    let was = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        said(&format!("the game stopped: {p}"));
        was(p);
    }));
    let card = Card::for_canvas(canvas.clone()).await?;
    let page = Page { canvas, card: RefCell::new(Some(card)), clips: RefCell::new(Some(starting.clips)) };
    let pool = starting.pool.unwrap_or_else(Pool::for_this_computer);
    let opened = desk::window::Opened { told, root: PathBuf::from("."), folder: PathBuf::new(), pool, reports, began };
    desk::window::open(opened, page)?;
    Ok(())
}
