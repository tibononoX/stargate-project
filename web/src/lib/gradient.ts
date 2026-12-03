// The basic colour picker's model: a vertical two-colour gradient, as every default planet colour is
// ("linear-gradient(0deg, <bottom> <from>%, <top> <to>%)"). Anything else (a third stop, transparency,
// another angle) is custom CSS: the picker can't show it and only the text field edits it.

export type TwoStop = {
  /** #rrggbb, as <input type="color"> wants it. */
  bottom: string;
  top: string;
  /** Where the bottom colour ends and the top colour is reached, in % from the bottom (0..100). */
  from: number;
  to: number;
};

const COLOR = String.raw`(#[0-9a-fA-F]{6}|#[0-9a-fA-F]{3}|rgba?\(\s*[\d.]+\s*,\s*[\d.]+\s*,\s*[\d.]+\s*(?:,\s*[\d.]+\s*)?\))`;
const STOP = String.raw`${COLOR}\s+([\d.]+)%`;
const GRADIENT = new RegExp(String.raw`^\s*linear-gradient\(\s*0deg\s*,\s*${STOP}\s*,\s*${STOP}\s*\)\s*$`, 'i');

const hex2 = (n: number) => Math.round(Math.min(255, Math.max(0, n))).toString(16).padStart(2, '0');

/** A colour as #rrggbb, or null when it isn't opaque (the native picker has no alpha). */
export function toHex(color: string): string | null {
  const c = color.trim();
  if (/^#[0-9a-f]{6}$/i.test(c)) return c.toLowerCase();
  if (/^#[0-9a-f]{3}$/i.test(c)) return `#${[...c.slice(1)].map((d) => d + d).join('')}`.toLowerCase();
  const m = /^rgba?\(\s*([\d.]+)\s*,\s*([\d.]+)\s*,\s*([\d.]+)\s*(?:,\s*([\d.]+)\s*)?\)$/i.exec(c);
  if (!m) return null;
  if (m[4] !== undefined && Number(m[4]) < 1) return null;
  return `#${hex2(Number(m[1]))}${hex2(Number(m[2]))}${hex2(Number(m[3]))}`;
}

/** The gradient as the picker's model, or null when it's custom CSS. */
export function parseTwoStop(css: string): TwoStop | null {
  const m = GRADIENT.exec(css);
  if (!m) return null;
  const bottom = toHex(m[1]!);
  const top = toHex(m[3]!);
  const from = Number(m[2]);
  const to = Number(m[4]);
  if (!bottom || !top || from > 100 || to > 100 || from > to) return null;
  return { bottom, top, from, to };
}

function rgb(hex: string): string {
  const n = parseInt(hex.slice(1), 16);
  return `rgb(${(n >> 16) & 255}, ${(n >> 8) & 255}, ${n & 255})`;
}

/** The CSS the server stores, in the same rgb() form as the old app's colours. */
export function twoStopCss(g: TwoStop): string {
  const to = Math.round(Math.min(100, Math.max(0, g.to)));
  const from = Math.round(Math.min(to, Math.max(0, g.from)));
  return `linear-gradient(0deg, ${rgb(g.bottom)} ${from}%, ${rgb(g.top)} ${to}%)`;
}

/** The old signup form's starting colours. */
export const DEFAULT_COLORS = {
  front: 'linear-gradient(0deg, rgb(201, 168, 92) 0%, rgba(255, 209, 136, 1) 40%)',
  mid: 'linear-gradient(0deg, rgb(255, 235, 199) 0%, rgb(255, 193, 136) 50%)',
  sky: 'linear-gradient(0deg, rgba(211,242,255,1) 0%, rgba(136,199,255,1) 100%)',
};
