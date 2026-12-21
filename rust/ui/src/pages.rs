//! The options' pages: Game, Graphics, Sound, Controls, Interface. A row a setting: its name, its "?", what sets it; a page back to the
//! defaults from the options' head (`reset`). Each says if it changed anything.
use egui::{Rect, Sense, Ui, pos2, vec2};

use crate::controls::{self, Controls};
use crate::look::{self, AMBER, CYAN, LINE, SECOND, TEXT, UNIT};
use crate::pick::Pick;
use crate::settings::{Api, Clock, Edges, Game, Graphics, Interface, LIMITS, Level, Range, SOUNDS, Settings, Sound, Units, WIDES};
use crate::stored::Stored;
use crate::Page;

const NAME: f32 = 13.0 * UNIT;

/// A setting's row: its name and its "?", then what sets it.
pub(crate) fn row<R>(ui: &mut Ui, name: &str, help: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(NAME, 1.6 * UNIT), Sense::hover());
        let g = ui.painter().layout(name.into(), look::read(1.0), TEXT, NAME - 1.6 * UNIT);
        let at = pos2(r.left(), r.center().y - g.size().y / 2.0);
        let end = at.x + g.size().x;
        ui.painter().galley(at, g, TEXT);
        ui.scope_builder(egui::UiBuilder::new().max_rect(Rect::from_center_size(pos2(end + 0.8 * UNIT, r.center().y), vec2(1.2 * UNIT, 1.2 * UNIT))), |ui| look::help(ui, help));
        add(ui)
    })
    .inner
}

/// One of some, side by side.
pub(crate) fn choices<T: Copy + PartialEq>(ui: &mut Ui, now: &mut T, each: &[(T, &str)]) -> bool {
    let mut changed = false;
    for (v, name) in each {
        if look::button(ui, name, true, *v == *now).clicked() && *v != *now {
            (*now, changed) = (*v, true);
        }
    }
    changed
}

/// A bar cut in segments, set by pointing along it; its figure beside it.
pub(crate) fn bar(ui: &mut Ui, v: &mut f32, [lo, hi, step]: [f32; 3], said: impl Fn(f32) -> String) -> bool {
    const SEGMENTS: usize = 24;
    let (r, response) = ui.allocate_exact_size(vec2(14.0 * UNIT, 1.1 * UNIT), Sense::click_and_drag());
    let was = *v;
    if let Some(p) = response.interact_pointer_pos().filter(|_| response.dragged() || response.clicked()) {
        let t = ((p.x - r.left()) / r.width()).clamp(0.0, 1.0);
        *v = (lo + ((t * (hi - lo)) / step).round() * step).clamp(lo, hi);
    }
    let share = (*v - lo) / (hi - lo);
    let w = r.width() / SEGMENTS as f32;
    for k in 0..SEGMENTS {
        let s = Rect::from_min_size(pos2(r.left() + k as f32 * w + 1.0, r.top()), vec2(w - 2.0, r.height()));
        let on = (k as f32 + 0.5) / SEGMENTS as f32 <= share;
        let c = if on { if response.hovered() { CYAN } else { look::faded(CYAN, 0.85) } } else { look::faded(LINE, 0.25) };
        ui.painter().rect_filled(s, 0.0, c);
    }
    ui.label(egui::RichText::new(said(*v)).font(look::read(1.0)).color(TEXT));
    *v != was
}

/// A page's settings back to the game's own.
pub fn reset(page: Page, s: &mut Settings) {
    match page {
        Page::Game => s.game = Game::default(),
        Page::Graphics => s.graphics = Graphics::default(),
        Page::Sound => s.sound = Sound::default(),
        Page::Controls => s.controls = Stored::from(&Controls::default()),
        Page::Interface => s.interface = Interface::default(),
    }
}

/// A page; true if a setting changed. `hour`: the hour where one is, and the one asked for if it is set here.
pub fn page(ui: &mut Ui, page: Page, s: &mut Settings, pick: &mut Pick, hour: (Option<f64>, &mut Option<f64>)) -> bool {
    match page {
        Page::Game => game(ui, &mut s.game, hour),
        Page::Graphics => graphics(ui, &mut s.graphics),
        Page::Sound => sound(ui, &mut s.sound),
        Page::Controls => controls_page(ui, &mut s.controls, pick),
        Page::Interface => interface(ui, &mut s.interface),
    }
}

fn interface(ui: &mut Ui, i: &mut Interface) -> bool {
    let mut changed = false;
    look::heading(ui, "Menus");
    changed |= row(ui, "Menu background", "How much the menus' glass hides the game behind it: 0 % clear, 100 % solid.", |ui| {
        bar(ui, &mut i.glass, [0.0, 1.0, 0.05], |v| format!("{:.0} %", v * 100.0))
    });
    changed
}

fn game(ui: &mut Ui, g: &mut Game, (hour, asked): (Option<f64>, &mut Option<f64>)) -> bool {
    let mut changed = false;
    look::heading(ui, "Time");
    changed |= row(
        ui,
        "The worlds' clock",
        "How fast the worlds' days go: 1x is real life, a second a second (their days are their own lengths); 10x, 60x and 300x faster; Held stops it where it is.",
        |ui| choices(ui, &mut g.clock, &Clock::ALL.map(|c| (c, c.name()))),
    );
    if let Some(h) = hour {
        row(ui, "The hour here", "Sets the hour of the world one is on, where one is; its clock goes on from there.", |ui| {
            let mut v = h.rem_euclid(24.0) as f32;
            if bar(ui, &mut v, [0.0, 23.75, 0.25], |v| {
                let m = (v * 60.0) as u32;
                format!("{:02}:{:02}", m / 60, m % 60)
            }) {
                *asked = Some(f64::from(v));
            }
        });
    }
    look::heading(ui, "The view");
    changed |= row(ui, "Width of the view", "How wide the view is, from its left edge to its right: on foot, through one's eyes and flying alike.", |ui| {
        bar(ui, &mut g.wide, [WIDES[0], WIDES[1], 0.5], |v| format!("{v:.0}°"))
    });
    changed |= row(
        ui,
        "Motion of the view",
        "For comfort: how much the view moves with what one does: one's head with one's steps, the views from the jumper behind it as it turns and speeds up. 100 % as the game has it; at 0 % the view is still, and the screens open and shut at once.",
        |ui| bar(ui, &mut g.motion, [0.0, 1.0, 0.05], |v| format!("{:.0} %", v * 100.0)),
    );
    look::heading(ui, "Units");
    changed |=
        row(ui, "Heights and distances", "In metres and kilometres, or in feet and miles.", |ui| choices(ui, &mut g.units, &[(Units::Metres, "Metres"), (Units::Feet, "Feet")]));
    changed
}

fn graphics(ui: &mut Ui, g: &mut Graphics) -> bool {
    let mut changed = false;
    look::heading(ui, "Quality");
    changed |=
        row(ui, "Quality", "Every part below set at once, quality against speed: Low for a weak graphics card, Ultra for a strong one. Custom: the parts set one by one.", |ui| {
            let mut q = g.quality;
            let c = choices(ui, &mut q, &[Level::Low, Level::Medium, Level::High, Level::Ultra].map(|l| (Some(l), l.name())));
            if q.is_none() {
                look::button(ui, "Custom", true, true);
            }
            if let (true, Some(l)) = (c, q) {
                g.at(l);
            }
            c
        });
    let levels = Level::ALL.map(|l| (l, l.name()));
    let parts: [(&str, &str, &mut Level); 4] = [
        ("Land", "How fine the land is drawn round one and how far off it stays fine: its hills' and its mountains' shape, its coasts.", &mut g.land),
        ("Ground up close", "How far round one the ground has its fine look, its grass, earth and stones painted on it, and how deep its stones and ripples seem.", &mut g.ground),
        ("Trees", "How far the trees are drawn one by one: 3 km at Low, 5 at Medium, 6.5 at High, 8 at Ultra; past it, their woods are painted.", &mut g.trees),
        ("Grass and small things", "How far the grass is drawn: 200 m at Low, 500 at Medium, 750 at High, 1 km at Ultra.", &mut g.grass),
    ];
    let mut part = false;
    for (name, help, level) in parts {
        part |= row(ui, name, help, |ui| choices(ui, level, &levels));
    }
    if part {
        (g.quality, changed) = (None, true);
    }
    look::heading(ui, "The screen");
    changed |= row(ui, "Window", "In a window, or the whole screen (F11 switches too).", |ui| choices(ui, &mut g.full_screen, &[(false, "Window"), (true, "Full screen")]));
    changed |= row(ui, "Frame limit", "The most frames a second drawn, and so everything that moves; None, as many as the graphics card can.", |ui| {
        choices(
            ui,
            &mut g.limit,
            &LIMITS.map(|l| (l, if l == 0 { "None" } else { ["30", "60", "90", "120", "144", "165", "240"][LIMITS.iter().position(|x| *x == l).unwrap_or(0)] })),
        )
    });
    changed |= row(
        ui,
        "Edge smoothing",
        "How the edges of what is drawn are smoothed: Off, sharp and stepped; Simple, each frame by itself; Several frames, the last frames' pictures joined, the smoothest (DLSS comes later).",
        |ui| choices(ui, &mut g.edges, &Edges::ALL.map(|e| (e, e.name()))),
    );
    changed |= row(ui, "Graphics API", "How the game speaks to the graphics card: Direct3D 12 or Vulkan. Takes effect at the next start.", |ui| {
        choices(ui, &mut g.api, &[(Api::Direct3D12, "Direct3D 12"), (Api::Vulkan, "Vulkan")])
    });
    changed
}

fn sound(ui: &mut Ui, s: &mut Sound) -> bool {
    let mut changed = false;
    look::heading(ui, "Volume");
    changed |= row(ui, "All of it", "The volume of every sound of the game.", |ui| bar(ui, &mut s.whole, [0.0, 1.0, 0.01], |v| format!("{:.0} %", v * 100.0)));
    for (k, name) in SOUNDS.iter().enumerate() {
        let help = [
            "The gate: its dialling, its chevrons, the kawoosh, the open wormhole, a trip through it.",
            "Each world's own: its wind, its water, its animals.",
            "The puddle jumper: its engines, its ramp, its lights, its seats.",
            "One's own steps on each ground.",
            "The menus and the map as they are used.",
        ][k];
        let v = &mut s.kinds[k];
        changed |= row(ui, name, help, |ui| bar(ui, v, [0.0, 1.0, 0.01], |v| format!("{:.0} %", v * 100.0)));
    }
    look::heading(ui, "Heard through");
    changed |= row(ui, "Heard through", "Headphones: each sound placed round one as it would reach each ear. Speakers: left and right alone, for sound in a room.", |ui| {
        choices(ui, &mut s.headphones, &[(true, "Headphones"), (false, "Speakers")])
    });
    changed |= row(ui, "Loud and quiet", "Night: the loud brought nearer the quiet. Cinema: as far apart as in a film.", |ui| {
        choices(ui, &mut s.range, &[(Range::Night, "Night"), (Range::Normal, "Normal"), (Range::Cinema, "Cinema")])
    });
    changed
}

fn controls_page(ui: &mut Ui, stored: &mut Stored, pick: &mut Pick) -> bool {
    let mut c = stored.controls();
    let mut changed = looking(ui, &mut c);
    changed |= sticks(ui, &mut c);
    changed |= flying(ui, &mut c);
    look::heading(ui, "Every key, button and stick");
    ui.horizontal(|ui| {
        ui.add(egui::TextEdit::singleline(&mut pick.search).hint_text("Search by name").desired_width(14.0 * UNIT).font(look::read(1.0)));
        let label = if pick.find { "Press a key or a button..." } else { "Find by pressing" };
        if look::button(ui, label, true, pick.find).clicked() {
            (pick.find, pick.slot) = (true, None);
        }
        if let Some(f) = &pick.found {
            ui.label(egui::RichText::new(format!("What {} does", controls::bound_name(f))).color(AMBER));
            if look::button(ui, "Show all", true, false).clicked() {
                pick.found = None;
            }
        }
    });
    changed |= list(ui, &mut c, pick);
    look::heading(ui, "Devices");
    crate::tune::devices(ui, &pick.pads);
    if changed {
        *stored = Stored::from(&c);
    }
    changed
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
fn looking(ui: &mut Ui, c: &mut Controls) -> bool {
    let l = &mut c.looks;
    look::heading(ui, "Looking round");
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

/// A controller's sticks on foot (today's "Joystick curves"): each curve drawn, from how far the stick is pushed to what it gives.
fn sticks(ui: &mut Ui, c: &mut Controls) -> bool {
    let l = &mut c.looks;
    look::heading(ui, "Controllers' sticks");
    let dead = l.dead;
    let drawn = |ui: &mut Ui, k: f64, dead: f64| crate::tune::curve(ui, 2.4 * UNIT, |v| sim::binds::stick_ask(-v, k, dead), false, None);
    let mut changed = false;
    let curves: [(&str, &str, &mut f64, f64); 3] = [
        ("Right stick, across", "Its curve, turning left and right: 1 as far as it is pushed; more, softer round its middle for fine aim.", &mut l.curve_x, dead),
        ("Right stick, up and down", "Its curve, looking up and down: 1 as far as it is pushed; more, softer round its middle for fine aim.", &mut l.curve_y, dead),
        ("Left stick, my speed", "From how far the left stick is pushed to how fast one goes: 1 as far as it is pushed; more, slower till it is pushed far.", &mut l.curve_walk, 0.0),
    ];
    for (name, help, k, dead) in curves {
        changed |= row(ui, name, help, |ui| {
            let moved = bar64(ui, k, [0.5, 4.0, 0.1], |v| format!("{v:.1}"));
            drawn(ui, *k, dead);
            moved
        });
    }
    changed |= row(ui, "Right stick, dead zone", "How far round its middle the right stick does nothing, of its way: a stick at rest is never quite in its middle.", |ui| {
        bar64(ui, &mut l.dead, [0.0, 0.4, 0.01], |v| format!("{:.0} %", v * 100.0))
    });
    changed
}

/// Flying the jumper: how its keys ramp, the mouse as its stick.
fn flying(ui: &mut Ui, c: &mut Controls) -> bool {
    let b = &mut c.binds;
    look::heading(ui, "Flying the jumper");
    let mut changed = row(ui, "Keys to full", "How long a key or a button held takes to give all of its way, and to give it back once let go: 0 at once.", |ui| {
        bar64(ui, &mut b.ramp, [0.0, 1.0, 0.05], |v| format!("{v:.2} s"))
    });
    changed |= row(ui, "Mouse as the jumper's stick", "Flying the jumper, the mouse is its stick: how far it is moved for the stick to go all its way, px. Less: a quicker stick.", |ui| {
        bar64(ui, &mut b.mouse, [50.0, 1000.0, 10.0], |v| format!("{v:.0} px"))
    });
    changed |= row(ui, "Back to the middle", "How soon the mouse's stick comes back to its middle by itself when the mouse rests, s; 0: it stays where it is left.", |ui| {
        bar64(ui, &mut b.recenter, [0.0, 5.0, 0.1], |v| if v > 0.0 { format!("{v:.1} s") } else { "Never".into() })
    });
    changed
}

/// A slot's button: what it holds, or what it waits for; pressed, it waits.
fn slot_button(ui: &mut Ui, c: &Controls, pick: &mut Pick, slot: controls::Slot) {
    let waits = pick.slot == Some(slot);
    let words = match (waits, controls::get(c, slot)) {
        (true, _) if controls::takes_axis(slot) => "Move a stick or the mouse...".into(),
        (true, _) => "Press...".into(),
        (false, Some(b)) => controls::bound_name(&b),
        (false, None) => "+".into(),
    };
    if look::button(ui, &words, true, waits).clicked() {
        (pick.slot, pick.find) = (Some(slot), false);
    }
}

/// An axis's binds: each with its slots, a stick's tuning opened, each taken off by its cross; a stick or a pair of keys added.
fn axis_binds(ui: &mut Ui, c: &mut Controls, pick: &mut Pick, axis: usize) -> bool {
    use controls::Slot;
    let mut changed = false;
    let mut drop = None;
    for (bind, b) in c.binds.axes[axis].clone().iter().enumerate() {
        match b {
            sim::binds::AxisBind::Keys(..) => {
                slot_button(ui, c, pick, Slot::AxisKey { axis, bind, plus: false });
                slot_button(ui, c, pick, Slot::AxisKey { axis, bind, plus: true });
            }
            sim::binds::AxisBind::Axis(..) => {
                slot_button(ui, c, pick, Slot::Axis { axis, bind });
                let open = pick.open == Some((axis, bind));
                if look::button(ui, "Tune", true, open).clicked() {
                    pick.open = if open { None } else { Some((axis, bind)) };
                }
            }
        }
        if look::button(ui, "×", true, false).on_hover_text("Take it off").clicked() {
            drop = Some(bind);
        }
    }
    if let Some(bind) = drop {
        controls::drop_bind(c, axis, bind);
        (pick.open, pick.slot, changed) = (None, None, true);
    }
    slot_button_new(ui, pick, controls::new_axis(c, axis), "+ Stick");
    if look::button(ui, "+ Keys", true, false).clicked() {
        pick.slot = controls::add_keys(c, axis);
        changed = true;
    }
    changed
}

/// The button that adds a stick to an axis: it waits for one moved.
fn slot_button_new(ui: &mut Ui, pick: &mut Pick, slot: controls::Slot, words: &str) {
    let waits = pick.slot == Some(slot);
    if look::button(ui, if waits { "Move a stick or the mouse..." } else { words }, true, waits).clicked() {
        (pick.slot, pick.find) = (Some(slot), false);
    }
}

/// The list: a row each, its group's heading before it, each place it is bound to a button; one pressed waits for a key, a button or a stick. An
/// axis's stick is tuned below its row, once opened. Says if it changed anything itself.
fn list(ui: &mut Ui, c: &mut Controls, pick: &mut Pick) -> bool {
    let search = pick.search.to_lowercase();
    let rows = controls::rows(c);
    let mut group = "";
    let mut changed = false;
    for row in &rows {
        let bound: Vec<Option<controls::Bound>> = row.slots.iter().map(|s| controls::get(c, *s)).collect();
        if !search.is_empty() && !row.name.to_lowercase().contains(&search) && !row.group.to_lowercase().contains(&search) {
            continue;
        }
        if pick.found.as_ref().is_some_and(|f| !bound.iter().flatten().any(|b| b == f)) {
            continue;
        }
        if row.group != group {
            group = row.group;
            ui.label(egui::RichText::new(group).font(look::read(0.9)).color(SECOND));
        }
        ui.horizontal_wrapped(|ui| {
            ui.add_sized(vec2(NAME, 1.6 * UNIT), egui::Label::new(egui::RichText::new(row.name).color(TEXT)).truncate());
            if let Some(axis) = row.axis {
                changed |= axis_binds(ui, c, pick, axis);
                return;
            }
            for slot in &row.slots {
                slot_button(ui, c, pick, *slot);
                if let controls::Slot::Button { button, index } = *slot
                    && index < c.binds.buttons[button].len()
                    && look::button(ui, "×", true, false).on_hover_text("Take it off").clicked()
                {
                    controls::set(c, *slot, None);
                    (pick.slot, changed) = (None, true);
                }
            }
        });
        if let Some((axis, bind)) = pick.open.filter(|o| Some(o.0) == row.axis) {
            let now = match c.binds.axes[axis].get(bind) {
                Some(sim::binds::AxisBind::Axis(source, _)) => crate::tune::now_of(source, &pick.pads),
                _ => None,
            };
            if let Some(t) = controls::tuning(c, axis, bind) {
                changed |= crate::tune::tune(ui, t, axis == 0, now);
            }
        }
    }
    changed
}
