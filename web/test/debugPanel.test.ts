// Play in 3D's debug panel (src/tuner/camera/CameraTrial.tsx, camera.css; the owner, 2026-12-14: "Clamp the debug menu size and refactor the informations
// it shows ... planet name, seed, current location"): in groups, the world first, no wider than 440 px. Read from the code.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const trial = readFileSync(new URL('../src/tuner/camera/CameraTrial.tsx', import.meta.url), 'utf8');
const css = readFileSync(new URL('../src/tuner/camera/camera.css', import.meta.url), 'utf8');

describe('the debug panel', () => {
  it('is clamped: as wide as 440 px at most, a long value wrapping, kept inside the view', () => {
    const rule = /\.camera-trial-figures \{[^}]*\}/.exec(css)![0];
    expect(rule).toContain('max-width: min(440px, calc(100% - 20px));');
    expect(rule).toContain('max-height: calc(100% - 120px);');
    expect(rule).toContain('grid-template-columns: max-content minmax(0, 1fr);');
    expect(css).toMatch(/\.camera-trial-figures dd \{[^}]*overflow-wrap: anywhere;/);
  });

  it('shows its rows in groups, the world first: its name and seed, where one is, the planetary coordinates', () => {
    const at = ['The world', 'The flight', 'Him', 'The camera', 'The card', 'The sound'].map((h) => trial.indexOf(`'${h}'`, trial.indexOf('const rows: (string | [string, string])[] = [')));
    for (const i of at) expect(i).toBeGreaterThan(0);
    expect([...at].sort((a, b) => a - b)).toEqual(at);
    // (Another planet of its system: its own seed, docs/real-sky-plan/10 phase 8.)
    for (const row of ["['Planet', GATED ? `${WORLD_NAME}, seed ${SEED}` : `${WORLD_NAME}, its seed ${SEED}`]", "['Where', where]", "['On the planet',", "['Local time', timeNow]"]) expect(trial).toContain(row);
    // (The planet's time where one is, by its sun from one's own meridian; the gate's hour, the game's clock, and its day beside it.)
    expect(trial).toContain("          return `${hhmm(local)}${GATED ? `, the gate's ${hhmm(skyClock(ENV, SEED, time).hour)}` : ''}, day ${day}`;");
    expect(trial).toContain("free && high > SPACE_FROM\n            ? 'in space'");
    // (Its gate's world's name; another planet of its system so many from its star: docs/real-sky-plan/10 phase 8.)
    expect(trial).toContain('GATE_NAME = LORE_WORLDS.find((w) => LORE_SEEDS[w.name]?.[0] === SYSTEM_SEED)?.name ?? `World ${SYSTEM_SEED}`');
    // (A moon's page: its name as the star system map has it, docs/real-sky-plan/11 phase 5.)
    expect(trial).toContain("const worldName = () => (GATED ? GATE_NAME : MOON ? `${GATE_NAME}'s system, ${moonName(MOON)}` : `${GATE_NAME}'s system, planet ${INDEX! + 1}`);");
    // (Made again for another world placed in the page's stead: docs/ONE_SYSTEM_PLAN.md phase 1.)
    expect(trial).toMatch(/onWorld\(\(\) => \{\n  WORLD_NAME = worldName\(\);/);
    // (The worlds held beside it, how each is drawn and what it has made: docs/ONE_SYSTEM_PLAN.md phase 4.)
    expect(trial).toContain("...worlds.told(near, perRadian).map((h) => [h.name, `${h.stage ?? 'far'}, ${h.made}`] as [string, string]),");
  });

  it('keeps each value short: the terrain in two rows, none of a paragraph', () => {
    const block = trial.slice(trial.indexOf("          'The world',"), trial.indexOf('        figures.current.replaceChildren('));
    expect(block).toContain("['Terrain', `${t.counts.nodes} nodes,");
    expect(block).toContain("['Its making', `${t.counts.made} made,");
    // (The old rows' paragraphs gone.)
    for (const gone of ['for room, ', 'ms (medians of', 'triangles, ${t.counts.patches} patches (']) expect(block).not.toContain(gone);
  });
});
