//! The key hints at the bottom right (rust/docs/systems/window-and-devices.md): what they are made for, and what they say, each key as the player has it.
use sim::binds::{DISPLAY_BACK, DISPLAY_DO, DISPLAY_DOWN, DISPLAY_LEFT, DISPLAY_RIGHT, DISPLAY_UP, DISPLAYS, ENGINE, HUD_OUTSIDE, LEAVE, LOOK, ON_LAND, ORBIT, Press, RAMP};
use ui::help::Verb;
use ui::settings::OnLand;

use crate::displays::ship::engine_does;
use crate::displays::{Free, HINTS, Hints, With};
use crate::flown::Flown;

/// What they are made for: seated; at the controls; its engine on; what the keys of the HUD's displays do now, and what the cursor would be freed for; on foot, what the use key would do to what one looks at.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hinted {
    seated: bool,
    pilots: bool,
    engine: bool,
    hud: Option<(Hints, Free)>,
    /// Seen from outside: whether its HUD is shown there.
    outside: Option<bool>,
    /// Its marks on the land, where there are any to lay: how much of them the player has.
    land: Option<OnLand>,
    uses: Option<&'static str>,
    /// Its ramp waits to be asked for again.
    waits: bool,
    /// A controller was the last thing touched: its buttons are named, not the keys.
    pad: bool,
    /// Free view turned on by its button.
    cam: bool,
}
impl Hinted {
    pub fn of(f: &Flown) -> Hinted {
        Hinted {
            seated: f.seated,
            pilots: f.pilots(),
            engine: f.ship.as_ref().is_some_and(|s| s.flying.ship.on),
            hud: f.hud_keys(),
            outside: f.chased.is_some().then_some(f.hud.outside.on),
            land: f.hud.onland.told(),
            uses: f.use_says(),
            waits: f.ramp_waits(),
            pad: f.controls.by_pad,
            cam: f.controls.cam,
        }
    }
    /// On foot, the use key where it does something to what one looks at; seated, leaving; at the controls alone, where they do something, the engine and the view (ticket 95); there
    /// with the HUD up, what its displays' keys do and what the use key held frees the cursor for; a display out, those alone.
    pub fn said(self, c: &ui::controls::Controls) -> Vec<(Verb, String, &'static str)> {
        let Hinted { seated, pilots, engine, hud, outside, land, uses, waits, pad, cam } = self;
        // (A key before a controller's button, or its X would be taken for the key X; on a controller the button first, the key where it has none.)
        let first = |p: &Press| if pad { matches!(p, Press::Button(None, _)) } else { matches!(p, Press::Key(_)) };
        let key = |p: &[Press]| p.iter().find(|p| first(p)).or(p.first()).map(name);
        let b = &c.binds.buttons;
        let own = |k: usize| Some(if pad { ["Y", "View"][k].to_string() } else { ui::controls::key_name(&c.own[k]) });
        if seated {
            // (The displays' keys as they are bound: two ways' keys said together, "↑↓", or "R / F".)
            let joined = |ways: &[usize]| {
                let all: Option<Vec<String>> = ways.iter().map(|w| key(&b[*w])).collect();
                let cross = |k: &Vec<String>| k.iter().map(|k| CROSS.iter().find(|w| w.0 == k).map(|w| w.1)).collect::<Option<String>>();
                all.map(|k| cross(&k).map(|c| format!("D-pad {c}")).unwrap_or_else(|| k.join(if k.iter().all(|k| ARROWS.iter().any(|w| w.1 == k)) { "" } else { " / " })))
            };
            // (Their lines are laid from the corner up: the last of them first.)
            let shows = hud.map_or([None; HINTS], |h| h.0).into_iter().rev().flatten().map(|(with, does)| {
                let (verb, k) = match with {
                    With::Along => (Verb::Press, joined(&[DISPLAY_UP, DISPLAY_DOWN])),
                    With::Aside => (Verb::Press, joined(&[DISPLAY_LEFT, DISPLAY_RIGHT])),
                    With::Do => (Verb::Press, key(&b[DISPLAY_DO])),
                    With::DoHeld => (Verb::Hold, key(&b[DISPLAY_DO])),
                    // (On a controller, the button that goes back.)
                    With::Key if pad && does == "Put away" => (Verb::Press, key(&b[DISPLAY_BACK])),
                    With::Key => (Verb::Press, key(&b[DISPLAYS])),
                    With::Held => (Verb::Hold, key(&b[DISPLAYS])),
                    With::LetGo => (Verb::LetGo, key(&b[DISPLAYS])),
                    With::Push if pad => (Verb::Push, Some("Left stick".to_string())),
                    // (The mouse pushes it whatever its keys.)
                    With::Push => (Verb::Push, Some(joined(&[DISPLAY_LEFT, DISPLAY_RIGHT, DISPLAY_DOWN]).unwrap_or_else(|| "Mouse".to_string()))),
                };
                (verb, k, does)
            });
            // (The cursor is the mouse's: none on a controller.)
            let cursor = hud.filter(|_| !pad).and_then(|h| h.1.does()).map(|does| (Verb::Hold, own(0), does));
            // (A display out, or their ring, its own hints alone.)
            let out = hud.is_some_and(|h| h.1 == Free::Shown || h.0.iter().flatten().any(|(with, _)| matches!(with, With::Push)));
            let flies = [(Verb::Press, key(&b[ENGINE]), engine_does(engine)), (Verb::Press, own(1), "Change the view")];
            let from_outside = outside.map(|on| (Verb::Press, key(&b[HUD_OUTSIDE]), if on { "HUD off" } else { "HUD on" }));
            let marks = land.map(|m| {
                let does = match m {
                    OnLand::All => "Landing marks alone",
                    OnLand::Outline => "No marks on the land",
                    OnLand::Off => "Marks on the land",
                };
                (Verb::Press, key(&b[ON_LAND]), does)
            });
            // (A controller's button for it, a click on, a click off, from the seat too; a key, held.)
            let free = &b[if outside.is_some() { ORBIT } else { LOOK }];
            let clicks = pad && free.iter().any(|p| matches!(p, Press::Button(None, _)));
            let round = if clicks {
                Some((Verb::Press, key(free), if cam { "Back to flying" } else { "Look round" }))
            } else {
                outside.map(|_| (Verb::Hold, key(free), "Look round the jumper"))
            };
            let sure = waits.then(|| (Verb::Press, key(&b[RAMP]), crate::boarding::SURE_SAYS));
            [(Verb::Hold, key(&b[LEAVE]), "Leave the seat")]
                .into_iter()
                .chain(flies.into_iter().chain(marks).chain(round).chain(from_outside).chain(sure).filter(|_| pilots))
                .filter(|_| !out)
                .chain(shows)
                .chain(cursor)
                .filter_map(|(v, k, d)| Some((v, k?, d)))
                .collect()
        } else {
            uses.and_then(|does| Some((Verb::Press, own(0)?, does))).into_iter().collect()
        }
    }
}

/// The arrows' own signs, as the keys have them.
const ARROWS: [(&str, &str); 4] = [("ArrowUp", "↑"), ("ArrowDown", "↓"), ("ArrowLeft", "←"), ("ArrowRight", "→")];
/// A controller's cross, two of its ways said together.
const CROSS: [(&str, &str); 4] = [("D-pad up", "↑"), ("D-pad down", "↓"), ("D-pad left", "←"), ("D-pad right", "→")];
fn name(p: &Press) -> String {
    let arrow = |k: &sim::binds::Key| ARROWS.iter().find(|w| w.0 == k.code()).map(|w| w.1.to_string());
    match p {
        Press::Key(k) => arrow(k).unwrap_or_else(|| ui::controls::key_name(k)),
        p => ui::controls::bound_name(&ui::controls::Bound::Press(p.clone())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::displays::Displays;

    fn of(d: &Displays) -> Hinted {
        Hinted { seated: true, pilots: true, engine: false, hud: Some((d.hints(), d.free())), outside: None, land: None, uses: None, waits: false, pad: false, cam: false }
    }
    /// On a controller its own buttons are named: what accepts is A, and what pushes the ring its left stick; none for the cursor, the mouse's.
    #[test]
    fn on_a_controller_its_buttons_are_named() {
        let c = ui::controls::Controls::default();
        let mut d = Displays::default();
        d.called.call(crate::displays::hand::Icon::Ship);
        let said = Hinted { pad: true, ..of(&d) }.said(&c);
        let keys: Vec<&str> = said.iter().map(|h| h.1.as_str()).collect();
        assert_eq!(keys, ["B", "A", "D-pad ←→", "D-pad ↑↓"], "{said:?}");
        let said = Hinted { pad: true, uses: Some("Sit down"), ..Hinted::default() }.said(&c);
        assert_eq!(said, [(Verb::Press, "Y".to_string(), "Sit down")]);
        for (outside, cam, does) in [(None, false, "Look round"), (Some(true), false, "Look round"), (Some(true), true, "Back to flying")] {
            let said = Hinted { pad: true, outside, cam, ..of(&Displays::default()) }.said(&c);
            assert!(said.iter().any(|h| h.1 == "Right stick in" && h.2 == does), "{said:?}");
        }
        let mut d = Displays::default();
        d.called.key(true);
        (0..20).for_each(|_| d.called.step(1.0 / 60.0));
        let said = Hinted { pad: true, ..of(&d) }.said(&c);
        assert!(said.iter().any(|h| h.0 == Verb::Push && h.1 == "Left stick") && said.iter().any(|h| h.0 == Verb::LetGo && h.1 == "X"), "{said:?}");
    }
    /// The hints name the keys as they are bound, changed ones too; one with no key is not told; a display out, its own are told alone.
    #[test]
    fn the_hints_name_the_keys_as_they_are_bound() {
        let mut c = ui::controls::Controls::default();
        let mut d = Displays::default();
        let said = of(&d).said(&c);
        assert!(said.iter().any(|(v, k, does)| (*v, k.as_str(), *does) == (Verb::Press, "H", "Where to go")), "{said:?}");
        assert!(said.iter().any(|(v, k, does)| (*v, k.as_str(), *does) == (Verb::Hold, "H", "The displays")), "{said:?}");
        d.called.call(crate::displays::hand::Icon::Ship);
        let said = of(&d).said(&c);
        assert!(said.iter().all(|h| h.2 != "Leave the seat") && said.len() <= HINTS + 1, "{said:?}");
        // (From the corner up: put away, what is in hand done, the two pairs of ways.)
        let keys: Vec<&str> = said.iter().map(|h| h.1.as_str()).collect();
        assert_eq!(keys[..4], ["H", "Enter", "←→", "↑↓"], "{said:?}");
        c.binds.buttons[DISPLAY_DO] = vec![Press::Key(sim::binds::Key::of("KeyG"))];
        c.binds.buttons[DISPLAY_LEFT] = Vec::new();
        let said = of(&d).said(&c);
        assert!(said.iter().any(|h| h.1 == "G" && h.2 == "Engine on") && said.iter().all(|h| h.2 != "Turn it about"), "{said:?}");
        c.binds.buttons[DISPLAY_UP] = vec![Press::Key(sim::binds::Key::of("KeyR"))];
        assert!(of(&d).said(&c).iter().any(|h| h.1 == "R / ↓"));
        // (Moved from H to J, the key is told, not the controller's button that is now the first of them.)
        c.binds.buttons[DISPLAYS] = vec![Press::Button(None, 2), Press::Key(sim::binds::Key::of("KeyJ"))];
        assert!(of(&d).said(&c).iter().any(|h| h.1 == "J" && h.2 == "Put away"));
        // (The ring's: what pushes it, as bound; the mouse always does.)
        let mut d = Displays::default();
        d.called.key(true);
        (0..20).for_each(|_| d.called.step(1.0 / 60.0));
        let pushes = |c: &ui::controls::Controls| of(&d).said(c).into_iter().find(|h| h.0 == Verb::Push).map(|h| h.1);
        assert_eq!(pushes(&c).as_deref(), Some("Mouse"));
        assert_eq!(pushes(&ui::controls::Controls::default()).as_deref(), Some("←→↓"));
        c.binds.buttons[DISPLAY_LEFT] = vec![Press::Key(sim::binds::Key::of("KeyJ"))];
        assert_eq!(pushes(&c).as_deref(), Some("J / → / ↓"));
    }
}
