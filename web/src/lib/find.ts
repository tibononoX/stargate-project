// Finding things by the words typed (the scene viewer's settings, the long lists): each word must start one of theirs, so
// "ice" finds Ice, not Device; accents and case don't matter. Pure.
const words = (text: string) =>
  text
    .normalize('NFKD')
    .replace(/\p{M}/gu, '')
    .toLowerCase()
    .split(/[^\p{L}\p{N}]+/u)
    .filter(Boolean);

/** Whether there is anything to look for in `query`. */
export const asked = (query: string) => words(query).length > 0;

/** Whether every word of `query` starts a word of `text`. */
export function finds(query: string, text: string): boolean {
  const there = words(text);
  return words(query).every((q) => there.some((w) => w.startsWith(q)));
}
