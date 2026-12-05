// The rare gates (the owner's requests of 2026-12-05): under the sea, in a cavern, in an ice cave; very rare, an ice
// cave only where the ground is frozen where the gate stands (environment.ts gateTemperature).
import { describe, expect, it } from 'vitest';
import { CAVERN_ODDS, UNDERSEA_ODDS, VARIANTS, gateTemperature, seededPlanet, survival, variantOf, type Environment } from '../src/index.js';

const SEEDS = 20000;
const worlds = Array.from({ length: SEEDS }, (_, i) => ({ seed: i + 1, env: seededPlanet(i + 1) }));
const of = (biome: Environment['biome']) => worlds.filter((w) => w.env.biome === biome);

describe('how rare they are', () => {
  it('puts about one gate in 250 under the sea or underground', () => {
    const rare = of('undersea').length + of('cavern').length + of('icecave').length;
    expect(rare / SEEDS).toBeGreaterThan((UNDERSEA_ODDS + CAVERN_ODDS) * 0.6);
    expect(rare / SEEDS).toBeLessThan((UNDERSEA_ODDS + CAVERN_ODDS) * 1.4);
    expect(of('undersea').length).toBeGreaterThan(10);
    expect(of('cavern').length).toBeGreaterThan(10);
    expect(of('icecave').length).toBeGreaterThan(3);
  });
});

describe('ice caves', () => {
  it('are caves where the gate stands on frozen ground; the other caves are not', () => {
    for (const { env } of of('icecave')) expect(gateTemperature(env)).toBeLessThan(-3);
    const thawed = of('cavern').filter(({ env }) => gateTemperature(env) >= -3).length;
    expect(thawed).toBeGreaterThan(of('cavern').length / 2);
  });

  it('are lit by their own kinds of light', () => {
    for (const { seed, env } of [...of('icecave'), ...of('cavern'), ...of('undersea')]) expect(VARIANTS[env.biome] as readonly string[]).toContain(variantOf(env, seed));
    expect(of('icecave').map(({ env }) => env.variant)).toContain('blue');
  });
});

describe('the warmth where the gate stands', () => {
  const env = seededPlanet(7);
  const at = (latitude: number, locked?: number): Environment => ({ ...env, day: { ...env.day, latitude, ...(locked === undefined ? {} : { locked }) } });

  it('is warmer at the equator than at the poles, less so under thick air', () => {
    expect(gateTemperature(at(0))).toBeGreaterThan(gateTemperature(at(70)) + 20);
    const thick: Environment = { ...at(0), atmosphere: { ...env.atmosphere, pressure: 60 } };
    const thickPole: Environment = { ...at(70), atmosphere: { ...env.atmosphere, pressure: 60 } };
    expect(gateTemperature(thick) - gateTemperature(thickPole)).toBeLessThan(5);
  });

  it('on a locked world, is hottest under its sun and coldest in its night', () => {
    expect(gateTemperature(at(0, 0))).toBeGreaterThan(gateTemperature(at(0, 80)));
    expect(gateTemperature(at(0, 80))).toBeGreaterThan(gateTemperature(at(0, 170)));
  });
});

describe('a gate under the sea', () => {
  it('needs a suit: no air where it stands', () => {
    for (const { env } of of('undersea').slice(0, 5)) expect(survival(env, 1)).toContain('underwater');
  });
});
