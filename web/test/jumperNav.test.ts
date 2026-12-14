// The puddle jumper's nav (docs/jumper-plan/13-nav.md phase 1; src/tuner/camera/navList.ts, navPicture.ts, glNavPane.ts): every body of the system, each
// under what it goes round; a point of the view to a row of its pane; its card and its target. Its wiring read as text: it needs a page.
import { readFileSync } from 'node:fs';
import { seededPlanet, starSystem, systemBodies, type SystemBodies } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { bodyCard } from '../src/lib/starMapCards.ts';
import { navPanes, navPoint } from '../src/tuner/camera/glNavPane.ts';
import { navRows, type NavRow } from '../src/tuner/camera/navList.ts';
import { CARD, LIST, ROWS, SHOWN, TARGET_ICON, navHit, scrolled, type NavShow } from '../src/tuner/camera/navPicture.ts';

const source = (file: string) => readFileSync(new URL(`../src/tuner/camera/${file}`, import.meta.url), 'utf8');
const mapOf = (seed: number): SystemBodies => {
  const env = seededPlanet(seed);
  return systemBodies(starSystem(env, seed), env, seed);
};

/** Each row's own and all under it come before the next of its depth or less: what goes round a body is right under it. */
function nested(rows: readonly NavRow[], map: SystemBodies) {
  rows.forEach((row, i) => {
    const body = map.byId.get(row.id)!;
    if (body.star) return expect(row.depth).toBe(0);
    if (!body.parent) return expect(row.depth).toBe(1);
    const parent = rows.findIndex((r) => r.id === body.parent);
    expect(parent, row.name).toBeLessThan(i);
    expect(row.depth).toBe(rows[parent]!.depth + 1);
    // (Nothing shallower between it and what it goes round.)
    for (let k = parent + 1; k < i; k++) expect(rows[k]!.depth, `${rows[k]!.name} between ${rows[parent]!.name} and ${row.name}`).toBeGreaterThan(rows[parent]!.depth);
  });
}

describe("the jumper's nav (docs/jumper-plan/13-nav.md)", () => {
  it('lists every body of the system once, the stars first, each under what it goes round, the gate\'s world by its name', () => {
    for (const seed of [3000, 10, 9, 1700001231]) {
      const map = mapOf(seed);
      const rows = navRows(map, 'Home');
      expect(rows.map((r) => r.id).sort()).toEqual(map.bodies.map((b) => b.id).sort());
      const stars = rows.filter((r) => r.star).length;
      expect(rows.slice(0, stars).every((r) => r.star)).toBe(true);
      nested(rows, map);
      expect(rows.find((r) => r.gate)!.name).toBe('Home');
    }
    // (A world going round a giant: under it, its own moons under it in turn.)
    const giant = mapOf(9);
    const rows = navRows(giant, 'Home');
    const home = rows.find((r) => r.gate)!;
    expect(home.depth).toBe(2);
    expect(rows.filter((r) => giant.byId.get(r.id)!.parent === home.id).every((r) => r.depth === 3)).toBe(true);
  });

  it('finds the row, the target icon or the panels under a point of its picture, scrolled; nothing off them', () => {
    const rows = navRows(mapOf(3000));
    const show: NavShow = { rows, scroll: 0, hover: null, picked: null, target: null, here: null, card: null };
    const rowAt = (k: number) => LIST.y + ROWS.top + (k + 0.5) * ROWS.high;
    expect(navHit(show, LIST.x + 200, rowAt(0))).toEqual({ what: 'row', id: rows[0]!.id });
    expect(navHit(show, LIST.x + 200, rowAt(3))).toEqual({ what: 'row', id: rows[3]!.id });
    expect(navHit({ ...show, scroll: 2 }, LIST.x + 200, rowAt(3))).toEqual({ what: 'row', id: rows[5]!.id });
    expect(navHit(show, LIST.x + 200, LIST.y + 20)).toEqual({ what: 'list' });
    // (Its card only while one is picked; its icon on it.)
    expect(navHit(show, TARGET_ICON.x + 10, TARGET_ICON.y + 10)).toBeNull();
    const card = bodyCard(mapOf(3000), rows[4]!.id, 1.765e12);
    expect(navHit({ ...show, picked: rows[4]!.id, card }, TARGET_ICON.x + 10, TARGET_ICON.y + 10)).toEqual({ what: 'target' });
    expect(navHit({ ...show, picked: rows[4]!.id, card }, CARD.x + 40, CARD.y + 200)).toEqual({ what: 'card' });
    expect(navHit(show, 1020, 1020)).toBeNull();
    // (Scrolled within the list, no farther than its last row shows.)
    expect(scrolled(0, -3, rows.length)).toBe(0);
    expect(scrolled(0, 1000, rows.length)).toBe(Math.max(0, rows.length - SHOWN));
    expect(scrolled(2, 1, 5)).toBe(0);
  });

  it('takes a point of the view to the point of its pane under it, seen from either pilot\'s seat; nothing beside them', () => {
    // (A camera at the seated eyes, looking at a point: its view, column by column, as the scene's.)
    const view = (eye: readonly number[], at: readonly number[]) => {
      const f = [at[0]! - eye[0]!, at[1]! - eye[1]!, at[2]! - eye[2]!];
      const fl = Math.hypot(...f);
      const fw = f.map((c) => c / fl);
      const r0 = [fw[1]! * 0 - fw[2]! * 1, fw[2]! * 0 - fw[0]! * 0, fw[0]! * 1 - fw[1]! * 0];
      const rl = Math.hypot(...r0);
      const r = r0.map((c) => c / rl);
      const u = [r[1]! * fw[2]! - r[2]! * fw[1]!, r[2]! * fw[0]! - r[0]! * fw[2]!, r[0]! * fw[1]! - r[1]! * fw[0]!];
      const t = (v: number[]) => -(v[0]! * eye[0]! + v[1]! * eye[1]! + v[2]! * eye[2]!);
      const look = [r[0]!, u[0]!, -fw[0]!, 0, r[1]!, u[1]!, -fw[1]!, 0, r[2]!, u[2]!, -fw[2]!, 0, t(r), t(u), -t(fw), 1];
      const [n, far, k] = [0.05, 1000, 1 / Math.tan(0.6)];
      const proj = [k / 1.6, 0, 0, 0, 0, k, 0, 0, 0, 0, (far + n) / (n - far), -1, 0, 0, (2 * far * n) / (n - far), 0];
      return Array.from({ length: 16 }, (_, i) => [0, 1, 2, 3].reduce((s, j) => s + proj[j * 4 + (i % 4)]! * look[Math.floor(i / 4) * 4 + j]!, 0));
    };
    const ndcOf = (m: number[], p: readonly number[]) => {
      const c = [0, 1, 2, 3].map((r) => m[r]! * p[0]! + m[4 + r]! * p[1]! + m[8 + r]! * p[2]! + m[12 + r]!);
      return { x: c[0]! / c[3]!, y: c[1]! / c[3]! };
    };
    const mid = (a: readonly number[], b: readonly number[], s = 0.5) => [0, 1, 2].map((i) => a[i]! + (b[i]! - a[i]!) * s);
    for (const side of [1, -1]) {
      const { list, card } = navPanes(side);
      // (The seated eyes, as the HUD's: glHudPane.ts.)
      const eye = [side * 0.56, list[2][1] + 0.85, list[2][2] - 0.6];
      const m = view(eye, mid(list[0], list[3]));
      // (The list's middle, a third of the way down and a fiftieth in from its left side; the card's middle.)
      const middle = navPoint(m, 0, side, ndcOf(m, mid(list[0], list[3])))!;
      expect(middle.x).toBeCloseTo(LIST.x + LIST.w / 2, 3);
      expect(middle.y).toBeCloseTo(LIST.y + LIST.h / 2, 3);
      const left = navPoint(m, 0, side, ndcOf(m, mid(mid(list[0], list[2], 1 / 3), mid(list[1], list[3], 1 / 3), 0.02)))!;
      expect(left.x).toBeCloseTo(LIST.x + 0.02 * LIST.w, 3);
      expect(left.y).toBeCloseTo(LIST.y + LIST.h / 3, 3);
      const cm = view(eye, mid(card[0], card[3]));
      const onCard = navPoint(cm, 0, side, ndcOf(cm, mid(card[0], card[3])))!;
      expect(onCard.x).toBeCloseTo(CARD.x + CARD.w / 2, 3);
      expect(onCard.y).toBeCloseTo(CARD.y + CARD.h / 2, 3);
      // (Lifted with the jumper, the same: the lift taken off.)
      const up = view([eye[0]!, eye[1]! + 2, eye[2]!], mid(list[0], list[3]).map((c, i) => c + (i === 1 ? 2 : 0)));
      const lifted = navPoint(up, 2, side, ndcOf(up, mid(list[0], list[3]).map((c, i) => c + (i === 1 ? 2 : 0))))!;
      expect(lifted.x).toBeCloseTo(LIST.x + LIST.w / 2, 3);
      // (Off to the side of both, nothing.)
      expect(navPoint(m, 0, side, { x: side > 0 ? -0.98 : 0.98, y: 0.95 })).toBeNull();
      // (The card by the seat one sits in, out at the windshield's side; the list between the seats.)
      expect(Math.sign(mid(card[0], card[3])[0]!)).toBe(side);
      expect(Math.abs(mid(list[0], list[3])[0]!)).toBeLessThan(1e-9);
    }
  });

  it('is wired so: in a pilot\'s seat of the powered jumper its key held brings the mouse to it, the view still, its stick let go', () => {
    const page = source('CameraTrial.tsx');
    expect(page).toContain('const navOn = piloting;');
    expect(page).toContain('height.stick = piloting && !looking && !dhd.points');
    expect(page).toContain("key: shipAimed !== null || (sitting && !navOn) ? { ...key, pressed: false, down: false } : key,");
    expect(page).toContain('menu: bookShown || navOn,');
    expect(page).toContain(', panes });');
    expect(page).toContain("else if (hit?.what === 'target' && nav.picked) nav.target = nav.target === nav.picked ? null : nav.picked;");
    expect(page).toContain("for its nav on the dashboard: every body of the system, each under what it goes round");
    const hand = source('dhdHand.ts');
    expect(hand).toContain('this.down = this.page.press(at) || b.panes?.press(at) ? null : this.part(at);');
    const trial = source('glTrial.ts');
    expect(trial).toContain('this.navs?.draw(s, parked, lift, this.hudBright, this.hudSeen);');
    expect(trial).toContain('return seen && navPoint(seen.view, seen.lift, seen.side, { x: (2 * x) / w - 1, y: 1 - (2 * y) / h });');
  });
});
