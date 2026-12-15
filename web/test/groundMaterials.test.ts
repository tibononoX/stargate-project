// The ground's materials near (docs/land-up-close-plan/16, phase 4): more of them, the higher of two showing where they meet, wet ground, colour varying
// over a few sizes (glTrial.ts GROUND_LAY; groundPaint.ts BLEND, WET, VARY, PATCHES).
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { COVERS, GRASSY, PLANT_COVERS } from '../src/tuner/camera/cover.ts';
import { footMaterial, SANDY, UNGROWN } from '../src/tuner/camera/foot.ts';
import { BLEND, DEPTHS, MATERIALS, PAINT_FS, PATCHES, SHOWN, VARY, WET } from '../src/tuner/camera/groundPaint.ts';

const trial = readFileSync(new URL('../src/tuner/camera/glTrial.ts', import.meta.url), 'utf8');

describe("the ground's materials", () => {
  it('has humus, gravel and a crust besides the first eight, mud last, in the order the land shader names them by', () => {
    // (GROUND_LAY's colours, shades and wetness name them by their places in this order.)
    expect(MATERIALS).toEqual(['grass', 'earth', 'litter', 'rock', 'scree', 'snow', 'sand', 'humus', 'gravel', 'crust', 'mud']);
    for (const m of ['humus', 'gravel', 'crust'] as const) {
      expect(PAINT_FS).toContain(`if (u_material == \${MATERIALS.indexOf('${m}')}) {`.replace(/\$\{MATERIALS\.indexOf\('\w+'\)\}/, String(MATERIALS.indexOf(m))));
      expect(DEPTHS[m]).toBeGreaterThan(0);
      expect(SHOWN[m].tone.length).toBe(3);
    }
  });

  it('lays them by its covers, each in patches some metres wide, mud on wet flat ground', () => {
    expect(trial).toContain("float gHum = clamp(cw${COVERS.indexOf('jungle')}_");
    expect(trial).toContain("float gGrav = clamp(0.5 * cw${COVERS.indexOf('steppe')}_");
    expect(trial).toContain("float gCrust = clamp(cw${COVERS.indexOf('desert')}_");
    expect(trial).toContain("${PATCHES.size.map((size, i) => `    ${['gHum', 'gGrav', 'gCrust'][i]} *= mix(${PATCHES.mean[i]!.toFixed(3)}, smoothstep(${PATCHES.edges[i]![0].toFixed(2)}, ${PATCHES.edges[i]![1].toFixed(2)}, same(v_at.xz / ${size.toFixed(1)}, ${91 + i}))");
    expect(trial).toContain('float gMud = ${WET.mud.toFixed(2)} * gRainy * (1.0 - gSteep) * (gEarth + gHum);');
    for (const s of PATCHES.size) expect(s).toBeGreaterThan(3);
  });

  it('lays no grass where its cover grows none, and rippled sand on dunes and beaches as on a desert (the owner, 2026-12-15: "do it for living worlds too")', () => {
    expect([...SANDY]).toEqual(['desert', 'sand sea', 'beach']);
    for (const c of COVERS) {
      // (Rock and ice aside: GROUND_LAY has their shares apart, so that a meadow by a cliff keeps all its grass.)
      expect(UNGROWN.includes(c), c).toBe(!PLANT_COVERS.includes(c) && c !== 'ice' && c !== 'bare rock');
      if (UNGROWN.includes(c)) expect(GRASSY[c], c).toBe(0);
      // (A rock's foot and the ground it lies in: both sand, or neither.)
      expect(footMaterial(c) === 'sand', c).toBe(SANDY.includes(c));
    }
    expect(trial).toContain("clamp((${SANDY.map((c) => `cw${COVERS.indexOf(c)}_`).join(' + ')}) / soil_, 0.0, 1.0)");
    expect(trial).toContain("(1.0 - clamp((${UNGROWN.map((c) => `cw${COVERS.indexOf(c)}_`).join(' + ')}) / max(1.0 - cw0_ - cw1_, 0.001), 0.0, 1.0))");
    // (What it divides by: the shares but ice's and bare rock's.)
    expect([COVERS.indexOf('ice'), COVERS.indexOf('bare rock')]).toEqual([0, 1]);
  });

  it('shows the higher of two where they meet, by their heights and shares, its own detail kept', () => {
    expect(trial).toContain('float top = max(ha, hb) - ${BLEND.toFixed(2)};');
    expect(trial).toContain('c *= mix(colB, colA, gBy) / max(mix(colB, colA, gLin), vec3(0.02));');
    expect(BLEND).toBeGreaterThan(0);
    expect(BLEND).toBeLessThan(0.5);
  });

  it('darkens wet ground, its hollows first, by its rain and its material, a soft glint on the wettest; none on snow', () => {
    expect(trial).toContain('float gRainy = smoothstep(${WET.rain[0].toFixed(2)}, ${WET.rain[1].toFixed(2)}, own_.y) * (1.0 - gSnow);');
    expect(trial).toContain('gA == 5 ? 0.0');
    expect(trial).toContain('c *= mix(vec3(1.0), vec3(${WET.dark.join(\', \')}), gWet);');
    expect(trial).toContain('lit += ${WET.glint.toFixed(2)} * gWet * gWet * pow(max(dot(reflect(way, gN), u_sunTo), 0.0), ${WET.sharp.toFixed(1)}) * (1.0 - gShadow);');
    expect(WET.rain[0]).toBeLessThan(WET.rain[1]);
    for (const k of WET.dark) expect(k).toBeGreaterThan(0.6);
  });

  it('varies its colour over a few sizes, its mean its own, faded where its textures fade', () => {
    expect(VARY.sizes[0]).toBeLessThan(VARY.sizes[1]);
    expect(VARY.sizes[1]).toBeLessThan(VARY.sizes[2]);
    // (Its warmth's two ends about the same mean.)
    VARY.cool.forEach((c, i) => expect((c + VARY.warm[i]!) / 2).toBeCloseTo(1, 6));
    expect(trial).toContain('c *= 1.0 + gKeep * ${VARY.tone.toFixed(2)} * (0.4 * (gV1 - 0.5) + 0.6 * (gV2 - 0.5));');
  });
});
