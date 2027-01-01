//! What the jumper's options are, as its HUD goes by them (rust/docs/systems/the-jumpers-hud-displays.md): those its list shows (`displays/go/options.rs`), read from what
//! each sets and put back there; kept with the player's settings (`screened.rs`).
use core::cell::Cell;

use ui::settings::{Game, HUD_LIGHTS, OnLand, WorldNames};

use crate::displays::go::options::{AVOIDS, BRINGS, DIMS, LIGHT, MANY, NAMES, NIGHT, ON_LAND, ORBITS, OUTSIDE, SCREENS, SHIP, Set};
use crate::hud::Hud;

/// How bright the HUD is, of 1; whether an option was turned from the list since the screens last looked, which keep it.
pub(crate) struct Options {
    pub light: f32,
    pub turned: Cell<bool>,
}
impl Default for Options {
    fn default() -> Options {
        Options { light: 1.0, turned: Cell::new(false) }
    }
}
const LANDS: [OnLand; 3] = [OnLand::Off, OnLand::Outline, OnLand::All];
const WORLDS: [WorldNames; 3] = [WorldNames::Off, WorldNames::Looked, WorldNames::All];
/// Where one is among what it may be.
fn nth<T: PartialEq>(all: &[T], one: &T) -> u8 {
    all.iter().position(|a| a == one).unwrap_or(0) as u8
}
/// The step of its light the nearest one so bright.
fn lit(light: f32) -> u8 {
    let far = |k: &usize| (HUD_LIGHTS[*k] - light).abs();
    (0..HUD_LIGHTS.len()).min_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or(0) as u8
}

impl Hud {
    /// As it is at first, its displays put away, nowhere picked; kept: the options as they are, its small pictures on the card, its keys' names.
    pub(crate) fn anew(&mut self) {
        let was = std::mem::take(self);
        let mut own = Game::default();
        was.options.turned.set(true);
        was.keep(&mut own);
        self.kept(&own);
        // (One turned a moment ago is in the settings yet.)
        self.options.turned.set(true);
        (self.displays.small, self.displays.keys) = (was.displays.small, was.displays.keys);
    }
    /// Before its list is laid: what was turned in it put to work, and each told it as it is now.
    pub(crate) fn options_told(&mut self) {
        if let Some(one) = self.displays.go.turned.take() {
            self.put(one);
        }
        if core::mem::take(&mut self.displays.go.sifted) {
            self.options.turned.set(true);
        }
        self.displays.go.set = self.set();
    }
    /// Each option as it is now.
    pub(crate) fn set(&self) -> Set {
        let mut set = [0; MANY];
        set[AVOIDS] = u8::from(self.avoids.on());
        set[BRINGS] = u8::from(!self.modes.arriving.bringing.off);
        set[NIGHT] = u8::from(self.onland.night);
        set[DIMS] = u8::from(self.onland.whites);
        set[LIGHT] = lit(self.options.light);
        set[NAMES] = nth(&WORLDS, &self.modes.places.worlds);
        set[ORBITS] = u8::from(self.modes.orbits);
        set[ON_LAND] = nth(&LANDS, &self.onland.much);
        set[OUTSIDE] = u8::from(self.outside.on);
        set[SCREENS] = u8::from(self.displays.tablet.parted);
        set
    }
    /// One of them as the list has it from now on.
    pub(crate) fn put(&mut self, (k, to): (usize, u8)) {
        let (on, n) = (to > 0, usize::from(to));
        match k {
            AVOIDS => *self.avoids.one() = on,
            BRINGS => self.modes.arriving.bringing.off = !on,
            NIGHT => self.onland.night = on,
            DIMS => self.onland.whites = on,
            LIGHT => self.options.light = HUD_LIGHTS[n],
            NAMES => self.modes.places.worlds = WORLDS[n],
            ORBITS => self.modes.orbits = on,
            ON_LAND => self.onland.much = LANDS[n],
            SCREENS => self.displays.tablet.parted = on,
            // (A page, not a choice: `displays/deck.rs`.)
            SHIP => return,
            _ => self.outside.on = on,
        }
        self.options.turned.set(true);
    }
    /// What the player's settings have of them, put to work.
    pub(crate) fn kept(&mut self, g: &Game) {
        self.displays.go.sifts(g.unlisted);
        self.modes.arriving.bringing.off = !g.brings;
        (self.outside.on, self.onland.much, self.avoids.each) = (g.hud_outside, g.on_land, [g.avoids, g.avoids_teltak]);
        (self.options.light, self.modes.places.worlds, self.modes.orbits) = (g.hud_light, g.world_names, g.orbit_lines);
        (self.displays.tablet.parted, self.onland.night, self.onland.whites) = (g.hud_sides, g.night_vision, g.night_dims);
    }
    /// What was turned, by its key or in the list, since this was last asked: put in the player's settings. Whether there was any.
    pub(crate) fn keep(&self, g: &mut Game) -> bool {
        let any = [&self.outside.turned, &self.onland.turned, &self.avoids.turned, &self.options.turned].map(Cell::take).contains(&true);
        if any {
            (g.brings, g.hud_outside) = (!self.modes.arriving.bringing.off, self.outside.on);
            (g.on_land, [g.avoids, g.avoids_teltak]) = (self.onland.much, self.avoids.each);
            (g.hud_light, g.world_names, g.orbit_lines) = (self.options.light, self.modes.places.worlds, self.modes.orbits);
            (g.hud_sides, g.night_vision, g.night_dims) = (self.displays.tablet.parted, self.onland.night, self.onland.whites);
            g.unlisted = self.displays.go.off;
        }
        any
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::displays::go::options::{ALL, next};
    use ui::settings::Settings;

    /// Begun again, it is as at first but for the options, which are as they were, and still to be kept if one was just turned.
    #[test]
    fn begun_again_its_options_stay() {
        let (mut h, mut s) = (Hud::default(), Settings::default());
        h.kept(&s.game);
        (0..MANY).for_each(|k| h.put((k, next(k, h.set()[k]))));
        let set = h.set();
        (h.precise, h.hid) = (true, true);
        h.displays.named(&sim::binds::Binds::default(), &Default::default());
        let keys = h.displays.keys;
        h.anew();
        assert!(h.displays.keys.iter().zip(&keys).all(|(a, b)| a.as_str() == b.as_str() && !a.as_str().is_empty()));
        assert!(h.set() == set && !h.precise && !h.hid);
        assert!(h.keep(&mut s.game));
        let mut again = Hud::default();
        again.kept(&s.game);
        assert_eq!(again.set(), set);
    }

    /// Whether it keeps off the ground is each ship's own: on at first for the jumper, off for the Tel'tak; one turned leaves the other, and both are kept.
    #[test]
    fn each_ship_has_its_own_ground_avoidance() {
        let (mut h, mut s) = (Hud::default(), Settings::default());
        assert_eq!(h.avoids.each, [s.game.avoids, s.game.avoids_teltak], "the ships' own numbers and the settings at first");
        assert_eq!(h.avoids.each, [true, false]);
        h.avoids.of = sim::craft::Craft::Teltak;
        assert!(!h.avoids.on() && !h.avoids.loose());
        h.put((AVOIDS, 1));
        assert!(h.keep(&mut s.game) && s.game.avoids && s.game.avoids_teltak);
        h.put((AVOIDS, 0));
        h.avoids.of = sim::craft::Craft::Jumper;
        h.put((AVOIDS, 0));
        assert!(h.avoids.loose() && h.keep(&mut s.game) && !s.game.avoids && !s.game.avoids_teltak);
    }

    /// A type unticked on the list's filter is kept in the player's file, and put back at the next start and as all begins again.
    #[test]
    fn what_is_left_out_of_the_list_is_kept() {
        let (mut h, mut s) = (Hud::default(), Settings::default());
        h.kept(&s.game);
        (h.displays.go.off, h.displays.go.sifted) = (1 << 15, true);
        h.options_told();
        assert!(h.keep(&mut s.game) && !h.keep(&mut s.game));
        let mut again = Hud::default();
        again.kept(&Settings::read(&s.written()).game);
        assert_eq!(again.displays.go.off, 1 << 15);
        again.anew();
        assert_eq!(again.displays.go.off, 1 << 15);
    }

    /// Each option turned through all it may be in the list is so in the game, and is kept in the player's file, which puts it back at the next start.
    #[test]
    fn each_option_is_put_to_work_and_kept() {
        let mut h = Hud::default();
        let mut s = Settings::default();
        h.kept(&s.game);
        assert!(!h.keep(&mut s.game), "nothing turned");
        // (The first opens the ship's own screen: nothing of it is kept here.)
        for k in (0..MANY).filter(|k| *k != SHIP) {
            for _ in ALL[k].of {
                let to = next(k, h.set()[k]);
                h.put((k, to));
                assert_eq!(h.set()[k], to, "{}", ALL[k].name);
                assert!(h.keep(&mut s.game));
                let mut again = Hud::default();
                again.kept(&Settings::read(&s.written()).game);
                assert_eq!(again.set(), h.set(), "{}", ALL[k].name);
            }
        }
        assert_eq!(s.game, Game::default(), "all the way round");
    }
}
