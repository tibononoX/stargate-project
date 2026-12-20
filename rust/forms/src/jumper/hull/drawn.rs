//! Outlines drawn on the hull's face, its rear and its belly (today's `ships/jumper.ts`): measured on the print model the owner gave as accurate and
//! read on the show's own pictures. In metres, each on its own surface.
use super::super::P2;

/// The port cheek's inner edge on the face (the starboard one the same), from its tip up: its body, a ledge, its lower panel, a ledge, a notch cut further out, its upper panel, up to its top.
pub const CHEEK_EDGE: &[P2] =
    &[[1.351, 0.56], [1.377, 0.69], [1.405, 0.825], [1.431, 0.97], [1.455, 1.105], [1.545, 1.16], [1.555, 1.5], [1.58, 1.96], [1.75, 1.98], [1.74, 2.13], [1.695, 2.13]];
/// Under the windshield one pocket sunk in the face, in steps, a tongue of the face jutting into it from each side.
pub const POCKET: &[P2] = &[
    [-1.165, 1.68],
    [-0.28, 1.68],
    [-0.147, 1.552],
    [0.26, 1.552],
    [0.362, 1.428],
    [0.585, 1.428],
    [0.693, 1.562],
    [1.105, 1.562],
    [1.207, 1.435],
    [1.205, 1.37],
    [1.008, 1.365],
    [0.855, 1.175],
    [0.485, 1.172],
    [0.43, 1.105],
    [-0.145, 1.105],
    [-0.21, 1.027],
    [-0.36, 1.027],
    [-0.33, 0.957],
    [-0.068, 0.962],
    [-0.027, 0.925],
    [0.46, 0.93],
    [0.545, 0.86],
    [0.865, 0.857],
    [0.862, 0.793],
    [0.8, 0.735],
    [-0.8, 0.735],
    [-0.885, 0.83],
    [-1.01, 0.83],
    [-1.1, 0.905],
    [-1.135, 1.172],
    [-0.85, 1.178],
    [-0.785, 1.26],
    [-0.095, 1.267],
    [0.003, 1.385],
    [-0.53, 1.39],
    [-0.597, 1.463],
    [-1.23, 1.463],
    [-1.24, 1.59],
];
/// Over the windshield, under the brow, a smaller pocket, not so deep, its upper edge stepped, one tongue jutting into it from starboard.
pub const OVER: &[P2] = &[
    [-0.7, 3.84],
    [-0.64, 3.925],
    [-0.47, 3.925],
    [-0.28, 4.115],
    [0.24, 4.115],
    [0.38, 3.95],
    [0.55, 3.95],
    [0.63, 3.83],
    [0.76, 3.78],
    [0.72, 3.73],
    [0.55, 3.77],
    [-0.07, 3.77],
    [-0.19, 3.675],
    [-0.47, 3.675],
    [-0.56, 3.75],
    [-0.72, 3.715],
    [-0.81, 3.685],
    [-0.83, 3.71],
    [-0.74, 3.78],
    [-0.21, 3.79],
    [-0.13, 3.87],
    [-0.64, 3.87],
    [-0.67, 3.84],
];
/// Cut in the rear beside the door: to port one like a wedge high up, one along the rim, narrow low down; to starboard a tall narrow one, its foot aslant, and one along the rim, wide low down.
pub const REAR_CUTS: &[&[P2]] = &[
    &[[1.26, 2.24], [1.26, 1.645], [1.455, 1.9], [1.43, 1.955]],
    &[[1.36, 1.5], [1.47, 1.66], [1.53, 1.6], [1.565, 1.4], [1.575, 1.2], [1.565, 0.9], [1.53, 0.6], [1.49, 0.46], [1.465, 0.5], [1.48, 0.94], [1.45, 1.06], [1.36, 1.17]],
    &[[-1.15, 2.4], [-1.15, 1.12], [-1.277, 1.25], [-1.277, 2.22]],
    &[[-1.47, 1.5], [-1.52, 1.6], [-1.55, 1.52], [-1.575, 1.2], [-1.565, 0.9], [-1.53, 0.6], [-1.47, 0.42], [-1.42, 0.35], [-1.3, 0.43], [-1.25, 0.79], [-1.47, 1.05]],
];
/// A post at each end of the slot the ramp's root turns in, which holds its hinge.
pub const HINGE_POSTS: &[&[P2]] = &[&[[-0.93, 0.05], [-0.87, 0.05], [-0.87, 0.185], [-0.93, 0.185]], &[[0.87, 0.05], [0.93, 0.05], [0.93, 0.185], [0.87, 0.185]]];
/// The belly, on the fore plate (across, and forward from where the plates meet): down the middle a spine of a light metal, narrow at its fore end.
pub const FORE_SPINE: &[P2] = &[
    [-0.3175, 0.0],
    [0.3175, 0.0],
    [0.3175, 1.99],
    [0.2, 2.03],
    [0.2, 2.34],
    [0.12, 2.38],
    [0.12, 3.05],
    [-0.12, 3.05],
    [-0.12, 2.38],
    [-0.2, 2.34],
    [-0.2, 2.03],
    [-0.3175, 1.99],
];
/// On the spine, a bottle-shaped outline, and the pockets in it.
pub const FORE_BOTTLE: &[P2] = &[
    [-0.2025, 1.515],
    [-0.1775, 1.515],
    [-0.1775, 1.085],
    [-0.0425, 0.99],
    [0.0425, 0.99],
    [0.1725, 1.085],
    [0.1725, 1.515],
    [0.1975, 1.515],
    [0.1975, 1.07],
    [0.0675, 0.98],
    [0.0675, 0.88],
    [0.1275, 0.73],
    [0.1275, 0.045],
    [-0.1275, 0.045],
    [-0.1275, 0.735],
    [-0.0675, 0.885],
    [-0.0675, 0.98],
    [-0.2025, 1.075],
];
pub const FORE_BOTTLE_HOLES: &[&[P2]] =
    &[&[[-0.0425, 0.885], [0.0425, 0.88], [0.0975, 0.73], [0.0975, 0.44], [-0.0975, 0.44], [-0.0975, 0.735]], &[[-0.0975, 0.2], [0.0975, 0.2], [0.0975, 0.25], [-0.0975, 0.25]]];
/// On the spine, a block.
pub const FORE_BOX: &[P2] = &[[-0.15, 2.08], [0.15, 2.08], [0.15, 2.29], [-0.15, 2.29]];
/// The belly, on the aft plate (across, and back from where the plates meet): its spine, its end; a block by the frame; two discs; a bottle-shaped outline and its pocket.
pub const AFT_SPINE: &[P2] = &[[-0.3175, 0.0], [0.3175, 0.0], [0.3175, 2.285], [-0.3175, 2.285]];
pub const AFT_SPINE_END: &[P2] = &[[-0.2425, 2.285], [0.2425, 2.285], [0.2425, 2.365], [-0.2425, 2.365]];
pub const AFT_BLOCK: &[P2] = &[[-1.0075, 1.985], [-0.8175, 1.91], [-0.8175, 0.615], [-1.0025, 0.555]];
pub const AFT_DISCS: &[P2] = &[[0.1225, 1.225], [0.1175, 0.985]];
pub const AFT_BOTTLE: &[P2] = &[
    [-0.1725, 0.77],
    [0.1375, 0.77],
    [0.1275, 0.425],
    [0.0675, 0.275],
    [0.0675, 0.175],
    [0.1975, 0.085],
    [0.1975, 0.0],
    [0.1725, 0.0],
    [0.1725, 0.07],
    [0.0425, 0.165],
    [-0.0425, 0.165],
    [-0.0675, 0.15],
    [-0.1775, 0.07],
    [-0.1775, 0.0],
    [-0.2025, 0.0],
    [-0.2025, 0.08],
    [-0.0675, 0.175],
    [-0.0675, 0.27],
    [-0.1275, 0.42],
    [-0.1275, 0.61],
    [-0.1725, 0.61],
];
pub const AFT_BOTTLE_HOLE: &[P2] = &[[-0.0975, 0.56], [0.0975, 0.56], [0.0975, 0.425], [0.0375, 0.27], [-0.0425, 0.27], [-0.0975, 0.42]];
