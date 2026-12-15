// The puddle jumper's nav (docs/jumper-plan/13-nav.md phase 1; src/tuner/camera/navList.ts, navPicture.ts, glNavPane.ts): every body of the system, each
// under what it goes round; a point of the view to a row of its pane; its card and its target. Its wiring read as text: it needs a page.
import { readFileSync } from 'node:fs';
import { seededPlanet, starSystem, systemBodies, type SystemBodies } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { bodyCard } from '../src/lib/starMapCards.ts';
import { NAV_PANE, navPane, navPoint } from '../src/tuner/camera/glNavPane.ts';
import { PANE } from '../src/tuner/camera/glHudPane.ts';
import { GATE_ROW, bodyOfRow, navRows, type NavRow } from '../src/tuner/camera/navList.ts';
import { CARD, LIST, MAP_ICON, NAV_SIZE, ROWS, SET_ICON, SHOWN, navHit, scrolled, type NavShow } from '../src/tuner/camera/navPicture.ts';
import { ARROW_AT, PLATE, farTo, farWords, inGlass, markOf, markWords, plateAt, plateOf, rowAt, soonWords, targetOf } from '../src/tuner/camera/navMark.ts';
import { PLACES } from '../src/tuner/camera/seated.ts';
import { heavensAt } from '../src/tuner/camera/heavens.ts';
import { onGlass } from '../src/tuner/ships/jumper.ts';
import { GLASS } from '../src/tuner/ships/windshield.ts';

const source = (file: string) => readFileSync(new URL(`../src/tuner/camera/${file}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n'); // (A checkout on Windows may end its lines so.)
const mapOf = (seed: number): SystemBodies => {
  const env = seededPlanet(seed);
  return systemBodies(starSystem(env, seed), env, seed);
};

/** Each row's own and all under it come before the next of its depth or less: what goes round a body is right under it. */
function nested(rows: readonly NavRow[], map: SystemBodies) {
  rows.forEach((row, i) => {
    if (row.place) return expect(row.depth).toBe(rows[i - 1]!.depth + 1);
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
      expect(rows.filter((r) => !r.place).map((r) => r.id).sort()).toEqual(map.bodies.map((b) => b.id).sort());
      // (Its gate right under its world, a place there and no body: the owner, "POIs like the stargate should also appear, nested under their planet".)
      const gate = rows.findIndex((r) => r.id === GATE_ROW);
      expect([rows[gate]!.name, rows[gate - 1]!.gate, rows[gate]!.depth - rows[gate - 1]!.depth]).toEqual(['Stargate', true, 1]);
      expect(bodyOfRow(map, GATE_ROW)).toBe(map.gate.id);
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
    expect(rows.filter((r) => giant.byId.get(r.id)?.parent === home.id).every((r) => r.depth === 3)).toBe(true);
  });

  it('finds the row, the card, its two icons under it or the list under a point of its picture, scrolled; nothing off them', () => {
    const rows = navRows(mapOf(3000));
    const show: NavShow = { rows, scroll: 0, hover: null, picked: null, target: null, here: null, card: null };
    const rowAt = (k: number) => LIST.y + ROWS.top + (k + 0.5) * ROWS.high;
    expect(navHit(show, LIST.x + 200, rowAt(0))).toEqual({ what: 'row', id: rows[0]!.id });
    expect(navHit(show, LIST.x + 200, rowAt(3))).toEqual({ what: 'row', id: rows[3]!.id });
    expect(navHit({ ...show, scroll: 2 }, LIST.x + 200, rowAt(3))).toEqual({ what: 'row', id: rows[5]!.id });
    expect(navHit(show, LIST.x + 200, LIST.y + 20)).toEqual({ what: 'list' });
    // (The list on the left, the card on the right, its two icons under it, all on the picture: the owner's sketch.)
    for (const b of [LIST, CARD, SET_ICON, MAP_ICON]) expect(b.x >= 0 && b.y >= 0 && b.x + b.w <= NAV_SIZE.w && b.y + b.h <= NAV_SIZE.h).toBe(true);
    expect(CARD.x).toBeGreaterThan(LIST.x + LIST.w);
    for (const icon of [SET_ICON, MAP_ICON]) expect(icon.y).toBeGreaterThan(CARD.y + CARD.h);
    expect(MAP_ICON.x).toBeGreaterThan(SET_ICON.x + SET_ICON.w);
    // (Its card and its icons act only while a body is picked.)
    expect(navHit(show, SET_ICON.x + 10, SET_ICON.y + 10)).toBeNull();
    expect(navHit(show, CARD.x + 40, CARD.y + 200)).toBeNull();
    const card = bodyCard(mapOf(3000), rows[4]!.id, 1.765e12);
    const picked = { ...show, picked: rows[4]!.id, card };
    expect(navHit(picked, SET_ICON.x + 10, SET_ICON.y + 10)).toEqual({ what: 'target' });
    expect(navHit(picked, MAP_ICON.x + 10, MAP_ICON.y + 10)).toEqual({ what: 'map' });
    expect(navHit(picked, CARD.x + 40, CARD.y + 200)).toEqual({ what: 'card' });
    // (Between the icons, and out at the picture's corner, nothing.)
    expect(navHit(picked, (SET_ICON.x + SET_ICON.w + MAP_ICON.x) / 2, SET_ICON.y + 10)).toBeNull();
    expect(navHit(picked, NAV_SIZE.w - 4, NAV_SIZE.h - 4)).toBeNull();
    // (Scrolled within the list, no farther than its last row shows.)
    expect(scrolled(0, -3, rows.length)).toBe(0);
    expect(scrolled(0, 1000, rows.length)).toBe(Math.max(0, rows.length - SHOWN));
    expect(scrolled(2, 1, 5)).toBe(0);
  });

  it('takes a point of the view to the point of its pane under it, seen from either pilot\'s seat; nothing beside it; one pane, between the HUDs', () => {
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
    const board = navPane();
    for (const side of [1, -1]) {
      // (The seated eyes, as the HUD's: glHudPane.ts.)
      const eye = [side * 0.56, board[2][1] + 0.85, board[2][2] - 0.6];
      const m = view(eye, mid(board[0], board[3]));
      // (Its middle; a third of the way down and a fiftieth in from its left side; its card's middle, on the right.)
      const middle = navPoint(m, 0, ndcOf(m, mid(board[0], board[3])))!;
      expect(middle.x).toBeCloseTo(NAV_SIZE.w / 2, 3);
      expect(middle.y).toBeCloseTo(NAV_SIZE.h / 2, 3);
      const left = navPoint(m, 0, ndcOf(m, mid(mid(board[0], board[2], 1 / 3), mid(board[1], board[3], 1 / 3), 0.02)))!;
      expect(left.x).toBeCloseTo(0.02 * NAV_SIZE.w, 3);
      expect(left.y).toBeCloseTo(NAV_SIZE.h / 3, 3);
      const [cu, cv] = [(CARD.x + CARD.w / 2) / NAV_SIZE.w, (CARD.y + CARD.h / 2) / NAV_SIZE.h];
      const onCard = navPoint(m, 0, ndcOf(m, mid(mid(board[0], board[2], cv), mid(board[1], board[3], cv), cu)))!;
      expect(onCard.x).toBeCloseTo(CARD.x + CARD.w / 2, 3);
      expect(onCard.y).toBeCloseTo(CARD.y + CARD.h / 2, 3);
      // (Lifted with the jumper, the same: the lift taken off.)
      const up = view([eye[0]!, eye[1]! + 2, eye[2]!], mid(board[0], board[3]).map((c, i) => c + (i === 1 ? 2 : 0)));
      const lifted = navPoint(up, 2, ndcOf(up, mid(board[0], board[3]).map((c, i) => c + (i === 1 ? 2 : 0))))!;
      expect(lifted.x).toBeCloseTo(NAV_SIZE.w / 2, 3);
      // (Off to the side of it, nothing.)
      expect(navPoint(m, 0, { x: side > 0 ? -0.98 : 0.98, y: 0.95 })).toBeNull();
    }
    // (One pane, in the middle between the seats, a little short of the two HUDs' inner edges; none by the side any more: the owner, "Get rid of the left side panel for now".)
    expect(Math.abs(mid(board[0], board[3])[0]!)).toBeLessThan(1e-9);
    expect(NAV_PANE.wide / 2).toBeLessThan(PANE.foot.across - PANE.wide / 2);
  });

  it('is used by looking at it in a pilot\'s seat of the powered jumper, its look key held: the middle of the view its pointer, a click or the interaction key picking', () => {
    const page = source('CameraTrial.tsx');
    expect(page).toContain('const navOn = piloting;');
    // (The owner: "holding Alt should make you pan the view so you can select the menus by looking at it instead of having to use the mouse".)
    expect(page).toContain('const gazed = navOn && looking && middle && dimmerOver === null ? navUnder(middle) : null;');
    expect(page).toContain('if (gazed && (asks.clicked || key.pressed)) {');
    // (Clicked twice, the target: the owner, "double clicking on an item should set is as destination".)
    expect(page).toContain('const twice = navClicked?.id === gazed.id && now - navClicked.at < NAV_TWICE;');
    expect(page).toContain('if (twice) nav.target = nav.picked = gazed.id;');
    expect(page).toContain("else if (gazed.what === 'target' && nav.picked) nav.target = nav.target === nav.picked ? null : nav.picked;");
    expect(page).toContain("if (gazed && asks.wheel && (gazed.what === 'row' || gazed.what === 'list')) nav.scroll = scrolled(nav.scroll, asks.wheel, navList.length);");
    // (The interaction key held no longer brings the mouse in the cockpit: merged into looking.)
    expect(page).toContain('key: shipAimed !== null || sitting ? { ...key, pressed: false, down: false } : key,');
    expect(page).toContain('menu: bookShown,');
    expect(page).toContain("its nav on the dashboard is used by looking at it instead: hold the look-round key");
    expect(source('dhdHand.ts')).not.toContain('panes');
    // (A click with the view holding the mouse, counted for the beat.)
    const hand = source('hand.ts');
    expect(hand).toContain('if (e.button === 0 && document.pointerLockElement === this.el) this.clicks++;');
    expect(hand).toContain('const clicked = this.clicks > 0;');
    const trial = source('glTrial.ts');
    expect(trial).toContain('this.navs?.draw(s, parked, lift, this.hudBright, this.hudSeen);');
    expect(trial).toContain('return seen && navPoint(seen.view, seen.lift, { x: (2 * x) / w - 1, y: 1 - (2 * y) / h });');
    // (Its map icon: the star system map opened on the picked body, at its planet's level, as its key opens it.)
    expect(page).toContain("else if (gazed.what === 'map' && nav.picked) {\n          mapBodyNow.current = bodyOfRow(systemMap(), nav.picked);\n          height.map = true;");
    expect(page).toContain("const l: Level = mapBodyNow.current ? 'orbit' : levelFor(at);");
    expect(source('MapScreen.tsx')).toContain('            body={body}\n');
    expect(source('maps/Maps.tsx')).toContain("const [body, setBody] = useState<string>(opensOn ?? 'gate');");
  });
});

// Phase 2: its target marked on its windshield, collimated, on its glass only (navMark.ts, glNavMark.ts).
describe("the jumper's target on its windshield (docs/jumper-plan/13-nav.md phase 2)", () => {
  const plus = (a: readonly number[], b: readonly number[], k = 1) => a.map((c, i) => c + b[i]! * k) as unknown as [number, number, number];
  const minus = (a: readonly number[], b: readonly number[]) => a.map((c, i) => c - b[i]!) as unknown as [number, number, number];
  /** The pilot's eyes, about where they are (seated.ts PLACES: over his hips); the glass's middle as he sees it, where he looks straight through it. */
  const hips = PLACES.find((p) => p.name.includes('pilot’s seat') && !p.name.includes('co-pilot'))!.hips;
  const EYE = [hips[0], hips[1] + 0.72, hips[2]] as [number, number, number];
  const AHEAD = [0, 0, 1] as [number, number, number];
  const HALF = Math.atan(Math.tan((35 * Math.PI) / 180 / 2));
  const angle = (a: readonly number[], b: readonly number[]) => Math.acos(a.reduce((t, c, i) => t + c * b[i]!, 0) / (Math.hypot(...a) * Math.hypot(...b)));

  it('lays its pane as the model has it: flat, square, a unit a metre; the pilot sees out through it ahead', () => {
    const dot = (a: readonly number[], b: readonly number[]) => a.reduce((t, c, i) => t + c * b[i]!, 0);
    expect(Math.hypot(...PLATE.across)).toBeCloseTo(1, 9);
    expect(Math.hypot(...PLATE.up)).toBeCloseTo(1, 9);
    expect(dot(PLATE.across, PLATE.up)).toBeCloseTo(0, 9);
    for (const [x, v] of [GLASS[0]!, GLASS[3]!, GLASS[9]!]) expect(plateAt([x, v])).toEqual(onGlass(x, v).map((c) => expect.closeTo(c, 9)));
    const ahead = plateOf(EYE, AHEAD);
    expect(ahead && inGlass(ahead)).toBe(true);
  });

  it('marks a target where the way to it from the eye crosses the glass, in the view, so it sits on it whichever eye it is seen from', () => {
    for (const way of [AHEAD, [0.2, 0.1, 1], [-0.25, -0.05, 1]] as [number, number, number][]) {
      const m = markOf(EYE, way, AHEAD, HALF)!;
      expect(m.arrow).toBeNull();
      expect(inGlass(m.at)).toBe(true);
      // (On the line from the eye along its way.)
      const along = minus(plateAt(m.at), EYE);
      expect(angle(along, way)).toBeLessThan(1e-6);
      // (Collimated: from another eye, the same way, its mark moved with the eye, on that eye's line to it.)
      const other = plus(EYE, [0.08, 0.05, -0.03]);
      const n = markOf(other, way, AHEAD, HALF)!;
      expect(angle(minus(plateAt(n.at), other), way)).toBeLessThan(1e-6);
    }
  });

  it('out of the view, or off the glass, an arrow on the glass out from where one looks, the way to turn: aside, overhead, below, behind', () => {
    const cases: [string, [number, number, number], (turn: number) => boolean][] = [
      // (Across is to his left, the jumper's port.)
      ['to the left', [1, 0, 0.3], (t) => Math.cos(t) > 0.9],
      ['to the right', [-1, 0, 0.3], (t) => Math.cos(t) < -0.9],
      // (Overhead, still on the glass, as it wraps up over him: out of the view all the same.)
      ['high up', [0, 1, 0.6], (t) => Math.sin(t) > 0.9],
      ['down under the nose', [0, -1, 0.5], (t) => Math.sin(t) < -0.9],
      ['behind, a little to the left', [0.2, 0, -1], (t) => Math.cos(t) > 0.5],
    ];
    for (const [name, way, turn] of cases) {
      const m = markOf(EYE, way, AHEAD, HALF);
      expect(m, name).not.toBeNull();
      expect(m!.arrow, name).not.toBeNull();
      expect(turn(m!.arrow!), `${name}: ${m!.arrow}`).toBe(true);
      expect(inGlass(m!.at), name).toBe(true);
      // (Where he looks: out from the view's middle so far, within it.)
      expect(angle(minus(plateAt(m!.at), EYE), AHEAD), name).toBeCloseTo(HALF * ARROW_AT, 6);
    }
    // (Looking about him, the arrow with his look; looking down at the floor, through no glass, none.)
    const turnedLook = [0.5, 0.2, 1] as [number, number, number];
    const m = markOf(EYE, [-1, 0, 0.3], turnedLook, HALF)!;
    expect(angle(minus(plateAt(m.at), EYE), turnedLook)).toBeCloseTo(HALF * ARROW_AT, 6);
    expect(markOf(EYE, [1, 0, 0], [0, -1, 0.05], HALF)).toBeNull();
  });

  it('finds every body of the sky by its map id, the moons as the sky draws them', () => {
    for (const seed of [3000, 10]) {
      const env = seededPlanet(seed);
      const h = heavensAt(env, seed, 1765000000000, env.day.latitude, 0);
      const map = mapOf(seed);
      const R = 6.4e6;
      expect(targetOf(h, h.home.id, R)).toEqual({ at: [0, 0, 0], radius: R });
      expect(targetOf(h, h.sunId, R)!.radius).toBeGreaterThan(1e8);
      for (const p of h.planets) expect(targetOf(h, p.id, R)!.at).toEqual(p.way.map((c) => c * p.far));
      for (const m of h.moons) expect(targetOf(h, m.id!, R)!.at).toEqual(m.at);
      // (Every moon and planet of the map is somewhere in its sky.)
      const findable = map.bodies.filter((b) => b.role === 'moon' || b.role === 'planet' || b.role === 'star');
      const lost = findable.filter((b) => !targetOf(h, b.id, R)).map((b) => `${b.role} ${b.id}`);
      expect(lost, `seed ${seed}`).toEqual([]);
      expect(targetOf(h, 'nowhere', R)).toBeNull();
      // (The gate where it stands, on its own world; from another, its world. How far: to the ground under one, not the planet's mean radius.)
      expect(rowAt(h, GATE_ROW, R, [0, R, 0], h.home.id)).toEqual({ at: [0, R, 0], radius: 0 });
      expect(rowAt(h, GATE_ROW, R, null, h.sunId)).toEqual(targetOf(h, h.sunId, R));
      expect(farTo({ at: [0, 0, 0], radius: R }, [0, R - 500, 0], 34)).toBe(34);
      expect(farTo({ at: [0, 0, 5000], radius: 1000 }, [0, 0, 0], 7)).toBe(4000);
    }
  });

  it('says how far, and how long at the speed it is closed on', () => {
    expect(farWords(850)).toBe('850 m');
    expect(farWords(384_400_000)).toBe('384,400 km');
    // (Out between the planets as far as light goes: the owner, 2026-12-15, "Replace the AU unit display for distanc with ls and ly".)
    expect(farWords(2.2e11)).toBe('734 ls');
    expect(soonWords(42)).toBe('42 s');
    expect(soonWords(600)).toBe('10 min');
    expect(soonWords(9000)).toBe('2 h 30 min');
    expect(markWords('VII', 384_400_000, 0)).toEqual(['VII', '384,400 km']);
    expect(markWords('VII', 384_400_000, 1_000_000)).toEqual(['VII', '384,400 km · 6 min']);
  });

  it('is drawn on the glass only, from the pilot\'s eyes, with the HUD, once the jumper is powered and a target set', () => {
    const mark = source('glNavMark.ts');
    expect(mark).toContain('  if (!inside) discard;');
    // (Its picture read as the pilot sees it, not mirrored: its left at the pane's port side, its arrow turned to match.)
    expect(mark).toContain('const [x0, x1, v0, v1] = [x + s / 2, x + s / 2 - (s * SIZE.w) / SIZE.h, v - s / 2, v + s / 2];');
    expect(mark).toContain('c.rotate(Math.PI + show.mark.arrow);');
    // (As big on the screen however wide the view.)
    expect(mark).toContain('const s = 2 * toEye * Math.tan(show.wide / 2) * (SIZE.h / 86);');
    expect(source('CameraTrial.tsx')).toContain('markNow = mark && { mark, words: targetWords, eye, wide: viewHalf * MARK_SHARE };');
    expect(mark).toContain('if (seen <= 0 || !this.shown || !program || !this.texture || !this.vao || gl.isContextLost()) return;');
    const trial = source('glTrial.ts');
    // (Faded with the other holographic displays by their dimmer: test/jumperDimmers.test.ts.)
    expect(trial).toContain('      this.marks?.draw(s, parked, lift, this.hudBright, this.hudSeen);');
    expect(mark).toContain('  o = vec4(c.rgb * u_bright, c.a) * u_seen;');
    const page = source('CameraTrial.tsx');
    expect(page).toContain('const marked = nav.target && parked && ship?.on && shipAt ? rowAt(heavensFor(beat), nav.target, RADIUS, gatePlace(), systemMap().gate.id) : null;');
    expect(page).toMatch(/if \(cockpit && piloted\) \{\n\s+const way = intoShip\(parked, outOf\(frameAt\(wayTo\(ship\.at\[0\], ship\.at\[2\]\)\), to\), true\);/);
    expect(page).toContain(', mark: markNow, nav: ');
  });
});

// Phase 3: the target kept as one goes, on the star system map, on the HUD.
describe("the jumper's target kept as one goes (docs/jumper-plan/13-nav.md phase 3)", () => {
  it('stays as it is over to another world, the page going on: nothing of it touched there', () => {
    const page = source('CameraTrial.tsx');
    expect(page).toContain('const nav = { picked: null as string | null, target: null as string | null, scroll: 0,');
    const over = page.slice(page.indexOf('    const goOver = ('), page.indexOf("performance.mark('world switch');"));
    expect(over).not.toMatch(/\bnav\b|navClose/);
  });

  it('is on its HUD in any view, and marked on the star system map', () => {
    const page = source('CameraTrial.tsx');
    expect(page).toContain('hud: hudNow ? { data: targetWords ? { ...hudNow, target: targetWords } : hudNow, show:');
    expect(page).toContain('          navTarget={navTarget}\n');
    expect(source('MapScreen.tsx')).toContain('            navTarget={navTarget}\n');
    expect(source('maps/Maps.tsx')).toContain('          navTarget={away ? undefined : navTarget}\n');
    const map = source('maps/StarMap.tsx');
    expect(map).toContain('      targetAt();\n');
    expect(map).toContain('const b = id === null ? undefined : l.shown[l.model.layout.byId.get(id) ?? -1];');
    expect(map).toContain('<div ref={targetMark} className="sm-target" hidden title="Your target" />');
    expect(source('camera.css')).toContain('.star-map .sm-surface .sm-target[data-off]::after {');
  });

  it("is set from the star system map's body card too, and marked in its list, kept in step with the cockpit's nav", () => {
    // (The owner: "add a set target button in the starmap bod's info panel as well, synched with the cockpit".)
    const map = source('maps/StarMap.tsx');
    expect(map).toContain('{onTarget && selected !== null && (');
    expect(map).toContain('const to = targetShown === selected ? null : selected;');
    expect(map).toContain('if (id !== targetShownNow.current) setTargetShown((targetShownNow.current = id));');
    expect(map).toContain('{body.id === target && <b className="sm-target-row" title="Your jumper\'s target" />}');
    expect(source('maps/Maps.tsx')).toContain('          onTarget={away ? undefined : onTarget}\n');
    expect(source('MapScreen.tsx')).toContain('            onTarget={onTarget}\n');
    const page = source('CameraTrial.tsx');
    expect(page).toContain('          onTarget={setNavTarget}\n');
    expect(page).toContain('if (navTargetAsk.current) [nav.target, navTargetAsk.current] = [navTargetAsk.current.target, null];\n      navTargetNow.current = nav.target && bodyOfRow(systemMap(), nav.target);');
    expect(source('camera.css')).toContain(".star-map .sm-card .sm-target-set[aria-pressed='true'] {");
    expect(source('camera.css')).toContain(':is(#sm, .star-map) .sm-bodies button:has(.sm-target-row) {\n  grid-template-columns: 10px auto 1fr auto;');
  });
});
