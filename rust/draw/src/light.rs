//! The new light's switch (docs/rust-plan/15-the-new-light, `--new-light`, F1): off, each program gives the screen's numbers by itself and they are smoothed, as
//! today; on, the scene's picture holds light, in the eye's own units, and one pass gives it to the screen at the end (`pass/tone.wgsl`). The same programs draw
//! both: a number of the frame's block says which (`u_light`, made/globe.wgsl `inLight`), and the frame's list has an end for each (`list::When`).
use base::bytemuck;
use base::jobs::Pool;

use crate::bound::made;
use crate::data::Data;
use crate::frame::Aside;
use crate::glow::Glow;
use crate::pictures::Pictures;
use crate::programs::Programs;
use crate::scene::Scene;

impl Aside {
    /// As a scene begins: its glow whole; none for one drawn beside.
    pub(crate) fn begun(device: &wgpu::Device, (programs, data): (&Programs, &mut Data), size: [u32; 2], beside_only: bool) -> Result<Aside, String> {
        let glow = if beside_only { None } else { Some(Glow::new(device, programs, data, 1.0, size)?) };
        Ok(Aside { glow, ..Aside::default() })
    }
}

impl Scene {
    /// Whether its picture holds light, which one pass gives to the screen at the end.
    pub fn new_light(&self) -> bool {
        self.new_light
    }
    /// Whether it can be turned so: the programs that draw into its picture are made for one end, by what that holds (`pictures::colour`), and asked for the
    /// other here, the first time and after a text changed; asked again and again till they are there. Those another scene (`of`) has for that end are its own too.
    /// One that cannot be made: said, and all of them let go of.
    pub fn light_ready(&mut self, device: &wgpu::Device, pool: &Pool, on: bool, of: Option<&Scene>) -> Result<bool, String> {
        if on == self.new_light {
            return Ok(true);
        }
        self.other_end.take_if(|p| !p.of_the_texts_of(&self.programs));
        let p = self.other_end.get_or_insert_with(|| {
            let mut p = self.programs.other_end(device, &self.given.kind, self.given.has_near());
            if let Some(theirs) = of.and_then(|s| s.other_end.as_ref()) {
                p.share(theirs);
            }
            p.ask(device, pool, &self.trust, None);
            p
        });
        let (wrong, waits) = (p.take().1.into_iter().next(), p.waiting());
        if let Some((name, wrong)) = wrong {
            self.other_end = None;
            return Err(format!("{name}: {wrong}"));
        }
        Ok(!waits)
    }
    /// Turned on or off between two frames, once it is ready to be (`light_ready`): its picture made anew for what it holds then, told to its shaders at once, its
    /// past, kept in the other's numbers, thrown away.
    pub fn light_turned(&mut self, (device, queue): (&wgpu::Device, &wgpu::Queue), on: bool) -> Result<(), String> {
        if on != self.new_light {
            let other = self.other_end.take().filter(|p| !p.waiting()).ok_or("the light's other end: its programs are not there")?;
            self.other_end = Some(core::mem::replace(&mut self.programs, other));
            self.new_light = on;
            self.pictures = Pictures::new(device, queue, self.pictures.size, (self.beside_only, on)).ok_or("no pictures")?;
            self.regroup(device)?;
            self.air_shade_made(device)?;
            self.smoothing().anew();
        }
        self.light_told(queue);
        Ok(())
    }
    /// How much of the glow round what is brighter than the screen can show is laid, with the light in its picture: 1, as the eye has it; 0, none.
    pub fn glows(&self) -> f64 {
        self.aside.glow.as_ref().map_or(1.0, |g| g.much)
    }
    /// So much of it from the next frame told on.
    pub fn glow_as(&mut self, much: f64) {
        if let Some(g) = &mut self.aside.glow {
            g.much = much.max(0.0);
        }
    }
    /// The glow's pictures for the window as it is, given to the last pass (whose group is then made again); none for one drawn beside.
    pub(crate) fn glow_sized(&mut self, device: &wgpu::Device, much: f64) -> Result<(), String> {
        if !self.beside_only {
            self.aside.glow = Some(Glow::new(device, &self.programs, &mut self.data, much, self.pictures.size)?);
        }
        Ok(())
    }
    /// Which it is, told to the blocks its programs read it in, over what a moment has just written there. (On the card alone: a copy of the block made by
    /// others, for a picture no last pass gives to the screen, holds 0.)
    pub(crate) fn light_told(&self, queue: &wgpu::Queue) {
        let (at, on) = (core::mem::offset_of!(made::Frame, u_light) as u64, f32::from(u8::from(self.new_light)));
        let into = [self.data.buffers.get("fr"), self.whole.as_ref().map(|w| &w.sky)];
        into.into_iter().flatten().for_each(|b| queue.write_buffer(b, at, bytemuck::bytes_of(&on)));
    }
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
            let own = ["shown", "curved", "encoded"].iter().map(|f| calls(text, f, &["shown", "asSeen", "northernSeen_"])).sum::<usize>();
            // (The northern lights are held to their colours before the curve is laid: `northernSeen_`, as `asSeen` a function of its own.)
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
            // (`under` lays black alone, at most 0.7 of it: less of what is there already.)
            for base in p.programs.iter().filter(|b| !["sunseen", "sheetdeep", "under"].contains(b)) {
                let all: Vec<_> = texts().filter(|(b, _)| b == base).collect();
                assert!(!all.is_empty(), "{base}");
                for (_, t) in all {
                    let ends = ["dithered", "painted", "paintedOver", "asSeen"].iter().any(|f| calls(t, f, &["shown", "asSeen", "dithered", "painted", "paintedOver"]) > 0);
                    assert!(ends, "{base}: light, or what is painted, by none of the four");
                }
            }
        }
    }
    /// The functions of a text that read one of these, but where they are told: as a word, whole.
    fn readers<'a>(text: &'a str, words: &[&str], but: &[&str]) -> Vec<(&'a str, &'a str)> {
        let mut within = "";
        let mut out = Vec::new();
        for l in text.lines() {
            if let Some(f) = l.strip_prefix("fn ") {
                within = f.split('(').next().unwrap_or("");
            }
            let whole = |w: &&&str| l.match_indices(**w).any(|(k, _)| !l[k + w.len()..].starts_with(|c: char| c.is_alphanumeric() || c == '_'));
            if !within.is_empty() && !but.contains(&within) && !l.trim_start().starts_with("//") {
                out.extend(words.iter().find(whole).map(|_| (within, l)));
            }
        }
        out
    }

    /// The light that falls is told in one place (world/rules/falls.wgsl and falls/): no other text reads how strong the lights are, the pictures of what stands in
    /// their way, nor the lamps', so that a change of one of them (a second sun, a cloud's shade, a lamp more) reaches all that is drawn.
    #[test]
    fn the_light_that_falls_is_read_in_one_place() {
        // (Which words, where they may be read: by `falls` itself; then by what lights nothing or tells its own light, each for its reason.)
        let kept: [(&[&str], &[&str]); 5] = [
            (&["fr.u_direct", "fr.u_ambient", "fr.u_groundLight", "fr.u_around"], &["fallsHere_", "overGround_"]),
            (&["shp.u_direct", "shp.u_ambient", "shp.u_groundLight"], &["fallsShip_"]),
            (&["fr.u_sunsee", "fr.u_sunsee2", "fr.u_sunsee3", "fr.u_shaded", "fr.u_landSee", "fr.u_landShaded"], &["openAt", "hillOpen_", "hillOff_", "landOpen", "seaOpen", "standsOpen_"]),
            (
                &["torch_.torchLight_", "torch_.torchMore_", "gate_.gateDisc_", "gate_.gateLamps_", "gate_.gateChevrons_", "gate_.gatePlumeLight_", "gate_.lavaAt_", "gate_.lampsAre_", "gate_.lampsIn_"],
                &["gateOn", "torchOn", "lampsSeen", "lavaLit", "lampsNear_"],
            ),
            // (The pictures themselves, by what reads them: whatever a new text sees them by.)
            (
                &["shadowAt_sunMap", "shadowAt_sunMap2", "shadowAt_sunMap3", "look_u_landDepth", "shade_u_landMap", "shade_u_airMap"],
                &["shade_u_airMap", "landInAir_", "shadowAt_sunMap", "shadowAt_sunMap2", "shadowAt_sunMap3", "look_u_landDepth", "shade_u_landMap", "openAt", "hillOpen_", "landOpen", "seaOpen", "standsOpen_"],
            ),
        ];
        let mut wrong = Vec::new();
        for p in PROGRAMS {
            for text in [p.corners, p.pixels, p.run].into_iter().flatten() {
                for (words, by) in kept {
                    wrong.extend(readers(text, words, by).into_iter().map(|(f, l)| format!("{}: {f}: {}", p.name, l.trim())));
                }
            }
        }
        assert!(wrong.is_empty(), "read past `falls`:\n{}", wrong.join("\n"));
        for word in kept.iter().flat_map(|(words, _)| *words) {
            let read = |t: Option<&str>| t.is_some_and(|t| !readers(t, &[*word], &[]).is_empty());
            assert!(PROGRAMS.iter().any(|p| read(p.pixels) || read(p.corners) || read(p.run)), "nobody reads {word}: its name has changed");
        }
    }
}
