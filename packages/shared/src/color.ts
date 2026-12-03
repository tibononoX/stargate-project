// Reading the colours out of a planet's CSS colour or gradient (the same strings isPlanetColor accepts),
// to classify old planets and to colour the details drawn on them.

export type Rgb = { r: number; g: number; b: number };
type Stop = Rgb & { a: number };

const NAMED: Record<string, Rgb> = {
  black: { r: 0, g: 0, b: 0 },
  white: { r: 255, g: 255, b: 255 },
  gray: { r: 128, g: 128, b: 128 },
  grey: { r: 128, g: 128, b: 128 },
  silver: { r: 192, g: 192, b: 192 },
  red: { r: 255, g: 0, b: 0 },
  maroon: { r: 128, g: 0, b: 0 },
  orange: { r: 255, g: 165, b: 0 },
  yellow: { r: 255, g: 255, b: 0 },
  gold: { r: 255, g: 215, b: 0 },
  olive: { r: 128, g: 128, b: 0 },
  green: { r: 0, g: 128, b: 0 },
  lime: { r: 0, g: 255, b: 0 },
  teal: { r: 0, g: 128, b: 128 },
  cyan: { r: 0, g: 255, b: 255 },
  aqua: { r: 0, g: 255, b: 255 },
  blue: { r: 0, g: 0, b: 255 },
  navy: { r: 0, g: 0, b: 128 },
  skyblue: { r: 135, g: 206, b: 235 },
  purple: { r: 128, g: 0, b: 128 },
  violet: { r: 238, g: 130, b: 238 },
  magenta: { r: 255, g: 0, b: 255 },
  fuchsia: { r: 255, g: 0, b: 255 },
  pink: { r: 255, g: 192, b: 203 },
  brown: { r: 165, g: 42, b: 42 },
  tan: { r: 210, g: 180, b: 140 },
  beige: { r: 245, g: 245, b: 220 },
  sienna: { r: 160, g: 82, b: 45 },
};

const clamp255 = (n: number) => Math.max(0, Math.min(255, n));

function channel(token: string): number {
  return token.endsWith('%') ? (parseFloat(token) / 100) * 255 : parseFloat(token);
}

function alpha(token: string | undefined): number {
  if (token === undefined) return 1;
  const a = token.endsWith('%') ? parseFloat(token) / 100 : parseFloat(token);
  return Number.isFinite(a) ? Math.max(0, Math.min(1, a)) : 1;
}

function hslToRgb(h: number, s: number, l: number): Rgb {
  const k = (n: number) => (n + h / 30) % 12;
  const a = s * Math.min(l, 1 - l);
  const f = (n: number) => l - a * Math.max(-1, Math.min(k(n) - 3, 9 - k(n), 1));
  return { r: f(0) * 255, g: f(8) * 255, b: f(4) * 255 };
}

/** Every colour in a CSS colour or gradient, in order, with its alpha. Unknown parts are skipped. */
export function cssColors(value: string): Stop[] {
  const stops: Stop[] = [];
  const re = /#([0-9a-f]{3,8})\b|\b(rgba?|hsla?)\(([^()]*)\)|\b([a-z]+)\b/gi;
  for (const m of value.matchAll(re)) {
    if (m[1]) {
      let hex = m[1];
      if (hex.length === 3 || hex.length === 4) hex = [...hex].map((c) => c + c).join('');
      if (hex.length !== 6 && hex.length !== 8) continue;
      const n = (i: number) => parseInt(hex.slice(i, i + 2), 16);
      stops.push({ r: n(0), g: n(2), b: n(4), a: hex.length === 8 ? n(6) / 255 : 1 });
    } else if (m[2]) {
      const parts = m[3]!.split(/[\s,/]+/).filter(Boolean);
      if (parts.length < 3) continue;
      if (m[2].toLowerCase().startsWith('rgb')) {
        stops.push({ r: clamp255(channel(parts[0]!)), g: clamp255(channel(parts[1]!)), b: clamp255(channel(parts[2]!)), a: alpha(parts[3]) });
      } else {
        const h = parseFloat(parts[0]!);
        const rgb = hslToRgb(((h % 360) + 360) % 360, parseFloat(parts[1]!) / 100, parseFloat(parts[2]!) / 100);
        stops.push({ ...rgb, a: alpha(parts[3]) });
      }
    } else if (m[4]) {
      const named = NAMED[m[4].toLowerCase()];
      if (named) stops.push({ ...named, a: 1 });
    }
  }
  return stops.filter((s) => [s.r, s.g, s.b].every(Number.isFinite));
}

/** The average colour of a CSS colour or gradient (weighted by alpha), or `fallback` if it has none. */
export function averageColor(value: string, fallback: Rgb = { r: 128, g: 128, b: 128 }): Rgb {
  const stops = cssColors(value);
  const weight = stops.reduce((sum, s) => sum + s.a, 0);
  if (weight === 0) return fallback;
  const avg = (key: 'r' | 'g' | 'b') => stops.reduce((sum, s) => sum + s[key] * s.a, 0) / weight;
  return { r: avg('r'), g: avg('g'), b: avg('b') };
}

/** Hue in degrees [0, 360), saturation and lightness in [0, 1]. */
export function toHsl({ r, g, b }: Rgb): { h: number; s: number; l: number } {
  const [R, G, B] = [r / 255, g / 255, b / 255];
  const max = Math.max(R, G, B);
  const min = Math.min(R, G, B);
  const l = (max + min) / 2;
  const d = max - min;
  if (d === 0) return { h: 0, s: 0, l };
  const s = d / (1 - Math.abs(2 * l - 1));
  let h = max === R ? ((G - B) / d) % 6 : max === G ? (B - R) / d + 2 : (R - G) / d + 4;
  h *= 60;
  return { h: h < 0 ? h + 360 : h, s, l };
}
