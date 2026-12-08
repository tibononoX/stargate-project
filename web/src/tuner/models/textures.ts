// The texture tool's settings (Textures.tsx): what each colour and each slider of our own gate's stone (lib/gate3d/texture.ts) is called, what has been changed of them, kept
// in this browser for the tools that show the gate (the 3D models, the two gates), and copied out to become the gate's own.
import { NUMBERS, STONE_NAMES, TEXTURE, type ColorName, type NumberName, type Rgb, type Stone, type Texture } from '../../lib/gate3d/texture.ts';

/** Only what is changed: numbers, colours as #rrggbb. */
export type Edits = { numbers: Partial<Record<NumberName, number>>; colors: Partial<Record<ColorName, string>> };
export const NONE: Edits = { numbers: {}, colors: {} };

export const PARTS: Record<ColorName, string> = {
  ring: 'Symbol ring',
  sign: 'Symbols',
  signSide: 'Sides of symbols and ridges',
  ridge: 'Ridges, scales, lip',
  rim: 'Inner rim',
  frame: 'Comb',
  edge: 'Plain bands, shoulders',
  steel: 'Chevrons',
  slate: 'Chevron studs',
  plate: 'Maze plates',
  floor: 'Maze floor',
  collarPlate: 'Edge maze plates',
  collarFloor: 'Edge maze floor',
  wall: 'Walls, lighter',
  dark: 'Walls, darker',
  panel: 'Back panel',
  groove: 'Back panel, grooves',
  slab: 'Back chevrons, dead glass',
  deep: 'Deepest parts',
  blade: 'Iris',
  glass: 'Big lamps, off',
  slat: 'Side lamps, off',
  patch1: 'Patina 1',
  patch2: 'Patina 2',
  patch3: 'Patina 3',
  worn: 'Worn edges',
};
export const isStone = (name: ColorName): name is Stone => (STONE_NAMES as string[]).includes(name);

type Slider = readonly [name: NumberName, label: string, min: number, max: number, step: number];
export const SLIDERS: readonly { title: string; sliders: readonly Slider[] }[] = [
  { title: 'All the stone', sliders: [['light', 'Brightness', 0.5, 1.6, 0.01], ['warm', 'Cold to warm', -1, 1, 0.02], ['colour', 'Colour', 0, 2.5, 0.02]] },
  { title: 'The back', sliders: [['backLight', 'Brightness', 0.1, 1.4, 0.01], ['backGrey', 'Grey', 0, 1, 0.02]] },
  { title: 'Patina', sliders: [['patina', 'Amount', 0, 1, 0.01], ['patinaSize', 'Size', 0.4, 2.5, 0.02], ['panels', 'Panel to panel', 0, 0.5, 0.01]] },
  { title: 'Small patches', sliders: [['mottle', 'Amount', 0, 0.8, 0.01], ['mottleSize', 'Size (cm)', 2, 25, 0.5]] },
  { title: 'Cut lines and worn edges', sliders: [['cutsDark', 'Cuts: darkness', 0, 1.7, 0.02], ['cutsWide', 'Cuts: width', 0.3, 3, 0.02], ['cutsLit', 'Cuts: lit side', 0, 3, 0.02], ['worn', 'Worn edges', 0, 3, 0.02]] },
  { title: 'Light and shade', sliders: [['relief', 'Relief', 0, 2, 0.02]] },
];

export const toHex = (c: Rgb) => `#${c.map((v) => Math.round(Math.min(1, Math.max(0, v)) * 255).toString(16).padStart(2, '0')).join('')}`;
export const fromHex = (hex: string): Rgb => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255) as unknown as Rgb;
/** Hue (0 to 360), colour and light (0 to 100), and back. */
export function toHsl([r, g, b]: Rgb): [number, number, number] {
  const [max, min] = [Math.max(r, g, b), Math.min(r, g, b)];
  const [l, d] = [(max + min) / 2, max - min];
  if (d < 1e-6) return [0, 0, l * 100];
  const h = max === r ? ((g - b) / d + 6) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
  return [h * 60, (d / (1 - Math.abs(2 * l - 1))) * 100, l * 100];
}
export function fromHsl([h, s, l]: readonly [number, number, number]): Rgb {
  const a = (s / 100) * Math.min(l / 100, 1 - l / 100);
  const f = (n: number) => l / 100 - a * Math.max(-1, Math.min(((n + h / 30) % 12) - 3, 9 - ((n + h / 30) % 12), 1));
  return [f(0), f(8), f(4)];
}

/** The gate's texture with these changes. */
export const withEdits = ({ numbers, colors }: Edits): Texture => ({
  numbers: { ...NUMBERS, ...numbers },
  colors: { ...TEXTURE.colors, ...Object.fromEntries(Object.entries(colors).map(([name, hex]) => [name, fromHex(hex)])) },
});
export const isEdited = ({ numbers, colors }: Edits) => Object.keys(numbers).length + Object.keys(colors).length > 0;
/** One more change (its own value again: no longer changed). */
export function withNumber(edits: Edits, name: NumberName, value: number): Edits {
  const { [name]: _, ...numbers } = edits.numbers;
  return { ...edits, numbers: Math.abs(value - NUMBERS[name]) < 1e-9 ? numbers : { ...numbers, [name]: value } };
}
export function withColor(edits: Edits, name: ColorName, hex: string | null): Edits {
  const { [name]: _, ...colors } = edits.colors;
  return { ...edits, colors: hex === null || hex === toHex(TEXTURE.colors[name]) ? colors : { ...colors, [name]: hex } };
}

/** What was kept, whatever of it still means something. */
export function readEdits(kept: unknown): Edits {
  const { numbers = {}, colors = {} } = (kept && typeof kept === 'object' ? kept : {}) as { numbers?: Record<string, unknown>; colors?: Record<string, unknown> };
  let edits = NONE;
  for (const [name, , min, max] of SLIDERS.flatMap((g) => g.sliders)) {
    const v = numbers?.[name];
    if (typeof v === 'number' && Number.isFinite(v)) edits = withNumber(edits, name, Math.min(max, Math.max(min, v)));
  }
  for (const name of Object.keys(PARTS) as ColorName[]) {
    const hex = colors?.[name];
    if (typeof hex === 'string' && /^#[0-9a-f]{6}$/.test(hex)) edits = withColor(edits, name, hex);
  }
  return edits;
}

export const STORE = 'stargate-gate-textures';
export function keptEdits(): Edits {
  try {
    return readEdits(JSON.parse(localStorage.getItem(STORE) ?? 'null'));
  } catch {
    return NONE;
  }
}
export function keepEdits(edits: Edits) {
  try {
    if (isEdited(edits)) localStorage.setItem(STORE, JSON.stringify(edits));
    else localStorage.removeItem(STORE);
  } catch {
    // (Nowhere to keep them: they last as long as the page.)
  }
}
