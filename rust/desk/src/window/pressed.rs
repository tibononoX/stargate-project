//! What is pressed in the view, no menu over it: play's own keys and the developer's; the mouse, its wheel: whose they are.
use draw::scene::Scene;
use winit::event::MouseScrollDelta;
use winit::keyboard::KeyCode;

use super::{Running, telling};
use crate::flown::Flown;

/// What F4's colours tell (farPages.wgsl `levelsTinted`).
const LEVELS_TOLD: &str = "drawn live, the map's finest level there: grey the base map alone, green the first, yellow the second, orange the third, red the fourth; \
baked, the page that gives most: from the coarsest violet, blue, cyan, white, pink, dark green";

impl Running {
    /// A key of play's own, or of the developer's: these not a player's, unless they turned them on (`dev on` in the console); what one of them did is told in their panel.
    pub(super) fn pressed(&mut self, key: KeyCode) {
        let (s, dev, mut did) = (&mut self.screen, self.screened.ui.dev.1, None);
        match key {
            KeyCode::Home => self.fly.eye = self.fly.first,
            KeyCode::F6 => self.flown.iter_mut().for_each(Flown::walk),
            KeyCode::KeyC => self.flown.iter_mut().for_each(Flown::next_camera),
            KeyCode::PageUp if dev => self.flown.iter_mut().for_each(|f| f.later(1.0)),
            KeyCode::PageDown if dev => self.flown.iter_mut().for_each(|f| f.later(-1.0)),
            KeyCode::F11 => self.screened.full_other(&self.window),
            // (A page asks for no other card yet: it would only stop.)
            KeyCode::F9 if dev && !cfg!(target_arch = "wasm32") => s.card.lose(),
            KeyCode::F12 => self.marks = dev,
            KeyCode::F2 if dev => {
                if let Some(scene) = &mut self.scene {
                    let much = scene.much().turned();
                    scene.much_as(much);
                    did = Some(format!("the glow round what is bright: {}; the range of light squeezed: {}", much.glow, much.squeeze));
                }
            }
            KeyCode::F4 if dev => {
                if let Some(f) = &mut self.flown {
                    let on = !f.levels_tinted();
                    f.tint_levels(on);
                    did = Some(format!("the far land coloured by its levels: {}\n{LEVELS_TOLD}", if on { "on" } else { "off" }));
                }
            }
            KeyCode::F5 => self.flown.iter_mut().for_each(|f| f.hud.hid = !f.hud.hid),
            KeyCode::F7 if dev => did = self.scene.as_mut().map(|scene| format!("edges smoothed {}", scene.smoothing().turned())),
            KeyCode::F8 if dev => {
                let mut each: String = s.times.iter().flat_map(|t| &t.all).map(|(n, ms)| format!("{ms:>8.3} ms Card {n}\n")).collect();
                if let Some(ms) = self.flown.as_ref().and_then(Flown::beside_took) {
                    each += &format!("{ms:>8.3} ms Card, the world beside\n");
                }
                for (map, ms) in ["near", "far", "wide"].iter().zip(self.scene.as_ref().map_or([None; 3], Scene::suns_took)) {
                    each += &ms.map(|ms| format!("{ms:>8.3} ms Card, the sun's {map} map (its last drawing)\n")).unwrap_or_default();
                }
                did = Some(format!("what the last frames took, all its parts: in the terminal\n{each}{}", self.profiler.told(self.profiler.now().saturating_sub(20_000_000))));
            }
            KeyCode::F10 if dev => {
                let waits = s.config.present_mode == wgpu::PresentMode::AutoVsync;
                s.config.present_mode = if waits { wgpu::PresentMode::AutoNoVsync } else { wgpu::PresentMode::AutoVsync };
                s.set();
                did = Some(format!("a frame waits for the screen: {}", if waits { "no" } else { "yes" }));
            }
            _ => {}
        }
        if let Some(did) = did {
            telling::says(&did);
            self.screened.watch.said(&did);
        }
    }
    /// The developer's buttons that are on (on foot or flying is told by the panel's first lines).
    pub(super) fn lit(&self) -> Vec<ui::Do> {
        let (flown, much) = (self.flown.as_ref(), self.scene.as_ref().map(Scene::much));
        let on = [
            (ui::Do::Glow, much.is_some_and(|m| m.glow > 0.0)),
            (ui::Do::Waits, self.screen.config.present_mode == wgpu::PresentMode::AutoVsync),
            (ui::Do::Levels, flown.is_some_and(Flown::levels_tinted)),
            (ui::Do::Hud, flown.is_some_and(|f| f.hud.hid)),
        ];
        on.into_iter().filter(|o| o.1).map(|o| o.0).collect()
    }
    /// A click in the view: at the jumper's controls, the cursor out, its displays'; the DHD's, while it has the mouse; else the mouse caught.
    pub(super) fn clicked(&mut self) {
        if self.screened.ui.holds() || self.flown.as_mut().is_some_and(Flown::hud_click) {
            return;
        }
        match self.flown.as_mut().and_then(|f| f.gated.as_mut()).map(|g| &mut g.hand).filter(|h| !self.screened.tunnel() && h.frees_mouse()) {
            Some(h) => h.pointer.clicks += 1,
            None => self.caught.wanted = true,
        }
    }
    /// The wheel: at the jumper's controls, its displays'; how far off one sees it from outside; else how fast the free camera goes, or how far off a body it goes round.
    pub(super) fn wheeled(&mut self, delta: MouseScrollDelta) {
        let (y, held) = (crate::fly::lines(delta), self.screened.ui.holds() || self.screened.tunnel());
        if !held && !self.flown.as_mut().is_some_and(|f| f.hud_wheel(f64::from(y)) || f.outside_wheel(f64::from(y)) || f.camera_wheel(f64::from(y))) {
            self.fly.faster(y);
        }
    }
}
