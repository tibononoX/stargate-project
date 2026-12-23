//! The game in a page (docs/systems/the-page.md): what `page/index.html` calls. Its sound's clips handed over first, then the game started on its
//! canvas as `desk` starts a window, told as the page's address tells it (`?world=3000&hour=10`: `--world=3000 --hour=10`).
#![cfg(target_arch = "wasm32")]
use std::cell::RefCell;
use std::path::PathBuf;

use base::jobs::Pool;
use desk::card::Card;
use desk::reports::Reports;
use desk::told::Told;
use desk::web::{Page, said};
use sound::clips::{Clips, decode};
use wasm_bindgen::prelude::*;

/// The world a page opens on, unless its address names one.
const WORLD: &str = "--world=3000";

/// What the page hands over before the game starts.
#[wasm_bindgen]
#[derive(Default)]
pub struct Starting {
    clips: Clips,
}

#[wasm_bindgen]
impl Starting {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Starting {
        Starting::default()
    }
    /// One of today's clips: its name under `web/src/assets/sounds` without `.mp3`, its bytes.
    pub fn clip(&mut self, name: String, mp3: &[u8]) {
        match decode(mp3) {
            Ok((pcm, rate)) => self.clips.add(name, pcm, rate),
            Err(e) => said(&format!("sound: {name}: {e}")),
        }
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
    let card = Card::for_canvas(canvas.clone()).await?;
    let page = Page { canvas, card: RefCell::new(Some(card)), clips: RefCell::new(Some(starting.clips)) };
    let pool = Pool::for_this_computer();
    let opened = desk::window::Opened { told, root: PathBuf::from("."), folder: PathBuf::new(), pool, reports, began };
    desk::window::open(opened, page)?;
    Ok(())
}
