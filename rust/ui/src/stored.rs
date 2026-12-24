//! The controls as words in the settings' file: a key by its code (`KeyW`), a controller's button `pad 3` (of a named one, `pad 3 Its name`), its
//! axis `stick 1`, the mouse `mouse x`. What cannot be read is the default's.
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use sim::binds::{AxisBind, Binds, FootKeys, Key, Looks, Press, Source, Tuning};

use crate::controls::Controls;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum StoredAxis {
    Keys(Option<String>, Option<String>),
    Axis { from: String, invert: bool, dead: f64, sat_x: f64, sat_y: f64, curve: f64, full: bool },
}

/// (What a file written before a setting was had is the default's.)
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stored {
    pub foot: [String; 8],
    /// (As many as were kept: a key added since is the game's own.)
    pub own: Vec<String>,
    pub axes: [Vec<StoredAxis>; 6],
    /// (As many as were kept: one added since is bound as the game has it.)
    pub buttons: Vec<Vec<String>>,
    pub ramp: f64,
    pub mouse: f64,
    pub recenter: f64,
    pub look: f32,
    /// Looking round: up and down the other way; the arrows' and the right stick's speeds, degrees a second; softness, s; the curves; the dead zone.
    pub invert: bool,
    pub turn: f64,
    pub turn_up: f64,
    pub soft: f64,
    pub curve_x: f64,
    pub curve_y: f64,
    pub curve_walk: f64,
    pub dead: f64,
}
impl Default for Stored {
    fn default() -> Stored {
        Stored::from(&Controls::default())
    }
}

fn device(name: &Option<Arc<str>>) -> String {
    name.as_ref().map_or(String::new(), |n| format!(" {n}"))
}
fn press_word(p: &Press) -> String {
    match p {
        Press::Key(k) => k.code().into(),
        Press::Button(d, i) => format!("pad {i}{}", device(d)),
    }
}
fn source_word(s: &Source) -> String {
    match s {
        Source::MouseX => "mouse x".into(),
        Source::MouseY => "mouse y".into(),
        Source::Axis(d, i) => format!("stick {i}{}", device(d)),
    }
}
/// `pad 3` or `pad 3 Its name`: the number, and the name if there is one.
fn numbered(rest: &str) -> Option<(Option<Arc<str>>, usize)> {
    let (n, name) = rest.split_once(' ').map_or((rest, None), |(n, name)| (n, Some(Arc::from(name))));
    Some((name, n.parse().ok()?))
}
fn press_of(w: &str) -> Option<Press> {
    match w.strip_prefix("pad ") {
        Some(rest) => numbered(rest).map(|(d, i)| Press::Button(d, i)),
        None if !w.is_empty() && w.len() <= 20 => Some(Press::Key(Key::of(w))),
        None => None,
    }
}
fn source_of(w: &str) -> Option<Source> {
    match w {
        "mouse x" => Some(Source::MouseX),
        "mouse y" => Some(Source::MouseY),
        w => numbered(w.strip_prefix("stick ")?).map(|(d, i)| Source::Axis(d, i)),
    }
}

impl From<&Controls> for Stored {
    fn from(c: &Controls) -> Stored {
        let f = &c.binds.foot;
        Stored {
            foot: [f.forward, f.back, f.left, f.right, f.sprint, f.walk, f.jump, f.crouch].map(|k| k.code().into()),
            own: c.own.iter().map(|k| k.code().into()).collect(),
            axes: c.binds.axes.clone().map(|binds| {
                binds
                    .iter()
                    .map(|b| match b {
                        AxisBind::Keys(m, p) => StoredAxis::Keys(m.as_ref().map(press_word), p.as_ref().map(press_word)),
                        AxisBind::Axis(s, t) => {
                            StoredAxis::Axis { from: source_word(s), invert: t.invert, dead: t.dead, sat_x: t.sat_x, sat_y: t.sat_y, curve: t.curve, full: t.full }
                        }
                    })
                    .collect()
            }),
            buttons: c.binds.buttons.iter().map(|list| list.iter().map(press_word).collect()).collect(),
            ramp: c.binds.ramp,
            mouse: c.binds.mouse,
            recenter: c.binds.recenter,
            look: c.look,
            invert: c.looks.invert,
            turn: c.looks.turn,
            turn_up: c.looks.turn_up,
            soft: c.looks.soft,
            curve_x: c.looks.curve_x,
            curve_y: c.looks.curve_y,
            curve_walk: c.looks.curve_walk,
            dead: c.looks.dead,
        }
    }
}

impl Stored {
    pub fn controls(&self) -> Controls {
        let d = Controls::default();
        let key = |w: &str, or: Key| match press_of(w) {
            Some(Press::Key(k)) => k,
            _ => or,
        };
        let f = &d.binds.foot;
        let was = [f.forward, f.back, f.left, f.right, f.sprint, f.walk, f.jump, f.crouch];
        let [forward, back, left, right, sprint, walk, jump, crouch] = std::array::from_fn(|i| key(&self.foot[i], was[i]));
        let axes = std::array::from_fn(|a| {
            self.axes[a]
                .iter()
                .filter_map(|s| match s {
                    StoredAxis::Keys(m, p) => Some(AxisBind::Keys(m.as_deref().and_then(press_of), p.as_deref().and_then(press_of))),
                    StoredAxis::Axis { from, invert, dead, sat_x, sat_y, curve, full } => Some(AxisBind::Axis(
                        source_of(from)?,
                        Tuning { invert: *invert, dead: dead.clamp(0.0, 0.9), sat_x: *sat_x, sat_y: *sat_y, curve: curve.clamp(-1.0, 1.0), full: *full },
                    )),
                })
                .collect()
        });
        let buttons = std::array::from_fn(|b| self.buttons.get(b).map_or_else(|| d.binds.buttons[b].clone(), |list| list.iter().filter_map(|w| press_of(w)).collect()));
        let binds = Binds {
            foot: FootKeys { forward, back, left, right, sprint, walk, jump, crouch },
            axes,
            buttons,
            ramp: self.ramp.clamp(0.0, 3.0),
            mouse: self.mouse.clamp(50.0, 2000.0),
            recenter: self.recenter.clamp(0.0, 10.0),
        };
        Controls { binds, own: std::array::from_fn(|i| self.own.get(i).map_or(d.own[i], |w| key(w, d.own[i]))), look: self.look.clamp(0.1, 4.0), looks: self.looks() }
    }
    /// Looking round as kept, each brought within the page's bounds (today's).
    fn looks(&self) -> Looks {
        let curve = |v: f64| v.clamp(0.5, 4.0);
        Looks {
            invert: self.invert,
            turn: self.turn.clamp(30.0, 400.0),
            turn_up: self.turn_up.clamp(20.0, 300.0),
            soft: self.soft.clamp(0.01, 0.6),
            curve_x: curve(self.curve_x),
            curve_y: curve(self.curve_y),
            curve_walk: curve(self.curve_walk),
            dead: self.dead.clamp(0.0, 0.4),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Keys kept before his flashlight had one (four of the game's own) are read with its own, T; one kept since, as it was kept.
    #[test]
    fn the_flashlight_s_key_is_t_till_the_player_binds_another() {
        let mut kept = Stored::default();
        kept.own.truncate(4);
        assert_eq!(kept.controls().own[4], Key::of("KeyT"));
        kept.own = ["KeyF", "KeyV", "KeyM", "KeyH", "KeyL"].map(String::from).into();
        assert_eq!(kept.controls().own[4], Key::of("KeyL"));
    }

    /// Controls kept before the jumper's displays had bindings of their own (seven buttons): what the player bound is kept, the displays' are the game's.
    #[test]
    fn the_displays_have_the_game_s_bindings_till_the_player_changes_them() {
        use sim::binds::{BUTTONS, DISPLAY_DO, DISPLAYS, ENGINE};
        let mut kept = Stored::default();
        assert_eq!(kept.buttons.len(), BUTTONS.len());
        kept.buttons.truncate(DISPLAYS);
        kept.buttons[ENGINE] = vec!["KeyP".into()];
        let c = kept.controls();
        assert_eq!(c.binds.buttons[ENGINE], [Press::Key(Key::of("KeyP"))]);
        assert_eq!(c.binds.buttons[DISPLAYS..], Controls::default().binds.buttons[DISPLAYS..]);
        kept = Stored::from(&c);
        kept.buttons[DISPLAY_DO] = vec!["pad 8".into()];
        assert_eq!(kept.controls().binds.buttons[DISPLAY_DO], [Press::Button(None, 8)]);
    }
}
