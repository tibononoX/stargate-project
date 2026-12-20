//! The vortex's settings, the owner's (2026-12-07), by the opening's phases, then the closing's (`shut_`...).

numbers! {
    /// What each is, today's sliders say (`web/src/lib/vortex.ts` `VORTEX_SLIDERS`, not moved here).
    VortexParams {
        flecks, fleck_size, gather, gather_rush, fleck_front, fleck_sides, twinkle, glow, soft_edge, torn, pieces, sides, lead, rush, white,
        white_left, whole, breaks, size, billows, streaks, blue, frayed, edge, merge, patches, detail, sparkle, fineness, flow, length, width_burst,
        width_out, width_back, width_in, neck, base_wide, base_long, base_curve, base_blend, body_bulge, body_cover, body_size, body_base,
        body_speed, head_long, uneven, foam_depth, foam_size, foam_blue, foam_light, foam_run, foam_steel, foam_top, foam_soft, foam_front, spray,
        spray_thick, spray_fine, crests, crests_size, crests_lean, crests_torn, crests_end, spiky, spiky_sharp, spiky_size, spiky_lean, spiky_down,
        spiky_torn, spiky_when, spiky_varies, behind_water, behind_mist, behind_spread, deep_shows, deep_bare, deep_calms, deep_calm, bend,
        bend_curve, bend_spring, ripple_high, spiral, spiral_water, spiral_twist, spiral_whip, spiral_glints, spiral_lasts, spiral_spin, behind,
        behind_flecks, behind_dense, behind_rim, behind_fleck_size, behind_blend, fabric, stirs, behind_twinkle, agitation, to_rim, fills, waves,
        wave_width, wave_rings, wave_rough, fine_waves, wave_start, wave_speed, wave_lasts, wave_back, afterglow, settle, flakes, flake_edge, milk,
        boil, motion, haze, shut_white, shut_light, shut_bloom, shut_glints, shut_crinkles, shut_soft, shut_uneven, shut_holds, shut_burst,
        shut_spread, shut_ripples, shut_torn, shut_pieces, shut_edge, shut_halo, shut_blue, shut_sides, shut_lead, shut_tear, shut_churn,
        shut_flecks, shut_fleck_size, shut_reach, shut_twinkle,
    }
}
/// The numbers the game runs by: the owner's saved ones (`web/src/defaults/horizon.ts`, `vortex`) over the code's own. Of the code's own these differ:
/// length 1, width_burst 0.36, width_out 1, width_back 1, width_in 0.65, neck 1, base_wide 0.6, base_long 1.1, base_curve 2, base_blend 0.5,
/// body_bulge 0.7, body_cover 0.8, body_size 1, body_base 0.7, body_speed 1, foam_size 1, crests 0, crests_size 1, crests_lean -0.3,
/// crests_torn 0.6, crests_end 1, spiky 0, spiky_sharp 0, spiky_size 1, spiky_lean 0.25, spiky_down 0.4, spiky_torn 0.6, spiky_when 0.35,
/// deep_calms -0.12, deep_calm 0.9, bend 0.6, bend_curve 2, bend_spring 1, spiral 1, spiral_water 1, spiral_twist 1.4, spiral_whip 0.5,
/// spiral_glints 1, spiral_lasts 1.2, spiral_spin 1.
#[rustfmt::skip]
pub const VORTEX_DEFAULTS: VortexParams = VortexParams {
    flecks: 1.55, fleck_size: 1.0, gather: 1.26, gather_rush: 1.9, fleck_front: 1.08, fleck_sides: 0.58, twinkle: 1.8, glow: 0.8, soft_edge: 0.01,
    torn: 0.33, pieces: 0.95, sides: 0.21, lead: 0.0, rush: 0.9, white: 1.0, white_left: 0.69, whole: 0.0, breaks: 2.7, size: 0.96, billows: 0.12,
    streaks: 1.0, blue: 0.44, frayed: 0.02, edge: 0.07, merge: 0.85, patches: 1.0, detail: 1.0, sparkle: 1.0, fineness: 1.3, flow: 1.0, length: 1.41,
    width_burst: 0.84, width_out: 0.86, width_back: 0.78, width_in: 0.72, neck: 0.97, base_wide: 0.39, base_long: 3.65, base_curve: 4.4,
    base_blend: 0.65, body_bulge: 0.2, body_cover: 1.0, body_size: 0.96, body_base: 0.32, body_speed: 1.1, head_long: 1.1, uneven: 0.35,
    foam_depth: 0.85, foam_size: 1.2, foam_blue: 1.05, foam_light: 0.75, foam_run: 0.6, foam_steel: 0.8, foam_top: 1.0, foam_soft: 0.9,
    foam_front: 0.0, spray: 0.45, spray_thick: 0.6, spray_fine: 1.0, crests: 0.45, crests_size: 0.7, crests_lean: 1.15, crests_torn: 1.0,
    crests_end: 0.69, spiky: 0.36, spiky_sharp: 0.22, spiky_size: 2.1, spiky_lean: 0.05, spiky_down: 0.6, spiky_torn: 0.99, spiky_when: 0.0,
    spiky_varies: 1.0, behind_water: 1.0, behind_mist: 0.6, behind_spread: 0.3, deep_shows: 0.0, deep_bare: 0.0, deep_calms: -0.18, deep_calm: 0.42,
    bend: 0.13, bend_curve: 4.55, bend_spring: 1.8, ripple_high: 1.0, spiral: 0.0, spiral_water: 0.84, spiral_twist: 2.7, spiral_whip: 0.41,
    spiral_glints: 1.33, spiral_lasts: 0.72, spiral_spin: -0.05, behind: 0.47, behind_flecks: 1.4, behind_dense: 0.76, behind_rim: 0.9,
    behind_fleck_size: 0.9, behind_blend: 0.87, fabric: 0.7, stirs: 0.15, behind_twinkle: 2.9, agitation: 1.42, to_rim: 0.22, fills: 1.3, waves: 0.4,
    wave_width: 1.9, wave_rings: 2.2, wave_rough: 1.4, fine_waves: 0.4, wave_start: -380.0, wave_speed: 1.1, wave_lasts: 5.6, wave_back: 0.1,
    afterglow: 0.76, settle: 0.45, flakes: 1.8, flake_edge: 0.2, milk: 1.06, boil: 2.6, motion: 0.0, haze: 0.0, shut_white: 1.0, shut_light: 0.46,
    shut_bloom: 1.1, shut_glints: 0.15, shut_crinkles: 0.05, shut_soft: 0.59, shut_uneven: 0.75, shut_holds: 0.62, shut_burst: 0.3,
    shut_spread: 2.75, shut_ripples: 1.2, shut_torn: 0.85, shut_pieces: 1.0, shut_edge: 0.04, shut_halo: 1.0, shut_blue: 0.16, shut_sides: 0.18,
    shut_lead: 0.24, shut_tear: 0.9, shut_churn: 3.4, shut_flecks: 1.05, shut_fleck_size: 1.1, shut_reach: 0.75, shut_twinkle: 2.5,
};

/// The tool's phases, in order: an opening's, a closing's.
pub const PHASES_OPENING: [&str; 16] = [
    "Flecks",
    "Flare",
    "White disc",
    "Kawoosh",
    "Its length and width",
    "Bubbles on its body",
    "Foam and spray",
    "Spikes on its sides",
    "Supergate spikes",
    "Behind the kawoosh",
    "Bending",
    "Sucked back in",
    "Wave",
    "Settling",
    "Flakes on the disc",
    "Blur",
];
pub const PHASES_CLOSING: [&str; 3] = ["Turns white", "Tears", "Last sparks"];

impl VortexParams {
    pub const fn widths(&self) -> super::plume::Widths {
        super::plume::Widths { burst: self.width_burst, out: self.width_out, back: self.width_back, into: self.width_in }
    }
}
