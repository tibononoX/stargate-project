//! The game in a page (docs/systems/the-page.md): what the page gives the window in the place of a computer's (its canvas, its card already had, the
//! sound's clips already fetched), where the settings are kept, how a fault is said.
use std::cell::RefCell;

use sound::clips::Clips;
use wasm_bindgen::JsCast;

use crate::card::Card;

/// What the page made ready before the window opens: the card is asked for without waiting, which a window's start cannot do.
pub struct Page {
    pub canvas: web_sys::HtmlCanvasElement,
    pub card: RefCell<Option<(Card, wgpu::Surface<'static>)>>,
    pub clips: RefCell<Option<Clips>>,
}
impl Page {
    /// Its card, once.
    pub(crate) fn card(&self) -> Option<(Card, wgpu::Surface<'static>)> {
        self.card.borrow_mut().take()
    }
    /// What is heard, by the clips it fetched.
    pub(crate) fn heard(&self, _: &std::path::Path) -> crate::heard::Heard {
        crate::heard::Heard::of(self.clips.borrow_mut().take().unwrap_or_default())
    }
}

/// Where a file of ours is kept in the browser: its storage, by its name.
fn key(name: &str) -> String {
    format!("stargate-galaxy/{name}")
}
fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}
pub fn read(name: &str) -> Option<String> {
    storage()?.get_item(&key(name)).ok()?
}
/// Read, and there no more.
pub fn taken(name: &str) -> Option<String> {
    let text = read(name)?;
    storage()?.remove_item(&key(name)).ok()?;
    Some(text)
}
pub fn write(name: &str, text: &str) {
    if let Some(s) = storage() {
        let _ = s.set_item(&key(name), text);
    }
}

/// Whether the browser holds the mouse for the page.
pub fn holds_mouse() -> bool {
    web_sys::window().and_then(|w| w.document()).is_some_and(|d| d.pointer_lock_element().is_some())
}

/// Said on the page, over the canvas, and in its console.
pub fn said(text: &str) {
    web_sys::console::error_1(&text.into());
    let on = web_sys::window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id("said"));
    if let Some(e) = on.and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()) {
        e.set_inner_text(text);
        let _ = e.style().set_property("display", "block");
    }
}

/// Told in its console: a page has no terminal.
pub fn logged(text: &str) {
    web_sys::console::info_1(&text.into());
}

/// What a loading screen waits for, told in the console every five seconds, and how many frames there were.
#[derive(Default)]
pub struct Waits {
    beats: u32,
    at: Option<web_time::Instant>,
}
impl Waits {
    pub fn beat(&mut self, waits: &[(bool, &'static str, usize)], come: &[(usize, usize); 3]) {
        self.beats += 1;
        let since = self.at.map_or(5.0, |a| a.elapsed().as_secs_f64());
        if since >= 5.0 {
            let names: Vec<_> = waits.iter().filter(|w| w.0).map(|w| w.1).collect();
            logged(&format!("waits, {:.1} frames a second: {}; land, trees, light {come:?}", f64::from(self.beats) / since, names.join(", ")));
            (self.beats, self.at) = (0, Some(web_time::Instant::now()));
        }
    }
}

/// Whether this is the page given to whoever has its address, a release's at `/galaxy/` (docs/RELEASES.md), not the admins' own.
pub fn given() -> bool {
    web_sys::window().and_then(|w| w.location().pathname().ok()).is_some_and(|p| p.starts_with("/galaxy/"))
}

/// Quit: the game's own page where it was given from there; else the site's first page in its place, as Play in 3D's did; the game stopped alone left its last picture there, its menu on it, answering nothing.
pub fn left() {
    let Some(w) = web_sys::window() else { return };
    let whole = w.top().ok().flatten().unwrap_or(w);
    let _ = whole.location().assign(if given() { "/galaxy" } else { "/" });
}

/// The version of the release this page is of (scripts/release.mjs); empty in a build of ours.
pub fn version() -> String {
    let meta = web_sys::window().and_then(|w| w.document()).and_then(|d| d.query_selector("meta[name=version]").ok().flatten());
    meta.and_then(|m| m.get_attribute("content")).unwrap_or_default()
}
/// The page's title: what a window's would be.
pub fn titled(text: &str) {
    if let Some(d) = web_sys::window().and_then(|w| w.document()) {
        d.set_title(text);
    }
}
