// The owner's choices over the code's numbers (the owner's request, 2026-12-08): each editor's "Save as new defaults" (features/SaveDefaults.tsx) writes them to a file of
// src/defaults, on the computer the game is made on (web/saveDefaults.ts), which what they are about reads here. Pure.

const isRecord = (v: unknown): v is Record<string, unknown> => !!v && typeof v === 'object' && !Array.isArray(v);

/** The code's own numbers with those saved over them: of the same names and kinds, anything else left out. */
export function saved<T extends object>(code: T, over: unknown): T {
  if (!isRecord(over)) return code;
  return Object.fromEntries(
    Object.entries(code).map(([key, was]: [string, unknown]) => {
      const now = Object.hasOwn(over, key) ? over[key] : undefined;
      if (isRecord(was)) return [key, saved(was, now)];
      if (Array.isArray(was)) return [key, Array.isArray(now) && now.length === was.length && now.every((v) => Number.isFinite(v)) ? now : was];
      return [key, typeof now === typeof was && (typeof now !== 'number' || Number.isFinite(now)) ? now : was];
    }),
  ) as T;
}

/** Numbers as they are saved: to six places. */
export function tidy(v: unknown): unknown {
  if (typeof v === 'number') return Math.round(v * 1e6) / 1e6;
  if (Array.isArray(v)) return v.map(tidy);
  return isRecord(v) ? Object.fromEntries(Object.entries(v).map(([k, of]) => [k, tidy(of)])) : v;
}
