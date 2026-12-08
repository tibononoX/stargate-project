// What our own gate's stone looks like (docs/GATE_PLAN.md): the colour of each thing it is made of, its patina, its cuts and worn edges, how the light falls on it.
// `TEXTURE` is the gate's own: its numbers mostly the owner's, set by hand with the texture tool, its tint their photograph's (2026-12-08). That tool (src/tuner/models/Textures.tsx) shows another while one changes it
// (`setTexture`): only tools do.
import kept from '../../defaults/textures.ts';
import { saved } from '../saved.ts';

export type Rgb = readonly [number, number, number];

/** What it is made of, in the tint of the owner's photograph of it outdoors (2026-12-08): warm weathered grey, the ring a little paler than the frame; the chevrons' metal and their dull red glass, the owner's own colours; what lies deep; its back is of the same. */
const STONES = {
  frame: [0.49, 0.465, 0.418],
  edge: [0.545, 0.518, 0.468],
  ring: [0.575, 0.549, 0.498],
  sign: [0.665, 0.636, 0.578],
  signSide: [0.44, 0.416, 0.373],
  ridge: [0.635, 0.606, 0.55],
  rim: [0.53, 0.505, 0.456],
  steel: [0.514, 0.482, 0.435],
  slate: [0.36, 0.332, 0.325],
  plate: [0.425, 0.401, 0.359],
  floor: [0.36, 0.339, 0.303],
  collarPlate: [0.43, 0.406, 0.364],
  collarFloor: [0.31, 0.292, 0.262],
  wall: [0.42, 0.397, 0.356],
  dark: [0.33, 0.31, 0.279],
  panel: [0.5, 0.475, 0.428],
  groove: [0.225, 0.21, 0.19],
  slab: [0.27, 0.25, 0.232],
  deep: [0.15, 0.14, 0.128],
  blade: [0.43, 0.435, 0.445],
  glass: [0.376, 0.243, 0.224],
  slat: [0.4, 0.18, 0.135],
} as const satisfies Record<string, Rgb>;
export type Stone = keyof typeof STONES;
export const STONE_NAMES = Object.keys(STONES) as Stone[];
/** Each one's number, as the mesh has it; on the gate's back, as many more (`behind`). */
export const STONE = Object.fromEntries(STONE_NAMES.map((name, i) => [name, i])) as Record<Stone, number>;
export const behind = (stone: number) => stone + STONE_NAMES.length;

/** The rest: its patches of patina, a little darker or lighter than the stone, never of another colour (the owner's rule); the colour of a worn edge. */
const OTHERS = { patch1: [0.453, 0.479, 0.525], patch2: [0.444, 0.47, 0.515], patch3: [0.473, 0.501, 0.549], worn: [0.84, 0.812, 0.75] } as const satisfies Record<string, Rgb>;
export type ColorName = Stone | keyof typeof OTHERS;

export const NUMBERS = saved({
  /** All of its stone at once: how light, from cold to warm, how coloured. */
  light: 0.97,
  warm: 0,
  colour: 0.68,
  /** Its patina: how much of it, how big its patches are; how much one panel of the ring differs from the next. */
  patina: 1,
  patinaSize: 0.4,
  panels: 0,
  /** Small patches cut straight, as the iris has: how much, how big (cm). */
  mottle: 0.06,
  mottleSize: 2,
  /** Its cuts: how dark, how wide, their far side, which catches the light; its worn edges. */
  cutsDark: 1.25,
  cutsWide: 0.58,
  cutsLit: 1.58,
  worn: 1.42,
  /** How much its light and dark sides differ. (How dark its shadows are is the scene's light's: look.ts.) */
  relief: 0.9,
  /** Its back, against its front: how light, how grey. */
  backLight: 1,
  backGrey: 0,
}, kept.numbers);
export type NumberName = keyof typeof NUMBERS;

export type Texture = { numbers: Record<NumberName, number>; colors: Record<ColorName, Rgb> };
export const TEXTURE: Texture = { numbers: NUMBERS, colors: saved<Record<ColorName, Rgb>>({ ...STONES, ...OTHERS }, kept.colors) };

const grey = ([r, g, b]: Rgb) => 0.3 * r + 0.59 * g + 0.11 * b;
/** A colour so much lighter, warmer, more coloured. */
const changed = (c: Rgb, light: number, warm: number, colour: number): Rgb => {
  const l = grey(c);
  return [(l + (c[0] - l) * colour) * light * (1 + 0.14 * warm), (l + (c[1] - l) * colour) * light, (l + (c[2] - l) * colour) * light * (1 - 0.14 * warm)];
};
const held = (v: number) => Math.min(1, Math.max(0, v));

/** The colours its mesh has by number: the front's, then the back's. `shown`: one to point out (orange). */
export function paletteOf({ numbers: n, colors }: Texture, shown: Stone | null = null): Float32Array {
  const front = STONE_NAMES.map((name): Rgb => {
    // (The lamps' glass is not stone.)
    const c = name === 'glass' || name === 'slat' ? colors[name] : changed(colors[name], n.light, n.warm, n.colour);
    return name === shown ? [0.3 * c[0] + 0.7, 0.3 * c[1] + 0.34, 0.3 * c[2] + 0.1] : c;
  });
  return new Float32Array([...front, ...front.map((c) => changed(c, n.backLight, 0, 1 - n.backGrey))].flat().map(held));
}

/** The stone its patches of patina were chosen on. */
const UNDER: Rgb = [0.464, 0.491, 0.538];
/**
 * Its patches of patina, each as what it makes of the stone it is on (as light or dark as it: they never stand out of a darker one), and its worn edges' colour; its front's, or its
 * back's.
 */
export function shadesOf({ numbers: n, colors }: Texture, back: boolean): { patches: number[]; worn: Rgb } {
  const [light, colour] = back ? [n.light * n.backLight, n.colour * (1 - n.backGrey)] : [n.light, n.colour];
  return { patches: ([colors.patch1, colors.patch2, colors.patch3] as const).flatMap((c) => changed([c[0] / UNDER[0], c[1] / UNDER[1], c[2] / UNDER[2]], 1, 0, colour)), worn: changed(colors.worn, Math.min(1.2, light), n.warm, colour) };
}

const made = (texture: Texture, shown: Stone | null = null) => ({ texture, palette: paletteOf(texture, shown), front: shadesOf(texture, false), back: shadesOf(texture, true) });
let now = { ...made(TEXTURE), turn: 0 };
/** What the gate is drawn with; `turn` changes with it. */
export const textureNow = () => now;
/** Another one, for a tool to show; none: the gate's own. */
export function setTexture(texture: Texture = TEXTURE, shown: Stone | null = null) {
  now = { ...made(texture, shown), turn: now.turn + 1 };
}
