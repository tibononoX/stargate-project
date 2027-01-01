//! The View tab: the world's picture as the game draws it, the game's overlays over it, its keys behind the "?" of its bottom right corner; under it,
//! the day bar (`editor::day`).
use egui::{Align2, Color32, Rect, Sense, pos2, vec2};
use ui::help::{Key, Page, Part, Verb};
use ui::look;

use crate::tab::{Bare, Group, Host, Tab};

pub struct Seen {
    /// The world's seed in its top right corner.
    seed: crate::editor::seed::Seed,
}

/// The keys told behind the "?" of the view's corner: flying, on foot, in a viewer's view.
pub const HINTED: [&[Key]; 9] = [FLYING, ON_FOOT, ROUND, MODEL, PLANET, GROUND, HEARD, LIVED, RIDDEN];

const FLYING: &[Key] = &[
    Key { key: "Right mouse", verb: Verb::Hold, does: "Look round" },
    Key { key: "W A S D", verb: Verb::Press, does: "Fly; Space up, Ctrl down, Shift faster" },
    Key { key: "Wheel", verb: Verb::Turn, does: "Speed; in orbit, nearer or farther" },
    Key { key: "C", verb: Verb::Press, does: "Next camera: fly, reference, orbit" },
    Key { key: "F6", verb: Verb::Press, does: "On foot" },
];
/// A viewer's view, its eye turned round a spot.
pub const ROUND: &[Key] = &[
    Key { key: "Left mouse", verb: Verb::Hold, does: "Turn round" },
    Key { key: "Right mouse", verb: Verb::Hold, does: "Move over the ground" },
    Key { key: "Wheel", verb: Verb::Turn, does: "Nearer, farther" },
    Key { key: "W A S D", verb: Verb::Press, does: "Move over the ground" },
];
/// The Model Viewer's, round a model alone.
const MODEL: &[Key] = &[
    Key { key: "Left mouse", verb: Verb::Hold, does: "Turn round" },
    Key { key: "Right mouse", verb: Verb::Hold, does: "Slide" },
    Key { key: "Wheel", verb: Verb::Turn, does: "Nearer, farther" },
    Key { key: "W A S D", verb: Verb::Press, does: "Slide" },
];
/// The Planet Viewer's planet's.
const PLANET: &[Key] = &[Key { key: "Left mouse", verb: Verb::Hold, does: "Turn it round" }, Key { key: "Wheel", verb: Verb::Turn, does: "Nearer, farther" }];
/// The Texture Viewer's piece of ground's.
const GROUND: &[Key] = &[
    Key { key: "Left mouse", verb: Verb::Hold, does: "Turn round" },
    Key { key: "Right mouse", verb: Verb::Hold, does: "Slide" },
    Key { key: "Wheel", verb: Verb::Turn, does: "Nearer, farther" },
];
/// The Wormhole Viewer's trip's.
const RIDDEN: &[Key] = &[
    Key { key: "Space", verb: Verb::Press, does: "Play it, or hold it" },
    Key { key: "Left, Right", verb: Verb::Press, does: "A frame back, or on" },
    Key { key: "Home", verb: Verb::Press, does: "From its start" },
    Key { key: "Left mouse", verb: Verb::Hold, does: "On its bar: to any moment" },
    Key { key: "Right mouse", verb: Verb::Hold, does: "On its bar: that piece, over and over" },
    // (By the gate; the last for an eye put anywhere.)
    Key { key: "Either mouse", verb: Verb::Hold, does: "At the water: look round" },
    Key { key: "W A S D", verb: Verb::Press, does: "Fly the eye put there; E up, Q down, Shift faster" },
];
/// The Audio Tuner's place's.
const HEARD: &[Key] = &[
    Key { key: "Left mouse", verb: Verb::Hold, does: "Turn one's head" },
    Key { key: "Right mouse", verb: Verb::Hold, does: "Move one's ear over the land" },
    Key { key: "Wheel", verb: Verb::Turn, does: "How far the map reaches" },
    Key { key: "W A S D", verb: Verb::Press, does: "Walk, where one looks" },
    Key { key: "1 to 4", verb: Verb::Press, does: "Dawn, noon, dusk, midnight" },
    Key { key: "Space", verb: Verb::Press, does: "Silence it, or hear it again" },
];
/// Its map's, beside the world one flies.
const LIVED: &[Key] = &[
    Key { key: "Wheel", verb: Verb::Turn, does: "How far the map reaches" },
    Key { key: "Space", verb: Verb::Press, does: "Silence it, or hear it again" },
];
const ON_FOOT: &[Key] = &[
    Key { key: "Click", verb: Verb::Press, does: "Catch the mouse" },
    Key { key: "Esc", verb: Verb::Press, does: "Free it" },
    Key { key: "F", verb: Verb::Press, does: "Use what is looked at" },
    Key { key: "F6", verb: Verb::Press, does: "Fly again" },
];

impl Tab for Seen {
    const NAME: &'static str = "View";
    const GROUP: Group = Group::Editor;
    const HELP: Page = Page {
        about: "The world as the game draws, lights and hears it, its overlays on it. Flying first; F6 puts the character down.",
        parts: &[
            Part {
                name: "Its views",
                does: "The world's; the Nature Viewer's and the Model Viewer's own once each is open, another copy of the world: round a patch of its woods, round what stands by its gate; the Planet Viewer's planet; the Texture Viewer's piece of ground; the Audio Tuner's place, heard, seen from above; the Wormhole Viewer's trip, in and out by the gate of this world. The one shown alone runs.",
            },
            Part {
                name: "Its seed",
                does: "In its top right corner: the world it runs, as --world takes it. Typed over, Enter opens that world in place; Roll new, a world drawn at random, not while one opens. Over the view meanwhile, its steps and a bar, till its land, its trees and its light are in: the view takes no key and no mouse till then, the rest of the editor does. Every tab follows it.",
            },
            Part { name: "The picture", does: "The game's own scene, drawn by its passes into a picture of the view's size, settled 0.3 s after a resize." },
            Part { name: "The overlays", does: "The game's own: the address book over the dial, the aim and the compass on foot." },
            Part { name: "Its controls", does: "Behind the \"?\" in its bottom right corner, shown while it is pointed at: what the keys and the mouse do in the view shown; seated, or by a door, what they do there." },
            Part {
                name: "The day bar",
                does: "Under the view: one day of the world's own clock, 0 to 24 h. Dragged or clicked, the world's clock goes there at once; ‹ › a day sooner or later, the hour kept.",
            },
        ],
        keys: &[
            Key { key: "Right mouse", verb: Verb::Hold, does: "Look round" },
            Key { key: "W A S D", verb: Verb::Press, does: "Fly; Space up, Ctrl down, Shift faster" },
            Key { key: "Wheel", verb: Verb::Turn, does: "Speed; in orbit, nearer or farther" },
            Key { key: "C", verb: Verb::Press, does: "Flying, the next camera: fly (where one looks), reference (over a planet or moon as over its ground), orbit (round one)" },
            Key { key: "F6", verb: Verb::Press, does: "On foot, or flying again" },
            Key { key: "Click", verb: Verb::Press, does: "On foot: catch the mouse" },
            Key { key: "Esc", verb: Verb::Press, does: "Free the mouse; the address book's search cleared, then shut" },
            Key { key: "F", verb: Verb::Press, does: "On foot: use what is looked at (the DHD, the jumper's door, its seat)" },
            Key { key: "PageUp", verb: Verb::Press, does: "An hour later; PageDown sooner" },
            Key {
                key: "Left mouse",
                verb: Verb::Hold,
                does: "The Nature Viewer's view and the Model Viewer's: held, the mouse turns round what is shown; the right held, moves over the ground (slides a model alone) as W A S D; the wheel nearer",
            },
            Key { key: "Space", verb: Verb::Press, does: "The Audio Tuner's place: silenced, or heard again" },
            Key { key: "1 to 4", verb: Verb::Press, does: "The Audio Tuner's place: at dawn, noon, dusk, midnight" },
            Key { key: "Left, Right", verb: Verb::Press, does: "The Wormhole Viewer's trip, that Space plays or holds: a frame back, or on" },
            Key { key: "Home", verb: Verb::Press, does: "The Wormhole Viewer's trip: from its start" },
            Key { key: "Either mouse", verb: Verb::Hold, does: "The Wormhole Viewer, at the water: look round" },
            Key { key: "W A S D", verb: Verb::Press, does: "The Wormhole Viewer, an eye put anywhere: fly it; E up, Q down, Shift faster" },
        ],
    };

    fn opened(_: &mut Host<'_>, _: Option<&serde_json::Value>) -> Seen {
        Seen { seed: crate::editor::seed::Seed::default() }
    }

    fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        let whole = ui.max_rect();
        let ppp = ui.ctx().pixels_per_point();
        ui.allocate_rect(whole, Sense::hover());
        let (r, strip) = parted(whole);
        let px = |v: f32| (v * ppp).round().max(0.0) as u32;
        for v in host.views.each() {
            (v.rect, v.corner) = (None, None);
        }
        host.views.follow();
        let lit = host.views.lit;
        for v in host.views.each() {
            v.lit.unwrap_or(lit).told(v);
        }
        // (The Planet Viewer's planet, in place of a world's view: the whole of it, no day bar.)
        if host.views.shown == crate::views::Shown::Planet {
            let crate::views::Views { planet, world, .. } = &mut *host.views;
            if let Some(planet) = planet {
                planet.beat(ui.ctx(), host.pool, world);
                planet.ui(ui, whole);
                hints(ui, whole, &told(PLANET));
                let _ = self.seed.ui(ui, (host.views, host.pool), crate::editor::seed::corner(whole, None));
                return;
            }
        }
        let making = host.views.making();
        let loading = host.views.loading();
        if textures(ui, host.views, whole, loading) {
            hints(ui, whole, &told(GROUND));
            let _ = self.seed.ui(ui, (host.views, host.pool), crate::editor::seed::corner(whole, None));
            return;
        }
        if sounds(ui, host.views, whole) {
            if let Some(s) = &mut host.views.sounds {
                about(ui, s, whole);
                s.ground.taken.push(crate::editor::seed::corner(whole, None));
            }
            let _ = self.seed.ui(ui, (host.views, host.pool), crate::editor::seed::corner(whole, None));
            return;
        }
        if wormhole(ui, host.views, (r, strip), px) {
            let _ = self.seed.ui(ui, (host.views, host.pool), crate::editor::seed::corner(r, None));
            return;
        }
        // (What the Spaceship editor tells of its ship.)
        let over = (host.views.shown == crate::views::Shown::Ship).then(|| std::mem::take(&mut host.views.over_ship));
        let view = host.views.shown();
        view.rect = (!making).then_some([px(r.left()), px(r.top()), px(r.width()), px(r.height())]);
        let p = ui.painter_at(r);
        p.rect_filled(r, 0.0, look::GROUND);
        match view.lent.filter(|_| !making) {
            // (Its first row the lowest: drawn upside down.)
            Some(_) => {
                let flipped = Rect::from_min_max(pos2(0.0, 1.0), pos2(1.0, 0.0));
                p.image(egui::TextureId::User(view.ids[0]), r, flipped, Color32::WHITE);
                p.image(egui::TextureId::User(view.ids[1]), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            }
            None => {
                p.text(r.center(), Align2::CENTER_CENTER, "MAKING THE WORLD…", look::titled(0.9), look::SECOND);
            }
        }
        if let Some(o) = over.filter(|_| loading.is_none()) {
            o.ui(&p, r, view);
        }
        if let Some(l) = loading {
            ui::loading::drawn(ui.painter(), &desk::loading::shown(l), r, (ui.input(|i| i.time), false));
        }
        let keys = if view.orbits() {
            if view.orbit.as_ref().is_some_and(|o| o.alone.is_some()) { MODEL } else { ROUND }
        } else if view.flown.walks || view.flown.seated {
            ON_FOOT
        } else {
            FLYING
        };
        // (None over a world being opened.)
        if loading.is_none() {
            hints(ui, r, &now(view, keys));
        }
        let c = crate::editor::seed::corner(r, view.compass(r).filter(|_| loading.is_none()));
        view.corner = Some([px(c.left()), px(c.top()), px(c.width()), px(c.height())]);
        crate::editor::day::ui(ui, strip, Some(view), loading.is_some());
        let _ = self.seed.ui(ui, (host.views, host.pool), c);
    }

    fn bare(_: &Bare<'_>) -> Option<Seen> {
        Some(Seen { seed: crate::editor::seed::Seed::default() })
    }
    /// The first world's loading screen, where the world will be.
    fn ui_bare(&mut self, ui: &mut egui::Ui, bare: &Bare<'_>) {
        let (r, strip) = parted(ui.max_rect());
        ui::loading::drawn(ui.painter(), &desk::loading::shown(bare.loading), r, (ui.input(|i| i.time), false));
        crate::editor::day::ui(ui, strip, None, true);
    }
}

/// The Texture Viewer's piece of ground, in place of a world's view: the whole of it, no day bar (its light is its own). True: it is shown.
fn textures(ui: &mut egui::Ui, views: &mut crate::views::Views, whole: Rect, loading: Option<desk::loading::Loading>) -> bool {
    let shown = views.shown == crate::views::Shown::Textures;
    let crate::views::Views { textures, world, .. } = views;
    let Some(t) = textures else { return false };
    t.rect = None;
    if !shown {
        return false;
    }
    t.ui(ui, whole);
    // (Its world's ground not painted yet: that world drawn under it till it is, or it would wait for ever.)
    if t.waits_for_its_world() {
        world.rect = t.rect;
    }
    if let Some(l) = loading {
        ui::loading::drawn(ui.painter(), &desk::loading::shown(l), whole, (ui.input(|i| i.time), false));
    }
    true
}

/// The Wormhole Viewer's trip, in the world's own picture and nothing of the game's over it, its bar in the day's place. True: it is shown.
fn wormhole(ui: &mut egui::Ui, views: &mut crate::views::Views, (r, strip): (Rect, Rect), px: impl Fn(f32) -> u32) -> bool {
    let (loading, making) = (views.loading(), views.making());
    let shown = views.shown == crate::views::Shown::Wormhole;
    let crate::views::Views { wormhole, world, .. } = views;
    let Some(w) = wormhole else { return false };
    w.rect = None;
    if !shown {
        return false;
    }
    world.rect = (!making).then_some([px(r.left()), px(r.top()), px(r.width()), px(r.height())]);
    w.rect = world.rect;
    let p = ui.painter_at(r);
    p.rect_filled(r, 0.0, look::GROUND);
    if world.lent.is_some() && !making {
        p.image(egui::TextureId::User(world.ids[0]), r, Rect::from_min_max(pos2(0.0, 1.0), pos2(1.0, 0.0)), Color32::WHITE);
    }
    match loading {
        Some(l) => ui::loading::drawn(ui.painter(), &desk::loading::shown(l), r, (ui.input(|i| i.time), false)),
        None => {
            if !ui.ctx().egui_wants_keyboard_input() {
                crate::wormhole::bar::keys(ui, w);
            }
            crate::wormhole::water::hands(ui, r, w);
            hints(ui, r, &told(if !w.is_wet() { &RIDDEN[..5] } else if w.water.seen == crate::wormhole::water::Seen::Put { RIDDEN } else { &RIDDEN[..6] }));
        }
    }
    crate::wormhole::bar::ui(ui, strip, w, loading.is_some());
    true
}

/// The Audio Tuner's place, in place of a world's view (its hour is its own). True: it is shown.
fn sounds(ui: &mut egui::Ui, views: &mut crate::views::Views, whole: Rect) -> bool {
    let loading = views.loading();
    let shown = views.shown == crate::views::Shown::Sounds;
    let crate::views::Views { sounds, world, .. } = views;
    let Some(s) = sounds else { return false };
    s.rect = None;
    if !shown {
        return false;
    }
    s.ui(ui, whole, (&*world, true));
    if let Some(l) = loading {
        ui::loading::drawn(ui.painter(), &desk::loading::shown(l), whole, (ui.input(|i| i.time), false));
    }
    true
}

/// Over the tuner's map in `r`: what its keys do, behind its "?", and where else it may be drawn.
pub fn about(ui: &egui::Ui, s: &mut crate::sounds::Sounds, r: Rect) {
    let mark = hints(ui, s.over(r), &told(if s.lives() { LIVED } else { HEARD }));
    s.ground.taken = vec![s.moves(ui, mark)];
}

/// The View's rectangle: the world's picture over the day bar.
fn parted(whole: Rect) -> (Rect, Rect) {
    let y = whole.bottom() - crate::editor::day::HIGH * look::UNIT;
    (Rect::from_min_max(whole.min, pos2(whole.right(), y)), Rect::from_min_max(pos2(whole.left(), y), whole.max))
}

/// A key as it is told: "Hold", "F", what it does.
type Told<'a> = (Verb, &'a str, &'a str);
fn told(keys: &[Key]) -> Vec<Told<'_>> {
    keys.iter().map(|k| (k.verb, k.key, k.does)).collect()
}
/// A "?" in a rectangle's bottom right corner; pointed at, the keys over it, flat, one above the other (the owner, 2026-12-24: "In the AE, hide the control
/// tips under a ? display on hover"). Where it is drawn, with them while they show.
pub fn hints(ui: &egui::Ui, r: Rect, keys: &[Told<'_>]) -> Rect {
    let u = look::UNIT;
    let mark = Rect::from_center_size(pos2(r.right() - 1.4 * u, r.bottom() - 1.4 * u), egui::Vec2::splat(1.6 * u));
    let response = ui.interact(mark, ui.scope_id().with("the controls"), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "The controls"));
    let (p, lit) = (ui.painter_at(r), response.contains_pointer());
    // (Over what may be snow: on a dark plate, as the seed's.)
    let dark = Color32::from_black_alpha(150);
    p.circle_filled(mark.center(), 0.7 * u, dark);
    look::asked(&p, mark.center(), lit);
    if !lit || keys.is_empty() {
        return mark;
    }
    let plate = p.add(egui::Shape::Noop);
    let mut at = pos2(mark.right() - 0.6 * u, mark.top() - 1.2 * u);
    let mut there = Rect::from_min_max(at, at);
    for (verb, key, does) in keys.iter().rev() {
        let left = look::hinted(&p, at, verb.word(), key, does, 0.85);
        there = there.union(Rect::from_min_max(pos2(left, at.y - 0.6 * u), pos2(at.x, at.y + 0.6 * u)));
        at -= vec2(0.0, 1.7 * u);
    }
    let there = there.expand(0.6 * u);
    p.set(plate, egui::Shape::rect_filled(there, 3.0, Color32::from_black_alpha(215)));
    there.union(mark)
}
/// What the keys do in a world's view now: those the game says of where one is (seated, at a door), then the editor's own.
fn now<'a>(view: &'a crate::view::View, own: &'a [Key]) -> Vec<Told<'a>> {
    let game: Vec<Told<'_>> = view.screened.keys().iter().map(|(v, k, d)| (*v, k.as_str(), *d)).collect();
    let shut = view.booked().then_some((Verb::Press, "Esc", "Close the address book"));
    // (Seated, its own say all; on foot, what F does to what is looked at in place of what it does in general.)
    let own = told(if view.flown.seated { &[] } else { own }).into_iter().filter(|o| !game.iter().chain(&shut).any(|g| g.1 == o.1)).collect::<Vec<_>>();
    own.into_iter().chain(game.iter().copied().rev()).chain(shut).collect()
}
