//! The Controls page, laid out as today's (ControlsPage.tsx, and CameraTrial.tsx's "Looking round" and "Joystick curves") in the gate room's
//! look: on foot a key each; looking round; the controllers' sticks, each curve opened below its line; in flight each action a block, its binds a
//! line each (a stick's opened below it to tune it, each taken off by its cross), then what adds one; the devices. Each says if it changed anything.
use egui::{Sense, Stroke, Ui, pos2, vec2};
use sim::binds::{AxisBind, Source, stick_ask};

use crate::controls::{self, AXES, BUTTONS, Bound, Controls, FOOT, OWN, Slot, WAYS};
use crate::look::{self, AMBER, CYAN, LINE, SECOND, TEXT, UNIT};
use crate::pages::{NAME, bar, choices, row};
use crate::pick::{Open, Pick};
use crate::stored::Stored;
use crate::tune;

const KEY: f32 = 14.0 * UNIT;

pub fn page(ui: &mut Ui, stored: &mut Stored, pick: &mut Pick) -> bool {
    let mut c = stored.controls();
    let mut changed = on_foot(ui, &mut c, pick);
    changed |= looking(ui, &mut c, pick);
    changed |= sticks(ui, &mut c, pick);
    changed |= flight(ui, &mut c, pick);
    if look::section(ui, "Devices", &mut pick.parts[4]) {
        tune::devices(ui, &pick.pads);
    }
    if changed {
        *stored = Stored::from(&c);
    }
    changed
}

/// A bind's line: its words on the left, `width` wide; a chevron at its right if it opens (`open`: opened); amber while it waits for a press.
fn line(ui: &mut Ui, width: f32, text: &str, open: Option<bool>, waits: bool) -> egui::Response {
    let (r, response) = ui.allocate_exact_size(vec2(width.max(4.0 * UNIT), 1.8 * UNIT), Sense::click());
    let lit = response.hovered() || open == Some(true);
    let p = ui.painter();
    p.add(egui::epaint::PathShape::convex_polygon(look::cut_two(r, 0.4 * UNIT), look::faded(LINE, if lit { 0.28 } else { 0.12 }), egui::epaint::PathStroke::NONE));
    let colour = if waits { AMBER } else if lit { CYAN } else { TEXT };
    p.text(pos2(r.left() + 0.7 * UNIT, r.center().y), egui::Align2::LEFT_CENTER, text, look::read(1.0), colour);
    if let Some(open) = open {
        let (x, y, s) = (r.right() - 1.0 * UNIT, r.center().y, 0.3 * UNIT);
        let tip = if open { -s } else { s };
        let stroke = Stroke::new(1.5, if lit { CYAN } else { SECOND });
        p.line_segment([pos2(x - s, y - tip / 2.0), pos2(x, y + tip / 2.0)], stroke);
        p.line_segment([pos2(x, y + tip / 2.0), pos2(x + s, y - tip / 2.0)], stroke);
    }
    response
}

/// What opens below a line: framed, a little in.
fn dropdown(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> bool) -> bool {
    let wide = ui.available_width() - 3.6 * UNIT;
    egui::Frame::new()
        .stroke(Stroke::new(1.0, look::faded(LINE, 0.45)))
        .inner_margin(egui::Margin::same((0.5 * UNIT) as i8))
        .show(ui, |ui| {
            ui.set_min_width(wide);
            add(ui)
        })
        .inner
}

/// An action's name, its "?" if it has one.
fn action(ui: &mut Ui, name: &str, help: Option<&str>) {
    ui.add_space(0.5 * UNIT);
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(name).font(look::strong(1.0)).color(TEXT));
        if let Some(h) = help {
            look::help(ui, h);
        }
    });
}

/// A slot waited on, or no longer.
fn ask(pick: &mut Pick, slot: Slot) {
    pick.slot = if pick.slot == Some(slot) { None } else { Some(slot) };
}

/// A key's row: its name, the key's line, pressed to wait for another.
fn key_row(ui: &mut Ui, c: &Controls, pick: &mut Pick, name: &str, slot: Slot) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(NAME, 2.0 * UNIT), Sense::hover());
        ui.painter().text(pos2(r.left(), r.center().y), egui::Align2::LEFT_CENTER, name, look::read(1.0), TEXT);
        let waits = pick.slot == Some(slot);
        let text = if waits { "Press a key...".into() } else { controls::get(c, slot).map_or("+".into(), |b| controls::bound_name(&b)) };
        if line(ui, KEY, &text, None, waits).clicked() {
            ask(pick, slot);
        }
    });
}

/// On foot (today's "On foot"): a key each, the game's own keys after them; all back to the game's.
fn on_foot(ui: &mut Ui, c: &mut Controls, pick: &mut Pick) -> bool {
    if !look::section(ui, "On foot", &mut pick.parts[0]) {
        return false;
    }
    for (i, name) in FOOT.iter().enumerate() {
        key_row(ui, c, pick, name, Slot::Foot(i));
    }
    for (i, name) in OWN.iter().enumerate() {
        key_row(ui, c, pick, name, Slot::Own(i));
    }
    ui.add_space(0.3 * UNIT);
    if look::button(ui, "Reset the keys on foot", true, false).clicked() {
        let d = Controls::default();
        (c.binds.foot, c.own, pick.slot) = (d.binds.foot, d.own, None);
        return true;
    }
    false
}

/// A setting kept as f64 set by a bar.
fn bar64(ui: &mut Ui, v: &mut f64, bounds: [f32; 3], said: impl Fn(f32) -> String) -> bool {
    let mut f = *v as f32;
    let moved = bar(ui, &mut f, bounds, said);
    if moved {
        *v = f64::from(f);
    }
    moved
}

/// Looking round (today's "Looking round"): the mouse, up and down the other way, the arrows' and the right stick's speeds, the softness.
fn looking(ui: &mut Ui, c: &mut Controls, pick: &mut Pick) -> bool {
    if !look::section(ui, "Looking round", &mut pick.parts[1]) {
        return false;
    }
    let l = &mut c.looks;
    let mut changed = row(ui, "Mouse", "How fast the mouse turns one's head and the view, beside the game's own.", |ui| bar(ui, &mut c.look, [0.1, 4.0, 0.05], |v| format!("{v:.2}x")));
    changed |= row(ui, "Up and down the other way", "The mouse and the right stick looking up as they are moved down, and down as they are moved up.", |ui| {
        choices(ui, &mut l.invert, &[(false, "Off"), (true, "On")])
    });
    changed |= row(ui, "Stick and arrows, across", "How fast the arrow keys and a controller's right stick pushed all the way turn the view left and right, on foot.", |ui| {
        bar64(ui, &mut l.turn, [30.0, 400.0, 5.0], |v| format!("{v:.0}°/s"))
    });
    changed |= row(ui, "Stick and arrows, up and down", "How fast the arrow keys and a controller's right stick pushed all the way turn the view up and down, on foot.", |ui| {
        bar64(ui, &mut l.turn_up, [20.0, 300.0, 5.0], |v| format!("{v:.0}°/s"))
    });
    changed |= row(ui, "Softness", "How softly the view behind one follows where it is turned, s: more, smoother and later. None through one's eyes.", |ui| {
        bar64(ui, &mut l.soft, [0.01, 0.6, 0.01], |v| format!("{v:.2} s"))
    });
    changed
}

/// The controllers' sticks on foot (today's "Joystick curves"): a line each, opened below it to its curve drawn, its curve and the right stick's dead zone.
fn sticks(ui: &mut Ui, c: &mut Controls, pick: &mut Pick) -> bool {
    if !look::section(ui, "Controllers' sticks", &mut pick.parts[2]) {
        return false;
    }
    let mut changed = false;
    const NAMES: [(&str, &str); 3] = [
        ("Right stick, across", "Turning left and right: its curve, 1 as far as it is pushed, more softer round its middle for fine aim; and its dead zone, where it does nothing."),
        ("Right stick, up and down", "Looking up and down: its curve, 1 as far as it is pushed, more softer round its middle for fine aim; and its dead zone, where it does nothing."),
        ("Left stick, my speed", "From how far the left stick is pushed to how fast one goes: 1 as far as it is pushed; more, slower till it is pushed far."),
    ];
    for (k, (name, help)) in NAMES.iter().enumerate() {
        action(ui, name, Some(help));
        let l = &mut c.looks;
        let (curve, dead) = match k {
            0 => (&mut l.curve_x, Some(&mut l.dead)),
            1 => (&mut l.curve_y, Some(&mut l.dead)),
            _ => (&mut l.curve_walk, None),
        };
        let open = pick.open == Some(Open::Stick(k));
        let said = match &dead {
            Some(d) => format!("Curve {:.1}, dead zone {:.0} %", *curve, **d * 100.0),
            None => format!("Curve {:.1}", *curve),
        };
        if line(ui, ui.available_width() - 2.6 * UNIT, &said, Some(open), false).clicked() {
            pick.open = if open { None } else { Some(Open::Stick(k)) };
        }
        if !open {
            continue;
        }
        changed |= dropdown(ui, |ui| {
            ui.horizontal(|ui| {
                let shown = (*curve, dead.as_deref().copied().unwrap_or(0.0));
                tune::curve(ui, 6.0 * UNIT, |v| stick_ask(-v, shown.0, shown.1), false, None);
                ui.add_space(UNIT);
                ui.vertical(|ui| {
                    let mut moved = row(ui, "Curve", "1 as far as it is pushed; more, softer round its middle.", |ui| bar64(ui, curve, [0.5, 4.0, 0.1], |v| format!("{v:.1}")));
                    if let Some(d) = dead {
                        moved |= row(ui, "Dead zone", "How far round its middle the right stick does nothing, of its way: a stick at rest is never quite in its middle.", |ui| {
                            bar64(ui, d, [0.0, 0.4, 0.01], |v| format!("{:.0} %", v * 100.0))
                        });
                    }
                    moved
                })
                .inner
            })
            .inner
        });
    }
    changed
}

/// Flight (today's "Flight"): keys to full, the mouse as a stick; each way of going and turning, each of the jumper's buttons; all back to the game's.
fn flight(ui: &mut Ui, c: &mut Controls, pick: &mut Pick) -> bool {
    if !look::section(ui, "Flight", &mut pick.parts[3]) {
        return false;
    }
    let b = &mut c.binds;
    let mut changed = row(ui, "Keys to full", "How long a key or a button held takes to give all of its way, and to give it back once let go: 0 at once.", |ui| {
        bar64(ui, &mut b.ramp, [0.0, 1.0, 0.05], |v| format!("{v:.2} s"))
    });
    changed |= row(ui, "Mouse stick", "The mouse as a stick, for the axes bound to it: how far it goes from the middle of its circle to all of its way, px.", |ui| {
        bar64(ui, &mut b.mouse, [50.0, 1000.0, 10.0], |v| format!("{v:.0} px"))
    });
    changed |= row(ui, "Mouse stick returns in", "In flight, the mouse as a stick comes back to the middle by itself as the mouse rests, most of the way in this time. 0: it stays where you leave it.", |ui| {
        bar64(ui, &mut b.recenter, [0.0, 5.0, 0.1], |v| if v > 0.0 { format!("{v:.1} s") } else { "Never".into() })
    });
    for (axis, name) in AXES.iter().enumerate() {
        action(ui, name, None);
        changed |= axis_binds(ui, c, pick, axis);
    }
    // (Its reverse only once a throttle has its full range one way, as today's.)
    let full = c.binds.axes[0].iter().any(|b| matches!(b, AxisBind::Axis(_, t) if t.full));
    for (button, name) in BUTTONS.iter().enumerate().filter(|(b, _)| *b != sim::binds::REVERSE || full) {
        action(ui, name, Some(BUTTON_HELP[button]));
        changed |= button_binds(ui, c, pick, button);
    }
    ui.add_space(0.5 * UNIT);
    if look::button(ui, "Reset flight", true, false).clicked() {
        let d = Controls::default().binds;
        (c.binds.axes, c.binds.buttons, c.binds.ramp, c.binds.mouse, c.binds.recenter) = (d.axes, d.buttons, d.ramp, d.mouse, d.recenter);
        (pick.open, pick.slot, changed) = (None, None, true);
    }
    changed
}

/// What each of the jumper's buttons does (today's).
const BUTTON_HELP: [&str; 7] = [
    "In either pilot's seat: its power on, or off. Off in the air, it falls as it was going until it is powered again.",
    "In either pilot's seat, powered: hover, its pods in, its speeds low near the ground; or flight, its pods out, on ahead at its least speed by itself, faster with its throttle.",
    "A throttle with its full range one way (tune it, Full range): ahead, or back, each press, in hover. Bind a key or a button: none by default.",
    "In either pilot's seat, powered: its headlight on, or off.",
    "In either pilot's seat: its ramp raised, or lowered, as looking at it and pressing the use key does.",
    "In any seat of it: held half a second, you stand up, once it has landed.",
    "Held while flying: the mouse looks round (through his eyes) or round the jumper (the far view), its stick left where it is. Let go, the view comes back ahead.",
];

fn named(p: &Option<sim::binds::Press>) -> String {
    p.clone().map_or("-".into(), |p| controls::bound_name(&Bound::Press(p)))
}

/// A flight axis's binds: a line each (a pair of keys pressed to bind both again; a stick opened to tune it), its cross; then + Axis, + Keys.
fn axis_binds(ui: &mut Ui, c: &mut Controls, pick: &mut Pick, axis: usize) -> bool {
    let mut changed = false;
    let mut drop = None;
    for bind in 0..c.binds.axes[axis].len() {
        let b = c.binds.axes[axis][bind].clone();
        ui.horizontal(|ui| {
            let wide = ui.available_width() - 2.6 * UNIT;
            match &b {
                AxisBind::Keys(minus, plus) => {
                    let ways = [false, true].map(|plus| Slot::AxisKey { axis, bind, plus });
                    let waits = ways.iter().position(|s| pick.slot == Some(*s));
                    let text = waits.map_or_else(|| format!("{} / {}", named(minus), named(plus)), |w| format!("{}: press a key or a button...", WAYS[axis][w]));
                    if line(ui, wide, &text, None, waits.is_some()).clicked() {
                        pick.slot = if waits.is_some() { None } else { Some(ways[0]) };
                    }
                }
                AxisBind::Axis(source, _) => {
                    let open = pick.open == Some(Open::Bind(axis, bind));
                    if line(ui, wide, &controls::bound_name(&Bound::Source(source.clone())), Some(open), false).clicked() {
                        pick.open = if open { None } else { Some(Open::Bind(axis, bind)) };
                    }
                }
            }
            if look::button(ui, "×", true, false).on_hover_text("Take it off").clicked() {
                drop = Some(bind);
            }
        });
        if pick.open == Some(Open::Bind(axis, bind))
            && let AxisBind::Axis(source, _) = &b
        {
            let now = tune::now_of(source, &pick.pads);
            let mouse = matches!(source, Source::MouseX | Source::MouseY);
            if let Some(t) = controls::tuning(c, axis, bind) {
                changed |= dropdown(ui, |ui| tune::tune(ui, t, axis == 0, if mouse { None } else { now }));
            }
        }
    }
    if let Some(bind) = drop {
        controls::drop_bind(c, axis, bind);
        (pick.open, pick.slot, changed) = (None, None, true);
    }
    ui.horizontal(|ui| {
        let new = controls::new_axis(c, axis);
        let waits = pick.slot == Some(new);
        if look::button(ui, if waits { "Move an axis or the mouse..." } else { "+ Axis" }, true, waits).clicked() {
            ask(pick, new);
        }
        if look::button(ui, "+ Keys", true, false).clicked() {
            pick.slot = controls::add_keys(c, axis);
            changed = true;
        }
    });
    changed
}

/// A button action's keys and buttons: a line each, pressed to bind it again, its cross; then + Key or button.
fn button_binds(ui: &mut Ui, c: &mut Controls, pick: &mut Pick, button: usize) -> bool {
    let mut changed = false;
    let n = c.binds.buttons[button].len();
    for index in 0..n {
        let slot = Slot::Button { button, index };
        ui.horizontal(|ui| {
            let waits = pick.slot == Some(slot);
            let text = if waits { "Press a key or a button...".into() } else { controls::get(c, slot).map_or("-".into(), |b| controls::bound_name(&b)) };
            if line(ui, ui.available_width() - 2.6 * UNIT, &text, None, waits).clicked() {
                ask(pick, slot);
            }
            if look::button(ui, "×", true, false).on_hover_text("Take it off").clicked() {
                controls::set(c, slot, None);
                (pick.slot, changed) = (None, true);
            }
        });
        if changed {
            return true;
        }
    }
    let new = Slot::Button { button, index: n };
    let waits = pick.slot == Some(new);
    if look::button(ui, if waits { "Press a key or a button..." } else { "+ Key or button" }, true, waits).clicked() {
        ask(pick, new);
    }
    changed
}
