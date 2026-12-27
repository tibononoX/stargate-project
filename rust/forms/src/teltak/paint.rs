//! The Tel'tak's colours (docs/TELTAK_PLAN.md): a blue-grey stone of a metal, its engraved lines paler, dull gold in its inlays, a bluer nose.
use crate::jumper::V3;

pub const HULL: V3 = [0.40, 0.425, 0.47];
pub const PALE: V3 = [0.53, 0.55, 0.61];
/// The strips that edge its inlays and its corners.
pub const EDGE: V3 = [0.31, 0.33, 0.37];
pub const NOSE: V3 = [0.33, 0.375, 0.49];
pub const GOLD: V3 = [0.43, 0.355, 0.215];
/// Its windows' frames; its underside; the dark between its parts; its panes; the signs in its side windows.
pub const FRAME: V3 = [0.24, 0.25, 0.29];
pub const BELLY: V3 = [0.25, 0.265, 0.30];
pub const DARK: V3 = [0.05, 0.052, 0.06];
pub const PANE: V3 = [0.09, 0.10, 0.12];
pub const SIGNS: V3 = [0.34, 0.295, 0.19];
/// The hatch's frame, a pale sand.
pub const SILL: V3 = [0.50, 0.44, 0.345];
/// Inside: its dark walls, its black fittings, its floor, polished; its gold; its steel, a bluer one for its pods, the blocks over its hold's ledge; what is lit, a warm white, a rose, a red, a blue white.
pub const ROOM: V3 = [0.145, 0.145, 0.155];
pub const BLACK: V3 = [0.055, 0.057, 0.065];
pub const DECK: V3 = [0.10, 0.10, 0.108];
pub const GILT: V3 = [0.62, 0.475, 0.25];
pub const STEEL: V3 = [0.46, 0.48, 0.50];
pub const POD: V3 = [0.33, 0.39, 0.48];
pub const BLOCK: V3 = [0.12, 0.155, 0.215];
pub const LIT: V3 = [1.0, 0.86, 0.66];
pub const ROSE: V3 = [1.0, 0.55, 0.45];
pub const RED: V3 = [0.85, 0.10, 0.06];
pub const GLOW: V3 = [0.55, 0.62, 1.0];
