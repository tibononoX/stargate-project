//! The new light's switch (docs/rust-plan/15-the-new-light, `--new-light`, F1): off, each program gives the screen's numbers by itself and they are smoothed, as
//! today; on, the scene's picture holds light, in the eye's own units, and one pass gives it to the screen at the end (`pass/tone.wgsl`). The same programs draw
//! both: a number of the frame's block says which (`u_light`, made/globe.wgsl `inLight`), and the frame's list has an end for each (`list::When`).
use base::bytemuck;

use crate::bound::made;
use crate::scene::Scene;

impl Scene {
    /// Whether its picture holds light, which one pass gives to the screen at the end.
    pub fn new_light(&self) -> bool {
        self.new_light
    }
    /// Turned on or off between two frames: told to its shaders at once, its past, kept in the other's numbers, thrown away. Not before the programs of
    /// that end are there (`Scene::lacks_with`): nothing would be drawn meanwhile.
    pub fn light_turned(&mut self, queue: &wgpu::Queue, on: bool) {
        if on != self.new_light {
            self.new_light = on;
            self.smoothing().anew();
        }
        self.light_told(queue);
    }
    /// How much of the glow round what is brighter than the screen can show is laid, with the light in its picture: 1, as the eye has it; 0, none.
    pub fn glows(&self) -> f64 {
        self.glow.as_ref().map_or(1.0, |g| g.much)
    }
    /// So much of it from the next frame told on.
    pub fn glow_as(&mut self, much: f64) {
        if let Some(g) = &mut self.glow {
            g.much = much.max(0.0);
        }
    }
    pub(crate) fn light_told(&self, queue: &wgpu::Queue) {
        told(queue, self.new_light, [self.data.buffers.get("fr"), self.whole.as_ref().map(|w| &w.sky)]);
    }
}
/// Which it is, told to the blocks its programs read it in, over what a moment has just written there. (On the card alone: a copy of the block made by
/// others, for a picture no last pass gives to the screen, holds 0.)
pub(crate) fn told(queue: &wgpu::Queue, on: bool, into: [Option<&wgpu::Buffer>; 2]) {
    let (at, on) = (core::mem::offset_of!(made::Frame, u_light) as u64, f32::from(u8::from(on)));
    into.into_iter().flatten().for_each(|b| queue.write_buffer(b, at, bytemuck::bytes_of(&on)));
}

#[cfg(test)]
mod tests {
    use crate::bound::made::PROGRAMS;
    use crate::list::{FRAME, Res};

    /// A program's name without its kinds; its pixels' text.
    fn texts() -> impl Iterator<Item = (&'static str, &'static str)> {
        PROGRAMS.iter().filter_map(|p| Some((p.name.split('.').next()?, p.pixels?)))
    }
    /// The calls of a function in a text, but where it is made and in the functions named: by the line.
    fn calls(text: &str, name: &str, but: &[&str]) -> usize {
        let mut within = "";
        let mut n = 0;
        for l in text.lines() {
            if let Some(f) = l.strip_prefix("fn ") {
                within = f.split('(').next().unwrap_or("");
            }
            let here = l.match_indices(name).filter(|(k, _)| {
                let before = l[..*k].chars().next_back().is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
                before && l[k + name.len()..].starts_with('(') && !l[..*k].ends_with("fn ")
            });
            n += if but.contains(&within) { 0 } else { here.count() };
        }
        n
    }

    /// Light is given to the screen in one place. The few programs that mix what is painted in the screen's numbers are named, and give light back by `painted`
    /// (the sky for a card with no picture of its light, which this game has always); no other lays the eye's curve by itself.
    #[test]
    fn one_pass_gives_the_light_to_the_screen() {
        const MIX: [&str; 1] = ["sky"];
        for (base, text) in texts() {
            let own = ["shown", "curved", "encoded"].iter().map(|f| calls(text, f, &["shown", "asSeen"])).sum::<usize>();
            // (`raysLight` asks them what the screen shows bright, and lays nothing.)
            assert!(own == 0 || base == "tone" || base == "raysLight" || MIX.contains(&base), "{base} lays the eye's curve by itself, {own} times: it ends in dithered(asSeen(light))");
        }
        for base in MIX {
            assert!(texts().any(|(b, t)| b == base && (calls(t, "shown", &["shown", "asSeen"]) > 0)), "{base} no longer does: off the list");
        }
    }

    /// Whatever draws into the scene's picture ends by the functions that hold it to what that picture may hold: a number past what 16 bits hold, or none at
    /// all, would be kept from frame to frame.
    #[test]
    fn all_that_is_drawn_is_held_to_what_the_picture_holds() {
        for p in FRAME.iter().filter(|p| p.writes().any(|r| r == Res::Colour)) {
            for base in p.programs.iter().filter(|b| !["sunseen", "sheetdeep"].contains(b)) {
                let all: Vec<_> = texts().filter(|(b, _)| b == base).collect();
                assert!(!all.is_empty(), "{base}");
                for (_, t) in all {
                    let ends = ["dithered", "painted", "paintedOver", "asSeen"].iter().any(|f| calls(t, f, &["shown", "asSeen", "dithered", "painted", "paintedOver"]) > 0);
                    assert!(ends, "{base}: light, or what is painted, by none of the four");
                }
            }
        }
    }
}
