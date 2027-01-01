//! The options' pages: Game, Graphics, Sound, Controls, Interface. A row a setting: its name, its "?", what sets it; a page back to the
//! defaults from the options' head (`reset`). Each says if it changed anything.
use egui::{Rect, Sense, Ui, pos2, vec2};

use crate::controls::Controls;
use crate::look::{self, CYAN, LINE, TEXT, UNIT};

use crate::pick::Pick;
use crate::settings::{Api, Drawn, Edges, Game, Graphics, Interface, LIMITS, Level, Person, Range, SOUNDS, Settings, Sound, Through, Units, WIDES};
use crate::stored::Stored;
use crate::Page;

/// A setting's name column, so every setting's control starts at the same place; a row's height, room between rows.
pub(crate) const NAME: f32 = 17.0 * UNIT;
const ROW: f32 = 2.25 * UNIT;

/// A setting's row: its name in the name column, then what sets it; pointed at, what it does is told (`look::tell`, the box at the top right).
pub(crate) fn row<R>(ui: &mut Ui, name: &str, help: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    row_lit(ui, name, help, false, add)
}
/// A row, `lit`: found by a search, marked.
pub(crate) fn row_lit<R>(ui: &mut Ui, name: &str, help: &str, lit: bool, add: impl FnOnce(&mut Ui) -> R) -> R {
    let behind = ui.painter().add(egui::Shape::Noop);
    let r = ui.horizontal(|ui| {
        let (r, named) = ui.allocate_exact_size(vec2(NAME, ROW), Sense::hover());
        named.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, name));
        let g = ui.painter().layout(name.into(), look::read(1.0), if lit { CYAN } else { TEXT }, NAME - UNIT);
        ui.painter().galley(pos2(r.left() + 0.6 * UNIT, r.center().y - g.size().y / 2.0), g, TEXT);
        add(ui)
    });
    look::marked(ui, behind, r.response.rect, lit, name, help);
    r.inner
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
pub(crate) fn bar(ui: &mut Ui, v: &mut f32, range: [f32; 3], said: impl Fn(f32) -> String) -> bool {
    bar_sized(ui, v, range, (vec2(14.0 * UNIT, 1.1 * UNIT), look::read(1.0)), said)
}
/// The same, so big, its figure in that font.
pub(crate) fn bar_sized(ui: &mut Ui, v: &mut f32, [lo, hi, step]: [f32; 3], (size, font): (egui::Vec2, egui::FontId), said: impl Fn(f32) -> String) -> bool {
    const SEGMENTS: usize = 24;
    let (r, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let was = *v;
    response.widget_info(|| egui::WidgetInfo::slider(true, f64::from(was), ""));
    if let Some(p) = response.interact_pointer_pos().filter(|_| response.dragged() || response.clicked_by(egui::PointerButton::Primary)) {
        let t = ((p.x - r.left()) / r.width()).clamp(0.0, 1.0);
        *v = (lo + ((t * (hi - lo)) / step).round() * step).clamp(lo, hi);
    }
    let steps = crate::padded::stepped(ui, &response);
    if steps != 0.0 {
        *v = (lo + ((*v - lo) / step).round() * step + steps * step).clamp(lo, hi);
    }
    let share = (*v - lo) / (hi - lo);
    let w = r.width() / SEGMENTS as f32;
    for k in 0..SEGMENTS {
        let s = Rect::from_min_size(pos2(r.left() + k as f32 * w + 1.0, r.top()), vec2(w - 2.0, r.height()));
        let on = (k as f32 + 0.5) / SEGMENTS as f32 <= share;
        let c = if on { if response.hovered() { CYAN } else { look::faded(CYAN, 0.85) } } else { look::faded(LINE, 0.25) };
        ui.painter().rect_filled(s, 0.0, c);
    }
    ui.label(egui::RichText::new(said(*v)).font(font).color(TEXT));
    *v != was
}

/// A page's settings back to the game's own.
pub fn reset(page: Page, s: &mut Settings) {
    match page {
        // (The jumper's own are set in the jumper, on its display's settings: not this page's.)
        Page::Game => {
            let Game { brings, avoids, avoids_teltak, hud_outside, on_land, night_vision, night_dims, hud_light, world_names, orbit_lines, hud_sides, unlisted, .. } = s.game;
            s.game = Game { brings, avoids, avoids_teltak, hud_outside, on_land, night_vision, night_dims, hud_light, world_names, orbit_lines, hud_sides, unlisted, ..Game::default() };
        }
        Page::Graphics => s.graphics = Graphics::default(),
        Page::Sound => s.sound = Sound::default(),
        Page::Controls => s.controls = Stored::from(&Controls::default()),
        Page::Interface => s.interface = Interface::default(),
    }
}

/// A page; true if a setting changed.
pub fn page(ui: &mut Ui, page: Page, s: &mut Settings, pick: &mut Pick) -> bool {
    match page {
        Page::Game => game(ui, &mut s.game),
        Page::Graphics => graphics(ui, &mut s.graphics),
        Page::Sound => sound(ui, &mut s.sound),
        Page::Controls => crate::controls_page::page(ui, &mut s.controls, pick),
        Page::Interface => interface(ui, &mut s.interface),
    }
}

fn interface(ui: &mut Ui, i: &mut Interface) -> bool {
    let mut changed = false;
    look::heading(ui, "Menus");
    changed |= row(ui, "Menu background", "How much the menus' glass hides the game behind it: 0 % clear, 100 % solid.", |ui| {
        bar(ui, &mut i.glass, [0.0, 1.0, 0.05], |v| format!("{:.0} %", v * 100.0))
    });
    look::heading(ui, "In the view");
    changed |= row(ui, "Aiming dot", "How clear the dot in the middle of the view is, that shows what you aim at: 0 % none, 100 % as at first.", |ui| {
        bar(ui, &mut i.reticle, [0.0, 1.0, 0.05], |v| format!("{:.0} %", v * 100.0))
    });
    changed |= row(ui, "Outline what you can use", "On foot, a thin line goes round the door or the seat your use key would act on. What the key does there is said in the corner either way.", |ui| {
        choices(ui, &mut i.outlines, &[(true, "On"), (false, "Off")])
    });
    changed
}

fn game(ui: &mut Ui, g: &mut Game) -> bool {
    let mut changed = false;
    look::heading(ui, "Your person");
    changed |= row(ui, "You play", "Whom you play: a man or a woman, each with their own way of walking and their own eyes' height. Changed at once, wherever you are.", |ui| {
        choices(ui, &mut g.person, &[(Person::Man, "Man"), (Person::Woman, "Woman")])
    });
    changed |= row(ui, "Hide your body in first person", "Through your own eyes, on foot and in a seat, your body and hands are not drawn; your shadow still is. Seen from behind, you are there as ever.", |ui| {
        choices(ui, &mut g.bodiless, &[(false, "Off"), (true, "On")])
    });
    look::heading(ui, "The view");
    changed |= row(ui, "Width of the view", "How wide the view is, from its left edge to its right: on foot, through one's eyes and flying alike.", |ui| {
        bar(ui, &mut g.wide, [WIDES[0], WIDES[1], 0.5], |v| format!("{v:.0}°"))
    });
    changed |= row(
        ui,
        "Motion of the view",
        "For comfort: how much the view moves with what one does: one's head with one's steps; in the jumper, the seat as it turns and is pushed (in space, only as one steers), its tremble as the air presses on it, the view widening with speed. 100 % as the game has it; at 0 % the view is still, and the screens open and shut at once.",
        |ui| bar(ui, &mut g.motion, [0.0, 1.0, 0.05], |v| format!("{:.0} %", v * 100.0)),
    );
    changed |= row(
        ui,
        "Sun's rays and flares",
        "For comfort: the fine rays an eye sees round a bright sun; how much a red sun brightens the day as it flares, for some minutes. 100 % as they are, 0 % none. Seen with the new light alone (F1).",
        |ui| bar(ui, &mut g.rays, [0.0, 1.0, 0.05], |v| format!("{:.0} %", v * 100.0)),
    );
    look::heading(ui, "Units");
    changed |=
        row(ui, "Heights and distances", "In metres and kilometres, or in feet and miles.", |ui| choices(ui, &mut g.units, &[(Units::Metres, "Metres"), (Units::Feet, "Feet")]));
    changed
}

/// One of the graphics' parts: its name, what it does, its level.
type Part<'a> = (&'a str, &'a str, &'a mut Level);
/// A group of them under its heading; true if one was changed.
fn parts<const N: usize>(ui: &mut Ui, group: &str, parts: [Part; N]) -> bool {
    look::heading(ui, group);
    let levels = Level::ALL.map(|l| (l, l.name()));
    parts.into_iter().fold(false, |any, (name, help, level)| row(ui, name, help, |ui| choices(ui, level, &levels)) | any)
}
fn graphics(ui: &mut Ui, g: &mut Graphics) -> bool {
    let (mut changed, mut part) = (false, false);
    changed |= row(
        ui,
        "Graphics preset",
        "Quality against speed, all of Terrain, Nature and Water set at once: Low for a weak graphics card, Ultra for a strong one. Custom: they were set one by one.",
        |ui| {
            let mut q = g.quality;
            let c = choices(ui, &mut q, &Level::ALL.map(|l| (Some(l), l.name())));
            if q.is_none() {
                look::button(ui, "Custom", true, true);
            }
            if let (true, Some(l)) = (c, q) {
                g.at(l);
            }
            c
        },
    );
    let terrain: [Part; 4] = [
        ("Terrain detail", "How finely hills, mountains and coasts are shaped around you, and how far off they stay so.", &mut g.land),
        ("Terrain from the air", "How much finer the land is shaped as you climb, from 500 m up: up to 2 times at Low, 2.5 at Medium, 3 at High and Ultra.", &mut g.aloft),
        ("Ground textures", "How far around you the ground shows its grass, earth and stones up close.", &mut g.ground),
        ("Ground depth", "How far around you stones, cracks and ripples stand out of the ground: 6 m at Medium, 10 at High, 15 at Ultra. At Low the ground is flat, and you do not see down into clear ice.", &mut g.depth),
    ];
    part |= parts(ui, "Terrain", terrain);
    let nature: [Part; 2] = [
        ("Tree distance", "How far trees are drawn one by one: 3 km at Low, 5 at Medium, 6.5 at High, 8 at Ultra; past it, woods are painted on the land. And how far they are full models, for one 20 m tall: 60 m at Low, bushes sooner too, 100 at Medium, 150 at High and Ultra.", &mut g.trees),
        ("Grass distance", "How far the grass is drawn: 200 m at Low, 500 at Medium, 750 at High, 1 km at Ultra.", &mut g.grass),
    ];
    part |= parts(ui, "Nature", nature);
    look::heading(ui, "Water");
    part |= row(
        ui,
        "Surf on beaches",
        "Near you, waves run up the sand and drain off it, and the shore throws them back. Off, lighter for a weak graphics card: the sea keeps its waves, but none runs up the beach. Off at Low, on at Medium, High and Ultra.",
        |ui| choices(ui, &mut g.surf, &[(true, "On"), (false, "Off")]),
    );
    if part {
        (g.quality, changed) = (None, true);
    }
    look::heading(ui, "Display");
    changed |= row(ui, "Display mode", "The whole screen, at its own size, or a window (F11 switches too).", |ui| choices(ui, &mut g.full_screen, &[(true, "Full screen"), (false, "Window")]));
    changed |= row(
        ui,
        "Resolution",
        "How many points the world is drawn at, whatever the preset. Full: all your screen or your window has. At 1080p or 1440p on a larger screen the picture is a little softer, and the game much faster; the menus and the ship's displays stay as sharp.",
        |ui| choices(ui, &mut g.drawn, &Drawn::ALL.map(|d| (d, d.name()))),
    );
    changed |= row(ui, "Frame rate limit", "The most frames a second drawn, and so everything that moves; None, as many as the graphics card can.", |ui| {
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
    // (A page has its browser's WebGPU: nothing to choose.)
    if !cfg!(target_arch = "wasm32") {
        changed |= row(ui, "Graphics API", "How the game speaks to the graphics card: Direct3D 12 or Vulkan. Takes effect at the next start.", |ui| {
            choices(ui, &mut g.api, &[(Api::Direct3D12, "Direct3D 12"), (Api::Vulkan, "Vulkan")])
        });
    }
    changed
}

/// What it is heard through, a dropdown: found by itself, or one of them.
fn through(ui: &mut Ui, s: &mut Sound) -> bool {
    let was = s.through;
    let said = |t: String| egui::RichText::new(t).font(look::read(1.0));
    look::dropped(ui, egui::ComboBox::from_id_salt("heard through").selected_text(said(s.told())).width(20.0 * UNIT).height(16.0 * UNIT), |ui| {
        for (t, _) in Through::ALL.into_iter().zip(s.offered).filter(|(_, can)| *can) {
            if ui.selectable_label(t == s.through, said(t.name().to_string())).clicked() {
                s.through = t;
            }
        }
    });
    s.through != was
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
    let help = "Automatic: as your computer says the device is, and again when another is plugged in. Headphones: each sound placed round one as it would reach each ear. Speakers: each sound from where they stand in the room.";
    changed |= row(ui, "Heard through", help, |ui| through(ui, s));
    changed |= row(ui, "Loud and quiet", "Night: the loud brought nearer the quiet. Cinema: as far apart as in a film.", |ui| {
        choices(ui, &mut s.range, &[(Range::Night, "Night"), (Range::Normal, "Normal"), (Range::Cinema, "Cinema")])
    });
    changed
}
