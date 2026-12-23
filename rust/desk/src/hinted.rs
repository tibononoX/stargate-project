//! The key hints at the bottom right (rust/docs/systems/window-and-devices.md): what they are made for, and what they say, each key as the player has it.
use sim::binds::{DISPLAY_DO, DISPLAY_DOWN, DISPLAY_LEFT, DISPLAY_RIGHT, DISPLAY_UP, DISPLAYS, LEAVE, POWER, Press};
use ui::help::Verb;

use crate::displays::{Free, HINTS, Hints, With};
use crate::flown::Flown;

/// What they are made for: seated; at the controls; what the keys of the HUD's displays do now, and what the cursor would be freed for; on foot, what the use key would do to what one looks at.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hinted {
    seated: bool,
    pilots: bool,
    hud: Option<(Hints, Free)>,
    uses: Option<&'static str>,
}
impl Hinted {
    pub fn of(f: &Flown) -> Hinted {
        Hinted { seated: f.seated, pilots: f.pilots(), hud: f.hud_keys(), uses: f.use_says() }
    }
    /// On foot, the use key where it does something to what one looks at; seated, leaving; at the controls alone, where they do something, the power and the view (ticket 95); there
    /// with the HUD up, what its displays' keys do and what the use key held frees the cursor for; a display out, those alone.
    pub fn said(self, c: &ui::controls::Controls) -> Vec<(Verb, String, &'static str)> {
        let Hinted { seated, pilots, hud, uses } = self;
        let key = |p: &[Press]| p.first().map(name);
        let b = &c.binds.buttons;
        let own = |k: usize| Some(ui::controls::key_name(&c.own[k]));
        if seated {
            // (The displays' keys as they are bound: two ways' keys said together, "↑↓", or "R / F".)
            let pair = |a: usize, c: usize| {
                let (a, c) = (key(&b[a])?, key(&b[c])?);
                let arrow = |s: &str| ARROWS.iter().any(|w| w.1 == s);
                Some(if arrow(&a) && arrow(&c) { a + &c } else { format!("{a} / {c}") })
            };
            // (Their lines are laid from the corner up: the last of them first.)
            let shows = hud.map_or([None; HINTS], |h| h.0).into_iter().rev().flatten().map(|(with, does)| {
                let (verb, k) = match with {
                    With::Along => (Verb::Press, pair(DISPLAY_UP, DISPLAY_DOWN)),
                    With::Aside => (Verb::Press, pair(DISPLAY_LEFT, DISPLAY_RIGHT)),
                    With::Do => (Verb::Press, key(&b[DISPLAY_DO])),
                    With::Key => (Verb::Press, key(&b[DISPLAYS])),
                    With::Held => (Verb::Hold, key(&b[DISPLAYS])),
                    With::LetGo => (Verb::LetGo, key(&b[DISPLAYS])),
                    With::Push => (Verb::Push, Some("←→↓".to_string())),
                };
                (verb, k, does)
            });
            let cursor = hud.and_then(|h| h.1.does()).map(|does| (Verb::Hold, own(0), does));
            // (A display out, or their ring, its own hints alone.)
            let out = hud.is_some_and(|h| h.1 == Free::Shown || h.0.iter().flatten().any(|(with, _)| matches!(with, With::Push)));
            let flies = [(Verb::Press, key(&b[POWER]), "Power"), (Verb::Press, own(1), "Change the view")];
            [(Verb::Hold, key(&b[LEAVE]), "Leave the seat")]
                .into_iter()
                .chain(flies.into_iter().filter(|_| pilots))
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
        Hinted { seated: true, pilots: true, hud: Some((d.hints(), d.free())), uses: None }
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
        assert!(said.iter().any(|h| h.1 == "G" && h.2 == "Power") && said.iter().all(|h| h.2 != "Turn it about"), "{said:?}");
        c.binds.buttons[DISPLAY_UP] = vec![Press::Key(sim::binds::Key::of("KeyR"))];
        assert!(of(&d).said(&c).iter().any(|h| h.1 == "R / ↓"));
    }
}
