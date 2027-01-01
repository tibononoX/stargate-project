//! The controls as words in the settings' file: a key by its code (`KeyW`), a controller's button `pad 3` (of a named one, `pad 3 Its name`), its
//! axis `stick 1`, the mouse `mouse x`. What cannot be read is the default's.
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use sim::binds::{AxisBind, Binds, FootKeys, Key, Looks, Press, Source, Tuning, WAYS};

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
    /// (As many as were kept: the view's, had since, are the game's.)
    pub axes: Vec<Vec<StoredAxis>>,
    /// (As many as were kept: one added since is bound as the game has it.)
    pub buttons: Vec<Vec<String>>,
    pub ramp: f64,
    pub mouse: f64,
    pub recenter: f64,
    pub look: f32,
    /// Looking round: up and down the other way; the arrows' and the right stick's speeds, degrees a second; softness, s; the curves; the right stick's dead zone, the left's on foot.
    pub invert: bool,
    pub turn: f64,
    pub turn_up: f64,
    pub soft: f64,
    pub curve_x: f64,
    pub curve_y: f64,
    pub curve_walk: f64,
    pub dead: f64,
    pub dead_walk: f64,
    /// Which of the game's own layouts of a controller it was kept with (a file without it: the first).
    #[serde(default)]
    pub laid: u8,
}
/// The layout now (`Binds::default`): 1, the owner's of 2026-12-25; 2, its nose the other way (2026-12-26).
const LAID: u8 = 2;
/// How a controller flew it in the first layout, a way each: its left stick to go, its triggers down and up, its right stick to yaw and for its nose, its
/// bumpers to roll.
fn first_layout() -> [AxisBind; 6] {
    let axis = |i, invert| AxisBind::Axis(Source::Axis(None, i), Tuning { invert, ..sim::binds::TUNING });
    let pair = |a, b| AxisBind::Keys(Some(Press::Button(None, a)), Some(Press::Button(None, b)));
    [axis(1, true), axis(0, false), pair(6, 7), axis(2, false), axis(3, true), pair(4, 5)]
}
/// The jumper's buttons on a controller that were elsewhere in the first layout, or had none.
const FIRST_BUTTONS: [(usize, Option<usize>); 4] = [(sim::binds::ENGINE, Some(3)), (sim::binds::RAMP, None), (sim::binds::LEAVE, Some(1)), (sim::binds::LOOK, None)];
/// Kept with the first layout and the player changed none of its ways to fly: the one now, its buttons with it.
fn laid_anew(b: &mut Binds) {
    let (first, now) = (first_layout(), Binds::default());
    let at: Vec<usize> = first.iter().zip(&b.axes).filter_map(|(f, axis)| axis.iter().position(|a| a == f)).collect();
    if at.len() < first.len() {
        return;
    }
    let pads = |a: &&AxisBind| matches!(a, AxisBind::Axis(Source::Axis(None, _), _) | AxisBind::Keys(Some(Press::Button(None, _)), _));
    for ((axis, at), now) in b.axes.iter_mut().zip(at).zip(&now.axes) {
        axis[at] = now.iter().find(pads).expect("a controller's").clone();
    }
    // (Its buttons that moved, each where a controller's part of it was the first's; the player's keys as they are.)
    let pad = |p: &Press| matches!(p, Press::Button(None, _));
    for (which, was) in FIRST_BUTTONS {
        let list = &mut b.buttons[which];
        if list.iter().filter(|p| pad(p)).eq(was.map(|i| Press::Button(None, i)).iter()) {
            list.retain(|p| !pad(p));
            list.extend(now.buttons[which].iter().filter(|p| pad(p)).cloned());
        }
    }
}
/// Its nose on a controller's left stick as the layout before had it, pushed on for up: pulled back for up, as now. Tuned otherwise by the player: left so.
fn nose_anew(b: &mut Binds) {
    let left = |invert| AxisBind::Axis(Source::Axis(None, 1), Tuning { invert, ..sim::binds::TUNING });
    for axis in b.axes[4].iter_mut().filter(|a| **a == left(true)) {
        *axis = left(false);
    }
}
impl Default for Stored {
    fn default() -> Stored {
        Stored::from(&Controls::default())
    }
}

fn device(name: &Option<Arc<str>>) -> String {
    name.as_ref().map_or(String::new(), |n| format!(" {n}"))
}
/// An axis pressed one way (`Way`), as it is written.
const WAY_WORDS: [&str; 4] = ["up", "down", "from-low", "from-high"];
fn press_word(p: &Press) -> String {
    match p {
        Press::Key(k) => k.code().into(),
        Press::Button(d, i) => format!("pad {i}{}", device(d)),
        Press::Axis(d, i, way) => format!("{} {i}{}", WAY_WORDS[*way as usize], device(d)),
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
    if let Some((way, rest)) = w.split_once(' ')
        && let Some(k) = WAY_WORDS.iter().position(|o| *o == way)
    {
        return numbered(rest).map(|(d, i)| Press::Axis(d, i, WAYS[k]));
    }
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
            axes: (c.binds.axes.iter()).map(|binds| {
                binds
                    .iter()
                    .map(|b| match b {
                        AxisBind::Keys(m, p) => StoredAxis::Keys(m.as_ref().map(press_word), p.as_ref().map(press_word)),
                        AxisBind::Axis(s, t) => {
                            StoredAxis::Axis { from: source_word(s), invert: t.invert, dead: t.dead, sat_x: t.sat_x, sat_y: t.sat_y, curve: t.curve, full: t.full }
                        }
                    })
                    .collect()
            }).collect(),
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
            dead_walk: c.looks.dead_walk,
            laid: LAID,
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
            let Some(kept) = self.axes.get(a) else { return d.binds.axes[a].clone() };
            kept.iter()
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
        let mut binds = Binds {
            foot: FootKeys { forward, back, left, right, sprint, walk, jump, crouch },
            axes,
            buttons,
            ramp: self.ramp.clamp(0.0, 3.0),
            mouse: self.mouse.clamp(50.0, 2000.0),
            recenter: self.recenter.clamp(0.0, 10.0),
        };
        if self.laid < 1 {
            laid_anew(&mut binds);
        }
        if self.laid < LAID {
            nose_anew(&mut binds);
        }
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
            dead_walk: self.dead_walk.clamp(0.0, 0.4),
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

    /// Controls kept with a controller's first layout have the one now; not where the player changed a part of it, nor once kept anew.
    #[test]
    fn a_controller_s_first_layout_is_laid_anew_where_it_was_left() {
        let now = Controls::default();
        let mut first = now.clone();
        for (axis, was) in first.binds.axes.iter_mut().zip(first_layout()) {
            axis[1] = was;
        }
        for (which, was) in FIRST_BUTTONS {
            first.binds.buttons[which].truncate(1);
            first.binds.buttons[which].extend(was.map(|i| Press::Button(None, i)));
        }
        let kept = Stored { laid: 0, ..Stored::from(&first) };
        assert_eq!(kept.controls().binds, now.binds);
        assert_eq!(Stored::from(&first).controls().binds, first.binds, "put back so by the player: left so");
        let mut own = first;
        own.binds.axes[5].pop();
        assert_eq!(Stored { laid: 0, ..Stored::from(&own) }.controls().binds, own.binds, "changed by the player: left alone");
        let mut file = serde_json::to_value(Stored::default()).expect("written");
        file.as_object_mut().expect("its fields").remove("laid");
        assert_eq!(serde_json::from_value::<Stored>(file).expect("read").laid, 0, "a file from before");
    }

    /// Kept with its nose pushed on for up, as a controller had it before: the other way now; not where the player tuned it, nor once put back so by them.
    #[test]
    fn a_controller_s_nose_goes_the_other_way_where_it_was_left() {
        let now = Controls::default();
        let with = |t: Tuning| {
            let mut c = now.clone();
            c.binds.axes[4][1] = AxisBind::Axis(Source::Axis(None, 1), t);
            c
        };
        let was = with(Tuning { invert: true, ..sim::binds::TUNING });
        assert_ne!(was.binds, now.binds);
        assert_eq!(Stored { laid: 1, ..Stored::from(&was) }.controls().binds, now.binds);
        assert_eq!(Stored::from(&was).controls().binds, was.binds, "put back so by the player: left so");
        let own = with(Tuning { invert: true, curve: 0.5, ..sim::binds::TUNING });
        assert_eq!(Stored { laid: 1, ..Stored::from(&own) }.controls().binds, own.binds, "tuned by the player: left alone");
    }

    /// Controls kept before the view had axes (six): read as they were, the view's none; one bound to it is kept.
    #[test]
    fn controls_kept_before_the_view_had_axes_are_read() {
        let mut c = Controls::default();
        c.binds.axes[0].pop();
        let mut file = serde_json::to_value(Stored::from(&c)).expect("written");
        file["axes"].as_array_mut().expect("its axes").truncate(sim::binds::VIEW);
        let read = |file| serde_json::from_value::<Stored>(file).expect("read").controls();
        assert_eq!(read(file).binds, c.binds);
        let slot = crate::controls::new_axis(&c, sim::binds::VIEW + 1);
        crate::controls::set(&mut c, slot, Some(crate::controls::Bound::Source(Source::Axis(Some("Stick".into()), 4))));
        assert!(matches!(&c.binds.axes[sim::binds::VIEW + 1][..], [AxisBind::Axis(_, t)] if t.invert), "pushed on, up");
        assert_eq!(read(serde_json::to_value(Stored::from(&c)).expect("written")).binds, c.binds);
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
