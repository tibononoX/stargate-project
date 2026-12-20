//! The event horizon's picture, a frame of it (today's `lib/glHorizon.ts` `HorizonRenderer.draw`): which programs draw into what, with the card's state
//! then and every uniform told. In order: its phases' map, when its size changes (no uniforms: each place's own moment in its water's swing, made once
//! a size); its surface (the calm water, its froth, its deep water behind the vortex, its whitening as it closes); the same again, small, for its
//! light's meter, when nothing but its own light shows; its foam over it, or alone, as it opens and closes; and, drawn aside until then, all of it laid
//! on the picture blurred, while an opening moves (today's `lib/glBlur.ts`).
use super::super::{Given, HORIZON_UNIFORMS, HorizonParams, Wave, horizon_alpha};
use super::{HORIZON_RADIUS, Kept, Program, Room, Start, Table, waves_told};
use crate::vortex::behind::{Behind, behind_at};
use crate::vortex::disc::{DiscLook, disc_at, disc_smear, flecks_at, haze_at, pulled_at, stir_at, swell_at, whiten_at};
use crate::vortex::own::{Own, own_of, sided};
use crate::vortex::{Kind, Passage, SHUTS, VORTEX_DEFAULTS, VortexParams, WHEN, clamp01};
use base::sums::{cos, sin};

/// How far the plain softness reaches at its most, of the disc's width.
pub const HAZE: f64 = 0.03;
/// The side of the small copy of the surface measured for its light, px.
pub const METER_PX: usize = 48;

/// The air in front of it: its colour (0 to 255 a channel), how much of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Veil {
    pub color: [f64; 3],
    pub amount: f64,
}
/// What the surface shows this frame (today's `HorizonState`): its settings and its opening's; the ripples of what touched it (disc coordinates, y up;
/// `at`: the beat's time, ms); what the wormhole is doing and how long it has, ms; the air in front of it (none in Play in 3D); its picture's size,
/// px; how it is bent, where it is drawn so; the lightning it reflects (how bright, from which side).
#[derive(Clone, Copy, Debug)]
pub struct State<'a> {
    pub params: &'a HorizonParams,
    pub vortex: &'a VortexParams,
    pub waves: &'a [Wave],
    pub passage: Passage,
    pub ms: f64,
    pub veil: Option<Veil>,
    pub px: usize,
    pub bent: Option<[f64; 3]>,
    pub sheen: [f64; 2],
}

/// Which program draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Phase,
    Surface,
    Meter,
    Foam,
    Blur,
}
/// What is drawn into, a square each: its phases' map (RGBA, eight bits a channel, read as it is: NEAREST, held at its edges; the surface's program
/// reads it as `u_phaseMap`); the picture itself; one aside of the same size (RGBA8, LINEAR, held at its edges), which the blur reads as `u_drawn`;
/// the meter's small copy (RGBA, NEAREST).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Phases,
    Picture,
    Aside,
    Meter,
}
/// How a drawing is laid over what is there: in its place (BLEND off), or over it, its colours already times how much of it there is (BLEND on, ONE,
/// ONE_MINUS_SRC_ALPHA).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blend {
    Off,
    Over,
}
/// A draw call of the picture's, with the card's state: into what, how many px across; whether that was cleared since it was bound (to nothing: 0, 0,
/// 0, 0); how it is laid; its corners: a strip of four (the whole square, `strip`), or one triangle's three that covers it. Nothing is tested (depth,
/// cull and scissor off).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Laid {
    pub step: Step,
    pub target: Target,
    pub size: usize,
    pub cleared: bool,
    pub blend: Blend,
    pub strip: bool,
    pub count: usize,
}
/// Who is given a draw call of the picture's: the card's state then, what its program has been told by then.
pub type PictureSink<'a> = &'a mut dyn FnMut(&Laid, &Table);
/// A draw call of the picture's.
#[derive(Clone, Debug, PartialEq)]
pub struct PictureDraw {
    pub laid: Laid,
    pub told: Table,
}

/// The surface's settings as its program is told them, by today's names, in `HORIZON_UNIFORMS`' order.
const SETTINGS: [&str; HORIZON_UNIFORMS.len()] = [
    "u_body",
    "u_deep",
    "u_core",
    "u_glintColor",
    "u_tint",
    "u_glow",
    "u_glowSize",
    "u_glints",
    "u_middle",
    "u_reach",
    "u_stretch",
    "u_soft",
    "u_halo",
    "u_water",
    "u_curve",
    "u_small",
    "u_rings",
    "u_ringCount",
    "u_drift",
    "u_ripples",
    "u_waveStrength",
    "u_waveSpeed",
    "u_waveLength",
    "u_waveTurb",
];

/// How much of the surface is its calm water: none under its froth (0.6 and up: its flakes), its deep water, or the white it closes in.
pub fn calm_shown(look: Option<&DiscLook>, kind: Kind, ms: f64, vortex: &VortexParams, deep: f64) -> f64 {
    let Some(look) = look else { return 1.0 };
    if !look.surface {
        return 0.0;
    }
    if kind == Kind::Closing {
        return 1.0 - whiten_at(ms, vortex).pale;
    }
    clamp01(1.0 - f64::max(look.froth[0], look.froth[1]) / 0.6) * (1.0 - clamp01(deep))
}

/// What a frame's drawings share: its opening's own look, the disc's (none for one who asked for less motion), the air in front, the deep water
/// behind the vortex, the surface's froth and swell, the ripples.
struct Frame {
    own: Own,
    look: Option<DiscLook>,
    veil: [f64; 4],
    behind: Option<Behind>,
    froth: [f64; 4],
    swell: [f64; 4],
    waves: [f32; 16],
}
fn frame(state: &State, still: bool, now: f64) -> Frame {
    let (kind, ms, vortex) = (state.passage.kind, state.ms, state.vortex);
    let own = own_of(state.passage.at, vortex);
    let look = (!still).then(|| disc_at(kind, ms, vortex));
    let moves = kind == Kind::Opening && !still;
    let [run, high] = swell_at(ms, vortex);
    let pulled = pulled_at(ms, own.shape.length, own.shape.fabric, vortex);
    Frame {
        own,
        look,
        veil: state.veil.map_or([0.0; 4], |v| [v.color[0] / 255.0, v.color[1] / 255.0, v.color[2] / 255.0, v.amount]),
        behind: moves.then(|| behind_at(ms, &own.shape, HORIZON_RADIUS, vortex)),
        froth: look.map_or([0.0; 4], |l| [l.froth[0], l.froth[1], own.seed, l.froth[2]]),
        swell: if moves { [run, high * vortex.waves, pulled[0], pulled[1]] } else { [0.0, 0.0, 0.0, 1.0] },
        // (The vortex sinking back into it sends waves over it, as whoever steps in does, stronger.)
        waves: waves_told(moves.then_some((ms, vortex)), state.waves, now),
    }
}

/// Its renderer a frame on: its clock run at the look's speed (a late frame counts for a tenth of a second at the most), how visible it is (found
/// open, a player arriving: it fades in; for less motion, in as the gate opens and out as it closes).
fn stepped(k: &mut Kept, state: &State, still: bool, now: f64) {
    let (kind, ms) = (state.passage.kind, state.ms);
    let settled = kind == Kind::Opening && ms >= WHEN.calm;
    let (at, open) = *k.shown.get_or_insert((now, settled));
    if !still && k.drawn_at > f64::NEG_INFINITY {
        let late = now - k.drawn_at;
        k.clock += ((if late < 100.0 { late } else { 100.0 }) / 1000.0) * state.params.speed;
    }
    k.drawn_at = now;
    k.alpha = if still {
        let since = if settled {
            now - at
        } else if kind == Kind::Opening {
            ms - WHEN.white
        } else {
            f64::INFINITY
        };
        horizon_alpha(since, (kind == Kind::Closing).then_some(SHUTS.gone - ms))
    } else if open {
        horizon_alpha(now - at, None)
    } else {
        1.0
    };
}

/// What the surface's program is told (today's `drawSurface`).
fn surface_told(t: &mut Program, k: &Kept, still: bool, state: &State, f: &Frame) {
    let (vortex, closing) = (state.vortex, state.passage.kind == Kind::Closing);
    // (Its own glow swells as it closes, and as it settles.)
    let swell = f.look.map_or(0.0, |l| l.swell);
    let params = if swell > 0.0 { HorizonParams { glow: state.params.glow + 0.4 * swell, ..*state.params } } else { *state.params };
    for (name, given) in SETTINGS.into_iter().zip(params.uniforms()) {
        match given {
            Given::Color(c) => t.f64s(name, &c),
            Given::Number(v) => t.f64s(name, &[v]),
        }
    }
    t.f64s("u_time", &[k.clock]);
    t.f64s("u_alpha", &[k.alpha]);
    t.f64s("u_px", &[2.0 / k.px as f64]);
    t.tell("u_waves", f.waves.iter().copied());
    t.f64s("u_froth", &f.froth);
    t.f64s("u_swell", &f.swell);
    t.f64s("u_ring", &[1.0 / vortex.wave_width, 1.0 / (vortex.wave_rings * vortex.wave_width), vortex.wave_rough, vortex.wave_back]);
    let ms = if still { 0.0 } else { state.ms };
    let stirred = stir_at(if closing { 0.0 } else { ms }, vortex);
    t.f64s("u_stir", &stirred.stir);
    t.f64s("u_specks", &[0.65 * vortex.behind_flecks, vortex.behind_dense, vortex.behind_rim, if vortex.behind_flecks > 0.0 { stirred.flecked } else { 0.0 }]);
    t.f64s("u_speck", &[vortex.behind_fleck_size, 1.8 * vortex.behind_twinkle * stirred.stir[2], vortex.behind_blend]);
    let white = whiten_at(if closing { ms } else { 0.0 }, vortex);
    let b = f.behind;
    t.f64s("u_behind", &[b.map_or(0.0, |b| b.water), b.map_or(0.0, |b| b.base), vortex.behind_mist, vortex.behind_spread]);
    t.f64s("u_behindClock", &[b.map_or(0.0, |b| b.clock)]);
    t.f64s("u_bent", &state.bent.unwrap_or([0.0, 0.0, 1.0]));
    t.f64s("u_over", &b.map_or([1.0, 0.0], |b| b.over));
    t.f64s("u_gather", &[white.gather[0], white.gather[1], white.clock]);
    t.f64s("u_whiten", &[white.edge[0], white.edge[1], white.pale, white.crinkled]);
    t.f64s("u_spill", &[vortex.shut_bloom, white.uneven]);
    t.f64s("u_white", &[if closing { vortex.shut_white } else { vortex.white }]);
    // (Its edges as set once it is no longer all white: soft ones would let the blue through.)
    let (loose, edge) = (f.look.map_or(0.0, |l| l.loose), VORTEX_DEFAULTS.flake_edge);
    t.f64s("u_flakes", &[vortex.flakes, edge + loose * (vortex.flake_edge - edge), vortex.milk, vortex.boil]);
    t.f64s("u_sheen", &[if still { 0.0 } else { state.sheen[0] }, state.sheen[1]]);
    t.f64s("u_veil", &f.veil);
}
/// What it is told again for its light's meter: its own light only (a flash it reflects, or the air in front, is not light it gives off).
fn meter_told(t: &mut Program) {
    t.f64s("u_alpha", &[1.0]);
    t.f64s("u_sheen", &[0.0, 0.0]);
    t.f64s("u_veil", &[0.0; 4]);
    t.f64s("u_px", &[2.0 / METER_PX as f64]);
}

/// What the foam's program is told (today's `drawFoam`); the closing has its own look.
fn foam_told(t: &mut Program, k: &Kept, state: &State, look: &DiscLook, f: &Frame) {
    let (p, ms, own) = (state.vortex, state.ms, &f.own);
    let forms = look.azure == 0.0;
    let come = if forms { flecks_at(ms, p) } else { 1.0 };
    t.f64s("u_time", &[(ms / 1000.0) * 1.1]);
    t.f64s("u_px", &[2.0 / k.px as f64]);
    t.f64s("u_alpha", &[k.alpha]);
    t.f64s("u_form", &if forms { [p.glow * come, p.soft_edge, p.white] } else { [p.shut_halo, p.shut_edge, p.shut_white] });
    t.f64s("u_churn", &[if forms { 1.0 } else { p.shut_churn }]);
    // (As small whatever the pieces of the white are.)
    t.f64s("u_fleck", &if forms { [p.fleck_size / p.pieces, p.fleck_front, p.twinkle, come] } else { [p.shut_fleck_size / p.shut_pieces, p.shut_reach, p.shut_twinkle, 1.0] });
    t.f64s("u_patch", &[own.patch * if forms { p.pieces } else { p.shut_pieces }]);
    t.f64s("u_seed", &[own.seed]);
    t.f64s("u_side", &[cos(own.side), sin(own.side)]);
    t.f64s("u_middle", &own.middle);
    t.f64s("u_long", &[sided(own.long, if forms { p.sides } else { p.shut_sides })]);
    t.f64s("u_azure", &[if forms { 0.0 } else { f64::max(0.01, p.shut_blue) }]);
    t.f64s("u_flecks", &[if forms { p.flecks } else { p.shut_flecks }]);
    t.f64s("u_fleckLong", &[sided(own.long, p.fleck_sides)]);
    t.f64s("u_mask", &look.mask);
    t.f64s("u_white", &look.white);
    t.f64s("u_veil", &f.veil);
}

/// How an opening is blurred as it moves: how soft all of it is, px, and how far the disc is drawn inward (all over, in its middle, how fast that
/// falls towards its rim); none where it is too little to show, or past the opening's clearing.
fn smeared(state: &State, look: Option<&DiscLook>, own: &Own, px: usize) -> Option<(f64, [f64; 3])> {
    let (ms, vortex) = (state.ms, state.vortex);
    if !(state.passage.kind == Kind::Opening && look.is_some() && ms < WHEN.clear) {
        return None;
    }
    let (soft, disc) = (HAZE * vortex.haze * haze_at(ms) * px as f64, disc_smear(ms, own.shape.length, own.shape.fabric, vortex.motion));
    (soft > 0.3 || disc[0].abs() > 0.004 || disc[1].abs() > 0.004).then_some((soft, disc))
}

/// A frame of the picture drawn at the beat `now` (ms), each draw call given to `sink`, told in `room` (its renderer made if there is none). Nothing
/// is drawn once it stands still, for one who asked for less motion.
pub fn pictured(room: &mut Room, state: &State, now: f64, sink: PictureSink) {
    let Start { still, measure, .. } = room.start;
    let px = state.px;
    let strip = |step, target, size, cleared, blend| Laid { step, target, size, cleared, blend, strip: true, count: 4 };
    // (The phase of each place drawn again at that size.)
    let k = room.renderer();
    if k.px != px {
        (k.px, k.done) = (px, false);
        sink(&strip(Step::Phase, Target::Phases, px, false, Blend::Off), &room.phase);
    }
    let k = room.renderer();
    let settled = state.passage.kind == Kind::Opening && state.ms >= WHEN.calm;
    k.shown.get_or_insert((now, settled));
    if k.done && settled {
        return;
    }
    stepped(k, state, still, now);
    let f = frame(state, still, now);
    let smear = smeared(state, f.look.as_ref(), &f.own, px);
    k.calm = calm_shown(f.look.as_ref(), state.passage.kind, state.ms, state.vortex, f.behind.map_or(0.0, |b| b.water));
    let k = *k;
    let (mut target, mut cleared) = (if smear.is_some() { Target::Aside } else { Target::Picture }, true);
    if f.look.is_none_or(|l| l.surface) {
        surface_told(&mut room.surface, &k, still, state, &f);
        sink(&strip(Step::Surface, target, px, cleared, Blend::Off), &room.surface.table);
        cleared = false;
        if measure && !still && f.froth[0] + f.froth[1] + f.swell[1] == 0.0 {
            meter_told(&mut room.surface);
            sink(&strip(Step::Meter, Target::Meter, METER_PX, true, Blend::Off), &room.surface.table);
            // (Today's binds the picture itself again after it.)
            target = Target::Picture;
        }
    }
    if let Some(look) = f.look.filter(|l| l.foam) {
        foam_told(&mut room.foam, &k, state, &look, &f);
        sink(&strip(Step::Foam, target, px, cleared, Blend::Over), &room.foam.table);
    }
    if let Some((soft, disc)) = smear {
        let t = &mut room.blur;
        t.f64s("u_size", &[px as f64, px as f64]);
        t.f64s("u_grows", &[0.0; 3]);
        t.f64s("u_disc", &[disc[0], disc[1], disc[2], 1.0]);
        t.f64s("u_soft", &[soft]);
        t.f64s("u_edge", &[0.0]);
        sink(&Laid { step: Step::Blur, target: Target::Picture, size: px, cleared: false, blend: Blend::Off, strip: false, count: 3 }, &t.table);
    }
    let k = room.renderer();
    if still && k.alpha >= 1.0 && settled {
        k.done = true;
    }
}
/// The same, its draw calls as a list.
pub fn pictures(room: &mut Room, state: &State, now: f64) -> Vec<PictureDraw> {
    let mut all = Vec::new();
    pictured(room, state, now, &mut |laid, told| all.push(PictureDraw { laid: *laid, told: told.clone() }));
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_settings_are_told_by_today_s_names() {
        for (name, key) in SETTINGS.iter().zip(HORIZON_UNIFORMS) {
            assert_eq!(*name, format!("u_{key}"));
        }
    }
}
