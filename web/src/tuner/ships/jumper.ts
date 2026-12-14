// The puddle jumper (the owner's request, 2026-12-10): Atlantis's little ship, made to go through a gate. Redone from scratch on
// 2026-12-11 on the show's own pictures of the full-size set piece (docs/JUMPER_PLAN.md), then measured on a print model the owner gave
// as accurate (outside the repo), nothing of anyone's model copied. Here its hull and the whole put together: one tube, flat under; its
// nose cut aslant, a brow over its face, a cheek standing forward of it either side; its rear leaning the other way, its roof and the
// plates beside it running on past that as a hood, its pods lower down; its belly a tray hanging under it. Its measures are in shape.ts,
// its ramp in ramp.ts, its drive pods in pods.ts (and engine.ts), its cabin in cabin.ts, its side as a surface in side.ts, what a corner
// of the mesh holds in mesh.ts. Pure.

import { LEAF } from './bulkhead.ts';
import { cabin } from './cabin.ts';
import { COLOURS, MAT, Mesh, STRIDE, WALL, add, cross, dot, mul, sub, unit, withHole, withHoles, type Corner, type Light } from './mesh.ts';
import { BAY, CORNER, FOOT, SIDE_DEEP, across, bay, facing, mirrored, openAt, podPlaces, pods, put, type Place, type Pod } from './pods.ts';
import { OPENING, WEAPON_PANEL, seamAt, weaponAt, weaponBay, weaponOpenAt, weapons, type WeaponPart } from './weapons.ts';
import { detail, madeAt, type Level } from './detail.ts';
import { DOOR, RAMP, REAR_SUNK, SLOT_UNDER, doorway, ramp, rampAt, rampDown, rearSurface } from './ramp.ts';
import { along, area2, inset, keepSide, pieces, plain, triangles, type P2, type Surface, type V3 } from './relief.ts';
import { CHIN, JUMPER, MEET, SHAPE, SKIRT, TRAY, ends, heightAt, section, type Shape } from './shape.ts';
import { STAND, cutIn, flankOf, sideSurface, standing, tilted, type Flank } from './side.ts';
import { FRAME, GLASS, PANE, smooth, windshield } from './windshield.ts';

/**
 * Its nose: how high and how wide each part of it is are the print model's (the owner gave it as accurate), its depths mapped square to the
 * plane of its nose; its slope and its shapes are the show's, read in four stills of the full-size set piece (51, 54, 63, 64), their cameras
 * and every corner solved together (outside the repo), a corner read in two or three of them in one place, most within 3 cm. Across (m, its
 * port side +) and up that plane from its foot at the floor's front edge (m; some 4.53 m to the roof). The face is set back from the plane,
 * out to the hull's edge.
 * On it the windshield's glass, its head and its foot stepped; its bronze frame round it, standing out a little; under it one pocket sunk in
 * the face in steps, a tongue of the face jutting into it from each side, a slot along its foot; over it, under the brow, a smaller pocket
 * with one tongue. The brow stands forward of it over its top, a cheek either side, from its foot up to beside the windshield's lower third:
 * all three straight along the hull, their fronts in one plane. The line round the face runs from one cheek up and over, under the brow, to
 * the other.
 */
/** How far the face is set back from the plane. */
const SUNK = 0.115;
/**
 * How far apart the day's light on the face and its pockets is worked out, m: the light changes smoothly over it (13 cm since the weapon bays came, the ship
 * kept under its triangles: 10 before).
 */
const FACE_CELL = 0.13;
/** The same on its rear and its rim. */
const REAR_CELL = 0.16;
/**
 * How far forward of the face the brow and the cheeks stand, straight along the hull (m). (So far that the cheeks' tips are the ship's front
 * end: 9.11 m from them to the roof's rear edge.)
 */
const FORWARD = 0.4251;
/** How high the brow begins at the hull's edge: the upper edge of the sides' channel that runs out there (so far round the side, m). */
const BROW_FROM = heightAt(SHAPE, 4.06);
/**
 * The brow is the roof's own plates run on over the face, and the hood at the rear the same past the ramp: their inside lies so deep under the
 * hull's surface (m; `r` m round its side), some 8 cm under the plates themselves, which lie lower towards the sides.
 */
function shellDeep(r: number): number {
  const t = Math.max(0, Math.min(1, (5.1 - r) / 0.8));
  return 0.085 + 0.03 * t * t * (3 - 2 * t);
}
/**
 * The cheeks stand from their foot up to the lower edge of the sides' recess that runs out there; their tip is so high up: under it they slope
 * back to the floor at the face's foot.
 */
const CHEEK_TO = heightAt(SHAPE, 3.12);
const TIP = 0.18;
/**
 * How far from the middle the cheeks' inner edge is at their tip and under it: there the face ends, as high up, over a chin set back under it. (Their tips
 * some 34 cm wide, as on the show's film of the ship folding its pods, its nose solved over six seconds of it; the owner found them far too wide before.)
 */
const CHEEK_TIP = 1.33;
/**
 * The port cheek's inner edge on the face (the starboard one the same), from its tip up, as wide all the way as on that film: its body, round as the
 * hull is; a ledge; its lower panel; a ledge; a notch cut further out; its upper panel, up to its top. Its two panels are green (a patina).
 */
const CHEEK_EDGE: readonly P2[] = [[1.351, 0.56], [1.377, 0.69], [1.405, 0.825], [1.431, 0.97], [1.455, 1.105], [1.545, 1.16], [1.555, 1.5], [1.58, 1.96], [1.75, 1.98], [1.74, 2.13], [1.695, 2.13]];
/** How thick the cheeks are at their top, from the hull's surface in. */
const CHEEK_RIM = 0.115;
/** Which of its edges (each by its first corner, its tip's the first) are its lower panel, its notch and its upper panel. */
const PANELS: Readonly<Record<number, V3>> = { 6: [0.25, 0.28, 0.23], 7: [0.25, 0.28, 0.23], 9: [0.2, 0.25, 0.21], 11: [0.22, 0.29, 0.25] };
/** Under the windshield one pocket sunk so deep in the face, in steps, a tongue of the face jutting into it from each side. */
const POCKET: readonly P2[] = [
  [-1.165, 1.68], [-0.28, 1.68], [-0.147, 1.552], [0.26, 1.552], [0.362, 1.428], [0.585, 1.428], [0.693, 1.562], [1.105, 1.562], [1.207, 1.435],
  [1.205, 1.37], [1.008, 1.365], [0.855, 1.175], [0.485, 1.172], [0.43, 1.105], [-0.145, 1.105], [-0.21, 1.027], [-0.36, 1.027], [-0.33, 0.957], [-0.068, 0.962],
  [-0.027, 0.925], [0.46, 0.93], [0.545, 0.86], [0.865, 0.857], [0.862, 0.793], [0.8, 0.735], [-0.8, 0.735], [-0.885, 0.83], [-1.01, 0.83], [-1.1, 0.905], [-1.135, 1.172],
  [-0.85, 1.178], [-0.785, 1.26], [-0.095, 1.267], [0.003, 1.385], [-0.53, 1.39], [-0.597, 1.463], [-1.23, 1.463], [-1.24, 1.59],
];
const POCKET_DEEP = 0.075;
/** Along the pocket's foot a slot, as wide (either side of the middle), from so far up the plane to the pocket, its floor sloping in to so deep. */
const SLOT = { x: 0.8, from: 0.505, to: 0.735, deep: 0.26 };
/** The face's plane: across, up it from its foot, off it (out of it). */
function faceSurface(s: Shape): Surface {
  const [e, up] = [ends(s), unit([0, s.tall - s.lip, -s.noseRun])];
  const out = e.faceOut;
  return { at: (x, v, h) => [x + out[0] * h, s.lip + up[1] * v + out[1] * h, e.front + up[2] * v + out[2] * h], out: () => out, bends: [] };
}
/**
 * The headlight in that slot (the owner's request, 2026-12-13: "make that lower part on the nose a toggleable headlight"): a strip of light on its back wall,
 * facing forward ("The headlight should be facing forward"), so wide either side of the middle, from so deep in to so deep (m, off the face); where its
 * middle is; the way its beam goes, ahead and a little down; the cosines of how far off that way it is full and where it dies out.
 */
const DEG = Math.PI / 180;
export const HEADLIGHT = (() => {
  const strip = { half: 0.62, deep: -SLOT.deep + 0.012, shallow: -SUNK - POCKET_DEEP - 0.012 };
  const at = faceSurface(SHAPE).at(0, SLOT.to - 0.004, (strip.deep + strip.shallow) / 2);
  return { ...strip, at, way: unit([0, -0.22, 1]), cone: [Math.cos(30 * DEG), Math.cos(14 * DEG)] as P2 };
})();
/**
 * A place on the windshield's pane, by its outline's own reckoning (windshield.ts GLASS: across, and up the face from its lip, m), in the model's frame: where
 * the jumper's nav marks its target, as Elite Dangerous does, only where the glass is (docs/jumper-plan/13-nav.md phase 2). The face is flat: so is the pane.
 */
export const onGlass = (x: number, v: number) => faceSurface(SHAPE).at(x, v, -SUNK - PANE);
/** Over the windshield, under the brow, a smaller pocket, not so deep, its upper edge stepped, one tongue jutting into it from starboard. */
const OVER: readonly P2[] = [
  [-0.7, 3.84], [-0.64, 3.925], [-0.47, 3.925], [-0.28, 4.115], [0.24, 4.115], [0.38, 3.95], [0.55, 3.95], [0.63, 3.83], [0.76, 3.78], [0.72, 3.73],
  [0.55, 3.77], [-0.07, 3.77], [-0.19, 3.675], [-0.47, 3.675], [-0.56, 3.75], [-0.72, 3.715], [-0.81, 3.685], [-0.83, 3.71], [-0.74, 3.78], [-0.21, 3.79],
  [-0.13, 3.87], [-0.64, 3.87], [-0.67, 3.84],
];
const OVER_DEEP = 0.05;
/** The line round the face, from the port cheek's lower ledge up and over, under the brow, to the middle (the starboard half the same). */
const EDGE_LINE: readonly P2[] = smooth(
  [[1.498, 1.131], [1.48, 1.3], [1.465, 1.5], [1.467, 1.7], [1.472, 1.95], [1.47, 2.2], [1.45, 2.5], [1.395, 2.84], [1.285, 3.25], [1.07, 3.665], [0.86, 4.02], [0.6, 4.26], [0.3, 4.42], [0, 4.47], [-0.3, 4.42]],
  3,
).slice(0, -3);
/** Where a seam crosses the brow's front, a plate's edge running out at it (so far round, m). */
const BROW_SEAM = 4.405;
/**
 * Its sides and roof, the same on both: plates standing at their own levels on a base sunk so deep under the hull's surface, wide channels
 * between them where the base shows. Their outlines are drawn from the show's two sunlit stills of its set piece, its port side (63) and its
 * starboard (61), both laid flat on our hull through cameras solved together on the corners they share (outside the repo), with the card's
 * view from above for the roof; how deep each lies is measured on the print model the owner gave as accurate. Along them from the hull's rear
 * end at the roof (m) and round them from the floor's middle (m; the floor's edge some 1.58 m round, the roof's middle 5.42), the plates run
 * on past the hull's ends and its foot, to be cut to it.
 */
/** How deep the plates along the roof's shoulder lie, the deepest of all. */
const SHOULDER = -0.045;
/** (`seam`: its edges come against another's, a dark line between them, its paint not rubbed there.) */
type SidePlate = { level: number; poly: readonly P2[]; holes?: readonly (readonly P2[])[]; seam?: boolean };
/**
 * On the aft plate, over the pod, as the last frames of the show's film of the ship folding its pods have it (laid flat on our hull like the pods' own
 * panels, outside the repo): along its foot a long recess, narrow at its fore end, so deep; over that a face like a flag standing out of it, flat on it,
 * its foot straight along the hull as the lines of the face on the pod's panel under it are (the owner, 2026-12-13: "isn't parallel to the one below";
 * the film's had it turned 2.5°, its fore end higher); what else of it runs along the hull, its head and the edge across its notch, straight along it too, its
 * long slant parallel to the plate's own fore of it, turned about its middle, and the recess's long edges straight along it ("Same for this panel"); its aft
 * end a point, the slant under its head running straight up to it ("the back panel pointy instead").
 */
export const AFT_RECESS: readonly P2[] = [[0.848, 3.48], [1.134, 3.24], [3.34, 3.24], [3.34, 3.36], [2.84, 3.36], [2.683, 3.48]];
const AFT_RECESS_DEEP = -0.1;
/** That plate's head, where it slants down to run on lower, fore of the flag. */
export const AFT_SLANT: readonly [P2, P2] = [[1.31, 4.36], [2.075, 3.92]];
export const AFT_FLAG: readonly P2[] = [[1.205, 3.998], [0.8316, 3.998], [1.112, 3.7885], [0.608, 3.7885], [0.732, 3.654], [1.803, 3.654]];
/**
 * On the fore plate by the nose, the slants that lean as the face there does at its fore end, all parallel to it (the owner, 2026-12-13: "the front side panel
 * needs to be trimmed and its lines adjusted too"): how far aft one goes for each metre up. The slant the lower plate's top makes, up to the channel round
 * the six-sided plate, and the face's step up under it, parallel to that.
 */
const NOSE_LEAN = 0.235 / 0.24;
export const NOSE_CHANNEL: readonly [P2, P2] = [[5.995, 2.73], [6.45, 2.44]];
const CHANNEL_LEAN = (NOSE_CHANNEL[1][0] - NOSE_CHANNEL[0][0]) / (NOSE_CHANNEL[0][1] - NOSE_CHANNEL[1][1]);
/** The foot of the face's step down aft: its aft end, trimmed, and the end of the slot under it are one line from there; how far along that line is so high. */
const TRIM: P2 = [6.00917, 2.24];
const trimAt = (r: number): P2 => [TRIM[0] + (TRIM[1] - r) * NOSE_LEAN, r];
/** The end of the slot low down, on that line; the step where the upper plate's foot comes down to the nose, its top kept. */
export const NOSE_SLOT_END: readonly [P2, P2] = [trimAt(1.9), trimAt(1.84)];
export const NOSE_STEP: readonly [P2, P2] = [[7.425 + 0.1 * NOSE_LEAN, 2.44], [7.425, 2.54]];
/**
 * Along the top of the face's aft part a strip of what was trimmed, put back ("Re-add that part", 2026-12-13): how high its foot is, where the middle of its end
 * is; that end as steep as the face's step down (how far aft it goes for each metre down), its top the foot of that step's.
 */
const STRIP = { foot: 2.11, end: 5.3767 };
const DROP_LEAN = (6.04083 - TRIM[0]) / (2.33 - TRIM[1]);
const stripEnd = (r: number): P2 => [STRIP.end + (r - (TRIM[1] + STRIP.foot) / 2) * DROP_LEAN, r];
/**
 * On the fore plate beside the pod's panel a face that stands out of it, flat on it, as those on the panel do: its fore end one slant where it was two
 * ("Make those straighter too"); its step up parallel to the channel's slant over it, its top kept; aft, its step down, then the strip along its top, then its
 * end, trimmed (it ran on 0.8 m further aft at that height, its end there two slants), in line with the slot's end under it.
 */
export const FORE_FACE: readonly P2[] = [
  [7.64, 1.97], [7.405, 2.21], [6.33375 + 0.12 * CHANNEL_LEAN, 2.21], [6.33375, 2.33], [6.04083, 2.33], TRIM, stripEnd(TRIM[1]), stripEnd(STRIP.foot), trimAt(STRIP.foot),
  trimAt(1.97),
];
/**
 * That face cut along the weapon bay's front edge (weapons.ts `seamAt`): what lies fore of it stays on the plate, what lies aft of it goes out with the bay's
 * panel (an outline cut by a straight line, each side's part, which here is one piece).
 */
function cutBy(poly: readonly P2[], keepFore: boolean): P2[] {
  const side = ([u, r]: P2) => (u - seamAt(r)) * (keepFore ? 1 : -1);
  const out: P2[] = [];
  poly.forEach((a, i) => {
    const b = poly[(i + 1) % poly.length]!;
    const [sa, sb] = [side(a), side(b)];
    if (sa >= 0) out.push(a);
    if (sa * sb < 0) {
      const t = sa / (sa - sb);
      out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
    }
  });
  return out;
}
export const [FACE_KEPT, FACE_OUT] = [cutBy(FORE_FACE, true), cutBy(FORE_FACE, false)];
const SIDE_PLATES: readonly SidePlate[] = [
  // The roof: a tongue from the rear, a long recess along it, and the roof over the nose round its end; the channel between them comes down
  // either side of the tongue and, aft, aslant to the long channel under the roof's shoulder.
  {
    level: 0,
    poly: [
      [-0.2, 5.45], [4.44, 5.45], [4.42, 5.4], [4.25, 4.95], [3.94, 4.95], [3.975, 5.02], [3.965, 5.13], [3.575, 5.13], [3.575, 5.07], [1.455, 5.07],
      [1.455, 4.99], [0.955, 4.99], [0.955, 5.07], [0.375, 5.07], [0.375, 4.95], [-0.2, 4.95],
    ],
  },
  // (Over the hood, where the roof is only so thick, that recess is not so deep.)
  { level: -0.05, poly: [[0.375, 5.07], [0.68, 5.07], [0.68, 4.93], [0.375, 4.93]] },
  // (At its fore end two small blocks, one a step over from the other: the owner's film of it flying into the gate.)
  { level: -0.06, poly: [[3.62, 5.03], [3.76, 5.03], [3.76, 5.095], [3.62, 5.095]] },
  { level: -0.06, poly: [[3.76, 4.965], [3.9, 4.965], [3.9, 5.03], [3.76, 5.03]] },
  { level: 0, poly: [[4.53, 5.45], [9.9, 5.45], [9.9, 4.95], [4.34, 4.95], [4.51, 5.4]] },
  {
    level: -0.02,
    poly: [
      [-0.2, 4.95], [0.375, 4.95], [0.375, 4.93], [3.9, 4.93], [3.94, 4.95], [4.25, 4.95], [4.185, 4.75], [2.55, 4.75], [3.11, 4.47], [-0.2, 4.47],
    ],
  },
  { level: -0.02, poly: [[2.97, 4.65], [4.245, 4.65], [4.34, 4.95], [9.9, 4.95], [9.9, 4.405], [5.605, 4.405], [5.565, 4.47], [3.255, 4.47]] },
  // Between the two long channels, aft and fore of the slanting one that joins them.
  { level: SHOULDER, poly: [[1.47, 4.36], [4.965, 4.36], [4.79, 4.06], [2.105, 4.06]] },
  { level: SHOULDER, poly: [[5.065, 4.36], [5.64, 4.36], [5.605, 4.405], [9.9, 4.405], [9.9, 4.06], [4.9, 4.06]] },
  // Under them, aft: down to the channel over the pod.
  {
    level: SHOULDER,
    poly: [[-0.2, 4.36], ...AFT_SLANT, [4.55, 3.92], [4.6, 3.87], [4.98, 3.87], [4.6, 3.575], [4.045, 3.575], [3.64, 3.17], [-0.2, 3.17]],
    holes: [AFT_RECESS],
  },
  // The six-sided plate, each of its slanting edges parallel to the one across the channel from it (the owner, 2026-12-13: "These solid lines needs to be
  // parallel to the dashed ones"), turned about its middle: aft the plate over it and the pod's panel under it, fore the fore plate.
  { level: -0.02, poly: [[3.678, 3.093], [4.04, 3.455], [5.118, 3.455], [5.426, 3.115], [5.109, 2.82], [3.982, 2.82]] },
  // Fore, by the nose: the upper one, a recess running into it from the nose, its foot stepping down; the lower one, a recess along its
  // foot, stepping up at the nose.
  {
    level: 0,
    poly: [
      [5.14, 3.92], [9.9, 3.92], [9.9, 3.42], [5.73, 3.42], [5.645, 3.31], [6.17, 3.31], [6.44, 3.12], [9.9, 3.12], [9.9, 2.44], ...NOSE_STEP,
      [6.505, 2.54], [6.025, 2.83], [5.28, 2.83], [5.57, 3.1], [5.14, 3.575], [4.76, 3.575],
    ],
  },
  {
    level: 0,
    poly: [
      [4.75, 2.73], ...NOSE_CHANNEL, [9.9, 2.44], [9.9, 2.16], [8.01, 2.16], [7.745, 1.95], [7.005, 1.94], [6.995, 1.9], ...NOSE_SLOT_END,
      [9.9, 1.84], [9.9, 1.3], [5.22, 1.3], ...[...WEAPON_PANEL].reverse(), [5.2, 2.46],
    ],
  },
  // Under the pod (pods.ts): the corner its panel leaves; the hull's own foot, which runs on from the fore plate to the rear.
  { level: -0.012, poly: CORNER, seam: true },
  { level: 0, poly: [[-0.2, FOOT], [5.23, FOOT], [5.225, 1.3], [-0.2, 1.3]] },
];
/**
 * Its rear, the ramp's face, measured on the print model the owner gave as accurate seen square to it from behind (outside the repo), with
 * the card's view from behind and the show's clip of it flying off: across (m, its port side +) and up the rear from the floor (m). A rim
 * round it; the rear set back in it; the ramp's door (ramp.ts) over its doorway; under that the slot the ramp's root turns in, a post at each end
 * that holds its hinge; beside the door shapes cut in the rear, not the same on both sides.
 */
const REAR_RIM = 0.2;
const HINGE_POSTS: readonly (readonly P2[])[] = [[[-0.93, 0.05], [-0.87, 0.05], [-0.87, 0.185], [-0.93, 0.185]], [[0.87, 0.05], [0.93, 0.05], [0.93, 0.185], [0.87, 0.185]]];
/**
 * Cut in the rear beside the door, so deep, as the show's film of the set piece open at dusk has them (where they are, the print model too): to port
 * one like a wedge high up, one along the rim, narrow low down; to starboard a tall narrow one, its foot aslant, and one along the rim, wide low down.
 * (The print model has a block with a dark slot on the floor of each of those along the rim: the card's view from behind and the show's clips have none,
 * and the owner doubted them, 2026-12-13.)
 */
const REAR_CUTS: readonly (readonly P2[])[] = [
  [[1.26, 2.24], [1.26, 1.645], [1.455, 1.9], [1.43, 1.955]],
  [[1.36, 1.5], [1.47, 1.66], [1.53, 1.6], [1.565, 1.4], [1.575, 1.2], [1.565, 0.9], [1.53, 0.6], [1.49, 0.46], [1.465, 0.5], [1.48, 0.94], [1.45, 1.06], [1.36, 1.17]],
  [[-1.15, 2.4], [-1.15, 1.12], [-1.277, 1.25], [-1.277, 2.22]],
  [[-1.47, 1.5], [-1.52, 1.6], [-1.55, 1.52], [-1.575, 1.2], [-1.565, 0.9], [-1.53, 0.6], [-1.47, 0.42], [-1.42, 0.35], [-1.3, 0.43], [-1.25, 0.79], [-1.47, 1.05]],
];
const REAR_CUT_DEEP = 0.05;
/**
 * Over the door, as on the show's set piece (the owner, 2026-12-14: "add the losange panel above it", with a line drawn round the door's head): a band
 * standing out of the set-back rear round the door's head, from where its corners are cut, `LINTEL.from` to `LINTEL.to` off the door's edge, its outer
 * edge stepped as the door's own head is; over it, in the middle, a flat hexagon (`HEXAGON`: its half width, the half width of its top and foot, its half
 * height, how far over the band). Both stand out so far (`RAISED`).
 */
const LINTEL = { from: 0.03, to: 0.11, below: 0.12 };
const HEXAGON = { half: 0.17, flat: 0.11, high: 0.06, over: 0.06 };
const RAISED = 0.02;
export const [LINTEL_PLATE, HEXAGON_PLATE] = ((): [P2[], P2[]] => {
  const [inner, outer] = [inset(DOOR, -LINTEL.from), inset(DOOR, -LINTEL.to)];
  const end = DOOR[2]![1] - LINTEL.below;
  // (The door's head, from its port side's top over to its starboard side's: its outline's corners after its foot's two.)
  const head = (o: readonly P2[]) => o.slice(2);
  const band: P2[] = [[outer[2]![0], end], ...head(outer), [outer[9]![0], end], [inner[9]![0], end], ...head(inner).reverse(), [inner[2]![0], end]];
  const top = Math.max(...outer.map(([, v]) => v));
  const v = top + HEXAGON.over + HEXAGON.high;
  const { half, flat, high } = HEXAGON;
  return [band, [[-half, v], [-flat, v - high], [flat, v - high], [half, v], [flat, v + high], [-flat, v + high]]];
})();
/**
 * Its belly, its frame and its spine measured on the print model's two floor plates (outside the repo), what is on them after the show's film of it flying
 * over the camera: across (m, its port side +) and along from where the plates meet (m: forward on the fore plate, back on the aft one). On the tray's flat
 * bottom a frame round a dark field sunk so deep up into it. In that, either side alike: down the middle a spine of a light metal, not so deep, narrow at
 * its fore end; beside that two panels of the hull's own paint, a corner cut off each; fins across the channel; a cylinder in three lengths, a strip
 * along the frame beside it. On the spine a block, a ringed disc, two discs, and a bottle-shaped outline either side of where the plates meet,
 * standing to the frame's level.
 */
const BELLY = { half: 1.0075, fore: 3.185, aft: 2.365, deep: 0.13, spine: 0.04 };
const METAL: V3 = [0.36, 0.37, 0.355];
const FORE_SPINE: readonly P2[] = [
  [-0.3175, 0], [0.3175, 0], [0.3175, 1.99], [0.2, 2.03], [0.2, 2.34], [0.12, 2.38], [0.12, 3.05], [-0.12, 3.05], [-0.12, 2.38], [-0.2, 2.34], [-0.2, 2.03], [-0.3175, 1.99],
];
const FORE_PANELS: readonly (readonly P2[])[] = [
  [[0.2, 3.12], [0.97, 3.12], [0.94, 2.62], [0.62, 2.35], [0.2, 2.42]].map(([x, v]) => [x!, v!] as P2), [[0.47, 1.83], [0.47, 1.2], [0.74, 0.95], [0.97, 0.95], [0.97, 2.12], [0.8, 2.12]],
];
const FORE_PANEL_UP = 0.1;
/** The fins: so far along (m, aft under 0), reaching out from the spine to here: no further than the second panel where that is. */
const FINS = { from: 1.75, to: -0.27, n: 11, reach: 0.7, short: 0.45, until: 1.15, up: 0.075 };
const FORE_BOTTLE: readonly P2[] = [
  [-0.2025, 1.515], [-0.1775, 1.515], [-0.1775, 1.085], [-0.0425, 0.99], [0.0425, 0.99], [0.1725, 1.085], [0.1725, 1.515], [0.1975, 1.515], [0.1975, 1.07],
  [0.0675, 0.98], [0.0675, 0.88], [0.1275, 0.73], [0.1275, 0.045], [-0.1275, 0.045], [-0.1275, 0.735], [-0.0675, 0.885], [-0.0675, 0.98], [-0.2025, 1.075],
];
const FORE_BOTTLE_HOLES: readonly (readonly P2[])[] = [
  [[-0.0425, 0.885], [0.0425, 0.88], [0.0975, 0.73], [0.0975, 0.44], [-0.0975, 0.44], [-0.0975, 0.735]],
  [[-0.0975, 0.2], [0.0975, 0.2], [0.0975, 0.25], [-0.0975, 0.25]],
];
const FORE_BOX: readonly P2[] = [[-0.15, 2.08], [0.15, 2.08], [0.15, 2.29], [-0.15, 2.29]];
const FORE_DISC = { at: [0, 1.7475] as P2, r: 0.1635, ring: [0.195, 0.2225] as const };
const AFT_SPINE: readonly P2[] = [[-0.3175, 0], [0.3175, 0], [0.3175, 2.285], [-0.3175, 2.285]];
const AFT_SPINE_END: readonly P2[] = [[-0.2425, 2.285], [0.2425, 2.285], [0.2425, 2.365], [-0.2425, 2.365]];
const AFT_BLOCK: readonly P2[] = [[-1.0075, 1.985], [-0.8175, 1.91], [-0.8175, 0.615], [-1.0025, 0.555]];
const CYLINDERS = { x: 0.47, r: 0.062, runs: [[0.4, 0.86], [0.96, 1.3], [1.4, 1.95]] as const };
const AFT_DISCS: readonly P2[] = [[0.1225, 1.225], [0.1175, 0.985]];
const AFT_BOTTLE: readonly P2[] = [
  [-0.1725, 0.77], [0.1375, 0.77], [0.1275, 0.425], [0.0675, 0.275], [0.0675, 0.175], [0.1975, 0.085], [0.1975, 0], [0.1725, 0], [0.1725, 0.07], [0.0425, 0.165],
  [-0.0425, 0.165], [-0.0675, 0.15], [-0.1775, 0.07], [-0.1775, 0], [-0.2025, 0], [-0.2025, 0.08], [-0.0675, 0.175], [-0.0675, 0.27], [-0.1275, 0.42],
  [-0.1275, 0.61], [-0.1725, 0.61],
];
const AFT_BOTTLE_HOLE: readonly P2[] = [[-0.0975, 0.56], [0.0975, 0.56], [0.0975, 0.425], [0.0375, 0.27], [-0.0425, 0.27], [-0.0975, 0.42]];

/** Which part of the nose a stretch of the hull's section ends in: the brow over the top, a cheek either side, the face between them. */
type NoseZone = 'brow' | 'cheek' | 'face';
function noseZone(a: P2, b: P2): NoseZone {
  if (Math.min(a[1], b[1]) >= BROW_FROM - 1e-6) return 'brow';
  if (Math.max(a[1], b[1]) <= CHEEK_TO + 1e-6 && Math.min(Math.abs(a[0]), Math.abs(b[0])) >= CHEEK_TIP - 1e-6) return 'cheek';
  return 'face';
}
/**
 * Where the hull ends at the nose so high up (z): at the face, set back from the nose's plane; at the brow's front and the cheeks', straight
 * forward of it; under the cheeks' tip on the slope back to the floor at the face's foot.
 */
function noseEnd(s: Shape, y: number, zone: NoseZone): number {
  const e = ends(s);
  const face = (at: number) => e.front - (SUNK + (at - s.lip) * e.faceOut[1]) / e.faceOut[2];
  if (zone === 'face') return face(y);
  if (zone === 'brow' || y >= TIP) return face(y) + FORWARD;
  const [foot, tip] = [face(0), face(TIP) + FORWARD];
  return foot + ((tip - foot) * y) / TIP;
}
/**
 * Its tail: past the ramp's plane run on the roof, from so far round (m), to an upright end, and either side the plates under its shoulder,
 * from so far round to so far, to an end sloping forward so far for each metre down (40° from the floor: 36 to 42° on the show's clip, its stills
 * and a blueprint), until it meets the ramp's plane over the pods' housings. Between them the channel runs out open: the sky shows through it.
 */
const ROOF_FROM = 4.47;
const WING = { from: 3.17, to: 4.36, lean: 1.192 };
const WING_TOP = heightAt(SHAPE, WING.to);
/** Which part of its rear a stretch of the hull's side ends in (its middle so far round): the roof, the plates beside it, the ramp's plane. */
type TailZone = 'roof' | 'wing' | 'ramp';
const tailZone = (r: number): TailZone => (r > ROOF_FROM ? 'roof' : r > WING.from && r < WING.to ? 'wing' : 'ramp');
/** Where the hull ends at its rear so high up (z). */
function tailEnd(s: Shape, y: number, zone: TailZone): number {
  const e = ends(s);
  return Math.min(e.rearAt(y), zone === 'ramp' ? Infinity : zone === 'roof' ? e.rear : e.rear + (WING_TOP - y) * WING.lean);
}
/** Whether a place is in a polygon. */
function within(poly: readonly P2[], [x, y]: P2): boolean {
  let odd = false;
  for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) {
    const [a, b] = [poly[i]!, poly[j]!];
    if (a[1] > y !== b[1] > y && x < ((b[0] - a[0]) * (y - a[1])) / (b[1] - a[1]) + a[0]) odd = !odd;
  }
  return odd;
}
/** How high the sides' plates begin and end where they run out at the hull's ends, and the corners of the pods' and weapon bays: the hull's section has a corner at each. */
const SIDE_STEPS: readonly number[] = [...new Set(SIDE_PLATES.flatMap((pl) => pl.poly.filter(([u]) => u > SHAPE.long || u < 0).map(([, r]) => r)))]
  .concat(BAY.steps, [OPENING.low, OPENING.high])
  .filter((r) => r > SHAPE.keel + 1e-6 && r < 5.4)
  .map((r) => heightAt(SHAPE, r));
/** How far off the hull's surface what lies there is (so far along from the roof's rear end, so far round): a plate, or the channels' floor. */
const levelAt = (at: P2) => SIDE_PLATES.reduce((m, pl) => (pl.level > m && within(pl.poly, at) ? pl.level : m), -SIDE_DEEP);
/**
 * The hull's edge at its nose or at the ramp's plane, its port side, between two heights: the corners of its side there (`flank`, from its foot
 * up), each stretch as far off the hull's surface as what runs out at it, a plate, the floor of a channel between two, or the inside of what
 * runs on past the ramp, so that nothing of that end stands over them or closes a channel.
 */
function sideEdge(s: Shape, flank: Flank, end: 'nose' | 'rear', lo: number, hi: number): P2[] {
  const out: P2[] = [];
  for (let k = 0; k + 1 < flank.length; k++) {
    const [a, b] = [flank[k]!, flank[k + 1]!];
    if (a.p[1] < lo - 1e-9 || b.p[1] > hi + 1e-9) continue;
    const y = (a.p[1] + b.p[1]) / 2;
    const r = (a.s + b.s) / 2;
    const level = levelAt([(end === 'nose' ? noseEnd(s, y, noseZone(a.p, b.p)) - 0.01 : ends(s).rearAt(y) + 0.01) - ends(s).rear, r]);
    for (const c of [a, b]) {
      const h = end === 'rear' && tailZone(r) !== 'ramp' ? -shellDeep(c.s) : level;
      const q: P2 = [c.p[0] + c.n[0] * h, c.p[1] + c.n[1] * h];
      const last = out[out.length - 1];
      if (!last || Math.hypot(q[0] - last[0], q[1] - last[1]) > 1e-9) out.push(q);
    }
  }
  return out;
}

export type Jumper = {
  /**
   * Its hull and cabin; its ramp, shut, to be turned down about its hinge (ramp.ts `RAMP`, `rampDown`); its pods' moving parts, shut, to be put where they
   * are on their way (pods.ts `podPlaces`); its panes of glass (drawn after, see-through): triangles, STRIDE floats a corner.
   */
  solid: Float32Array;
  /**
   * The same in three, one after the other in it: its hull and all that is seen from outside (`outside`); what of its inside shows through its windshield,
   * the door between its rooms shut (`fore`: cabin.ts `Rooms`); the rest of it, its aft cabin (`aft`). glShip.ts draws the inside only from where it shows.
   */
  outside: Float32Array;
  fore: Float32Array;
  aft: Float32Array;
  /** What holds its hull, its ramp shut (its inside is in that); its windshield's plane: what is not before it does not see through it (`n`·p < `d`). */
  box: { lo: V3; hi: V3 };
  window: { n: V3; d: number };
  ramp: Float32Array;
  pods: readonly Pod[];
  /** Its weapon bays' moving parts, shut, to be slid straight out of its sides (weapons.ts `weaponAt`). */
  weapons: readonly WeaponPart[];
  /** The two leaves of the door in the wall between its rooms, port and starboard, shut, to be slid apart (`leafAt`). */
  leaves: readonly Leaf[];
  glass: Float32Array;
  /** A sphere that holds it, its ramp up or down, its pods in or out. */
  centre: V3;
  radius: number;
};

/**
 * Between each two corners of the section round the hull's side (how far round, m), what is kept of a piece of a plate lying so far off the
 * surface there: up to where the hull ends at its nose (`fore`), from where it ends at its rear (`aft`), as high as that is (lower, the deeper
 * it lies): at the brow's front where it is under the brow (`brow`), at the tail's end where that is (`tail`), or if asked no further than
 * the face and the ramp's plane.
 */
type Strip = { lo: number; hi: number; brow: boolean; tail: boolean; fore: Kept; aft: Kept };
type Kept = (part: readonly P2[], h: number, short: boolean) => P2[];
function hullStrips(s: Shape, flank: Flank): Strip[] {
  const e = ends(s);
  return flank.slice(1).map((b, k) => {
    const a = flank[k]!;
    const [nose, tail] = [noseZone(a.p, b.p), tailZone((a.s + b.s) / 2)];
    const keep = (part: readonly P2[], h: number, end: (y: number) => number, sign: number) => {
      const [ua, ub] = [end(a.p[1] + a.n[1] * h) - e.rear, end(b.p[1] + b.n[1] * h) - e.rear];
      return keepSide(part, (p) => sign * ((p[0] - ua) * (b.s - a.s) - (ub - ua) * (p[1] - a.s)));
    };
    return {
      lo: a.s,
      hi: b.s,
      brow: nose === 'brow',
      tail: tail !== 'ramp',
      fore: (part, h, short) => keep(part, h, (y) => (a.p[1] < 0 ? skirtEnd(s, y) : noseEnd(s, y, nose === 'brow' && short ? 'face' : nose)), -1),
      aft: (part, h, short) => keep(part, h, (y) => tailEnd(s, y, short ? 'ramp' : tail), 1),
    };
  });
}

/** Where the chin stands (z), an upright plate under the face's foot, some 4 cm back from it, between the cheeks: straight up from the sides' foot. */
const chinAt = (s: Shape) => skirtEnd(s, -SKIRT);

/** One of the door's leaves: on which side (1 port, -1 starboard), its triangles, shut. */
export type Leaf = { side: 1 | -1; data: Float32Array };
/** How far one of them is from where it is shut, the door so far open (0 shut, 1 open): slid into the wall on its side. */
export const leafAt = (side: 1 | -1, open: number): V3 => [side * LEAF.slide * Math.max(0, Math.min(1, open)), 0, 0];

/** Where its sides' lower part, under its floor, ends at the nose so high up (z; `y` under 0): sloping back from the floor to its foot. */
function skirtEnd(s: Shape, y: number): number {
  return ends(s).rearAt(0) + MEET + CHIN.top + ((CHIN.top - CHIN.foot) / SKIRT) * y;
}
/**
 * The puddle jumper, its floor at y = 0 (its belly hangs `JUMPER.hang` under it), its nose towards +z, its port side +x; at a level of detail (detail.ts: 0
 * all of it, for close up, the coarser ones for further away).
 */
export function makeJumper(s: Shape = SHAPE, level: Level = 0): Jumper {
  return madeAt(level, () => make(s));
}
/** How far apart the corners round its section are at each level (m), the bends of all that lies on it with them. */
export const STEPS = [0.04, 0.08, 0.14, 0.25];
function make(s: Shape): Jumper {
  const solid = new Mesh();
  const door = new Mesh();
  const glass = new Mesh();
  const HULL = COLOURS[MAT.hull]!;
  const e = ends(s);
  const stops = [s.lip, TIP, CHEEK_TO, BROW_FROM, ...SIDE_STEPS];
  const half = section(s, STEPS[detail()]!, stops, [CHEEK_TIP]);
  // Round the whole section: its port half, then its starboard half back down.
  const ring = [...half, ...half.slice(1, -1).reverse().map((c) => ({ p: [-c.p[0], c.p[1]] as P2, n: [-c.n[0], c.n[1]] as P2, s: c.s }))];
  const N = ring.length;
  // --- The tube, from the rear's cut to the nose's: the base its sides' plates stand on, sunk under its surface, dark in the channels
  // between them, the pods' bays cut in it. (To the face at the nose, forward to the cheeks' front where they are; under the brow to the face,
  // the plates over it reaching on to the brow.) The floor is the belly's.
  const BASE = mul(HULL, 0.62);
  const sunk = (c: { p: P2; n: P2 }): { p: P2; n: P2 } => ({ p: [c.p[0] - c.n[0] * SIDE_DEEP, c.p[1] - c.n[1] * SIDE_DEEP], n: c.n });
  for (let i = 0; i < N; i++) {
    const [a, b] = [ring[i]!, ring[(i + 1) % N]!];
    if (a.p[1] === 0 && b.p[1] === 0) continue;
    // (Higher up the cheeks are thinner than it is sunk, and no channel runs out at their front.)
    const zone = noseZone(a.p, b.p) === 'cheek' && Math.max(a.p[1], b.p[1]) < 0.7 ? 'cheek' : 'face';
    const [p, q] = [sunk(a), sunk(b)];
    const at = (c: { p: P2; n: P2 }, z: number): Corner => ({ p: [c.p[0], c.p[1], z], n: [c.n[0], c.n[1], 0] });
    const strip = (from: P2, to: P2) => solid.poly([at(p, from[0]), at(q, from[1]), at(q, to[1]), at(p, to[0])], BASE, MAT.rough);
    const [rear, nose]: [P2, P2] = [[e.rearAt(p.p[1]), e.rearAt(q.p[1])], [noseEnd(s, p.p[1], zone), noseEnd(s, q.p[1], zone)]];
    const [lo, hi] = [Math.min(a.s, b.s), Math.max(a.s, b.s)];
    const opens = [openAt(lo, hi), weaponOpenAt(lo, hi)].filter((o): o is { aft: P2; fore: P2 } => o !== null).sort((o, q) => o.aft[0] - q.aft[0]);
    const edge = (u: P2): P2 => (a.s < b.s ? [e.rear + u[0], e.rear + u[1]] : [e.rear + u[1], e.rear + u[0]]);
    let from = rear;
    for (const open of opens) {
      strip(from, edge(open.aft));
      from = edge(open.fore);
    }
    strip(from, nose);
  }
  // (The same under its floor's edge, down to its side's foot.)
  const flank = flankOf(s, half);
  for (const side of [1, -1])
    for (let i = 0; i + 1 < flank.length && flank[i]!.p[1] < 0; i++) {
      const [a, b] = [flank[i]!, flank[i + 1]!];
      const [p, q] = [sunk(a), sunk(b)];
      const at = (c: { p: P2; n: P2 }, z: number): Corner => ({ p: [side * c.p[0], c.p[1], z], n: [side * c.n[0], c.n[1], 0] });
      solid.poly([at(p, e.rearAt(p.p[1])), at(q, e.rearAt(q.p[1])), at(q, skirtEnd(s, b.p[1])), at(p, skirtEnd(s, a.p[1]))], BASE, MAT.hull);
      // (At its foot straight down to the sides' flat underside, whose other face a channel running down to it shows.)
      if (i > 0) continue;
      const [x, y0] = a.p;
      const [za, zb] = [e.rearAt(y0), skirtEnd(s, y0)];
      const q0 = p.p;
      solid.flat([[side * q0[0], q0[1], e.rearAt(q0[1])], [side * q0[0], q0[1], zb], [side * q0[0], y0, zb], [side * q0[0], y0, za]], [side, 0, 0], BASE, MAT.hull);
      solid.flat([[side * q0[0], y0, za], [side * x, y0, za], [side * x, y0, zb], [side * q0[0], y0, zb]], [0, 1, 0], BASE, MAT.hull);
      // (And at its rear end the rear's other face, which shows over that underside's edge from low down in front.)
      solid.flat([[side * q0[0], q0[1], e.rearAt(q0[1])], [side * q0[0], y0, za], [side * x, y0, za]], mul(e.rearOut, -1), BASE, MAT.hull);
    }
  face(solid, glass, s, flank);
  belly(solid, s, flank);
  sides(solid, s, flank);
  rear(solid, door, s, ring, flank);
  for (const to of [solid, mirrored(solid)]) {
    bay(to, s, flank);
    weaponBay(to, s, flank);
  }
  const leaves: [Mesh, Mesh] = [new Mesh(), new Mesh()];
  // (Its inside's outline from the finest section whatever the level: a few broad faces, the window cut in the one, which a coarser one could close.)
  const rooms = { fore: new Mesh(), aft: new Mesh() };
  cabin(rooms, s, detail() ? section(s, STEPS[0]!, stops, [CHEEK_TIP]) : half, GLASS, leaves);

  const solidF = new Float32Array([...solid.out, ...rooms.fore.out, ...rooms.aft.out]);
  const [o, f] = [solid.out.length, solid.out.length + rooms.fore.out.length];
  const [outside, fore, aft] = [solidF.subarray(0, o), solidF.subarray(o, f), solidF.subarray(f)];
  const rampF = new Float32Array(door.out);
  const glassF = new Float32Array(glass.out);
  const podsF = pods(s, flank);
  const weaponsF = weapons(s, flank, FACE_OUT);
  // (A sphere round it all, its ramp shut or on its way down, to level with the ground it stands on, its pods in or on their way out.)
  const places = (data: Float32Array, turn: number) => Array.from({ length: data.length / STRIDE }, (_, k) => rampAt([data[k * STRIDE]!, data[k * STRIDE + 1]!, data[k * STRIDE + 2]!], turn));
  const down = rampDown(JUMPER.hang);
  const all = [places(solidF, 0), places(weaponsAt(weaponsF, 1), 0), ...[0, 0.25, 0.5, 0.75, 1].flatMap((k) => [places(rampF, down * k), places(podsAt(podsF, k), 0)])].flat();
  let lo: V3 = [Infinity, Infinity, Infinity];
  let hi: V3 = [-Infinity, -Infinity, -Infinity];
  for (const p of all) {
    lo = [Math.min(lo[0], p[0]), Math.min(lo[1], p[1]), Math.min(lo[2], p[2])];
    hi = [Math.max(hi[0], p[0]), Math.max(hi[1], p[1]), Math.max(hi[2], p[2])];
  }
  const centre = mul(add(lo, hi), 0.5);
  const radius = all.reduce((r, p) => Math.max(r, Math.hypot(p[0] - centre[0], p[1] - centre[1], p[2] - centre[2])), 0);
  const corners = (data: Float32Array) => Array.from({ length: data.length / STRIDE }, (_, k): V3 => [data[k * STRIDE]!, data[k * STRIDE + 1]!, data[k * STRIDE + 2]!]);
  const hull = corners(outside);
  const box = { lo: [0, 1, 2].map((k) => hull.reduce((m, p) => Math.min(m, p[k]!), Infinity)) as V3, hi: [0, 1, 2].map((k) => hull.reduce((m, p) => Math.max(m, p[k]!), -Infinity)) as V3 };
  // (Through the innermost of its panes, a centimetre further in.)
  const out = ends(s).faceOut;
  const window = { n: out, d: corners(glassF).reduce((m, p) => Math.min(m, dot(p, out)), Infinity) - 0.01 };
  return { solid: solidF, outside, fore, aft, box, window, ramp: rampF, pods: podsF, weapons: weaponsF, leaves: leaves.map((m, k): Leaf => ({ side: k ? -1 : 1, data: new Float32Array(m.out) })), glass: glassF, centre, radius };
}

/** Which of its rooms are drawn (cabin.ts `Rooms`). */
export type Seen = { fore: boolean; aft: boolean };
export const ALL: Seen = { fore: true, aft: true };
export const NONE: Seen = { fore: false, aft: false };
/**
 * What of its inside can be seen from a place (in its own frame, its floor at 0): all of it from in what holds its hull, or through its ramp, down; from
 * outside, through its windshield, what is before the door between its rooms, and what is behind if that is open; nothing else (jumperRooms.test.ts).
 */
export function seen(ship: Jumper, at: readonly [number, number, number], { turn, door }: { turn: number; door: number }): Seen {
  const { box, window } = ship;
  const within = [0, 1, 2].every((k) => at[k]! > box.lo[k]! - 0.05 && at[k]! < box.hi[k]! + 0.05);
  if (within || turn > 0) return ALL;
  const through = at[0] * window.n[0] + at[1] * window.n[1] + at[2] * window.n[2] > window.d;
  return { fore: through, aft: through && door > 0 };
}

/** A part somewhere else: its triangles with each corner's place, and the way it faces, put there. */
function moved(data: Float32Array, at: (p: V3) => V3, way: (n: V3) => V3): Float32Array {
  const out = new Float32Array(data);
  for (let k = 0; k < out.length; k += STRIDE) out.set([...at([out[k]!, out[k + 1]!, out[k + 2]!]), ...way([out[k + 3]!, out[k + 4]!, out[k + 5]!])], k);
  return out;
}
/** Where one of its pods' parts is, so much of the way out (0 in, 1 out). */
export const podAt = ({ part, side }: Pod, places: ReturnType<typeof podPlaces>): Place => (side > 0 ? places[part] : across(places[part]));
/** Its pods' parts in one, so much of the way out. */
function podsAt(parts: readonly Pod[], out: number): Float32Array {
  const places = podPlaces(out);
  return inA(parts.map((pod) => moved(pod.data, (p) => put(podAt(pod, places), p), (n) => facing(podAt(pod, places), n))));
}
/** Its weapon bays' moving parts in one, so much of the way out. */
function weaponsAt(parts: readonly WeaponPart[], out: number): Float32Array {
  return inA(parts.map(({ part, side, data }) => moved(data, (p) => add(p, weaponAt(part, side, out)), (n) => n)));
}
function inA(parts: readonly Float32Array[]): Float32Array {
  const out = new Float32Array(parts.reduce((m, p) => m + p.length, 0));
  parts.reduce((at, p) => (out.set(p, at), at + p.length), 0);
  return out;
}
/**
 * Its hull, its cabin, its ramp, its pods, its weapon bays and its door in one, the ramp turned down so far (radians; shut if not said), the pods so much of the
 * way out (in if not), the door between its rooms so far open (open if not), the weapon bays so much of the way out (in if not).
 */
export function inOne(j: Jumper, turn = 0, out = 0, door = 1, armed = 0): Float32Array {
  const ramp = turn === 0 ? j.ramp : moved(j.ramp, (p) => rampAt(p, turn), (n) => sub(rampAt([n[0], RAMP.hinge[0] + n[1], RAMP.hinge[1] + n[2]], turn), [0, ...RAMP.hinge]));
  return inA([j.solid, ramp, podsAt(j.pods, out), weaponsAt(j.weapons, armed), ...j.leaves.map(({ side, data }) => moved(data, (p) => add(p, leafAt(side, door)), (n) => n))]);
}

/**
 * How much of the day's light reaches a place on one of its flat ends (its way out `out`; `place`: where a place on it is across and up, `at`
 * how far along the hull it is so high up) past what runs on beyond it, straight along the hull (`walls`: lines round the hull's section,
 * across and up, m, each with where it ends so high up, z): the share of what comes from all round before it, the ground's a third as strong
 * as the sky's, that they don't hide; a little comes back off them.
 */
type Screen = { line: readonly P2[]; end: (y: number) => number };
function daylight(out: V3, place: (a: number, b: number) => P2, at: (y: number) => number, walls: readonly Screen[]): Light {
  const rise = unit(cross([1, 0, 0], out));
  const WAYS = 64;
  // (Ways spread evenly as light falls on it.)
  const ways = Array.from({ length: WAYS }, (_, k) => {
    const [r, a] = [Math.sqrt((k + 0.5) / WAYS), k * 2.399963];
    const d = add(add([r * Math.cos(a), 0, 0], mul(rise, r * Math.sin(a))), mul(out, Math.sqrt(1 - r * r)));
    return { d, bright: d[1] > 0 ? 1 : 0.35 };
  });
  const all = ways.reduce((m, w) => m + w.bright, 0);
  const sign = Math.sign(out[2]);
  const parts = walls.flatMap(({ line, end }) => line.slice(1).map((b, i) => ({ a: line[i]!, b, end })));
  const known = new Map<number, number>();
  return (x, v) => {
    const key = Math.round(Math.abs(x) * 1e4) * 1e6 + Math.round(v * 1e4);
    const had = known.get(key);
    if (had !== undefined) return had;
    // (From a centimetre in off the walls' own feet.)
    const [px, py] = place(Math.abs(x), v);
    const l = Math.hypot(px, py - 1.4) || 1;
    const [x0, y0] = [px - (0.01 * px) / l, py - (0.01 * (py - 1.4)) / l];
    const z0 = at(y0);
    let seen = 0;
    for (const { d, bright } of ways) {
      const hidden = parts.some(({ a, b, end }) => {
        // (Hidden where the way crosses a wall before that ends: the wall's ends either side of the way, and the crossing ahead on it.)
        const [pa, pb] = [d[0] * (a[1] - y0) - d[1] * (a[0] - x0), d[0] * (b[1] - y0) - d[1] * (b[0] - x0)];
        if (pa > 0 === pb > 0) return false;
        const k = pa / (pa - pb);
        const [cx, cy] = [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k];
        const t = Math.abs(d[0]) > Math.abs(d[1]) ? (cx - x0) / d[0] : (cy - y0) / d[1];
        return t > 0 && sign * (end(cy) - z0 - t * d[2]) > 0;
      });
      if (!hidden) seen += bright;
    }
    const lit = 0.14 + (0.86 * seen) / all;
    known.set(key, lit);
    return lit;
  };
}

/** Whether an edge of a side plate lies on another plate as high or higher (no edge then shows there). */
function shared(ring: readonly P2[], i: number, level: number): boolean {
  const [a, b] = [ring[i]!, ring[(i + 1) % ring.length]!];
  const l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
  const n: P2 = [-(b[1] - a[1]) / l, (b[0] - a[0]) / l];
  // (Looked at just either side of its middle: a plate there as high on both.)
  return [1, -1].every((k) => levelAt([(a[0] + b[0]) / 2 + n[0] * 0.004 * k, (a[1] + b[1]) / 2 + n[1] * 0.004 * k]) >= level - 1e-9);
}

/**
 * A plate on the hull's side between two levels off it, its top and its walls (out of it along its edges, into its holes), all cut strip
 * by strip to where the hull ends.
 */
function plate(mesh: Mesh, surf: Surface, strips: readonly Strip[], poly: readonly P2[], lo: number, hi: number, col: V3, { holes = [], seam = false }: Partial<SidePlate> = {}) {
  // (Which strip a piece of it is on: an edge between two, on the one over it.)
  const strip = (r: number) => strips.find((q) => r >= q.lo - 1e-4 && r < q.hi - 1e-4);
  const middle = (part: readonly P2[]) => part.reduce((m, p) => m + p[1], 0) / part.length;
  const outline = withHoles(poly, holes);
  for (const [i, j, k] of triangles(outline))
    for (const piece of pieces([outline[i]!, outline[j]!, outline[k]!], surf.bends)) {
      const on = strip(middle(piece));
      const corners = on ? on.aft(on.fore(piece, hi, false), hi, false).map(([a, b]): Corner => ({ p: surf.at(a, b, hi), n: surf.out(a, b) })) : [];
      mesh.poly(corners, col, MAT.hull, { facing: corners.reduce<V3>((m, c) => add(m, c.n), [0, 0, 0]) });
    }
  // (What of a rubbed edge is within the hull's ends: not the slivers under a millimetre that a bend by the plate's own edge cuts off.)
  const cut = (piece: P2[]): P2[] => {
    const round = piece.map((p) => p[1]);
    const on = Math.max(...round) - Math.min(...round) > 1e-3 ? strip(middle(piece)) : undefined;
    return on ? on.aft(on.fore(piece, hi, false), hi, false) : [];
  };
  // (Its walls, a hand high, nothing from as far as the coarsest level of detail serves: the channels between the plates are under a pixel there.)
  if (detail() === 3) return;
  for (const [ring, into] of [[poly, false] as const, ...holes.map((h) => [h, true] as const)]) {
    if (!seam) mesh.worn(surf, ring, hi, col, { hole: into, cut, keep: (i) => !shared(ring, i, hi) });
    const right = area2(ring) > 0 !== into;
    for (let i = 0; i < ring.length; i++) {
      const line = along(ring[i]!, ring[(i + 1) % ring.length]!, surf.bends);
      for (let k = 0; k + 1 < line.length; k++) {
        const part = [line[k]!, line[k + 1]!];
        // (At its rear a wall ends where the plate it bounds does: that strip is on the plate's own side of it.)
        const inward = (right ? 1 : -1) * Math.sign(part[1]![0] - part[0]![0]) * 1e-3;
        const [on, own] = [strip(middle(part)), strip(middle(part) + inward)];
        if (!on || !own) continue;
        // (Over the brow and past the ramp a wall runs on to the end only as deep as the shell is thick, so that nothing of it hangs under it.)
        const thick = -shellDeep(middle(part));
        const tiers: [number, number, boolean][] = on.brow || own.tail ? [[lo, thick, true], [thick, hi, false]] : [[lo, hi, false]];
        for (const [from, to, short] of tiers) {
          const [[a, b], [c, d]] = [from, to].map((h) => own.aft(on.fore(part, h, short), h, short)) as [P2[], P2[]];
          if (a && b && c && d) mesh.rise(surf, [a, b], [c, d], from, to, right, mul(col, 0.86), MAT.hull);
        }
      }
    }
  }
}

/**
 * The nose: the face set back from the nose's plane out to the hull's edge, the windshield and its frame, the pocket under it and its slot,
 * the one over it, the line round the face; the brow over it; the cheeks either side, standing forward of it along the hull. `flank`: the
 * side's corners, from its foot up. Its edge is the sides' own all the way up (`sideEdge`): their channels run out at it, open.
 */
function face(solid: Mesh, glass: Mesh, s: Shape, flank: Flank) {
  const e = ends(s);
  const up = unit([0, s.tall - s.lip, -s.noseRun]);
  const out = e.faceOut;
  const surf = faceSurface(s);
  // (On the face and forward along the hull from it: the cheeks and the brow.)
  const along: Surface = { at: (x, v, h) => add(surf.at(x, v, -SUNK), [0, 0, h]), out: () => out, bends: [] };
  const HULL = COLOURS[MAT.hull]!;
  // A place of the section on the face (across, up it).
  const flat = ([x, y]: P2): P2 => [x, (y - s.lip + SUNK * out[1]) / up[1]];
  const mirror = (pts: readonly P2[]): P2[] => pts.map(([x, v]): P2 => [-x, v]);
  const turn = (pts: readonly P2[]): P2[] => [...pts].reverse();
  /** An outline's port half, from the middle round to the middle, closed by the same on the other side. */
  const whole = (port: readonly P2[]): P2[] => [...port, ...turn(mirror(port)).filter(([x]) => x < -1e-9)];
  const tip = flat([0, TIP])[1];
  const edge = (lo: number, hi: number) => sideEdge(s, flank, 'nose', lo, hi);
  // The brow's front, its port half from its end to the middle: its outer edge, the roof's own plates'; its inner one, as deep as it is thick.
  const lid = edge(BROW_FROM, s.tall).map(flat);
  const inside = flank
    .filter((c) => c.p[1] >= BROW_FROM - 1e-9)
    .map(({ p, n, s }) => ({ at: flat([p[0] - n[0] * shellDeep(s), p[1] - n[1] * shellDeep(s)]), n }));
  const lip = inside.map((c) => c.at);
  // A cheek's inner edge on the face, from its tip up to its top (that square to the hull's surface, as the recess's wall beside it is).
  const high = flank.find((c) => Math.abs(c.p[1] - CHEEK_TO) < 1e-6)!;
  const inner: P2[] = [[CHEEK_TIP, tip], ...CHEEK_EDGE, flat([high.p[0] - high.n[0] * CHEEK_RIM, high.p[1] - high.n[1] * CHEEK_RIM])];
  // The face: from the middle of its foot out to the port cheek, up its inner edge, up the hull's edge to the brow, along its inside to the
  // middle; the same to starboard; the frame's opening, the pocket with its slot and the one over the windshield cut out of it.
  const poly = whole([[0, tip], ...inner, ...edge(CHEEK_TO, BROW_FROM).map(flat), ...lip]);
  const slotAt = POCKET.findIndex((p) => p[0] === SLOT.x && p[1] === SLOT.to);
  const hole: P2[] = [...POCKET.slice(0, slotAt + 1), [SLOT.x, SLOT.from], [-SLOT.x, SLOT.from], ...POCKET.slice(slotAt + 1)];
  // (Darker the more of the sky the brow and the cheeks hide from it.)
  const place = (x: number, v: number): P2 => [x, surf.at(x, v, -SUNK)[1]];
  const stands = [lip.filter((_, k) => k % 3 === 0 || k === lip.length - 1), inner].map((line) => line.map(([x, v]) => place(x, v)));
  const light = daylight(out, place, (y) => noseEnd(s, y, 'face'), [...stands, ...stands.map(mirror)].map((line) => ({ line, end: (y) => noseEnd(s, y, 'brow') })));
  solid.shaded(surf, withHoles(poly, [FRAME, hole, OVER]), -SUNK, HULL, MAT.hull, light, FACE_CELL);
  // (The edges of what is cut in it, and its foot, rubbed.)
  for (const cut of [hole, OVER]) solid.worn(surf, cut, -SUNK, HULL, { light, hole: true });
  solid.worn(surf, poly, -SUNK, HULL, { light, keep: (i) => i === 0 || i === poly.length - 1 });
  windshield(solid, glass, surf, SUNK);
  // The pockets, their walls but where the slot opens under the one; the slot, its floor sloping in, dark.
  solid.shaded(surf, OVER, -SUNK - OVER_DEEP, mul(HULL, 0.97), MAT.rough, light, FACE_CELL);
  OVER.forEach(([x, v], i) => {
    const [x1, v1] = OVER[(i + 1) % OVER.length]!;
    solid.wall(surf, OVER, -SUNK - OVER_DEEP, -SUNK, mul(HULL, 0.8 * light((x + x1) / 2, (v + v1) / 2)), MAT.hull, true, (k) => k === i);
  });
  solid.shaded(surf, POCKET, -SUNK - POCKET_DEEP, mul(HULL, 0.97), MAT.rough, light, FACE_CELL);
  solid.wall(surf, POCKET, -SUNK - POCKET_DEEP, -SUNK, mul(HULL, 0.8), MAT.hull, true, (i) => i !== slotAt);
  const P = (x: number, v: number, h: number) => surf.at(x, v, h);
  const [sx, s0, s1] = [SLOT.x, SLOT.from, SLOT.to];
  const slope = unit(cross(sub(P(sx, s0, -SUNK), P(-sx, s0, -SUNK)), sub(P(-sx, s1, -SLOT.deep), P(-sx, s0, -SUNK))));
  solid.flat([P(-sx, s0, -SUNK), P(sx, s0, -SUNK), P(sx, s1, -SLOT.deep), P(-sx, s1, -SLOT.deep)], dot(slope, out) > 0 ? slope : mul(slope, -1), mul(HULL, 0.75), MAT.hull);
  solid.flat([P(-sx, s1, -SLOT.deep), P(sx, s1, -SLOT.deep), P(sx, s1, -SUNK - POCKET_DEEP), P(-sx, s1, -SUNK - POCKET_DEEP)], mul(up, -1), mul(HULL, 0.45), MAT.hull);
  for (const side of [-1, 1]) solid.flat([P(side * sx, s0, -SUNK), P(side * sx, s1, -SLOT.deep), P(side * sx, s1, -SUNK)], [-side, 0, 0], mul(HULL, 0.5), MAT.hull);
  // (The headlight, on its back wall, facing forward.)
  const { half: hx, deep: d0, shallow: d1 } = HEADLIGHT;
  solid.flat([P(-hx, s1 - 0.004, d0), P(hx, s1 - 0.004, d0), P(hx, s1 - 0.004, d1), P(-hx, s1 - 0.004, d1)], mul(up, -1), COLOURS[MAT.head]!, MAT.head);
  // The brow: its front, from one end over the top to the other, a seam across it where the roof's shoulder begins; its inside, straight back
  // along the hull to the face, dark: hardly any of the sky reaches in under it. (Its ends are the roof's own walls, run on to its front.)
  const front = [...lid, ...turn(mirror(lid)).slice(1), ...mirror(lip), ...turn(lip).slice(1)];
  solid.laid(along, front, FORWARD, mul(HULL, 1.03), MAT.hull);
  solid.worn(along, front, FORWARD, mul(HULL, 1.03));
  for (const side of [1, -1]) {
    const back = (c: (typeof inside)[number], h: number): Corner => ({ p: along.at(side * c.at[0], c.at[1], h), n: [-side * c.n[0], -c.n[1], 0], l: [0, h] });
    for (let k = 0; k + 1 < inside.length; k++) {
      const [a, b] = [inside[k]!, inside[k + 1]!];
      solid.poly([back(a, 0), back(b, 0), back(b, FORWARD), back(a, FORWARD)], mul(HULL, 0.55), MAT.hull, { size: [1, FORWARD], edges: WALL });
    }
    const seam = flank.find((c) => c.s > BROW_SEAM - 1e-3)!;
    const across = [0.006 - SHOULDER, shellDeep(seam.s) - 0.004].map((d): P2 => flat([side * (seam.p[0] - seam.n[0] * d), seam.p[1] - seam.n[1] * d]));
    solid.groove(along, across, 0.012, FORWARD);
  }
  // The cheeks: their front, cut where the sides' channel runs out at it; their inner side, its two panels green, its top; under their tip
  // the slope back to the floor, and what is left of their inner side over that. The line round the face from each up and over.
  const port = edge(TIP, CHEEK_TO).map(flat);
  const under = edge(0, TIP);
  for (const side of [1, -1]) {
    const sided = (pts: readonly P2[]) => (side > 0 ? [...pts] : mirror(pts));
    const cheek = sided([...inner, ...turn(port)]);
    solid.laid(along, cheek, FORWARD, mul(HULL, 1.03), MAT.hull);
    solid.worn(along, cheek, FORWARD, mul(HULL, 1.03));
    for (let i = 0; i < inner.length; i++) {
      const col = PANELS[i];
      solid.wall(along, cheek, 0, FORWARD, col ?? mul(HULL, 0.92), MAT.hull, false, (k) => k === i);
    }
    const z = (y: number) => noseEnd(s, y, 'cheek');
    const at = (y: number, along: number): V3 => [side * CHEEK_TIP, y, along];
    const chin = chinAt(s);
    solid.flat([at(TIP, z(TIP)), at(0, z(0)), at(0, chin), at(TIP, chin), at(TIP, noseEnd(s, TIP, 'face'))], [-side, 0, 0], mul(HULL, 0.8), MAT.hull);
    solid.flat([at(0, z(0)), ...under.map(([x, y]): V3 => [side * x, y, z(y)]), at(TIP, z(TIP))], unit([0, z(0) - z(TIP), TIP]), mul(HULL, 0.9), MAT.hull);
    solid.groove(surf, sided(EDGE_LINE), 0.016, -SUNK, light);
  }
}

/**
 * The rear: in the ramp's plane the rim round it, the ramp's face set in it, the doorway cut in that, the hinge and the slot under it, the slots and
 * lines beside it; under it the sides' and the tray's own ends, in its plane too; past it the tail. `ring`: the hull's section all round; `flank`:
 * its port side, from its foot up. The rim's edge is the sides' own (`sideEdge`): their channels run out at it, open. `door`: the ramp, a mesh of its
 * own (ramp.ts), shut.
 */
function rear(solid: Mesh, door: Mesh, s: Shape, ring: readonly { p: P2 }[], flank: Flank) {
  const e = ends(s);
  const up = unit([0, s.tall, -s.rearRun]);
  const surf = rearSurface(s);
  const HULL = COLOURS[MAT.hull]!;
  // The tail: the roof's and the side plates' own ends, between what they lie at and their inside; that inside, straight back along the hull from
  // the ramp's plane, dark as the brow's.
  const screens: Screen[] = [];
  const lean = unit([0, -WING.lean, -1]);
  for (const [zone, lo, hi] of [['roof', ROOF_FROM, Infinity], ['wing', WING.from, WING.to]] as const) {
    const run = flank.filter((c) => c.s > lo - 1e-3 && c.s < hi + 1e-3);
    const end = (y: number) => tailEnd(s, y, zone);
    for (const side of [1, -1]) {
      const place = (c: (typeof run)[number], h: number): P2 => [side * (c.p[0] + c.n[0] * h), c.p[1] + c.n[1] * h];
      for (let k = 0; k + 1 < run.length; k++) {
        const [a, b] = [run[k]!, run[k + 1]!];
        const level = levelAt([end((a.p[1] + b.p[1]) / 2) + 0.01 - e.rear, (a.s + b.s) / 2]);
        const far = (c: (typeof run)[number], h: number): V3 => [...place(c, h), end(place(c, h)[1])];
        solid.flat([far(a, level), far(b, level), far(b, -shellDeep(b.s)), far(a, -shellDeep(a.s))], zone === 'roof' ? [0, 0, -1] : lean, mul(HULL, 1.03), MAT.hull);
        const inside = (c: (typeof run)[number], t: 0 | 1): Corner => {
          const [x, y] = place(c, -shellDeep(c.s));
          return { p: [x, y, t ? end(y) : e.rearAt(y)], n: [-side * c.n[0], -c.n[1], 0], l: [0, t] };
        };
        solid.poly([inside(a, 0), inside(b, 0), inside(b, 1), inside(a, 1)], mul(HULL, 0.55), MAT.hull, { size: [1, 1], edges: WALL });
      }
      screens.push({ line: run.filter((_, k) => k % 3 === 0 || k === run.length - 1).map((c) => place(c, -shellDeep(c.s))), end });
    }
  }
  const light = daylight(e.rearOut, (x, v) => [x, up[1] * v], e.rearAt, screens);
  const flat = ([x, y]: P2): P2 => [x, y / up[1]];
  // (The rim's inner edge, its foot open to the slot the ramp's root turns in.)
  const { half: wide, from } = SLOT_UNDER;
  const edge = inset(ring.map((c) => flat(c.p)), REAR_RIM);
  const foot = Math.min(...edge.map(([, v]) => v));
  const inner = plain([[wide, from], [wide, foot], ...edge.filter(([x, v]) => v > foot + 1e-6 || Math.abs(x) > wide), [-wide, foot], [-wide, from]]);
  // (From the tray's foot up its port side to the middle of the roof, and down the other.)
  const port = [[TRAY.half, -TRAY.deep] as P2, [TRAY.top, -SKIRT] as P2, flank[0]!.p, ...sideEdge(s, flank, 'rear', -SKIRT, s.tall)].map(flat);
  solid.shaded(surf, withHole([...port, ...port.map(([x, v]): P2 => [-x, v]).reverse().filter(([x]) => x < -1e-9)], inner), 0, HULL, MAT.hull, light, REAR_CELL);
  solid.worn(surf, inner, 0, HULL, { light, hole: true });
  solid.wall(surf, inner, -REAR_SUNK, 0, mul(HULL, 0.8), MAT.hull, true);
  solid.groove(surf, inner.slice(1, -1), 0.03, -REAR_SUNK, light);
  // The rear, set back, the doorway cut in it, a dark line where the door's edge comes; the ramp that shuts it.
  solid.shaded(surf, withHoles(inner, [doorway(), ...REAR_CUTS]), -REAR_SUNK, mul(HULL, 0.97), MAT.hull, light, REAR_CELL);
  for (const cut of REAR_CUTS) {
    solid.worn(surf, cut, -REAR_SUNK, mul(HULL, 0.97), { light, hole: true });
    solid.wall(surf, cut, -REAR_SUNK - REAR_CUT_DEEP, -REAR_SUNK, mul(HULL, 0.75), MAT.hull, true);
    solid.shaded(surf, cut, -REAR_SUNK - REAR_CUT_DEEP, mul(HULL, 0.85), MAT.rough, light, REAR_CELL);
  }
  solid.groove(surf, [...DOOR.slice(1), DOOR[0]!], 0.025, -REAR_SUNK, light);
  for (const plate of [LINTEL_PLATE, HEXAGON_PLATE]) solid.slab(surf, plate, -REAR_SUNK, -REAR_SUNK + RAISED, mul(HULL, 0.97), MAT.hull, light);
  ramp(door, s, light);
  // The slot its root turns in, dark, under the doorway's foot; its hinge along that, a post at each end.
  solid.laid(surf, [[-wide, from], [wide, from], [wide, DOOR[0]![1]], [-wide, DOOR[0]![1]]], -REAR_SUNK + 0.002, COLOURS[MAT.gap]!, MAT.gap);
  solid.rod([-wide - 0.01, ...RAMP.hinge], [wide + 0.01, ...RAMP.hinge], 0.014, mul(HULL, 1.15), MAT.deck);
  for (const post of HINGE_POSTS) solid.slab(surf, post, 0, 0.05, mul(HULL, 0.9), MAT.hull);
}

/**
 * Under its floor: the nose's underside, from the face's and the cheeks' feet back to where the sides' lower part slopes down from it
 * (`flank`: the side's corners, from its foot up); the tray between the sides' feet, down to its flat bottom; the relief in that.
 */
function belly(solid: Mesh, s: Shape, flank: readonly { p: P2 }[]) {
  const e = ends(s);
  const HULL = COLOURS[MAT.hull]!;
  const UNDER = COLOURS[MAT.belly]!;
  const meet = e.rearAt(0) + MEET;
  const [zf, zs, chin] = [noseEnd(s, 0, 'face'), skirtEnd(s, 0), chinAt(s)];
  const DOWN: V3 = [0, -1, 0];
  const level = (y: number): Surface => ({ at: (x, z, h) => [x, y - h, z], out: () => DOWN, bends: [] });
  // Between the cheeks, under the face's foot, the chin, set back; either side of it the cheeks' underside runs on, down to the sides' foot.
  const low = flank.filter((c) => c.p[1] <= 0).map((c) => c.p);
  solid.flat([[-CHEEK_TIP, TIP, chin], [CHEEK_TIP, TIP, chin], [CHEEK_TIP, -SKIRT, chin], [-CHEEK_TIP, -SKIRT, chin]], [0, 0, 1], mul(HULL, 0.7), MAT.hull);
  const lip = noseEnd(s, TIP, 'face');
  solid.flat([[-CHEEK_TIP, TIP, chin], [CHEEK_TIP, TIP, chin], [CHEEK_TIP, TIP, lip], [-CHEEK_TIP, TIP, lip]], DOWN, mul(HULL, 0.5), MAT.hull);
  for (const side of [1, -1]) {
    solid.laid(level(0), [[side * CHEEK_TIP, zs], [side * s.keel, zs], [side * s.keel, zf], [side * CHEEK_TIP, zf]], 0, mul(HULL, 0.9), MAT.hull);
    const across = [...low, [CHEEK_TIP, 0] as P2, [CHEEK_TIP, -SKIRT] as P2].map(([x, y]): V3 => [side * x, y, skirtEnd(s, y)]);
    solid.flat(across, unit([0, CHIN.foot - CHIN.top, SKIRT]), mul(HULL, 0.95), MAT.hull);
    solid.flat([[side * CHEEK_TIP, 0, zs], [side * CHEEK_TIP, -SKIRT, chin], [side * CHEEK_TIP, 0, chin]], [-side, 0, 0], mul(HULL, 0.8), MAT.hull);
  }
  // The sides' underside, flat, in to the tray.
  const D = TRAY.deep;
  const tray = (y: number) => meet + TRAY.fore + TRAY.slope * (y + D);
  const [x0, y0] = low[0]!;
  const [za, zb] = [e.rearAt(y0), skirtEnd(s, y0)];
  for (const side of [1, -1])
    solid.flat([[side * x0, y0, za], [side * x0, y0, zb], [side * TRAY.top, y0, tray(y0)], [side * TRAY.top, y0, za]], DOWN, mul(HULL, 0.8), MAT.hull);
  solid.flat([[-x0, y0, zb], [x0, y0, zb], [TRAY.top, y0, tray(y0)], [-TRAY.top, y0, tray(y0)]], DOWN, mul(HULL, 0.8), MAT.hull);
  // The tray: its sides, its fore end (its rear is the rear's), its flat bottom.
  for (const side of [1, -1]) {
    const n = unit([side * (y0 + D), TRAY.half - TRAY.top, 0]);
    solid.flat([[side * TRAY.top, y0, za], [side * TRAY.top, y0, tray(y0)], [side * TRAY.half, -D, tray(-D)], [side * TRAY.half, -D, e.rearAt(-D)]], n, HULL, MAT.hull);
  }
  solid.flat([[-TRAY.top, y0, tray(y0)], [TRAY.top, y0, tray(y0)], [TRAY.half, -D, tray(-D)], [-TRAY.half, -D, tray(-D)]], unit([0, -TRAY.slope, 1]), HULL, MAT.hull);
  const floor = level(-D);
  const [zr, zt] = [e.rearAt(-D), tray(-D)];
  const outline: P2[] = [[-TRAY.half, zr], [TRAY.half, zr], [TRAY.half, zt], [-TRAY.half, zt]];
  const field: P2[] = [[-BELLY.half, meet - BELLY.aft], [BELLY.half, meet - BELLY.aft], [BELLY.half, meet + BELLY.fore], [-BELLY.half, meet + BELLY.fore]];
  solid.laid(floor, withHole(outline, field), 0, HULL, MAT.hull);
  solid.wall(floor, field, -BELLY.deep, 0, mul(UNDER, 0.9), MAT.belly, true);
  solid.laid(floor, field, -BELLY.deep, UNDER, MAT.belly);
  // Each plate's outlines to the floor's own: forward from where they meet on the fore plate, back on the aft one.
  const fore = (pts: readonly P2[]): P2[] => pts.map(([x, v]): P2 => [x, meet + v]);
  const aft = (pts: readonly P2[]): P2[] => pts.map(([x, v]): P2 => [x, meet - v]);
  const mirror = (pts: readonly P2[]): P2[] => pts.map(([x, v]): P2 => [-x, v]);
  const raise = (poly: readonly P2[], up: number, col: V3) => solid.slab(floor, poly, -BELLY.deep, -BELLY.deep + up, col, MAT.belly);
  solid.worn(floor, field, 0, HULL, { hole: true });
  const SPINE = METAL;
  raise(fore(FORE_SPINE), BELLY.deep - BELLY.spine, SPINE);
  raise(aft(AFT_SPINE), BELLY.deep - BELLY.spine, SPINE);
  raise(aft(AFT_SPINE_END), BELLY.deep - 0.104, SPINE);
  for (const m of [(p: readonly P2[]) => [...p], mirror]) {
    for (const panel of FORE_PANELS) solid.slab(floor, fore(m(panel)), -BELLY.deep, -BELLY.deep + FORE_PANEL_UP, mul(HULL, 1.4), MAT.hull);
    solid.slab(floor, aft(m(AFT_BLOCK)), -BELLY.deep, -BELLY.spine, mul(HULL, 1.4), MAT.hull);
    for (let k = 0; k < FINS.n; k++) {
      const v = FINS.from + ((FINS.to - FINS.from) * k) / (FINS.n - 1);
      raise(fore(m([[0.3175, v - 0.03], [0.3175, v + 0.03], [v > FINS.until ? FINS.short : FINS.reach, v + 0.005], [v > FINS.until ? FINS.short : FINS.reach, v - 0.005]])), FINS.up, mul(METAL, 1.15));
    }
  }
  // On the spine, standing to the frame's level: the block, the ringed disc, the two discs, the bottles with their pockets.
  const onSpine = (poly: readonly P2[], holes: readonly (readonly P2[])[] = []) => {
    solid.laid(floor, withHoles(poly, holes), 0, mul(METAL, 1.3), MAT.belly);
    solid.wall(floor, poly, -BELLY.spine, 0, mul(METAL, 0.7), MAT.belly);
    for (const h of holes) solid.wall(floor, h, -BELLY.spine, 0, mul(METAL, 0.7), MAT.belly, true);
  };
  const circle = ([cx, cz]: P2, r: number, n = 24): P2[] => Array.from({ length: n }, (_, k): P2 => [cx + r * Math.cos((2 * Math.PI * k) / n), cz + r * Math.sin((2 * Math.PI * k) / n)]);
  onSpine(fore(FORE_BOX));
  onSpine(fore(FORE_BOTTLE), FORE_BOTTLE_HOLES.map(fore));
  onSpine(aft(AFT_BOTTLE), [aft(AFT_BOTTLE_HOLE)]);
  const discAt = fore([FORE_DISC.at])[0]!;
  onSpine(circle(discAt, FORE_DISC.r));
  onSpine(circle(discAt, FORE_DISC.ring[1]), [circle(discAt, FORE_DISC.ring[0])]);
  for (const d of aft(AFT_DISCS)) onSpine(circle(d, 0.1));
  // The cylinders either side of the spine aft, on one rod each.
  for (const side of [-1, 1]) {
    const [x, y] = [side * CYLINDERS.x, BELLY.deep - CYLINDERS.r - D];
    const rod = (a: number, b: number, r: number, col: V3) => solid.rod([x, y, meet - b], [x, y, meet - a], r, col, MAT.belly);
    for (const [a, b] of CYLINDERS.runs) rod(a, b, CYLINDERS.r, mul(METAL, 1.2));
    rod(CYLINDERS.runs[0][0] - 0.05, CYLINDERS.runs[2][1] + 0.05, CYLINDERS.r * 0.65, mul(METAL, 0.6));
  }
}

/**
 * Its sides' and roof's plates on their sunk base, both sides the same, cut to the hull's ends and its foot; the faces that stand out of two of them, the
 * recess cut in one.
 * `flank`: the side's corners from its foot up to the middle of the roof.
 */
function sides(solid: Mesh, s: Shape, flank: Flank) {
  const strips = hullStrips(s, flank);
  const HULL = COLOURS[MAT.hull]!;
  const foot = flank[0]!.s;
  for (const side of [1, -1] as const) {
    const surf = sideSurface(s, flank, side);
    for (const pl of SIDE_PLATES) {
      const poly = pl.poly.map(([u, r]): P2 => [u, Math.max(r, foot)]);
      plate(solid, surf, strips, poly, -SIDE_DEEP, pl.level, HULL, pl);
    }
    const on = tilted(surf, () => SHOULDER);
    cutIn(solid, on, tilted(surf, () => AFT_RECESS_DEEP), AFT_RECESS, mul(HULL, 0.8), 0.3, [], false);
    standing(solid, on, tilted(surf, () => SHOULDER + STAND), AFT_FLAG, mul(HULL, 0.88));
    standing(solid, surf, tilted(surf, () => STAND), FACE_KEPT, HULL);
  }
}

/** Where the windshield is, for the light it lets in (glShip.ts): the nose's plane's foot (the lip's middle), the way up it. */
export const WINDSHIELD = { origin: [0, SHAPE.lip, SHAPE.long / 2] as V3, up: unit([0, SHAPE.tall - SHAPE.lip, -SHAPE.noseRun]) } as const;
