//! What today's Play in 3D tells the graphics card as it draws its puddle jumper (today's `tuner/ships/glShip.ts` `ShipRenderer.inWorld`: `prepare`,
//! `cast`, `drawIn`, `whole`, `pass`), call by call in today's order, every uniform by today's name, as plain data (the gate's way). One program
//! draws all of it (today's `WORLD_VS`, `WORLD_FS`), told by `u_pass` what a call is: 0 its solid parts lit, 2 its panes, 3 its depth alone (from
//! the sun, or into one of the scene's shadow maps), 4 a glow. A frame: `prepare` once (its picture from the sun drawn again only when what it
//! holds has changed), `cast` into each of the scene's shadow maps that it reaches, `draw_in` into the view.
//! Its meshes (`Part`): each as `mesh::indexed` gives it, the corners once (16 floats each, 64 bytes: place `vec3` at 0, the way it faces `vec3` at
//! 1, colour `vec3` at 2, `vec4` at 3, `vec3` at 4, all floats) and its triangles' corners (32 bits each), drawn as triangles, all of them, once.
//! Sums in 64 bits as today's, made 32 where today's hands a number to the card; whole numbers (`u_pass`, `u_zero`, the pictures' units) told as
//! the floats that are the same. Held to today's to the bit: `tests/jumper_told.rs`.
//! Not told here: what every program of the scene is told of its light, air and shadows (the world's block, the gate's lamps', the flashlight's:
//! `WORLD_CORNER_GLSL`, `LAND_SEEN_GLSL`, `GATE_LAMPS_GLSL` read them); the glyphs' picture (`glyphs`: its outlines and where they go, the
//! filling is the browser's own).
pub mod placed;
pub mod said;

use super::controls::DIMMERS;
use crate::teltak::moves::{parted, place_of};
use super::hull::{ALL, Jumper, NONE, Seen, leaf_at, pod_at, seen};
use super::pods::{PodPart, Ways, across};
use super::ramp::{REAR_SUNK, door, hinge, ramp_at, rear_surface};
use super::relief::{least, most};
use super::shape::SHAPE;
use super::trig::{cos, sin};
use super::weapons::weapon_moved;
use super::windshield::{Glyph, glyph_outlines};
use super::{P2, V3};
use base::sums::length;
pub use placed::{Parked, SUN_PX, glows, head_glow, into_ship, matrix, moved, out_of_ship, parked_matrix, steady_way, sun_view, times, turn_of};
pub use said::{Cull, Eye, Look, Part, Pass, State, Step, WorldLight};

/// What the program has been told, by name, in the order each was first told.
pub type Table = Vec<(&'static str, Vec<f32>)>;
/// The texture units it reads its sun's picture (`u_lit`) and its glyphs (`u_glyphs`) from: two the scene leaves free.
pub const UNITS: [usize; 2] = [28, 29];
/// The glyphs' picture: the part of the windshield's plane it covers (from so far across, its port side +, and so far up it from the lip, so
/// wide and so high: m) and how many pixels across and up. One byte a pixel (R8), white inside the outlines (filled by the even-odd rule, a
/// place `[x, v]` at pixel `((x - x0) / wide * px[0], (v - v0) / high * px[1])`), with its smaller copies (LINEAR_MIPMAP_LINEAR, LINEAR, held at
/// its edges).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlyphBox {
    pub x0: f64,
    pub v0: f64,
    pub wide: f64,
    pub high: f64,
    pub px: [usize; 2],
}
pub const GLYPH_BOX: GlyphBox = GlyphBox { x0: -1.26, v0: 1.6, wide: 2.52, high: 2.16, px: [2048, 1756] };
/// The outlines drawn in it, and where a place of them is in it, px.
pub fn glyphs() -> Vec<Glyph> {
    glyph_outlines()
}
pub fn glyph_px([x, v]: P2) -> P2 {
    let b = GLYPH_BOX;
    [((x - b.x0) / b.wide) * b.px[0] as f64, ((v - b.v0) / b.high) * b.px[1] as f64]
}
/// A dimmer's pointer, the dimmer so far up (0 all down, 1 all up): turned so (radians).
pub fn dial_turn(v: f64) -> f64 {
    DIMMERS.up + DIMMERS.sweep * (1.0 - least([1.0, most([0.0, v])]))
}

/// Who is given each step.
pub type Sink<'a> = &'a mut dyn FnMut(Step);

/// What `prepare` was last given, for `cast` and `draw_in`: where it stands, the sun's way in its own frame, how it is shown, its picture from the sun.
#[derive(Clone, Copy, Debug)]
struct World {
    parked: Parked,
    way: V3,
    look: Look,
    light: [f32; 16],
}
/// The room its drawings are told in, kept from one frame to the next: its program's uniforms (each list refilled, so that a frame asks for no
/// memory), what its picture from the sun holds, what `prepare` was last given; the ways its pods go, its door's corners on
/// its ramp's inner side (`u_lid`, before the ramp is turned), worked out once.
pub struct Room {
    table: Table,
    sun: Option<[f64; 10]>,
    world: Option<World>,
    ways: Ways,
    lid: [V3; 6],
    /// How far the shade in its corners has come on it, 0 to 1 (`crate::nooks`): all of it, but for a ship seen before that was worked out.
    pub nooked: f64,
}
impl Default for Room {
    fn default() -> Room {
        Room::new()
    }
}
impl Room {
    /// Its pods' parts so much of the way out (`hull::pod_at`).
    pub fn pods(&self, out: f64) -> [super::pods::Place; super::pods::PARTS] {
        self.ways.places(out)
    }
    pub fn new() -> Room {
        let (rear, d) = (rear_surface(&SHAPE), door());
        let lid = [0, 1, 2, 3, 8, 9].map(|i| rear.at(d[i][0], d[i][1], -REAR_SUNK));
        Room { table: Vec::new(), sun: None, world: None, ways: Ways::new(), lid, nooked: 1.0 }
    }
    /// The list told by that name, emptied (made the first time).
    fn list(&mut self, name: &'static str) -> &mut Vec<f32> {
        let at = match self.table.iter().position(|(n, _)| *n == name) {
            Some(at) => at,
            None => {
                self.table.push((name, Vec::new()));
                self.table.len() - 1
            }
        };
        let list = &mut self.table[at].1;
        list.clear();
        list
    }
    fn tell(&mut self, name: &'static str, values: &[f32]) {
        self.list(name).extend_from_slice(values);
    }
    fn f64s(&mut self, name: &'static str, values: &[f64]) {
        self.list(name).extend(values.iter().map(|v| *v as f32));
    }
    fn pictures(&mut self) {
        self.f64s("u_lit", &[UNITS[0] as f64]);
        self.f64s("u_glyphs", &[UNITS[1] as f64]);
    }
    fn pass(&mut self, pass: Pass, part: Part, sink: Sink) {
        let n = match pass {
            Pass::Sun | Pass::Cast => 3.0,
            Pass::Solid => 0.0,
            Pass::Glass => 2.0,
            Pass::Glow => 4.0,
        };
        self.f64s("u_pass", &[n]);
        sink(Step::Draw(pass, part, &self.table));
    }
    /// All of it but its glass: its hull and what of its cabin is asked, its ramp turned down, its pods' parts where they are, its door's
    /// leaves, its weapon bays'.
    fn whole(&mut self, pass: Pass, ship: &Jumper, look: &Look, rooms: Seen, sink: Sink) {
        let (still, here) = ([0.0, 0.0, 1.0, 0.0], moved([0.0; 3]));
        self.f64s("u_turn", &still);
        self.tell("u_place", &here);
        self.pass(pass, Part::Outside, sink);
        if rooms.fore {
            self.pass(pass, Part::Fore, sink);
        }
        if rooms.aft {
            self.pass(pass, Part::Aft, sink);
        }
        let h = hinge();
        self.f64s("u_turn", &[h[0], h[1], cos(look.turn), sin(look.turn)]);
        self.pass(pass, Part::Ramp, sink);
        self.f64s("u_turn", &still);
        let places = self.ways.places(look.pods);
        for (k, pod) in ship.pods.iter().enumerate() {
            self.tell("u_place", &matrix(&pod_at(pod, &places)));
            self.pass(pass, Part::Pod(k), sink);
        }
        for (k, leaf) in ship.leaves.iter().enumerate() {
            self.tell("u_place", &moved(leaf_at(leaf.side, look.door)));
            self.pass(pass, Part::Leaf(k), sink);
        }
        for (k, w) in ship.weapons.iter().enumerate() {
            self.tell("u_place", &moved(weapon_moved(w.part, w.side, look.weapons)));
            self.pass(pass, Part::Weapon(k), sink);
        }
        for (k, m) in ship.moved.iter().enumerate() {
            self.tell("u_place", &matrix(&place_of(m.what, [look.pods, look.gear, look.door, look.weapons, look.hood])));
            self.pass(pass, Part::Moved(k), sink);
        }
        self.tell("u_place", &here);
    }

    /// Before the scene's picture is drawn: what of it is shown (`made`: which ship this is, each level of detail its own number), where it
    /// stands, the way to the sun (or the moon that lights it) on the chart; its picture from the sun made again if what it holds has changed.
    pub fn prepare(&mut self, (made, ship): (usize, &Jumper), parked: &Parked, sun: V3, look: &Look, sink: Sink) {
        let own = into_ship(parked, sun, true);
        let l = length(own);
        let l = if l == 0.0 { 1.0 } else { l };
        let way = [own[0] / l, own[1] / l, own[2] / l];
        // (Its picture from the sun by its way rounded, the same till that moves.)
        let steady = steady_way(way);
        let key = [made as f64, steady[0], steady[1], steady[2], look.turn, look.pods, look.door, look.weapons, look.gear, look.hood];
        // (The same as the last time while its picture from the sun is: `sun_view` makes a surface, which asks for memory.)
        let light = match self.world {
            Some(w) if self.sun.map(|k| k.map(f64::to_bits)) == Some(key.map(f64::to_bits)) => w.light,
            _ => sun_view(steady, ship, look.turn),
        };
        self.world = Some(World { parked: *parked, way, look: *look, light });
        if self.sun == Some(key) {
            return;
        }
        self.sun = Some(key);
        self.pictures();
        self.tell("u_light", &light);
        sink(Step::Sun);
        self.whole(Pass::Sun, ship, look, ALL, sink);
        sink(Step::SunDone);
    }

    /// Into one of the scene's shadow maps (its frame buffer bound, depth alone): the ship `prepare` was given, seen from the sun through `see`
    /// (the chart to the map, column by column). Its inside only once its ramp is down.
    pub fn cast(&mut self, ship: &Jumper, see: &[f64; 16], sink: Sink) {
        let Some(w) = self.world else { return };
        self.pictures();
        // (Lifted in its own frame, as it is drawn: turned in flight, up its own up.)
        let lifted = parked_matrix(&Parked { at: out_of_ship(&w.parked, [0.0, w.look.lift, 0.0]), ..w.parked });
        self.tell("u_light", &times(see, &lifted));
        self.whole(Pass::Cast, ship, &w.look, if w.look.turn > 0.0 { ALL } else { NONE }, sink);
        // (Its own picture from the sun reads it again: `draw_in`.)
        self.tell("u_light", &w.light);
    }

    /// What `draw_in` tells before its calls.
    fn lit(&mut self, w: &World, see: &[f64; 16], eye: &Eye, lit: &WorldLight, away: Option<V3>) -> V3 {
        let (parked, look) = (&w.parked, &w.look);
        self.f64s("u_zero", &[0.0]);
        self.f64s("u_eyeAt", &eye.at);
        self.f64s("u_away", &away.unwrap_or([0.0; 3]));
        self.pictures();
        self.tell("u_light", &w.light);
        self.tell("u_view", &times(see, &parked_matrix(parked)));
        let lid = self.lid.map(|p| ramp_at(p, look.turn));
        self.f64s("u_lid", lid.as_flattened());
        self.f64s("u_sun", &w.way);
        let at = into_ship(parked, eye.at, false);
        self.f64s("u_shipEye", &at);
        self.f64s("u_park", &parked_matrix(parked));
        self.f64s("u_lift", &[look.lift]);
        self.f64s("u_power", &look.power);
        self.f64s("u_panels", &look.panels.unwrap_or([look.power[0]; 2]));
        // (Its cockpit's, its console's, then all the others', as `draw/shaders/teltak_room.wgsl` has them.)
        let [fore, aft] = look.power;
        let [a, b, c, d, e, f] = look.groups.unwrap_or([fore, look.panels.map_or(fore, |p| p[1]), aft, aft, aft, aft]);
        // (And how far its console's hood is open; how much of what is white is taken.)
        self.f64s("u_groups", &[a, b, c, d, e, f, look.hood, look.whites]);
        self.f64s("u_dials", &look.dials.unwrap_or([1.0; 3]).map(dial_turn));
        self.f64s("u_stood", &[look.gear, look.low, look.pods, look.weapons]);
        self.f64s("u_nooked", &[self.nooked]);
        self.f64s("u_door", &[look.door]);
        self.f64s("u_head", &[look.head]);
        self.f64s("u_drive", &[look.drive]);
        self.f64s("u_glow", &[glow_of(look)]);
        self.f64s("u_right", &into_ship(parked, eye.right, true));
        self.f64s("u_up", &into_ship(parked, eye.up, true));
        self.f64s("u_direct", &lit.direct);
        self.f64s("u_ambient", &lit.ambient);
        self.f64s("u_groundLight", &lit.ground.unwrap_or([0.0; 3]));
        let [x, y, z, wide] = lit.ground_to;
        let [x, y, z] = into_ship(parked, [x, y, z], true);
        self.f64s("u_groundTo", &[x, y, z, wide]);
        self.f64s("u_wide", &lit.wide);
        self.f64s("u_cd", &[lit.cd]);
        // (The eye's curve, as the sky's and the land's take it: how bright a unit of light is, cd/m²; none while it is not open.)
        self.f64s("u_adapted", &[lit.adapt, if lit.cd > 0.0 { 1.0 / lit.cd } else { 0.0 }]);
        at
    }

    /// Into what the scene draws now (its frame buffer, its view, its depth range): the ship `prepare` was given, seen through `see` (the chart
    /// to the window, column by column) by an eye there, in the world's light. Its cabin only where it shows. Far out, all of it given from
    /// the drawing's origin `away`: its place where it was prepared, `see` and `eye` so too. After it the scene's state is as it was, but for
    /// its program and its vertex array (none).
    pub fn draw_in(&mut self, ship: &Jumper, see: &[f64; 16], eye: &Eye, lit: &WorldLight, away: Option<V3>, sink: Sink) {
        let Some(w) = self.world else { return };
        let look = w.look;
        let at = self.lit(&w, see, eye, lit, away);
        // (The Tel'tak's lets the day in only once its housing is out.)
        if !ship.moved.is_empty() {
            self.f64s("u_door", &[parted(look.door)]);
        }
        sink(Step::Pictures);
        self.whole(Pass::Solid, ship, &look, seen(ship, [at[0], at[1] - look.lift, at[2]], look.turn, look.door), sink);
        self.pass(Pass::Glass, Part::Glass, sink);
        if glow_of(&look) > 0.0 {
            let places = self.ways.places(look.pods);
            for (k, (side, part)) in [(1.0, PodPart::Engine), (1.0, PodPart::Half), (-1.0, PodPart::Engine), (-1.0, PodPart::Half)].into_iter().enumerate() {
                let place = places[part as usize];
                self.tell("u_place", &matrix(&if side > 0.0 { place } else { across(&place) }));
                self.pass(Pass::Glow, Part::Glow(k), sink);
            }
        }
        self.tell("u_place", &moved([0.0; 3]));
        if look.head > 0.0 {
            self.pass(Pass::Glow, Part::HeadGlow, sink);
        }
    }
}
/// How bright its nozzles' glows are: its engines lit, its pods out past three fifths of their way.
fn glow_of(look: &Look) -> f64 {
    look.drive * most([0.0, least([1.0, look.pods * 2.5 - 1.5])])
}
