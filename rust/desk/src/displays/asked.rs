//! What the window and the controls ask of the jumper's displays (rust/docs/systems/the-jumpers-hud-displays.md): their keys, their cursor, their hints, where one's own marks are
//! kept; what a test looks at.
use base::jobs::Pool;
use draw::scene::Scene;

use super::Free;
use crate::card::Card;
use crate::controls::Act;

impl crate::flown::Flown {
    /// The HUD this frame: what its displays are drawn by made ready, then all of it laid (`hud.rs`).
    pub(crate) fn hud_beat(&mut self, card: &Card, pool: &Pool, scene: &mut Scene) -> Result<(), String> {
        self.marks_beat();
        self.displays_beat(card, pool, scene);
        if self.hud.lit || self.seated {
            let (places, system) = (&mut self.hud.modes.places, &self.over.light.sky.system);
            (places.since, places.me) = (self.when.since, system.me);
            places.of(self.over.place(), (!self.whole).then_some(pool), &system.map);
            places.caves_met(&self.caved, self.at.up);
        }
        self.hud_laid(card, scene)?;
        self.onland_laid(card, scene)?;
        self.outline_laid(card, scene)?;
        self.sped_laid(card, scene)
    }
    /// While it is up: its small pictures' meshes on the card; the land read for them since the last frame laid there, more asked for.
    fn displays_beat(&mut self, card: &Card, pool: &Pool, scene: &mut Scene) {
        let craft = self.craft();
        let d = &mut self.hud.displays;
        d.ready = self.hud.lit && d.small.ready(craft, Some(pool), &card.device, scene);
        if !self.hud.lit {
            return;
        }
        if !d.ready {
            return d.lost();
        }
        let place = &self.over.under.place;
        d.heights.beat(pool, place, &card.queue, scene);
        d.under.ahead.beat(pool, place, &card.queue, scene);
        d.land.beat(pool, place);
    }
    /// What the displays' keys do, asked outright (their bindings' act, `controls::Act`): a frame later it is done.
    pub fn hud_act(&mut self, act: Act) {
        self.controls.displays.act(act);
    }
    /// What the controls are told: the HUD up; a display out, which takes its keys; its ring out.
    pub fn hud_takes(&self) -> [bool; 3] {
        let [keys, ring] = self.hud.displays.takes();
        // (Its power held off, their key is heard: it brings that back.)
        [self.hud.up || self.powered_off(), self.hud.up && keys, self.hud.up && ring]
    }
    /// Whether the display that has the keys has tabs: which places are listed.
    pub fn hud_tabs(&self) -> bool {
        let called = &self.hud.displays.called;
        self.hud.up && called.takes_keys() && !called.ringing() && called.hand == super::Icon::Go && !self.hud.displays.on_deck()
    }
    /// Whether what is under the jumper is out, whichever has the keys.
    pub fn hud_under(&self) -> bool {
        self.hud.up && self.pilots() && self.hud.displays.called.is_out(super::Icon::Under)
    }
    /// Whether it is seen from nearer or farther, and has no rows: what is under the jumper.
    pub fn hud_zooms(&self) -> bool {
        let called = &self.hud.displays.called;
        self.hud.up && called.takes_keys() && !called.ringing() && called.hand == super::Icon::Under
    }
    /// For its hints, the HUD up: what the displays' keys do now; what the cursor would be freed for.
    pub fn hud_keys(&self) -> Option<(super::Hints, Free)> {
        self.hud.up.then(|| (self.hud.displays.hints(), self.hud.displays.free()))
    }
    /// Whether the cursor is out: the use key held at the controls, a display out, or flying, to point at the land.
    pub fn hud_cursor(&self) -> bool {
        self.hud.up && self.hud.displays.free() != Free::No && self.controls.using()
    }
    /// Where the cursor is (window px; none: not out).
    pub fn hud_pointer(&mut self, at: Option<[f64; 2]>) {
        self.hud.displays.point(at);
    }
    /// It clicked: whether the click was the displays'.
    pub fn hud_click(&mut self) -> bool {
        let out = self.hud_cursor();
        if out {
            self.hud.displays.click();
        }
        out
    }
    /// The wheel turned (up, +) at the controls: whether it was the displays'.
    pub fn hud_wheel(&mut self, by: f64) -> bool {
        let takes = self.hud.up && self.hud.displays.any();
        if takes {
            self.hud.displays.wheel(by);
        }
        takes
    }
    /// Where one's own marks, the ships and what crossed the ground are kept from one run to the next, where the game is played: a driven copy's own in its folder; nowhere on a visit.
    pub fn hud_keeps(&mut self, told: &crate::told::Told, root: &std::path::Path, pool: &Pool) {
        if crate::screened::plays(told) && !told.visit {
            let at = &told.drive.as_ref().map_or_else(|| crate::away::save(root), Into::into);
            self.placed.keeps(at, Some(pool));
            self.tracks.keeps(at);
            self.fleet.keeps(at);
        }
    }
    /// The displays so long later, s: for a test, which waits for nothing.
    pub fn hud_hurry(&mut self, s: f64) {
        self.hud.displays.hurry += s;
    }
    /// How many rows its list of where to go has, and the name of the one in hand; whether its picture in small is there.
    pub fn hud_list(&self) -> (usize, Option<&str>, bool) {
        self.hud.displays.go.told()
    }
    /// The ship's own screen: how far open it is, whether its map is drawn, which row is in hand.
    pub fn hud_deck(&self) -> (f64, bool, super::deck::Row) {
        let d = &self.hud.displays.deck;
        (d.out(), d.drawn, d.row())
    }
    /// How far each display is out (where to go, the jumper, what is under it), 0 to 1.
    pub fn hud_out(&self) -> [f64; 3] {
        self.hud.displays.called.out.map(|o| o.v)
    }
}
