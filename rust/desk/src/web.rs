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
pub fn write(name: &str, text: &str) {
    if let Some(s) = storage() {
        let _ = s.set_item(&key(name), text);
    }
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

/// The page's title: what a window's would be.
pub fn titled(text: &str) {
    if let Some(d) = web_sys::window().and_then(|w| w.document()) {
        d.set_title(text);
    }
}
