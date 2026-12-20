// A gate's own point of origin: its symbol (origin.ts), its place on the ring and on the DHD (ring.ts), and the dialling turning the ring to it.
import { describe, expect, it } from 'vitest';
import {
  DEGREES_PER_SLOT, EMPTY_WORLD, addressSeed, GLYPHS, LORE_PLANETS, OWN_ORIGIN, RING_SLOTS, TIMINGS, TOO_LIKE, isBentCross, likeGlyphs, originGlyph, originKey, originOf, originPath, restingGate,
  ringAngleOf, ringOf, ringSlotOf, seededAddress, step, type GateEvent, type GateWorld, type PlanetInfo,
} from '../src/index.js';
import { ABYDOS, EARTH, TOLLAN } from './fixtures.js';

const GATES = Array.from({ length: 150 }, (_, i) => seededAddress(i * 7919 + 3));

describe("a gate's own symbol", () => {
  it('is the same each time, none like another', () => {
    expect(originPath('MNOPQR')).toBe(originPath('MNOPQR'));
    expect(new Set(GATES.map((g) => originPath(g.address))).size).toBe(GATES.length);
  }, 30_000);

  it('stays what it was: a gate players know does not change its symbol', () => {
    // (A sum of 150 gates' paths; change it only with the symbols themselves.)
    expect(addressSeed(GATES.map((g) => originPath(g.address)).join())).toBe(2542735493);
  });

  it('is never like one of the 40 glyphs, whichever way round, nor a cross with bent arms', () => {
    for (const { address } of GATES.slice(0, 60)) {
      const like = likeGlyphs(originOf(address));
      expect(like.upright, address).toBeLessThanOrEqual(TOO_LIKE.upright);
      expect(like.any, address).toBeLessThanOrEqual(TOO_LIKE.any);
      expect(isBentCross(originOf(address)), address).toBe(false);
    }
  }, 30_000);

  it('keeps to its square, its holes inside its outlines', () => {
    for (const { address } of GATES)
      for (const { at, hole } of originOf(address)) {
        for (const [x, y] of [...at, ...(hole ?? [])]) expect(Number.isFinite(x + y) && Math.min(x, y) > -12 && Math.max(x, y) < 112, address).toBe(true);
        if (hole) expect(Math.max(...hole.map((p) => p[0])), address).toBeLessThan(Math.max(...at.map((p) => p[0])));
      }
  }, 30_000);

  it('is kept from a world whose point of origin the show tells', () => {
    const world = (name: string) => LORE_PLANETS.find((w) => w.name === name);
    expect(originGlyph(world('Chulak'), 'IBWOkT')).toBe(7);
    expect(originGlyph(world('Abydos'), 'aGOfLd')).toBe(40);
    expect(originGlyph(world('Dakara'), 'PbCHgD')).toBe(OWN_ORIGIN);
    // (Its address would hold it.)
    expect(originGlyph(world('Chulak'), 'IBWOkG')).toBe(OWN_ORIGIN);
    expect(originGlyph(undefined, 'MNOPQR')).toBe(OWN_ORIGIN);
  });
});

describe("where a gate's symbols are", () => {
  it('every ring has its 39 symbols, its point of origin on top, the others in their usual order round', () => {
    const shared = GLYPHS.filter((g) => !g.exclusive).map((g) => g.id);
    for (const gate of [EARTH, ABYDOS, TOLLAN, ...GATES]) {
      const ring = ringOf(gate);
      expect(new Set(ring).size).toBe(RING_SLOTS);
      expect(ring[0]).toBe(gate.poo);
      const others = ring.filter((id) => shared.includes(id));
      const at = others.indexOf(shared[0]!);
      expect([...others.slice(at), ...others.slice(0, at)]).toEqual(shared);
    }
    expect(ringOf(EARTH)).toEqual(Array.from({ length: 39 }, (_, i) => i + 1));
  });

  it('the point of origin is between other symbols from a gate to another, all round the ring and all over the DHD', () => {
    expect(new Set(GATES.map((g) => ringOf(g)[1])).size).toBeGreaterThan(30);
    const keys = GATES.map((g) => originKey(g)!);
    expect(new Set(keys.map((k) => `${k.ring} ${k.before}`)).size).toBeGreaterThan(30);
    expect(keys.every((k) => k.before >= 0 && k.before < 19)).toBe(true);
    expect([originKey(EARTH), originKey(TOLLAN)]).toEqual([null, null]);
  });

  it('the ring turns to each symbol where this gate has it, and rests with its point of origin on top', () => {
    const planet: PlanetInfo = { id: 9, ...GATES[4]!, dialMode: 'earth', hasIris: false };
    const planets = new Map([[9, planet]]);
    expect(restingGate(planet).ring.to).toBe(0);
    const [first] = GLYPHS.filter((g) => !g.exclusive && ringSlotOf(planet, g.id) !== g.ringSlot);
    expect(ringAngleOf(planet, first!.id)).toBeCloseTo(360 - ringSlotOf(planet, first!.id) * DEGREES_PER_SLOT, 9);
    let world: GateWorld = EMPTY_WORLD;
    const at = (now: number, event: GateEvent) => (world = step(world, event, { now, planets }).world);
    at(0, { type: 'queueGlyphs', planetId: 9, glyphs: [first!.id, ...GLYPHS.filter((g) => !g.exclusive && g !== first).slice(0, 5).map((g) => g.id), planet.poo] });
    at(0, { type: 'pressActivate', planetId: 9 });
    at(TIMINGS.autoDialFirst, { type: 'tick' });
    expect(world.gates[9]!.dialed).toEqual([first!.id]);
    expect(world.gates[9]!.ring.to).toBeCloseTo(ringAngleOf(planet, first!.id), 9);
  });
});
