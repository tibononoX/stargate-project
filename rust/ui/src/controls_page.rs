//! The Controls page, laid out as today's (ControlsPage.tsx, and CameraTrial.tsx's "Looking round" and "Joystick curves") in the gate room's
//! look: searched by name or by pressing what is looked for, what is found opened and lit; on foot a key each; the camera; the controllers'
//! sticks, each curve opened below its line; in flight each action a block, its binds a line each (a stick's opened below it to tune it, each
//! taken off by its cross), then what adds one; the jumper's displays the same. Each part folds, shut at first. What a setting does is told in the box at the top right
//! (`look::tell`); the devices are in the box under it (`menu`). Each says if it changed anything.
use egui::{Sense, Stroke, Ui, pos2, vec2};
use sim::binds::{AxisBind, DISPLAY_BACK, DISPLAYS, NIGHT_VISION, ON_LAND, ORBIT, Source, TAB_LEFT, TAB_RIGHT, VIEW, ZOOM_IN, ZOOM_OUT, stick_ask};

use crate::controls::{self, AXES, BUTTONS, Bound, Controls, FOOT, IN_FLIGHT, OWN, Slot, WAYS};
use crate::look::{self, AMBER, CYAN, LINE, SECOND, TEXT, UNIT};
use crate::pages::{NAME, bar, choices, row_lit};
use crate::pick::{Open, Pick};
use crate::stored::Stored;
use crate::tune;

const KEY: f32 = 14.0 * UNIT;

/// What the page is searched for: words in a name, or what a key, a button or a stick pressed is bound to.
struct Seek {
    words: String,
    found: Option<Bound>,
}
/// Whether what is bound is a way of the axis looked for.
fn of_axis(b: &Bound, f: &Bound) -> bool {
    use sim::binds::{Press, Source};
    matches!((b, f), (Bound::Press(Press::Axis(d, i, _)), Bound::Source(Source::Axis(e, j))) if d == e && i == j)
}
impl Seek {
    fn of(pick: &Pick) -> Seek {
        Seek { words: pick.search.trim().to_lowercase(), found: pick.found.clone() }
    }
    fn on(&self) -> bool {
        !self.words.is_empty() || self.found.is_some()
    }
    /// Whether what is named so, bound to these, is what is looked for.
    fn hit(&self, name: &str, bound: &[Bound]) -> bool {
        self.on() && (self.words.is_empty() || name.to_lowercase().contains(&self.words)) && self.found.as_ref().is_none_or(|f| bound.iter().any(|b| b == f || of_axis(b, f)))
    }
    fn shows(&self, name: &str, bound: &[Bound]) -> bool {
        !self.on() || self.hit(name, bound)
    }
}

pub fn page(ui: &mut Ui, stored: &mut Stored, pick: &mut Pick) -> bool {
    let mut c = stored.controls();
    search(ui, pick);
    let seek = Seek::of(pick);
    let none = egui::Id::NULL.with("none found");
    ui.ctx().data_mut(|d| d.insert_temp(none, true));
    let mut changed = on_foot(ui, &mut c, pick, &seek);
    changed |= camera(ui, &mut c, pick, &seek);
    changed |= sticks(ui, &mut c, pick, &seek);
    changed |= flight(ui, &mut c, pick, &seek);
    changed |= displays(ui, &mut c, pick, &seek);
    if seek.on() && ui.ctx().data(|d| d.get_temp::<bool>(none)).unwrap_or(false) {
        ui.label(egui::RichText::new("Nothing found.").font(look::read(1.0)).color(SECOND));
    }
    if changed {
        *stored = Stored::from(&c);
    }
    changed
}

/// The search: words typed, or the next key, button or stick pressed; what was pressed said, each cleared.
fn search(ui: &mut Ui, pick: &mut Pick) {
    ui.horizontal(|ui| {
        let typed = egui::Frame::new()
            .fill(look::GLASS[0])
            .stroke(Stroke::new(1.0, LINE))
            .inner_margin(egui::Margin::symmetric(8, 4))
            .show(ui, |ui| ui.add(egui::TextEdit::singleline(&mut pick.search).hint_text("Search").frame(egui::Frame::NONE).desired_width(18.0 * UNIT).font(look::read(1.0))))
            .inner;
        if typed.changed() {
            (pick.found, pick.find) = (None, false);
        }
        let label = if pick.find { "Press a key, a button or a stick..." } else { "Press an input to find" };
        if look::button(ui, label, true, pick.find).clicked() {
            (pick.find, pick.slot) = (!pick.find, None);
        }
        if let Some(f) = &pick.found {
            ui.label(egui::RichText::new(format!("What {} does", controls::bound_name(f, &pick.caps))).font(look::read(1.0)).color(AMBER));
        }
        if (pick.found.is_some() || !pick.search.is_empty()) && look::button(ui, "Clear", true, false).clicked() {
            (pick.found, pick.search) = (None, String::new());
        }
    });
    ui.add_space(0.3 * UNIT);
}

/// A part's heading, folding what is under it; searched, open if anything in it is found, else not there at all.
fn part(ui: &mut Ui, pick: &mut Pick, seek: &Seek, k: usize, title: &str, any: bool) -> bool {
    if seek.on() {
        if any {
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::NULL.with("none found"), false));
        }
        let mut open = true;
        return any && look::section(ui, title, &mut open);
    }
    look::section(ui, title, &mut pick.parts[k])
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

/// A setting's row, left out if a search does not find it, lit if it does.
fn setting(ui: &mut Ui, seek: &Seek, name: &str, help: &str, add: impl FnOnce(&mut Ui) -> bool) -> bool {
    if !seek.shows(name, &[]) {
        return false;
    }
    row_lit(ui, name, help, seek.hit(name, &[]), add)
}

/// An action's block: its name, then what `body` lays under it; pointed at, what it does is told; left out if a search does not find it.
fn block(ui: &mut Ui, seek: &Seek, (name, help): (&str, &str), bound: &[Bound], body: impl FnOnce(&mut Ui) -> bool) -> bool {
    if !seek.shows(name, bound) {
        return false;
    }
    let lit = seek.hit(name, bound);
    ui.add_space(0.4 * UNIT);
    let behind = ui.painter().add(egui::Shape::Noop);
    let r = ui.vertical(|ui| {
        ui.label(egui::RichText::new(name).font(look::strong(1.0)).color(if lit { CYAN } else { TEXT }));
        body(ui)
    });
    look::marked(ui, behind, r.response.rect, lit, name, help);
    r.inner
}

/// A slot waited on, or no longer.
fn ask(pick: &mut Pick, slot: Slot) {
    pick.slot = if pick.slot == Some(slot) { None } else { Some(slot) };
}

/// A key's row: its name, the key's line, pressed to wait for another; left out if a search does not find it.
fn key_row(ui: &mut Ui, c: &Controls, pick: &mut Pick, seek: &Seek, (name, help): (&str, &str), slot: Slot) {
    let bound: Vec<Bound> = controls::get(c, slot).into_iter().collect();
    if !seek.shows(name, &bound) {
        return;
    }
    let lit = seek.hit(name, &bound);
    let behind = ui.painter().add(egui::Shape::Noop);
    let r = ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(NAME, 2.25 * UNIT), Sense::hover());
        ui.painter().text(pos2(r.left() + 0.6 * UNIT, r.center().y), egui::Align2::LEFT_CENTER, name, look::read(1.0), if lit { CYAN } else { TEXT });
        let waits = pick.slot == Some(slot);
        let text = if waits { "Press a key...".into() } else { bound.first().map_or("+".into(), |b| controls::bound_name(b, &pick.caps)) };
        if line(ui, KEY, &text, None, waits).clicked() {
            ask(pick, slot);
        }
    });
    look::marked(ui, behind, r.response.rect, lit, name, help);
}

/// What a key does, said for each of the game's own (`OWN`) and on foot.
const KEY_HELP: &str = "Its key: click it, then press another. Esc keeps the one it has.";
const OWN_HELP: [&str; 7] = [
    "What is in front of you: the gate's ring, the DHD, the jumper's seat and ramp. At the jumper's controls, held: the cursor, to pick a row of its displays or mark a place of the land. Its key: click it, then press another.",
    "The next way of seeing: from behind, near or far, or through one's own eyes. On a controller, View tapped. Its key: click it, then press another.",
    "The star map: the ground round you, the system, the galaxy. On a controller, View held; pressed again, it shuts. Its key: click it, then press another.",
    "The address book: the worlds and their addresses. At the jumper's controls, its power up, a key that is also its displays' is theirs. Its key: click it, then press another.",
    "Your flashlight on or off, anywhere: a lamp on your vest, its beam where you look, or where you face seen from behind. At the jumper's controls, if the headlight has the same key, that key is the headlight's. Its key: click it, then press another.",
    "On foot, a mark on the place in the middle of your view, near or far; in a cave, where you stand. Its card on the star map names it, and puts it on the compass. Its key: click it, then press another.",
    "A line to type commands in: another world, the hour, the gate dialled. What can be typed is told over it. At first the key left of 1. Its key: click it, then press another.",
];

/// On foot (today's "On foot"): a key each, the game's own keys after them (the view's is the camera's); all back to the game's.
fn on_foot(ui: &mut Ui, c: &mut Controls, pick: &mut Pick, seek: &Seek) -> bool {
    let own = [0, 2, 3, 4, 5, 6];
    let key = |s: Slot| controls::get(c, s).into_iter().collect::<Vec<_>>();
    let any = FOOT.iter().enumerate().any(|(i, n)| seek.hit(n, &key(Slot::Foot(i)))) || own.iter().any(|i| seek.hit(OWN[*i], &key(Slot::Own(*i))));
    if !part(ui, pick, seek, 0, "On foot", any) {
        return false;
    }
    for (i, name) in FOOT.iter().enumerate() {
        key_row(ui, c, pick, seek, (name, KEY_HELP), Slot::Foot(i));
    }
    for i in own {
        key_row(ui, c, pick, seek, (OWN[i], OWN_HELP[i]), Slot::Own(i));
    }
    ui.add_space(0.3 * UNIT);
    if !seek.on() && look::button(ui, "Reset the keys on foot", true, false).clicked() {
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

/// The camera's settings, by name, and what each does.
const CAMERA: [(&str, &str); 5] = [
    ("Mouse", "How fast the mouse turns one's head and the view, beside the game's own."),
    ("Up and down the other way", "The mouse and the right stick looking up as they are moved down, and down as they are moved up."),
    ("Stick and arrows, across", "How fast the arrow keys and a controller's right stick, or an axis bound above, pushed all the way turn the view left and right."),
    ("Stick and arrows, up and down", "How fast the arrow keys and a controller's right stick, or an axis bound above, pushed all the way turn the view up and down."),
    ("Softness", "How softly the view behind one follows where it is turned, s: more, smoother and later. None through one's eyes."),
];

/// The camera (today's "Looking round"): the key that changes the view, the axes that turn it, the mouse, up and down the other way, the arrows' and the right stick's
/// speeds, the softness.
fn camera(ui: &mut Ui, c: &mut Controls, pick: &mut Pick, seek: &Seek) -> bool {
    let view = Slot::Own(1);
    let any = seek.hit(OWN[1], &controls::get(c, view).into_iter().collect::<Vec<_>>()) || (VIEW..AXES.len()).any(|a| seek.hit(AXES[a], &axis_bound(c, a))) || CAMERA.iter().any(|(n, _)| seek.hit(n, &[]));
    if !part(ui, pick, seek, 1, "Camera", any) {
        return false;
    }
    key_row(ui, c, pick, seek, (OWN[1], OWN_HELP[1]), view);
    let mut changed = false;
    for axis in VIEW..AXES.len() {
        let bound = axis_bound(c, axis);
        changed |= block(ui, seek, (AXES[axis], &axis_help(axis)), &bound, |ui| axis_binds(ui, c, pick, axis));
    }
    ui.add_space(0.3 * UNIT);
    let l = &mut c.looks;
    changed |= setting(ui, seek, CAMERA[0].0, CAMERA[0].1, |ui| bar(ui, &mut c.look, [0.1, 4.0, 0.05], |v| format!("{v:.2}x")));
    changed |= setting(ui, seek, CAMERA[1].0, CAMERA[1].1, |ui| choices(ui, &mut l.invert, &[(false, "Off"), (true, "On")]));
    changed |= setting(ui, seek, CAMERA[2].0, CAMERA[2].1, |ui| bar64(ui, &mut l.turn, [30.0, 400.0, 5.0], |v| format!("{v:.0}°/s")));
    changed |= setting(ui, seek, CAMERA[3].0, CAMERA[3].1, |ui| bar64(ui, &mut l.turn_up, [20.0, 300.0, 5.0], |v| format!("{v:.0}°/s")));
    changed |= setting(ui, seek, CAMERA[4].0, CAMERA[4].1, |ui| bar64(ui, &mut l.soft, [0.01, 0.6, 0.01], |v| format!("{v:.2} s")));
    changed
}

/// The sticks on foot, by name, and what each does.
const STICKS: [(&str, &str); 3] = [
    ("Right stick, across", "Turning left and right: its curve, 1 as far as it is pushed, more softer round its middle for fine aim; and its dead zone, where it does nothing."),
    ("Right stick, up and down", "Looking up and down: its curve, 1 as far as it is pushed, more softer round its middle for fine aim; and its dead zone, where it does nothing."),
    ("Left stick, my speed", "From how far the left stick is pushed to how fast one goes: 1 as far as it is pushed; more, slower till it is pushed far; and its dead zone, where it does nothing."),
];

/// The controllers' sticks on foot (today's "Joystick curves"): a line each, opened below it to its curve drawn, its curve and its dead zone.
fn sticks(ui: &mut Ui, c: &mut Controls, pick: &mut Pick, seek: &Seek) -> bool {
    if !part(ui, pick, seek, 2, "Controllers' sticks", STICKS.iter().any(|(n, _)| seek.hit(n, &[]))) {
        return false;
    }
    let mut changed = false;
    for (k, named) in STICKS.iter().enumerate() {
        let l = &mut c.looks;
        let (curve, dead) = match k {
            0 => (&mut l.curve_x, &mut l.dead),
            1 => (&mut l.curve_y, &mut l.dead),
            _ => (&mut l.curve_walk, &mut l.dead_walk),
        };
        changed |= block(ui, seek, *named, &[], |ui| stick(ui, pick, k, curve, dead));
    }
    changed
}

/// A stick's line, opened below it: its curve drawn, its curve and its dead zone.
fn stick(ui: &mut Ui, pick: &mut Pick, k: usize, curve: &mut f64, dead: &mut f64) -> bool {
    let open = pick.open == Some(Open::Stick(k));
    let said = format!("Curve {:.1}, dead zone {:.0} %", *curve, *dead * 100.0);
    if line(ui, ui.available_width() - 2.6 * UNIT, &said, Some(open), false).clicked() {
        pick.open = if open { None } else { Some(Open::Stick(k)) };
    }
    if !open {
        return false;
    }
    dropdown(ui, |ui| {
        ui.horizontal(|ui| {
            let shown = (*curve, *dead);
            tune::curve(ui, 6.0 * UNIT, |v| stick_ask(-v, shown.0, shown.1), false, None);
            ui.add_space(UNIT);
            ui.vertical(|ui| {
                let mut moved = row_lit(ui, "Curve", "1 as far as it is pushed; more, softer round its middle.", false, |ui| bar64(ui, curve, [0.5, 4.0, 0.1], |v| format!("{v:.1}")));
                moved |= row_lit(ui, "Dead zone", "How far round its middle the stick does nothing, of its way: a stick at rest is never quite in its middle.", false, |ui| {
                    bar64(ui, dead, [0.0, 0.4, 0.01], |v| format!("{:.0} %", v * 100.0))
                });
                moved
            })
            .inner
        })
        .inner
    })
}

/// Flight's own settings, by name, and what each does.
const FLIGHT: [(&str, &str); 3] = [
    ("Keys to full", "How long a key or a button held takes to give all of its way, and to give it back once let go: 0 at once."),
    ("Mouse stick", "The mouse as a stick, for the axes bound to it: how far it goes from the middle of its circle to all of its way, px."),
    ("Mouse stick returns in", "In flight, the mouse as a stick comes back to the middle by itself as the mouse rests, most of the way in this time. 0: it stays where you leave it."),
];
/// What each way of going and turning does, said with its ways.
fn axis_help(axis: usize) -> String {
    if axis >= VIEW {
        return format!(
            "The view turned {} and {}, by a stick's or a controller's axes or by pairs of keys; the strongest wins. At a ship's controls it comes back once you let go; with Free view tapped on, it stays. What also flies the ship turns the view in free view alone. + Axis, then move one well over; + Keys, then press each way's in turn. Click an axis to tune it.",
            WAYS[axis][0].to_lowercase(),
            WAYS[axis][1].to_lowercase()
        );
    }
    format!(
        "Flying the jumper, {} and {}: its axes (a controller's, a stick's, a throttle's, or the mouse as a stick) and pairs of keys or buttons, one each way; the strongest wins. + Axis, then move one well over (a quarter of its way, from wherever it rests); + Keys, then press each way's in turn. Click an axis to tune it.",
        WAYS[axis][0].to_lowercase(),
        WAYS[axis][1].to_lowercase()
    )
}
fn axis_bound(c: &Controls, axis: usize) -> Vec<Bound> {
    c.binds.axes[axis]
        .iter()
        .flat_map(|b| match b {
            AxisBind::Keys(m, p) => [m, p].into_iter().flatten().cloned().map(Bound::Press).collect::<Vec<_>>(),
            AxisBind::Axis(s, _) => vec![Bound::Source(s.clone())],
        })
        .collect()
}
fn button_bound(c: &Controls, button: usize) -> Vec<Bound> {
    c.binds.buttons[button].iter().cloned().map(Bound::Press).collect()
}

/// Flight (today's "Flight"): keys to full, the mouse as a stick; each way of going and turning, each of the jumper's buttons; all back to the game's.
fn flight(ui: &mut Ui, c: &mut Controls, pick: &mut Pick, seek: &Seek) -> bool {
    // (Its reverse only once a throttle has its full range one way, as today's.)
    let full = c.binds.axes[0].iter().any(|b| matches!(b, AxisBind::Axis(_, t) if t.full));
    let buttons: Vec<usize> = (0..DISPLAYS).filter(|b| *b != sim::binds::REVERSE || full).chain(IN_FLIGHT).collect();
    let any = FLIGHT.iter().any(|(n, _)| seek.hit(n, &[])) || (0..VIEW).any(|a| seek.hit(AXES[a], &axis_bound(c, a))) || buttons.iter().any(|b| seek.hit(BUTTONS[*b], &button_bound(c, *b)));
    if !part(ui, pick, seek, 3, "Flight", any) {
        return false;
    }
    let b = &mut c.binds;
    let mut changed = setting(ui, seek, FLIGHT[0].0, FLIGHT[0].1, |ui| bar64(ui, &mut b.ramp, [0.0, 1.0, 0.05], |v| format!("{v:.2} s")));
    changed |= setting(ui, seek, FLIGHT[1].0, FLIGHT[1].1, |ui| bar64(ui, &mut b.mouse, [50.0, 1000.0, 10.0], |v| format!("{v:.0} px")));
    changed |= setting(ui, seek, FLIGHT[2].0, FLIGHT[2].1, |ui| bar64(ui, &mut b.recenter, [0.0, 5.0, 0.1], |v| if v > 0.0 { format!("{v:.1} s") } else { "Never".into() }));
    for (axis, name) in AXES[..VIEW].iter().enumerate() {
        let bound = axis_bound(c, axis);
        changed |= block(ui, seek, (name, &axis_help(axis)), &bound, |ui| axis_binds(ui, c, pick, axis));
    }
    for button in buttons {
        let bound = button_bound(c, button);
        changed |= block(ui, seek, (BUTTONS[button], BUTTON_HELP[button]), &bound, |ui| button_binds(ui, c, pick, button));
    }
    ui.add_space(0.5 * UNIT);
    if !seek.on() && look::button(ui, "Reset flight", true, false).clicked() {
        let d = Controls::default().binds;
        c.binds.buttons[..DISPLAYS].clone_from_slice(&d.buttons[..DISPLAYS]);
        IN_FLIGHT.iter().for_each(|b| c.binds.buttons[*b].clone_from(&d.buttons[*b]));
        c.binds.axes[..VIEW].clone_from_slice(&d.axes[..VIEW]);
        (c.binds.ramp, c.binds.mouse, c.binds.recenter) = (d.ramp, d.mouse, d.recenter);
        (pick.open, pick.slot, changed) = (None, None, true);
    }
    changed
}

/// The jumper's displays, at its controls: their key, the ways in the one in hand, each by itself; all back to the game's.
fn displays(ui: &mut Ui, c: &mut Controls, pick: &mut Pick, seek: &Seek) -> bool {
    let all = || (DISPLAYS..ORBIT).chain([ZOOM_IN, ZOOM_OUT, DISPLAY_BACK, TAB_LEFT, TAB_RIGHT, ON_LAND, NIGHT_VISION]);
    let any = all().any(|b| seek.hit(BUTTONS[b], &button_bound(c, b)));
    if !part(ui, pick, seek, 4, "The jumper's displays", any) {
        return false;
    }
    let mut changed = false;
    for button in all() {
        let bound = button_bound(c, button);
        changed |= block(ui, seek, (BUTTONS[button], BUTTON_HELP[button]), &bound, |ui| button_binds(ui, c, pick, button));
    }
    ui.add_space(0.5 * UNIT);
    if !seek.on() && look::button(ui, "Reset the displays", true, false).clicked() {
        let d = Controls::default().binds;
        all().for_each(|b| c.binds.buttons[b].clone_from(&d.buttons[b]));
        (pick.open, pick.slot, changed) = (None, None, true);
    }
    changed
}

/// What each of the jumper's buttons does (today's), then its displays'.
const BUTTON_HELP: [&str; 29] = [
    "In either pilot's seat: its engine on, or off; the rest of it stays powered. Off in the air, it falls as it was going until it is on again; off in space, it keeps the speed it had and drifts on, round the planet, the moon or the sun that holds it. On again, it is in the mode it had, hover or flight; in hover if it came to rest on the ground.",
    "In either pilot's seat, its engine on: hover, its pods in, its speeds low near the ground; or flight, its pods out, on ahead at its least speed by itself, faster with its throttle: up to 500 m/s low over the land, more the higher it climbs. In space, out of flight it goes to orbit: its pods in, it keeps the speed it had, and its ways push it gently, to fine-tune its path.",
    "A throttle with its full range one way (tune it, Full range): ahead, or back, each press, in hover. Bind a key, a button or an axis (pressed from half its way on): none by default.",
    "In either pilot's seat: its headlight on, or off.",
    "In either pilot's seat: its ramp raised, or lowered, as looking at it and pressing the use key does. Off the ground, in flight or in space, it asks first: press again within 4 seconds and it goes down.",
    "In any seat of it: held half a second, you stand up; in flight too, it goes on by itself. A controller's Y sits down too, and on foot uses what you look at.",
    "In either pilot's seat, held: the mouse looks round, its stick left where it is. Let go, the view comes back ahead; tapped, it goes on looking round till the next tap. In the other seats the mouse always does. A controller's button for it is clicked: its right stick looks round till the next click.",
    "In either pilot's seat. Tapped: the displays put away, or back; if something is wrong, the one that tells of it. Held: a ring in the middle; push the mouse towards one and let go to keep it. A controller's stick, or the ways in a display (the arrows, a hat), brings it out at once. A flight stick goes on flying meanwhile. The ship's power turned off on its own screen, this brings it back.",
    "In the display the keys are for: the row above. While a display is out, a key or a button that is also one of the jumper's is the display's; one that flies the jumper stays the flight's.",
    "In the display the keys are for: the row below. The mouse's wheel does both; in Reference Body, it brings it nearer or farther.",
    "In the display the keys are for: what is under the jumper, back along the way ahead, or the clear place before.",
    "In the display the keys are for: what is under the jumper, on along the way ahead, or the next clear place; where to go, the details of the place in hand shown, or put away. On the ship's display, its systems and its settings, both ways: less or more of the lights or the setting in hand; a door shut or open.",
    "In the display the keys are for: go to the place in hand, or no more (held on a mark of yours, the mark is taken off); turn the part of the jumper in hand on or off; mark the place under you, or be shown the way down to the clear place in hand. On the ship's own screen: open or close the list in hand, put lights out or back as they were, open or shut a door.",
    "Where to go, called or put away by itself: one list of every star, planet and moon, and on the world you are close to its gate, your marks and its places. Its filter, the funnel over it, takes any type out. Bind a key, a button or an axis: none by default.",
    "The jumper's own display, called or put away by itself: its power, its lights, its ramp. Bind a key, a button or an axis: none by default.",
    "Called or put away by itself. Near the ground: the land ahead, or the ground to land on. In space: the body whose pull holds you, a world, a moon or its star, how high you are over it and whether you stay up, come down or leave. Bind a key, a button or an axis: none by default.",
    "In either pilot's seat, seeing the jumper from outside (V): its HUD there, on or off. It stays as you leave it; the ship's display has it too, in its settings.",
    "In either pilot's seat, from outside (V), held: the mouse, the right stick or the arrows turn the view round the ship, which flies on as it was. Let go, it comes back behind; tapped, it stays till the next tap. The mouse's wheel brings it nearer or farther. A controller's button for it is clicked, on till the next click.",
    "In either pilot's seat, its HUD on: what it lays on the ground itself. Each press: all of it (where the jumper may set down, the ring sent out as Reference Body is called, what is written along rivers and ranges from high up); its landing outline alone; none. It stays as you leave it; the ship's display has it too, in its settings.",
    "In a display: the one the keys are for put away; on the ship's own screen, first out of the list one is in.",
    "Where to go's pages (its list; its filter, which says what types are listed), the ship's (how it stands, its systems, its settings), the options' pages, the map's levels: the one to the left. While one of those displays is out, a key or a button that also flies the jumper is this one's.",
    "The same, the one to the right.",
    "In either pilot's seat: whether the jumper keeps itself off the ground in flight mode, 7 m over the land and the treetops at least. Off, it goes where you point it, into the ground too; its mode is then amber on its HUD. It stays as you leave it; the ship's display has it too, in its settings.",
    "In either pilot's seat, Reference Body out: the land ahead, the ground to land on or the body you go round, seen from nearer, a step each press. The mouse's wheel does it too while the keys are for that display.",
    "The same, seen from farther, a step each press.",
    "In either pilot's seat, in space mode: the throttle gentler, or as it was. On, the jumper gains and loses speed a little at a time, the less the throttle is open the finer, to come to an orbit as you mean it; the HUD then says PRECISION in place of SPACE. It is off again once you leave space.",
    "In either pilot's seat, its HUD on: in the dark, the edges of hills and woods drawn over the land, in the ship's own colours. Nothing of it shows by day or in space. It stays as you leave it; the ship's display has it too, in its settings.",
    "In either pilot's seat of the Tel'tak, hovering: its landing gear in, or out, its skids and the panels of both its sides together, whatever its wings do. It is in in flight mode, and comes out by itself near the ground. Its hatch opens only once the gear is out, and is shut before the gear goes in.",
    "In either pilot's seat, its HUD on: where to go is what the ship's nose points at, a planet, a moon, a star, the gate, a mark of yours or a place of the land, the nearest to it. Pressed again on the same one: no more. A controller's A does it while no display is out.",
];

fn named(p: &Option<sim::binds::Press>, caps: &controls::Caps) -> String {
    p.clone().map_or("-".into(), |p| controls::bound_name(&Bound::Press(p), caps))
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
                    let text = waits.map_or_else(|| format!("{} / {}", named(minus, &pick.caps), named(plus, &pick.caps)), |w| format!("{}: press a key, a button or an axis...", WAYS[axis][w]));
                    if line(ui, wide, &text, None, waits.is_some()).clicked() {
                        pick.slot = if waits.is_some() { None } else { Some(ways[0]) };
                    }
                }
                AxisBind::Axis(source, _) => {
                    let open = pick.open == Some(Open::Bind(axis, bind));
                    if line(ui, wide, &controls::bound_name(&Bound::Source(source.clone()), &pick.caps), Some(open), false).clicked() {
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
        if look::button(ui, if waits && axis >= VIEW { "Move an axis..." } else if waits { "Move an axis or the mouse..." } else { "+ Axis" }, true, waits).clicked() {
            ask(pick, new);
        }
        if look::button(ui, "+ Keys", true, false).clicked() {
            pick.slot = controls::add_keys(c, axis);
            changed = true;
        }
    });
    changed
}

/// A button action's keys and buttons: a line each, pressed to bind it again, its cross; then + Key, button or axis.
fn button_binds(ui: &mut Ui, c: &mut Controls, pick: &mut Pick, button: usize) -> bool {
    let mut changed = false;
    let n = c.binds.buttons[button].len();
    for index in 0..n {
        let slot = Slot::Button { button, index };
        ui.horizontal(|ui| {
            let waits = pick.slot == Some(slot);
            let text = if waits { "Press a key, a button or an axis...".into() } else { controls::get(c, slot).map_or("-".into(), |b| controls::bound_name(&b, &pick.caps)) };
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
    if look::button(ui, if waits { "Press a key, a button or an axis..." } else { "+ Key, button or axis" }, true, waits).clicked() {
        ask(pick, new);
    }
    changed
}
