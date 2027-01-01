//! The key hints at the bottom right (rust/docs/systems/window-and-devices.md): what they are made for, and what they say, each key as the player has it.
//! Few, and of the moment (the owner, 2026-12-25: "declutter the hints at the bottom right and make them more contextual"): what the moment calls for stays;
//! what works at any time is told for a few seconds as one comes to where it does, then goes.
use sim::binds::{
    AVOIDS, DISPLAY_BACK, DISPLAY_DO, DISPLAY_DOWN, DISPLAY_LEFT, DISPLAY_RIGHT, DISPLAY_UP, DISPLAYS, ENGINE, GEAR, HUD_OUTSIDE, LEAVE, LOOK, MODE, ORBIT, PRECISION, Press, RAMP,
    TAB_LEFT, TAB_RIGHT, ZOOM_IN, ZOOM_OUT,
};
use ui::help::Verb;

use crate::displays::hand::Icon;
use crate::displays::ship::engine_does;
use crate::displays::{Free, Hints, With};
use crate::flown::Flown;

/// What they are made for: seated; at the controls; its engine on; what the keys of the HUD's displays do now, and what the cursor would be freed for; on foot, what the use key would do to what one looks at.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hinted {
    seated: bool,
    pilots: bool,
    engine: bool,
    /// Off the ground; in flight mode.
    air: bool,
    flies: bool,
    /// Its landing gear, where it has one that goes in: whether it is out.
    gear: Option<bool>,
    /// In space: out of flight mode it goes to orbit mode.
    space: bool,
    /// Its throttle gentler there.
    fine: bool,
    /// Nothing keeps it off the ground, as the player has it.
    free: bool,
    hud: Option<(Hints, Free)>,
    /// The display that is out and has the keys.
    hand: Option<Icon>,
    /// Seen from outside: whether its HUD is shown there.
    outside: Option<bool>,
    uses: Option<&'static str>,
    /// For that its key is held, not pressed.
    held: bool,
    /// Its hatch waits to be asked for again: what it says.
    waits: Option<&'static str>,
    /// A controller was the last thing touched: its buttons are named, not the keys.
    pad: bool,
    /// Free view turned on by its button.
    cam: bool,
    /// Its ship's power is held off: nothing of its HUD is lit.
    dark: bool,
    /// Flying freely: by which camera.
    camera: Option<&'static str>,
    /// One has just come to where one is (`Fresh`).
    new: bool,
}
/// What works at any time is told for so long, s.
const NEW: f64 = 8.0;
/// So many at once at the most: at the controls; with a display out.
const MOST: [usize; 2] = [3, 4];
/// Where one is, as the hints have it, and since when, s: sat down, lifted off or set down, its mode changed, seen from outside or not, another display out,
/// another camera.
#[derive(Default)]
pub struct Fresh {
    of: Option<([bool; 5], Option<Icon>, Option<&'static str>)>,
    since: f64,
}
impl Fresh {
    pub fn told(&mut self, h: Hinted, now: f64) -> Hinted {
        let of = Some(([h.pilots, h.air, h.flies, h.free, h.outside.is_some()], h.hand, h.camera));
        if self.of != of {
            (self.of, self.since) = (of, now);
        }
        Hinted { new: now - self.since < NEW, ..h }
    }
}
impl Hinted {
    pub fn of(f: &Flown) -> Hinted {
        let ship = f.ship.as_ref().map(|s| &s.flying.ship);
        let (called, to) = (&f.hud.displays.called, f.to_use());
        Hinted {
            seated: f.seated,
            pilots: f.pilots(),
            engine: ship.is_some_and(|s| s.on),
            air: ship.is_some_and(|s| !s.touching),
            flies: ship.is_some_and(|s| s.flies),
            gear: f.boarding.as_ref().and_then(|b| b.gear_goes()).map(|g| g[1] > 0.5),
            space: f.ship.as_ref().is_some_and(|s| s.mode().out()),
            fine: f.hud.precise,
            free: f.hud.avoids.loose(),
            hand: (f.hud.up && called.any()).then_some(called.hand),
            hud: f.hud_keys(),
            outside: f.chased.is_some().then_some(f.hud.outside.on),
            uses: to.and_then(|e| e.says),
            held: to.is_some_and(|e| e.held),
            waits: f.boarding.as_ref().filter(|b| b.waiting() == Some(0)).map(|b| b.confirms()[3]),
            pad: f.controls.by_pad,
            cam: f.controls.cam || f.controls.look.on,
            dark: f.powered_off() && !f.hud.up,
            camera: f.camera(),
            new: true,
        }
    }
    /// On foot, the use key where it does something to what one looks at. Seated, leaving, while it stands. At the controls, the engine while it stands, or off
    /// in the air; its ramp asking again, that alone; what is wrong, the key that tells of it; as one comes there, its mode, the displays, the view. A display out,
    /// what does the thing in hand and puts it away; as it comes, its other keys too.
    pub fn said(self, c: &ui::controls::Controls, caps: &ui::controls::Caps) -> Vec<(Verb, String, &'static str)> {
        let Hinted { seated, pilots, engine, air, flies, gear, space, fine, free: loose, hud, outside, uses, waits, pad, cam, dark, new, camera, .. } = self;
        // (A key before a controller's button, or its X would be taken for the key X; on a controller the button first, the key where it has none.)
        let first = |p: &Press| if pad { matches!(p, Press::Button(None, _) | Press::Axis(None, ..)) } else { matches!(p, Press::Key(_)) };
        let key = |p: &[Press]| p.iter().find(|p| first(p)).or(p.first()).map(|p| name(p, caps));
        let b = &c.binds.buttons;
        let own = |k: usize| Some(if pad { ["Y", "View"][k].to_string() } else { ui::controls::key_name(&c.own[k], caps) });
        if seated {
            // (The displays' keys as they are bound: two ways' keys said together, "↑↓", or "R / F".)
            let joined = |ways: &[usize]| {
                let all: Option<Vec<String>> = ways.iter().map(|w| key(&b[*w])).collect();
                let cross = |k: &Vec<String>| k.iter().map(|k| CROSS.iter().find(|w| w.0 == k).map(|w| w.1)).collect::<Option<String>>();
                all.map(|k| cross(&k).map(|c| format!("D-pad {c}")).unwrap_or_else(|| k.join(if k.iter().all(|k| ARROWS.iter().any(|w| w.1 == k)) { "" } else { " / " })))
            };
            // (Their lines are laid from the corner up: the last of them first.)
            let shown = |(with, does): (With, &'static str)| {
                let (verb, k) = match with {
                    With::Along => (Verb::Press, joined(&[DISPLAY_UP, DISPLAY_DOWN])),
                    With::Aside => (Verb::Press, joined(&[DISPLAY_LEFT, DISPLAY_RIGHT])),
                    With::Details => (Verb::Press, key(&b[DISPLAY_RIGHT])),
                    With::Tabs => (Verb::Press, joined(&[TAB_LEFT, TAB_RIGHT])),
                    With::Zoom => (Verb::Press, joined(&[ZOOM_IN, ZOOM_OUT])),
                    With::Do => (Verb::Press, key(&b[DISPLAY_DO])),
                    With::DoHeld => (Verb::Hold, key(&b[DISPLAY_DO])),
                    // (On a controller, the button that goes back.)
                    With::Key if pad && does == "Put away" => (Verb::Press, key(&b[DISPLAY_BACK])),
                    With::Back => (Verb::Press, key(&b[DISPLAY_BACK])),
                    With::Key => (Verb::Press, key(&b[DISPLAYS])),
                    With::Held => (Verb::Hold, key(&b[DISPLAYS])),
                    With::LetGo => (Verb::LetGo, key(&b[DISPLAYS])),
                    With::Push if pad => (Verb::Push, Some("Left stick".to_string())),
                    // (The mouse pushes it whatever its keys.)
                    With::Push => (Verb::Push, Some(joined(&[DISPLAY_LEFT, DISPLAY_RIGHT, DISPLAY_DOWN]).unwrap_or_else(|| "Mouse".to_string()))),
                };
                // (A stick brings one out at once.)
                (verb, k, if pad && with == With::Push { "Bring one out" } else { does })
            };
            let all: Vec<_> = hud.into_iter().flat_map(|h| h.0).flatten().collect();
            // (The cursor is the mouse's: none on a controller.)
            let cursor = hud.filter(|_| !pad).and_then(|h| h.1.does()).map(|does| (Verb::Hold, own(0), does));
            // (A display out, or their ring, its own hints alone.)
            let out = hud.is_some_and(|h| h.1 == Free::Shown) || all.iter().any(|(with, _)| matches!(with, With::Push));
            if out {
                // (Its ways told as it comes: with the mouse they are clicked, with a controller pushed.)
                let ways = |w: &With| matches!(w, With::Along | With::Aside | With::Details | With::Tabs | With::Zoom | With::DoHeld);
                let stays = all.iter().rev().filter(|(w, _)| !ways(w));
                // (Where there are pages, the keys that turn them are told before the cursor, which is told where there is room.)
                let (last, first) = if all.iter().any(|(w, _)| matches!(w, With::Tabs)) { (cursor, None) } else { (None, cursor) };
                let ways = all.iter().filter(|(w, _)| new && ways(w)).map(|h| shown(*h));
                let told = stays.map(|h| shown(*h)).chain(first.filter(|_| new)).chain(ways).chain(last.filter(|_| new));
                return told.filter_map(|(v, k, d)| Some((v, k?, d))).take(MOST[1]).collect();
            }
            if let Some(says) = waits.filter(|_| pilots) {
                return key(&b[RAMP]).map(|k| (Verb::Press, k, says)).into_iter().collect();
            }
            // (A controller's button for it, a click on, a click off, from the seat too; a key, held, or tapped on: then how to go back.)
            let free = &b[if outside.is_some() { ORBIT } else { LOOK }];
            let clicks = cam || pad && free.iter().any(|p| matches!(p, Press::Button(None, _)));
            let round =
                if clicks { Some((Verb::Press, key(free), if cam { "Back to flying" } else { "Look round" })) } else { outside.map(|_| (Verb::Hold, key(free), "Look round")) };
            // (Something is wrong: their key tells of it, and is not held for the ring then.)
            let held = all.iter().find(|(w, _)| matches!(w, With::Held));
            let wrong = all.iter().find(|(w, _)| held.is_none() && matches!(w, With::Key));
            let stays = [
                (pilots && dark).then(|| (Verb::Press, key(&b[DISPLAYS]), "Power on")),
                (!air || !pilots).then(|| (Verb::Hold, key(&b[LEAVE]), "Leave the seat")),
                (pilots && !(air && engine)).then(|| (Verb::Press, key(&b[ENGINE]), engine_does(engine))),
                wrong.filter(|_| pilots).map(|h| shown(*h)),
                round.clone().filter(|_| pilots && cam),
                (loose && flies && engine && pilots && new).then(|| (Verb::Press, key(&b[AVOIDS]), "Keep off the ground")),
            ];
            let mode = (air && engine).then(|| {
                (
                    Verb::Press,
                    key(&b[MODE]),
                    match (flies, space) {
                        (true, true) => "Orbit",
                        (true, false) => "Hover",
                        _ => "Flight mode",
                    },
                )
            });
            let view = Some((Verb::Press, own(1), "Change the view"));
            let gear = gear.filter(|_| air).map(|out| (Verb::Press, key(&b[GEAR]), if out { "Landing gear in" } else { "Landing gear out" }));
            let comes = match outside {
                Some(on) => [round.filter(|_| !cam), Some((Verb::Press, key(&b[HUD_OUTSIDE]), if on { "HUD off" } else { "HUD on" })), view, None],
                None if flies && space => [mode, Some((Verb::Press, key(&b[PRECISION]), if fine { "Precision off" } else { "Precision" })), held.map(|h| shown(*h)), view],
                None if flies => [view, mode, held.map(|h| shown(*h)), None],
                // (Where its landing gear goes in, its key in place of the cursor's, that the displays tell too.)
                None => [mode, held.map(|h| shown(*h)), gear.or(cursor), view],
            };
            let comes = comes.into_iter().filter(|_| pilots && new);
            stays.into_iter().chain(comes).flatten().filter_map(|(v, k, d)| Some((v, k?, d))).take(MOST[0]).collect()
        } else {
            let next = camera.filter(|_| new).map(|c| (Verb::Press, ui::controls::key_name(&sim::binds::Key::of("KeyC"), caps), after(c)));
            uses.and_then(|does| Some((if self.held { Verb::Hold } else { Verb::Press }, own(0)?, does))).into_iter().chain(next).collect()
        }
    }
}

/// The free camera its key brings after this one.
fn after(camera: &str) -> &'static str {
    match camera {
        "Fly" => "Reference camera",
        "Reference" => "Orbit camera",
        _ => "Fly camera",
    }
}

/// The arrows' own signs, as the keys have them.
const ARROWS: [(&str, &str); 4] = [("ArrowUp", "↑"), ("ArrowDown", "↓"), ("ArrowLeft", "←"), ("ArrowRight", "→")];
/// A controller's cross, two of its ways said together.
const CROSS: [(&str, &str); 4] = [("D-pad up", "↑"), ("D-pad down", "↓"), ("D-pad left", "←"), ("D-pad right", "→")];
fn name(p: &Press, caps: &ui::controls::Caps) -> String {
    let arrow = |k: &sim::binds::Key| ARROWS.iter().find(|w| w.0 == k.code()).map(|w| w.1.to_string());
    match p {
        Press::Key(k) => arrow(k).unwrap_or_else(|| ui::controls::key_name(k, caps)),
        p => ui::controls::bound_name(&ui::controls::Bound::Press(p.clone()), caps),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::displays::Displays;

    fn of(d: &Displays) -> Hinted {
        let hand = d.called.any().then_some(d.called.hand);
        Hinted { seated: true, pilots: true, hud: Some((d.hints(), d.free())), hand, new: true, ..Hinted::default() }
    }
    /// On a controller its own buttons are named: what accepts is A, and what pushes the ring its left stick; none for the cursor, the mouse's.
    #[test]
    fn on_a_controller_its_buttons_are_named() {
        let c = ui::controls::Controls::default();
        let mut d = Displays::default();
        d.called.call(crate::displays::hand::Icon::Ship);
        let said = Hinted { pad: true, ..of(&d) }.said(&c, &Default::default());
        let keys: Vec<&str> = said.iter().map(|h| h.1.as_str()).collect();
        assert_eq!(keys, ["B", "A", "D-pad ↑↓", "LB / RB"], "{said:?}");
        let mut d = Displays::default();
        d.called.call(Icon::Go);
        let said = Hinted { pad: true, ..of(&d) }.said(&c, &Default::default());
        assert!(said.iter().any(|h| h.1 == "LB / RB" && h.2 == "Its filter"), "{said:?}");
        // (With the keyboard too the list tells of its details and its pages, before the cursor.)
        let keyed = of(&d).said(&c, &Default::default());
        let at = |does: &str| keyed.iter().position(|h| h.2 == does);
        assert!(at("Its details").zip(at("Its filter")).is_some_and(|(a, b)| at("The cursor").is_none_or(|c| c > a.max(b))), "{keyed:?}");
        let said = Hinted { pad: true, uses: Some("Sit down"), ..Hinted::default() }.said(&c, &Default::default());
        assert_eq!(said, [(Verb::Press, "Y".to_string(), "Sit down")]);
        // (What its key is held for is said so.)
        let said = Hinted { uses: Some("Free the mouse"), held: true, ..Hinted::default() }.said(&c, &Default::default());
        assert_eq!(said, [(Verb::Hold, "F".to_string(), "Free the mouse")]);
        for (outside, cam, does) in [(None, true, "Back to flying"), (Some(true), false, "Look round"), (Some(true), true, "Back to flying")] {
            let said = Hinted { pad: true, outside, cam, ..of(&Displays::default()) }.said(&c, &Default::default());
            assert!(said.iter().any(|h| h.1 == "Right stick in" && h.2 == does), "{said:?}");
        }
        let mut d = Displays::default();
        d.called.key(true);
        (0..20).for_each(|_| d.called.step(1.0 / 60.0));
        let said = Hinted { pad: true, ..of(&d) }.said(&c, &Default::default());
        assert!(said.iter().any(|h| h.0 == Verb::Push && h.1 == "Left stick") && said.iter().any(|h| h.0 == Verb::LetGo && h.1 == "X"), "{said:?}");
    }
    /// Few, and of the moment: standing, the seat left and the engine; flying on, none; its ramp asking again, that alone; what one comes to is told, then goes.
    #[test]
    fn the_hints_are_few_and_of_the_moment() {
        let c = ui::controls::Controls::default();
        let says = |h: Hinted| h.said(&c, &Default::default()).into_iter().map(|h| h.2).collect::<Vec<_>>();
        let (d, mut fresh) = (Displays::default(), Fresh::default());
        let sat = Hinted { engine: true, ..of(&d) };
        assert_eq!(says(fresh.told(sat, 100.0)), ["Leave the seat", "Engine off", "The displays"]);
        assert_eq!(says(fresh.told(sat, 120.0)), ["Leave the seat", "Engine off"]);
        let up = Hinted { air: true, ..sat };
        assert_eq!(says(fresh.told(up, 121.0))[..2], ["Flight mode", "The displays"], "lifted off");
        assert_eq!(says(fresh.told(up, 140.0)), Vec::<&str>::new());
        assert_eq!(says(fresh.told(Hinted { flies: true, ..up }, 141.0)), ["Change the view", "Hover", "The displays"]);
        assert_eq!(says(Hinted { flies: true, space: true, ..up }), ["Orbit", "Precision", "The displays"], "in space");
        let free = says(fresh.told(Hinted { flies: true, free: true, ..up }, 300.0));
        assert_eq!(free[0], "Keep off the ground", "just let go of the ground");
        assert!(!says(fresh.told(Hinted { flies: true, free: true, ..up }, 320.0)).contains(&"Keep off the ground"));
        assert_eq!(says(Hinted { waits: Some("Confirm: lower the ramp"), ..up }), ["Confirm: lower the ramp"]);
        assert_eq!(says(Hinted { engine: false, new: false, ..up }), ["Engine on"]);
        assert_eq!(says(Hinted { pilots: false, air: true, ..sat }), ["Leave the seat"], "in the other seats");
        let mut d = Displays::default();
        d.called.call(Icon::Ship);
        assert_eq!(says(fresh.told(of(&d), 200.0)).len(), MOST[1]);
        assert_eq!(says(fresh.told(of(&d), 210.0)), ["Put away", "Engine on"]);
        // (Flying freely, the camera that is next, for a while each time.)
        let flies = |camera: &'static str| Hinted { camera: Some(camera), ..Hinted::default() };
        assert_eq!(says(fresh.told(flies("Fly"), 400.0)), ["Reference camera"]);
        assert_eq!(says(fresh.told(flies("Reference"), 420.0)), ["Orbit camera"]);
        assert_eq!(says(fresh.told(flies("Reference"), 430.0)), Vec::<&str>::new());
    }
    /// The hints name the keys as they are bound, changed ones too; one with no key is not told; a display out, its own are told alone.
    #[test]
    fn the_hints_name_the_keys_as_they_are_bound() {
        let mut c = ui::controls::Controls::default();
        let mut d = Displays::default();
        let said = of(&d).said(&c, &Default::default());
        assert!(said.iter().any(|(v, k, does)| (*v, k.as_str(), *does) == (Verb::Hold, "H", "The displays")), "{said:?}");
        d.called.call(crate::displays::hand::Icon::Ship);
        let said = of(&d).said(&c, &Default::default());
        assert!(said.iter().all(|h| h.2 != "Leave the seat") && said.len() <= MOST[1], "{said:?}");
        // (From the corner up: put away, what is in hand done, up and down, its pages.)
        let keys: Vec<&str> = said.iter().map(|h| h.1.as_str()).collect();
        assert_eq!(keys, ["H", "Enter", "↑↓", ", / ."], "{said:?}");
        c.binds.buttons[DISPLAY_DO] = vec![Press::Key(sim::binds::Key::of("KeyG"))];
        c.binds.buttons[DISPLAY_LEFT] = Vec::new();
        let said = of(&d).said(&c, &Default::default());
        assert!(said.iter().any(|h| h.1 == "G" && h.2 == "Engine on"), "{said:?}");
        c.binds.buttons[DISPLAY_UP] = vec![Press::Key(sim::binds::Key::of("KeyR"))];
        assert!(of(&d).said(&c, &Default::default()).iter().any(|h| h.1 == "R / ↓"));
        // (Moved from H to J, the key is told, not the controller's button that is now the first of them.)
        c.binds.buttons[DISPLAYS] = vec![Press::Button(None, 2), Press::Key(sim::binds::Key::of("KeyJ"))];
        assert!(of(&d).said(&c, &Default::default()).iter().any(|h| h.1 == "J" && h.2 == "Put away"));
        // (The ring's: what pushes it, as bound; the mouse always does.)
        let mut d = Displays::default();
        d.called.key(true);
        (0..20).for_each(|_| d.called.step(1.0 / 60.0));
        let pushes = |c: &ui::controls::Controls| of(&d).said(c, &Default::default()).into_iter().find(|h| h.0 == Verb::Push).map(|h| h.1);
        assert_eq!(pushes(&c).as_deref(), Some("Mouse"));
        assert_eq!(pushes(&ui::controls::Controls::default()).as_deref(), Some("←→↓"));
        c.binds.buttons[DISPLAY_LEFT] = vec![Press::Key(sim::binds::Key::of("KeyJ"))];
        assert_eq!(pushes(&c).as_deref(), Some("J / → / ↓"));
    }
}
