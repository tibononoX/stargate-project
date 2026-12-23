//! The key hints at the bottom right (rust/docs/systems/window-and-devices.md): what they are made for, and what they say, each key as the player has it.
use sim::binds::{DISPLAY_DO, DISPLAY_DOWN, DISPLAY_LEFT, DISPLAY_RIGHT, DISPLAY_UP, DISPLAYS, LEAVE, POWER, Press};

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
    pub fn said(self, c: &ui::controls::Controls) -> Vec<(String, &'static str)> {
        let Hinted { seated, pilots, hud, uses } = self;
        let key = |p: &[Press]| p.first().map(|p| ui::controls::bound_name(&ui::controls::Bound::Press(p.clone())));
        let b = &c.binds.buttons;
        let own = |k: usize| Some(ui::controls::key_name(&c.own[k]));
        if seated {
            // (The displays' keys as they are bound: two ways' keys said together, "Up / Down".)
            let pair = |a: usize, c: usize| Some(format!("{} / {}", key(&b[a])?, key(&b[c])?));
            let turns = |s: &str| Some(s.to_string());
            let shows = hud.map_or([None; HINTS], |h| h.0).into_iter().flatten().map(|(with, does)| {
                let k = match with {
                    With::Along => pair(DISPLAY_UP, DISPLAY_DOWN),
                    With::Aside => pair(DISPLAY_LEFT, DISPLAY_RIGHT),
                    With::Do => key(&b[DISPLAY_DO]),
                    With::Key => key(&b[DISPLAYS]),
                    With::Held => key(&b[DISPLAYS]).map(|k| format!("Hold {k}")),
                    With::LetGo => key(&b[DISPLAYS]).map(|k| format!("Let go of {k}")),
                    With::Push => turns("The mouse or the stick"),
                };
                (k, does)
            });
            let cursor = hud.and_then(|h| h.1.does()).map(|does| (own(0), does));
            // (A display out, its own hints alone.)
            let out = hud.is_some_and(|h| h.1 == Free::Shown);
            let flies = [(key(&b[POWER]), "Power"), (own(1), "Change the view")];
            [(key(&b[LEAVE]), "Hold to leave the seat")]
                .into_iter()
                .chain(flies.into_iter().filter(|_| pilots))
                .filter(|_| !out)
                .chain(shows)
                .chain(cursor)
                .filter_map(|(k, d)| Some((k?, d)))
                .collect()
        } else {
            uses.and_then(|does| Some((own(0)?, does))).into_iter().collect()
        }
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
        assert!(said.iter().any(|(k, does)| k == "H" && *does == "Where to go") && said.iter().any(|(k, _)| k == "Hold H"), "{said:?}");
        d.called.call(crate::displays::hand::Icon::Ship);
        let said = of(&d).said(&c);
        assert!(said.iter().all(|(_, does)| *does != "Hold to leave the seat") && said.len() <= HINTS + 1, "{said:?}");
        assert!(said.iter().any(|(k, does)| k == "Enter" && *does == "Power"), "{said:?}");
        c.binds.buttons[DISPLAY_DO] = vec![Press::Key(sim::binds::Key::of("KeyG"))];
        c.binds.buttons[DISPLAY_LEFT] = Vec::new();
        let said = of(&d).said(&c);
        assert!(said.iter().any(|(k, does)| k == "G" && *does == "Power") && said.iter().all(|(_, does)| *does != "Turn it about"), "{said:?}");
    }
}
