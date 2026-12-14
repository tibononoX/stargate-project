// Play in 3D's star system map at its planet level: what is over the body framed, before it or right behind it, gone while it is, never half there
// (maps/inTheWay.ts; the owner, 2026-12-14, of world 3000's Moon b and Moon c each shown with the other as a second ball round it: "Yes, fix it"). The
// 2D game's map keeps its own (lib/starMap.ts clearView).
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { clearView, type MapLayout, type Shown } from '../src/lib/starMap.ts';
import { clearInTheWay } from '../src/tuner/camera/maps/inTheWay.ts';

// (A star, its planet, the planet's two moons, a moon's own moon; the first moon framed.)
const layout = { items: [{ parent: -1, size: 1 }, { parent: 0, size: 1 }, { parent: 1, size: 0.01 }, { parent: 1, size: 0.01 }, { parent: 2, size: 0.001 }] } as unknown as MapLayout;
const at = (x: number, y: number, depth: number, r: number, show = 1): Shown => ({ x, y, depth, r, show }) as Shown;

describe('the map\'s planet level: no sister body over the body framed, before it or right behind it, as a second ball', () => {
  it('a sister moon nearer the eye over its edge: half there by the 2D game\'s map, gone here', () => {
    // (World 3000's, as the page had them: Moon b framed at depth 0.28, Moon c nearer, its middle some 330 px off.)
    const shown = [at(0, 0, 900, 5), at(519, 76, 0.6, 293), at(456, 376, 0.28, 179), at(546, 692, 0.18, 244), at(470, 380, 0.27, 20)];
    const twoD = clearView(layout, shown, 0, 2);
    expect(twoD[3]!.show).toBeGreaterThan(0.1);
    expect(twoD[3]!.show).toBeLessThan(0.9);
    expect(clearInTheWay(layout, twoD, 2)[3]!.show).toBe(0);
  });

  it('a sister moon right behind it and over it, as Moon b behind Moon c: gone too; back as they part', () => {
    const framed = at(456, 376, 0.28, 179);
    expect(clearInTheWay(layout, [at(0, 0, 900, 5), at(900, 76, 0.6, 293), framed, at(340, 250, 0.4, 200), at(470, 380, 0.27, 20)], 2)[3]!.show).toBe(0);
    expect(clearInTheWay(layout, [at(0, 0, 900, 5), at(900, 76, 0.6, 293), framed, at(1100, 376, 0.18, 244), at(470, 380, 0.27, 20)], 2)[3]!.show).toBe(1);
    expect(clearInTheWay(layout, [at(0, 0, 900, 5), at(900, 76, 0.6, 293), framed, at(1100, 376, 0.4, 244), at(470, 380, 0.27, 20)], 2)[3]!.show).toBe(1);
  });

  it('what it goes round kept behind it, its backdrop as it really is; its own moons left as they are', () => {
    const shown = clearInTheWay(layout, [at(0, 0, 900, 5), at(519, 76, 0.6, 293), at(456, 376, 0.28, 179), at(1100, 376, 0.18, 244), at(470, 380, 0.2, 20)], 2);
    expect(shown[1]!.show).toBe(1);
    expect(shown[4]!.show).toBe(1);
    // (Before it, its planet goes as anything would.)
    expect(clearInTheWay(layout, [at(0, 0, 900, 5), at(519, 300, 0.1, 293), at(456, 376, 0.28, 179), at(1100, 376, 0.18, 244), at(470, 380, 0.2, 20)], 2)[1]!.show).toBe(0);
  });

  it('so in the map, at its planet level only', () => {
    const map = readFileSync(new URL('../src/tuner/camera/maps/StarMap.tsx', import.meta.url), 'utf8');
    expect(map).toContain('const frame = closeNow.current && l.focus >= 0 ? { ...seen, shown: clearInTheWay(m.layout, seen.shown, l.focus) } : seen;');
  });
});
