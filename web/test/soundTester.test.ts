// The sound tester (web/sound.html, src/tuner/sound/): its scenes play what they say they do, its library has every
// sound of the game, and each has a name; its mix by hand moves what it says, and its notes hold all of it.
import { VARIANTS } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { SOUND_KEYS } from '../src/lib/audio.ts';
import { STRIKE_TRIM } from '../src/lib/ambience/ground.ts';
import { SONGS } from '../src/lib/ambience/life.ts';
import { AUDIBLE, bedsOf, hitsBetween, thunderOf, type Hit } from '../src/lib/ambience/score.ts';
import { LIBRARY } from '../src/tuner/sound/library.ts';
import { MATERIALS, type FoleyStrip } from '../src/lib/ambience/foleySounds.ts';
import { notesText } from '../src/tuner/sound/Mixer.tsx';
import { PLAIN_MIX as GAME_MIX, bedFamily, byHand, foleyKey, hitFamily, trimKey, type Mix } from '../src/lib/ambience/mix.ts';
import { mixLines } from '../src/tuner/sound/mix.ts';
import { describeHit, nameOf, recordedName } from '../src/tuner/sound/names.ts';
import { ALL_SCENES } from '../src/tuner/sound/scenes.ts';
import { CANON, DEFAULTS, placeOf } from '../src/tuner/sound/setup.ts';

const NOW = 1_800_000_000_000;
const items = LIBRARY.flatMap((g) => g.items);

describe("the tester's scenes", () => {
  it('are each a place the game has, under a name of its own', () => {
    expect(new Set(ALL_SCENES.map((s) => s.name)).size).toBe(ALL_SCENES.length);
    for (const { name, setup } of ALL_SCENES) expect(VARIANTS[setup.biome] as readonly string[], name).toContain(setup.variant === DEFAULTS.variant ? VARIANTS[setup.biome][0] : setup.variant);
  });

  it.each(ALL_SCENES.map((s) => [s.name, s] as const))('%s: plays what it is there to show', (_, scene) => {
    const { world, env, conditions } = placeOf(scene.setup, () => NOW).at(NOW);
    const beds = bedsOf(world, conditions).filter((b) => b.level * world.air.level >= AUDIBLE).map((b) => b.id);
    // Within ten minutes of it (a wave each few seconds, something large in the deep now and then).
    const hits = hitsBetween(env, world, conditions, NOW, NOW + 600_000);
    const heard = new Set([...beds, ...hits.map((h) => (h.voice === 'strike' ? h.strike.kind : h.voice))]);
    for (const what of scene.hears) expect([...heard], scene.name).toContain(what);
    if (scene.hears.length === 0) expect(heard.size).toBe(0);
  });

  it('starts another weather picked afresh, and keeps its voices as a slider moves', () => {
    const picked = { ...DEFAULTS, mode: 'kind', kind: 'storm' } as const;
    expect(placeOf({ ...picked, kind: 'clear' }).key).not.toBe(placeOf(picked).key);
    const hand = { ...DEFAULTS, mode: 'hand' } as const;
    expect(placeOf({ ...hand, hour: 3, hand: { ...hand.hand, rain: 1 } }).key).toBe(placeOf(hand).key);
  });

  it("has the game's canon worlds by name", () => {
    expect(CANON.length).toBeGreaterThan(100);
    const abydos = CANON.find((w) => w.name === 'Abydos')!;
    expect(placeOf({ ...DEFAULTS, source: 'seed', seed: abydos.seed, mode: 'own', clock: 'own' }, () => NOW).at(NOW).world.kind).toBe('open');
  });
});

describe("the tester's library", () => {
  const { world } = placeOf(ALL_SCENES[0]!.setup, () => NOW).at(NOW);
  const hits = items.flatMap((i): Hit[] => (i.plays === 'once' ? i.make(NOW, world) : []));
  const beds = items.flatMap((i) => (i.plays === 'on' ? [i.bed()] : []));

  it('has every song, every event, every steady voice and every recorded sound', () => {
    for (const kind of Object.keys(SONGS)) expect(items.some((i) => i.id === `song:${kind}`), kind).toBe(true);
    const struck = new Set(hits.map((h) => (h.voice === 'strike' ? h.strike.kind : h.voice)));
    for (const kind of [...Object.keys(STRIKE_TRIM), 'thunder', 'clank', 'door']) expect([...struck], kind).toContain(kind);
    const voices = new Set(beds.map((b) => b.voice));
    for (const voice of ['wind', 'rain', 'drip', 'hail', 'drift', 'ash', 'roomTone', 'hum', 'chorus', 'bees', 'bladders', 'pipes', 'plants', 'texture', 'wash', 'tones', 'sea', 'steam', 'falls', 'breath', 'tempest', 'growl']) expect([...voices], voice).toContain(voice);
    for (const key of SOUND_KEYS) expect(items.some((i) => i.id === key), key).toBe(true);
    expect(SOUND_KEYS.length).toBe(40);
  });

  it('names each once, and everything a planet plays', () => {
    expect(new Set(items.map((i) => i.id)).size).toBe(items.length);
    for (const key of SOUND_KEYS) expect(recordedName(key)).not.toContain('undefined');
    expect(new Set(SOUND_KEYS.map(recordedName)).size).toBe(SOUND_KEYS.length);
    for (const hit of hits) {
      const { name, where } = describeHit(hit, world);
      expect(`${name}, ${where}`).toMatch(/^[A-Z].*(left|right|ahead)$/);
    }
    expect(nameOf('caveCrickets')).toBe('Cave crickets');
    const singer = world.life.singers[0]!;
    const song = hits.find((h) => h.voice === 'song')!;
    const own = { ...song, id: `life:${singer.id}:0:5` } as Hit;
    expect(trimKey(own)).toBe(singer.id);
    expect(nameOf(singer.id, world)).toBe(describeHit(own, world).name);
  });
});

describe("the tester's mix", () => {
  const thunder = (km: number): Hit => ({ id: 'x', at: 0, voice: 'thunder', pan: 0, thunder: thunderOf(46, 1, km, 343) });
  const bed = (voice: 'rain' | 'hail' | 'wind', id: string = voice) => ({ id, voice, level: 1, params: {} });

  it("is the game's own until a fader moves", () => {
    const game = byHand(GAME_MIX);
    expect([game.bed(bed('rain')), game.hit(thunder(8)), game.dip, game.gateDip]).toEqual([0, 0, 1, 1]);
    expect(mixLines(GAME_MIX, nameOf)).toEqual([]);
  });

  it('moves a whole family, one sound over it, and thunder the more the farther it is', () => {
    const mix = byHand({ ...GAME_MIX, families: { rain: -4, thunder: 2 }, far: 6, trims: { hail: 1 } });
    expect(mix.bed(bed('rain'))).toBe(-4);
    expect(mix.bed(bed('hail'))).toBe(-3);
    expect(mix.bed(bed('wind'))).toBe(0);
    expect(mix.hit(thunder(0.3))).toBe(2);
    expect(mix.hit(thunder(10))).toBeCloseTo(8, 6);
    expect(mix.hit(thunder(3))).toBeCloseTo(2 + 6 * Math.log10(3), 6);
  });

  it('has a family for every sound', () => {
    const { world } = placeOf(ALL_SCENES[0]!.setup, () => NOW).at(NOW);
    for (const item of items) {
      if (item.plays === 'on') expect(bedFamily(item.bed().voice), item.id).toBeDefined();
      if (item.plays === 'once') for (const hit of item.make(NOW, world)) expect(hitFamily(hit), item.id).toBeDefined();
    }
  });

  it("moves the character's sounds together, and each ground's, each with a name", () => {
    const strips: FoleyStrip[] = [...MATERIALS.map((on): FoleyStrip => ({ of: 'step', on, act: 'heel' })), { of: 'cloth' }, { of: 'gear' }, { of: 'bubbles' }, { of: 'effort', who: 'man' }, { of: 'breath', who: 'man', way: 'in', hard: true, seconds: 0.45 }];
    for (const strip of strips) expect(nameOf(foleyKey(strip)), foleyKey(strip)).not.toContain(':');
    const mix = byHand({ ...GAME_MIX, families: { character: 3 }, trims: { 'on:gravel': -5 } });
    expect(mix.foley!({ of: 'step', on: 'gravel', act: 'run' })).toBe(-2);
    expect(mix.foley!({ of: 'cloth' })).toBe(3);
    expect(byHand(GAME_MIX).foley!({ of: 'gear' })).toBe(0);
  });

  it('puts every fader moved in the notes, with the place it was heard in', () => {
    const mix: Mix = { families: { rain: -4 }, far: 3, dip: 0, gateDip: 0.5, trims: { crickets: 2, frogs: 0 } };
    const text = notesText('Steady rain', { seed: 46 }, mix, { text: 'The rain was too loud', flags: ['a thunder'] });
    for (const line of ['The rain was too loud', 'Rain, all of it (rain): -4 dB', 'Far thunder (far): +3 dB at 10 km', '(dip): off', '(gateDip): 3 dB', 'Crickets (crickets): +2 dB', '- a thunder', 'Listening to: Steady rain', '{"seed":46}']) expect(text).toContain(line);
    expect(text).not.toContain('Frogs');
  });
});
