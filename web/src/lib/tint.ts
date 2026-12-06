// Lighting a CSS fill by changing its colours, instead of an SVG colour-matrix filter on the element: the land
// layers are flat colours or gradients, and a per-channel multiply plus an offset (the light of the hour, the
// haze of distance) applied to a gradient's stops gives the same gradient as applying it to its pixels (it is
// affine, and the gradient interpolates linearly between stops). The filter cost a full re-render of a layer of
// millions of pixels on every change of light, on the processor in Firefox (slow on phones); a new background is
// a cheap repaint. Pure, so it is tested.

/** Per channel: out = in × k + o (both 0-1, as feColorMatrix's diagonal and offset column in sRGB). */
export type Tint = { k: [number, number, number]; o: [number, number, number] };

const COLOR = /#[0-9a-f]{3,8}\b|rgba?\([^)]*\)/gi;
/** Words a gradient may hold besides colours. Any other word (a named colour, hsl()) and we don't tint. */
const KEYWORDS = new Set([
  'linear-gradient', 'radial-gradient', 'repeating-linear-gradient', 'repeating-radial-gradient', 'conic-gradient', 'deg', 'turn', 'rad',
  'to', 'top', 'bottom', 'left', 'right', 'center', 'at', 'circle', 'ellipse', 'closest-side', 'closest-corner', 'farthest-side',
  'farthest-corner', 'from', 'px', 'transparent',
]);

function parse(token: string): [number, number, number, number] | null {
  if (token.startsWith('#')) {
    let h = token.slice(1);
    if (h.length === 3 || h.length === 4) h = [...h].map((c) => c + c).join('');
    if (h.length !== 6 && h.length !== 8) return null;
    const n = (i: number) => parseInt(h.slice(i, i + 2), 16);
    return [n(0), n(2), n(4), h.length === 8 ? n(6) / 255 : 1];
  }
  const parts = token.slice(token.indexOf('(') + 1, -1).split(/[\s,/]+/).filter(Boolean);
  if (parts.length < 3 || parts.length > 4) return null;
  const nums = parts.map((p, i) => (p.endsWith('%') ? (parseFloat(p) / 100) * (i < 3 ? 255 : 1) : parseFloat(p)));
  if (nums.some((v) => !Number.isFinite(v))) return null;
  return [nums[0]!, nums[1]!, nums[2]!, nums[3] ?? 1];
}

/** Whether a fill is made only of colours we can tint (else the caller keeps the filter). */
function tintable(css: string): boolean {
  const words = css.replace(COLOR, ' ').toLowerCase().match(/[a-z][a-z-]*/g) ?? [];
  // Units glued to numbers ("0deg", "40%", "12px") leave their letters: allowed.
  return words.every((w) => KEYWORDS.has(w));
}

/**
 * A fill on its way to another (`t` 0 to 1: a season turning): made alike (the same gradient, other colours), each
 * colour on its way; else the one, then the other past halfway.
 */
export function blendFill(a: string, b: string, t: number): string {
  if (t <= 0 || a === b) return a;
  if (t >= 1) return b;
  const to = (b.match(COLOR) ?? []).map(parse);
  if (a.replace(COLOR, '') !== b.replace(COLOR, '') || to.some((c) => !c)) return t < 0.5 ? a : b;
  let i = 0;
  return a.replace(COLOR, (token) => {
    const from = parse(token);
    const next = to[i++];
    if (!from || !next) return token;
    const ch = (k: 0 | 1 | 2) => Math.round(from[k] + (next[k] - from[k]) * t);
    return `rgba(${ch(0)}, ${ch(1)}, ${ch(2)}, ${+(from[3] + (next[3] - from[3]) * t).toFixed(3)})`;
  });
}

/** The fill with every colour tinted, or null when it holds a colour we can't read. */
export function tintFill(css: string, { k, o }: Tint): string | null {
  if (!tintable(css)) return null;
  let failed = false;
  const out = css.replace(COLOR, (token) => {
    const c = parse(token);
    if (!c) {
      failed = true;
      return token;
    }
    const ch = (v: number, i: number) => Math.round(Math.min(255, Math.max(0, v * k[i]! + o[i]! * 255)));
    return `rgba(${ch(c[0], 0)}, ${ch(c[1], 1)}, ${ch(c[2], 2)}, ${+c[3].toFixed(3)})`;
  });
  return failed ? null : out;
}
