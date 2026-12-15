// The land's program in parts, so that a world loads what it has and a pixel runs what it needs (the owner, 2026-12-15: "Can't you just split all our planets
// shaders to become modular? So each planets only loads what it needs?"): by the kind of its world, what it has not (its water, its plants, its air) written
// into the shader's text, the compiler leaving out all that hangs on it; and by how far its pieces are (glTrial.ts fs `range`): `near`, the ground's textures,
// its depth and its near shadows, `far`, the relief finer than its mesh, none of which the other has anything of. Whole, the land's took 36 s to compile on
// Windows and was the last the first load waited for; a barren world's parts some 6 and 11 (docs/frame-rate-plan/05). By its kind alone, never by a world's
// own numbers (worldGlsl.ts): a handful of texts in all, each compiled once. Pure, tested (test/landParts.test.ts).
import type { Kit } from './kit.ts';

/** What a world has not: liquid water, plants, air. */
export type LandKind = { readonly dry: boolean; readonly bare: boolean; readonly airless: boolean };
/** A world with all of it, whose program draws any world. */
export const LIVING: LandKind = { dry: false, bare: false, airless: false };
/** A world's, by its kit (kit.ts kitOf: known before its map is made) and how much air it has, bar. */
export const kindOf = (kit: Pick<Kit, 'water' | 'plants'>, pressure: number): LandKind => ({ dry: !kit.water, bare: !kit.plants, airless: pressure <= 0 });
export const kindKey = (k: LandKind) => `${k.dry ? 'dry ' : ''}${k.bare ? 'bare ' : ''}${k.airless ? 'airless' : ''}`.trim() || 'living';

/** Whether anything grows on its ground near (glTrial.ts nearGround): its grass, the litter under its trees. Nothing on a world without plants (the owner,
 * 2026-12-15: "remove it from every world where nothing grows"), an airless one, a Mars, one of rain and bare rock: its ground had the grass's texture, its
 * blades and its meadow's green at its edges, whatever its covers. */
export const PLANTS_ON = 'const bool plantsOn_ = true;';
const NO_PLANTS_ON = 'const bool plantsOn_ = false;';

/** Where the air between the eye and the land is worked out (glTrial.ts), and what is left of it on a world without: the eye's own glare, no mist in its
 * valleys (glsl.ts airAt `low`: the same). */
export const AIR_NEAR = '  vec4 v_air = airAt(v_at, way, off, home, through_);';
const NO_AIR_NEAR = `  through_ = vec3(1.0);
  vec4 v_air = vec4(glareAt(vec3(way.x, way.y, -way.z)), 0.0);`;
/** The same seen through all of it, from high up. */
export const AIR_FAR = 'airLight(u_frame[1] * (1.0 + u_globe.y), to, min(into, off / R_), off / R_, 8, u_globe.y < u_airs.z ? 1.7 : -1.7, through, inAir);';
const NO_AIR_FAR = 'through = vec3(1.0);\n    inAir = vec3(0.0);';
/** The same once a pixel from 3 km up: read in its picture (airTable.ts), worked out only where the eye has none (another world near, a card that draws no floats). */
export const AIR_ONCE = `if (u_farAir.w > 0.5) airTo(way, off, v_at.y, through, inAir);
    else {
      ${AIR_FAR}
    }`;

/** The land's shader's text for a kind of world: what it has not written in (worldBlock.ts `kit_`, its first two numbers). */
export function forKind(text: string, kind: LandKind): string {
  let t = text;
  const put = (a: string, b: string) => {
    if (!t.includes(a)) throw new Error(`landParts.ts: no ${a}`);
    t = t.split(a).join(b);
  };
  if (kind.dry) put('kit_.x', '1.0');
  if (kind.bare) {
    put('kit_.y', '1.0');
    put(PLANTS_ON, NO_PLANTS_ON);
  }
  if (kind.airless) {
    put(AIR_NEAR, NO_AIR_NEAR);
    put(AIR_FAR, NO_AIR_FAR);
  }
  return t;
}

/** Its finest pieces whose spacing may show relief finer than their mesh (glTrial.ts finerGlsl): drawn by `far`, the finer ones, the nearer, by `near`. */
export const farFrom = (spacing: (depth: number) => number, bigForms: number): number => {
  let depth = 0;
  while (spacing(depth + 1) > bigForms) depth++;
  return depth;
};
