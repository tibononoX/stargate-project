// Rules for a planet's name and colours, shared by signup (server) and the planet designer (web).

/** The longest production name is 48 characters. */
export const PLANET_NAME_MAX = 48;
export const USERNAME_MAX = 32;
export const PASSWORD_MIN = 8;
export const PASSWORD_MAX = 256;
/** Same column size as the old database. */
export const COLOR_MAX = 255;

/** The CSS functions a planet colour may use. Anything else (url(), var(), expression()...) is refused. */
const COLOR_FUNCTIONS = new Set([
  'linear-gradient',
  'radial-gradient',
  'repeating-linear-gradient',
  'repeating-radial-gradient',
  'rgb',
  'rgba',
  'hsl',
  'hsla',
]);

/**
 * Whether `value` is safe to use as a planet colour: a CSS colour or gradient built only from colour
 * functions, numbers, units, hex colours and keywords. Production holds linear-gradient(), rgba() and
 * radial-gradient() values; all of them pass.
 */
export function isPlanetColor(value: string): boolean {
  if (value.length === 0 || value.length > COLOR_MAX) return false;
  if (!/^[a-zA-Z0-9#(),.%\s+-]+$/.test(value)) return false;
  let depth = 0;
  for (const ch of value) {
    if (ch === '(') depth++;
    else if (ch === ')' && --depth < 0) return false;
  }
  if (depth !== 0) return false;
  for (const match of value.matchAll(/([a-zA-Z-]*)\s*\(/g)) {
    if (!COLOR_FUNCTIONS.has(match[1]!.toLowerCase())) return false;
  }
  return true;
}

/** A name the old app gives guests ("Guest1234"): nobody may register it. */
export function isGuestLikeName(name: string): boolean {
  return /^guest\d*$/i.test(name.trim());
}
