//! The controllers of a page (docs/systems/the-page.md): what `sticks.js` has of the browser, read each frame. gilrs takes every device a browser has for a
//! standard pad: a stick's axes went to an Xbox controller's sticks, its first buttons to A, B, X and Y (the owner's Virpil, 2026-12-24).
use wasm_bindgen::prelude::*;

use super::whole::{Item, Layout, browsers};
use super::{Held, MOST, Pads, alike};

#[wasm_bindgen(module = "/src/pads/sticks.js")]
extern "C" {
    fn look() -> usize;
    fn number(i: usize) -> u32;
    fn name(i: usize) -> String;
    fn kind(i: usize) -> u8;
    fn layout(i: usize) -> Vec<f64>;
    fn state(i: usize) -> Vec<f64>;
    fn can() -> bool;
    fn ask();
}
const STANDARD: u8 = 1;
const WHOLE: u8 = 2;

/// A device known: its number in the page, its name as play and the binds know it, how it is laid out if it is read whole.
pub(super) struct Known {
    number: u32,
    name: String,
    layout: Option<Layout>,
    /// How many of its reports were heard: what is held as one first comes, a throttle's switches, was not pressed then.
    heard: usize,
}

impl Pads {
    /// Their models: a page's log stays in it, and is told none.
    pub fn models(&self) -> Vec<String> {
        Vec::new()
    }
    /// What the devices did since the last frame, as on a computer: the buttons just pressed, for the screens; each device's state kept.
    pub fn read(&mut self, pressed: &mut Vec<(Option<String>, usize)>) {
        let there = look().min(MOST);
        self.known.retain(|k| (0..there).any(|i| number(i) == k.number));
        for i in 0..there {
            let n = number(i);
            if !self.known.iter().any(|k| k.number == n) {
                let own = name(i);
                let named = alike(if own.is_empty() { "Game controller".into() } else { own }, self.known.iter().map(|k| k.name.as_str()));
                self.known.push(Known { number: n, name: named, layout: (kind(i) == WHOLE).then(|| Layout::of(&Item::all(&layout(i)))), heard: 0 });
            }
            let k = self.known.iter_mut().find(|k| k.number == n).expect("known by now");
            if i == self.list.len() {
                self.list.push(Held::default());
            }
            let h = &mut self.list[i];
            let mut met = h.id != k.name;
            if met {
                *h = Held { id: k.name.clone(), ..Held::default() };
            }
            let was: Vec<bool> = h.buttons.iter().map(|b| b.0).collect();
            let told = state(i);
            if let Some(l) = &k.layout {
                l.met(h);
                let (mut heard, mut rest) = (0, told.as_slice());
                while let [report, length, more @ ..] = rest {
                    let end = (*length as usize).min(more.len());
                    let sent: Vec<u8> = more[..end].iter().map(|b| *b as u8).collect();
                    l.read(*report as u8, &sent, h);
                    (heard, rest) = (heard + 1, &more[end..]);
                }
                met |= heard > k.heard;
                k.heard = heard;
            } else if let [axes, more @ ..] = told.as_slice() {
                let (axes, buttons) = more.split_at((*axes as usize).min(more.len()));
                let buttons: Vec<_> = buttons.chunks_exact(2).map(|b| (b[0] > 0.0, b[1])).collect();
                browsers(h, kind(i) == STANDARD, axes, &buttons);
            }
            if !met {
                let now = h.buttons.iter().enumerate().filter(|(b, now)| now.0 && !was.get(*b).copied().unwrap_or(false));
                pressed.extend(now.map(|(b, _)| ((!h.standard).then(|| h.id.clone()), b)));
            }
        }
        self.list.truncate(there);
    }
    /// Whether the player may pick a device for the page to read whole.
    pub fn may_ask(&self) -> bool {
        can()
    }
    /// The player asked which: the browser shows its own list, only soon after a click.
    pub fn ask(&self) {
        ask();
    }
}
