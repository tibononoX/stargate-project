// The characters' sounds (lib/ambience/foley.ts: what plays; foleySounds.ts: how it is made): every ground its own, changed by
// wet and cold, through the place as every other sound.
import { readFileSync } from 'node:fs';
import { ATMOSPHERE_PRESETS, deriveEnvironment, type Environment } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { SURFACES, type CharacterCue } from '../src/lib/character/cues.ts';
import { GROUND_DB, WALK_LEVEL, foleyOf, stripKey, stripsFor, underfoot, whereOf } from '../src/lib/ambience/foley.ts';
import { ACTS, FOLEY_LOUD, FOLEY_RATE, MATERIALS, loudest, renderStrip, stripOf, type FoleyStrip, type Material } from '../src/lib/ambience/foleySounds.ts';
import { windLevel } from '../src/lib/ambience/score.ts';
import { soundWorld } from '../src/lib/ambience/world.ts';
import { GROUNDS, ONCE, PACES, onceOf, stepOf, type Once, type Pace } from '../src/tuner/sound/walks.ts';

const env = (over: Partial<Environment> = {}): Environment => ({ ...deriveEnvironment(7), biome: 'plains', variant: 'grass', atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere, ...over }) as Environment;
const PLAIN = soundWorld(env(), 7);
const ROOM = soundWorld(env(), 7, true);
const SEA = soundWorld(env({ biome: 'undersea', variant: 'coral' } as Partial<Environment>), 7);
const airOf = (pressure: number) => soundWorld(env({ atmosphere: { ...ATMOSPHERE_PRESETS.earth.atmosphere, pressure } }), 7);
const MOMENT = { celsius: 15, breath: 1 };
const cue = (over: Partial<CharacterCue> = {}): CharacterCue => ({ kind: 'step', who: '', figure: 'man', x: 0, y: 0, z: 6, behind: false, surface: 'soil', wet: 0, force: 0.3, side: 0, part: 'heel', vx: 0, vz: 0, n: 5, ...over });
const loudOf = (c: CharacterCue, world = PLAIN, me: { x: number; y: number; z: number } | null = null) => Math.hypot(...foleyOf(c, world, MOMENT, me).map((p) => p.level));

/** How much of a sound is round \`f\` (an octave), dB against all of it. */
function octave(x: Float32Array, f: number): number {
  const w = (2 * Math.PI * f) / FOLEY_RATE;
  const a = Math.sin(w) / (2 * Math.SQRT2);
  let [x1, x2, y1, y2, e, all] = [0, 0, 0, 0, 0, 0];
  for (const v of x) {
    const y = (a * v - a * x2 + 2 * Math.cos(w) * y1 - (1 - a) * y2) / (1 + a);
    [x2, x1, y2, y1] = [x1, v, y1, y];
    e += y * y;
    all += v * v;
  }
  return 10 * Math.log10(e / all);
}

describe('what is under the boots', () => {
  it('is something for every surface, dry or wet, warm or cold: two things at most', () => {
    for (const surface of SURFACES) {
      for (const wet of [0, 0.3, 0.6, 1]) {
        for (const celsius of [-40, -8, -1, 3, 30]) {
          const parts = underfoot(surface, wet, celsius);
          expect(parts.length, surface).toBeGreaterThan(0);
          expect(parts.length, surface).toBeLessThanOrEqual(2);
          for (const [on] of parts) expect(MATERIALS).toContain(on);
        }
      }
    }
  });

  it('is the ground itself when dry; wet, it softens or is under a film of water', () => {
    for (const surface of SURFACES) if (surface !== 'snow') expect(underfoot(surface, 0, 15)).toEqual([[surface, 1]]);
    const wet = (surface: (typeof SURFACES)[number]) => underfoot(surface, 1, 15).map(([on]) => on);
    expect(wet('sand')).toEqual(['dampSand']);
    expect(wet('leaves')).toEqual(['wetLeaves']);
    expect(wet('soil')).toContain('mud');
    expect(wet('grating')).toEqual(['grating', 'film']);
  });

  it('is snow that creaks in a hard frost, packs near freezing, is slush in a thaw', () => {
    const snow = (celsius: number, wet = 0) => underfoot('snow', wet, celsius)[0]![0];
    expect([snow(-25), snow(-2), snow(4), snow(-2, 1)]).toEqual(['coldSnow', 'snow', 'slush', 'slush']);
    // Colder, squeakier.
    const creak = (celsius: number) => underfoot('snow', 0, celsius).find(([on]) => on === 'coldSnow')?.[1] ?? 0;
    expect(creak(-4)).toBe(0);
    expect(creak(-12)).toBeGreaterThan(creak(-8));
  });
});

describe('docs/GROUNDS.md', () => {
  it('has every ground, as loud as it is', () => {
    const rows = readFileSync(new URL('../../docs/GROUNDS.md', import.meta.url), 'utf8').split(/\r?\n/).map((line) => line.split('|').map((cell) => cell.trim()));
    for (const on of MATERIALS) {
      const row = rows.find((cells) => cells.length === 6 && cells[1] === '`' + on + '`');
      expect(row, `${on}: add it to docs/GROUNDS.md`).toBeDefined();
      expect(Number.parseFloat(row![4]!), on).toBe(GROUND_DB[on]);
    }
  });
});

describe("a cue's sounds", () => {
  it('are louder between walls than in the open', () => {
    expect(loudOf(cue(), ROOM)).toBeGreaterThan(1.8 * loudOf(cue()));
  });

  it('are a walk under a light wind, louder the harder he comes down', () => {
    // (The wind's voice is at -14 dB when at level 1, as a strip is.)
    expect(WALK_LEVEL).toBeLessThan(windLevel(3));
    const [sneak, walk, run, sprint] = [0.08, 0.3, 0.6, 0.85].map((force) => loudOf(cue({ force })));
    expect(sneak).toBeLessThan(0.4 * walk!);
    expect(run).toBeGreaterThan(1.5 * walk!);
    expect(sprint).toBeGreaterThan(run!);
    expect(sprint).toBeLessThan(4 * walk!);
    for (const db of Object.values(GROUND_DB)) expect(Math.abs(db)).toBeLessThanOrEqual(8);
  });

  it('are, in a 3D world, as loud and as bright as where they are made: the world places them (spatial/scene.ts)', () => {
    // Off to the side, far down the 2D game's view: there fainter, to one side, duller, more of its echo; placed, none of that.
    const far = cue({ x: 6, z: -20 });
    const [flat] = [foleyOf(far, PLAIN, MOMENT, null)[0]!];
    const [placed] = [foleyOf(far, PLAIN, MOMENT, null, true)[0]!];
    expect(placed.level).toBeGreaterThan(flat.level);
    expect(placed.pan).toBe(0);
    expect(placed.echo).toBe(0);
    expect(placed.cutoff).toBeGreaterThanOrEqual(flat.cutoff);
    expect(whereOf(far, null, PLAIN, true)).toMatchObject({ pan: 0, gain: 1, echo: 0 });
  });

  it("are the same on every page for the same number, another take for another's", () => {
    expect(foleyOf(cue(), PLAIN, MOMENT, null)).toEqual(foleyOf(cue(), PLAIN, MOMENT, null));
    const takes = new Set(Array.from({ length: 60 }, (_, n) => foleyOf(cue({ n: n * 7919 }), PLAIN, MOMENT, null)[0]!.take));
    expect(takes.size).toBe(stripOf({ of: 'step', on: 'soil', act: 'heel' }).takes);
  });

  it('tell a heel from a ball, a walk from a run, and end a skid when it ends', () => {
    const act = (over: Partial<CharacterCue>) => (foleyOf(cue(over), PLAIN, MOMENT, null)[0]!.strip as Extract<FoleyStrip, { of: 'step' }>).act;
    expect([act({}), act({ part: 'ball' }), act({ part: 'ball', force: 0.6 }), act({ kind: 'grab' }), act({ kind: 'bump' }), act({ kind: 'land' })]).toEqual(['heel', 'ball', 'run', 'palm', 'knock', 'land']);
    const skid = foleyOf(cue({ kind: 'skid', seconds: 0.4 }), PLAIN, MOMENT, null)[0]!;
    expect(skid.seconds).toBeLessThan(0.6);
  });

  it('breathe as who they are, through the nose at rest, the mouth out of breath', () => {
    const breath = (over: Partial<CharacterCue>) => foleyOf(cue({ kind: 'exhale', seconds: 0.5, ...over }), PLAIN, MOMENT, null)[0]!;
    expect(breath({ force: 0.1 }).strip).toMatchObject({ of: 'breath', who: 'man', way: 'out', hard: false });
    expect(breath({ force: 0.8, figure: 'woman' }).strip).toMatchObject({ who: 'woman', hard: true, seconds: 0.45 });
    expect(breath({ force: 0.1 }).level).toBeLessThan(0.2 * breath({ force: 0.8 }).level);
    // At rest far under a step.
    expect(breath({ force: 0.1 }).level).toBeLessThan(0.15 * loudOf(cue()));
  });

  it('reach the others by how far they are, the small ones only close by, from their side of the view', () => {
    const me = { x: 0, y: 0, z: 6 };
    const at = (x: number, over: Partial<CharacterCue> = {}) => loudOf(cue({ who: 'b', x, ...over }), PLAIN, me);
    expect(at(1)).toBeLessThan(loudOf(cue()));
    expect(at(8)).toBeLessThan(0.4 * at(1));
    expect(at(2, { kind: 'cloth' })).toBeGreaterThan(0);
    expect(at(6, { kind: 'cloth' })).toBe(0);
    expect(whereOf(cue({ who: 'b', x: -5 }), me, PLAIN).pan).toBeLessThan(-0.3);
    expect(Math.abs(whereOf(cue({ x: 5 }), me, PLAIN).pan)).toBeLessThan(whereOf(cue({ who: 'b', x: 5 }), me, PLAIN).pan);
  });

  it('depend on what carries them: thin air takes the highs on the way, none leaves only his own, through his body', () => {
    const body = (world: typeof PLAIN) => foleyOf(cue(), world, MOMENT, null)[0]!.body;
    expect(body(PLAIN)).toBe(0);
    expect(body(airOf(0.01))).toBeGreaterThan(0);
    expect(body(airOf(0))).toBeGreaterThan(body(airOf(0.01)));
    const other = cue({ who: 'b', x: 5 });
    const me = { x: 0, y: 0, z: 6 };
    expect(foleyOf(other, airOf(0), MOMENT, me)).toEqual([]);
    expect(foleyOf(other, airOf(0.01), MOMENT, me)[0]!.cutoff).toBeLessThan(0.6 * foleyOf(other, PLAIN, MOMENT, me)[0]!.cutoff);
    // The gas in his throat sets its pitch.
    const deep = foleyOf(cue({ kind: 'exhale' }), PLAIN, { celsius: 15, breath: 0.8 }, null)[0]!;
    expect(deep.pace).toBeCloseTo(0.8 * foleyOf(cue({ kind: 'exhale' }), PLAIN, MOMENT, null)[0]!.pace, 6);
  });

  it('swish as a leg leaving the ground swings through tall grass: none where none grows, louder the harder he goes', () => {
    const brushes = (over: Partial<CharacterCue>) => foleyOf(cue({ kind: 'push', part: 'ball', surface: 'grass', ...over }), PLAIN, MOMENT, null).filter((p) => p.strip.of === 'brush');
    expect(brushes({})).toHaveLength(0);
    expect(brushes({ brush: 0.01 })).toHaveLength(0);
    const [walk] = brushes({ brush: 0.6, force: 0.3 });
    const [run] = brushes({ brush: 0.6, force: 0.6 });
    expect(walk!.level).toBeGreaterThan(0);
    expect(run!.level).toBeGreaterThan(walk!.level);
    expect(run!.pace).toBeGreaterThan(walk!.pace);
    // Knee-high grass is louder than grass to the ankles; a foot coming down never swishes.
    expect(brushes({ brush: 1 })[0]!.level).toBeGreaterThan(brushes({ brush: 0.3 })[0]!.level);
    expect(foleyOf(cue({ kind: 'step', surface: 'grass', brush: 1 }), PLAIN, MOMENT, null).some((p) => p.strip.of === 'brush')).toBe(false);
  });

  it("click as his flashlight is switched on or off: well under a step, from his chest, heard by another only close by, dull through his body without air", () => {
    const click = foleyOf(cue({ kind: 'switch' }), PLAIN, MOMENT, null);
    expect(click.map((p) => p.strip)).toEqual([{ of: 'switch' }]);
    expect(click[0]!.level).toBeLessThan(0.5 * loudOf(cue()));
    expect(foleyOf(cue({ kind: 'switch', who: 'b', x: 1, z: 6 }), PLAIN, MOMENT, { x: 0, y: 0, z: 6 })).toHaveLength(1);
    expect(foleyOf(cue({ kind: 'switch', who: 'b', x: 6, z: 6 }), PLAIN, MOMENT, { x: 0, y: 0, z: 6 })).toHaveLength(0);
    expect(foleyOf(cue({ kind: 'switch' }), airOf(0), MOMENT, null)[0]!.body).toBeGreaterThan(0);
    // A hard little click: most of it high, nothing much low.
    const [left] = renderStrip({ of: 'switch' });
    expect(octave(left, 3200)).toBeGreaterThan(octave(left, 250) + 8);
  });

  it('are bubbles for a breath under the sea, from no side of it', () => {
    expect(foleyOf(cue({ kind: 'inhale' }), SEA, MOMENT, null)).toEqual([]);
    expect(foleyOf(cue({ kind: 'exhale' }), SEA, MOMENT, null)[0]!.strip).toEqual({ of: 'bubbles' });
    expect(Math.abs(whereOf(cue({ who: 'b', x: 5 }), null, SEA).pan)).toBeLessThan(0.3 * whereOf(cue({ who: 'b', x: 5 }), null, PLAIN).pan);
  });

  it('are there for everything the tester has him do, on every ground, in every place', () => {
    expect([...GROUNDS].sort()).toEqual([...SURFACES].sort());
    const who = { who: '', figure: 'woman', x: 0, z: 6, wet: 0.4 } as const;
    for (const world of [PLAIN, ROOM, airOf(0)]) {
      for (const on of GROUNDS) {
        const cues = [...(Object.keys(PACES) as Pace[]).flatMap((pace) => stepOf(on, pace, 0, who, () => 0.4)), ...(Object.keys(ONCE) as Once[]).flatMap((what) => onceOf(on, what, who, () => 0.4))];
        for (const { cue: each } of cues) {
          const pieces = foleyOf(each, world, MOMENT, null);
          expect(pieces.length, `${each.kind} on ${on}`).toBeGreaterThan(0);
          expect(pieces.length, `${each.kind} on ${on}`).toBeLessThanOrEqual(4);
          for (const p of pieces) expect([p.level, p.pace, p.pan, p.cutoff, p.echo, p.seconds].every(Number.isFinite) && p.level > 0 && p.seconds > 0.1).toBe(true);
        }
      }
    }
  });
});

describe('the sounds themselves', () => {
  const heel = Object.fromEntries(MATERIALS.map((on) => [on, renderStrip({ of: 'step', on, act: 'heel' })])) as Record<Material, [Float32Array, Float32Array]>;

  it('are sound, as loud as each other to the ear, every take its own, with no click at its ends', () => {
    const strips: FoleyStrip[] = [
      ...MATERIALS.map((on): FoleyStrip => ({ of: 'step', on, act: 'land' })),
      ...ACTS.map((act): FoleyStrip => ({ of: 'step', on: 'grating', act })),
      { of: 'cloth' }, { of: 'gear' }, { of: 'bubbles' }, { of: 'brush' }, { of: 'switch' }, { of: 'effort', who: 'man' }, { of: 'effort', who: 'woman' }, { of: 'breath', who: 'man', way: 'in', hard: true, seconds: 0.45 }, { of: 'breath', who: 'woman', way: 'out', hard: false, seconds: 1.1 },
    ];
    for (const strip of strips) {
      const name = stripKey(strip);
      const [left, right] = renderStrip(strip);
      const { takes, seconds } = stripOf(strip);
      const n = Math.round(seconds * FOLEY_RATE);
      expect(left.length, name).toBe(takes * n);
      expect(left.every(Number.isFinite) && right.every(Number.isFinite), name).toBe(true);
      const each = Array.from({ length: takes }, (_, k) => loudest(left.subarray(k * n, (k + 1) * n), right.subarray(k * n, (k + 1) * n), FOLEY_RATE));
      expect(each.reduce((a, b) => a + b, 0) / takes / FOLEY_LOUD, name).toBeCloseTo(1, 0);
      expect(Math.min(...each), name).toBeGreaterThan(0.25 * FOLEY_LOUD);
      expect(left.subarray(0, n), name).not.toEqual(left.subarray(n, 2 * n));
      for (let k = 0; k < takes; k++) expect(Math.abs(left[k * n]!) + Math.abs(left[(k + 1) * n - 1]!), name).toBeLessThan(0.01);
    }
  }, 30_000);

  it('are each their ground: sand hisses, moss is dull, hard floors are short, the ramp and the gate ring on', () => {
    const high = (on: Material) => octave(heel[on][0], 6000);
    expect(high('sand')).toBeGreaterThan(high('dampSand') + 5);
    expect(high('sand')).toBeGreaterThan(high('snow') + 3);
    expect(high('leaves')).toBeGreaterThan(high('wetLeaves') + 5);
    expect(high('moss')).toBeLessThan(high('grass') - 10);
    expect(high('film')).toBeGreaterThan(high('slab') + 10);
    // The creak of snow in a frost, round a kilohertz.
    expect(octave(heel.coldSnow[0], 1000)).toBeGreaterThan(octave(heel.snow[0], 1000) + 1);
    /** What is left of a step's sound past 120 ms (dB). */
    const tail = (on: Material) => {
      const { takes, seconds } = stripOf({ of: 'step', on, act: 'heel' });
      const n = Math.round(seconds * FOLEY_RATE);
      let [late, all] = [0, 0];
      for (let k = 0; k < takes; k++) for (let i = 0; i < n; i++) {
        const e = heel[on][0][k * n + i]! ** 2;
        all += e;
        if (i > 0.12 * FOLEY_RATE) late += e;
      }
      return 10 * Math.log10(late / all + 1e-12);
    };
    for (const hard of ['slab', 'concrete', 'rock'] as const) for (const rings of ['grating', 'gate'] as const) expect(tail(rings), `${rings}, ${hard}`).toBeGreaterThan(tail(hard) + 10);
  });

  it('has the few a ground needs made ready', () => {
    expect(stripsFor('snow', 0, -12).length).toBe(10);
    expect(new Set(stripsFor('gravel', 1, 10).map(stripKey)).size).toBe(10);
  });
});
