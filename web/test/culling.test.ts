// What the player cannot see is not drawn, in Play in 3D (the owner's rule, 2026-12-13, CLAUDE.md): each thing drawn in the view is left out when it is out of the
// view or behind hills and thick woods (skyline.ts; its own tests: skyline.test.ts), and the trees' cut-out leaves are lit once a pixel. Read from the code.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const read = (name: string) => readFileSync(new URL(`../src/tuner/camera/${name}`, import.meta.url), 'utf8');

describe('Play in 3D draws nothing the player cannot see', () => {
  const trial = read('glTrial.ts');

  it('its near trees: out of the view left out, their depth first, then lit once a pixel', () => {
    const forest = read('forest.ts');
    expect(trial).toMatch(/this\.forest\.draw\([^\n]*seen: \(x, y, z, r\) => isSeen\(planes/);
    expect(forest).toMatch(/if \(seen && !seen\(/);
    expect(forest).toMatch(/gl\.colorMask\(false, false, false, false\);\s+gl\.uniform1i\(made\.u\.u_early!, 1\);\s+this\.drawMeshes\(lists/);
    expect(forest).toMatch(/gl\.depthMask\(false\);\s+gl\.uniform1i\(made\.u\.u_early!, 0\);\s+this\.drawMeshes\(lists, made, 'see', true\);/);
    expect(forest).toMatch(/if \(u_early\) \{/);
  });

  it('its far trees, behind hills and thick woods left out', () => {
    expect(read('glWoods.ts')).toMatch(/!skyline\.hides\(/);
  });

  it('its rocks and plants, near and far, and its far grass: out of the view or behind thick woods left out', () => {
    expect(trial).toMatch(/this\.things\.view\(eye, \(x, y, z, r\) => isSeen\(planes, x, y, z, r\), hidden\)/);
    expect(trial).toMatch(/this\.turf\.prepare\(eye, planes, detail\.grass, hidden\)/);
    // (The woods' skyline is not asked of a beat they have not looked: what they hid last is not hidden now.)
    expect(trial).toMatch(/this\.woods\.look\([^\n]*\n\s+else this\.woods\.blind\(\);/);
    const things = read('glThings.ts');
    expect(things).toMatch(/const shows: Shows = \(x, y, z, r\) => isSeen\(x, y, z, r\) && !hidden\(x, y, z, r\);/);
    expect(things.match(/this\.models\(this\.sets\.(big|small), within, beyond, (false, null|true, each), shows\)/g)).toHaveLength(4);
    expect(things).toMatch(/lattice\.seen\(eye, shows,/);
    expect(read('turf.ts')).toMatch(/this\.far\.prepare\([^\n]*, hidden\);/);
    expect(read('grassCards.ts').match(/c\.seen = shows\(c\.round\);/g)).toHaveLength(2);
  });

  it("the sun's light through the leaves, and its share seen, only while it is in the view or near it", () => {
    expect(trial).toMatch(/const sunAt = [^\n]*sunOnWindow\(seeSun, this\.sunWay, h\) : null;\n    if \(sunAt\) this\.shafts\.draw\(/);
    expect(read('sunSeen.ts')).toMatch(/!inWindow\(see, sun\)\) return;/);
  });

  it("the system's other planets: one fainter than the faintest star left out before the frame, a way far from them and their air a test each, its ground and its air read while its disc shows", () => {
    expect(read('world.ts')).toContain('if (lum(light.map((c, i) => c * star[i]!)) < FAINTEST) return [];');
    const sky = read('glSky360.ts');
    expect(sky).toContain('    if (along_ <= 0.0 || off_ > r_ * u_planetLight[i].a + 4.0 * px) continue;');
    // (Its air and its ground read where its disc is drawn, not while it is a point; its ground on its disc alone; its limb's air where it reaches.)
    expect(sky).toContain('    if (shown_ > 0.0) {');
    expect(sky).toContain('      if (disc_ > 0.0) {');
    expect(sky).toContain('if (a0_.w > 0.0 && q_ > 1.0 - 2.0 * px / r_) limb_');
    expect(sky.indexOf('+ 4.0 * px) continue;')).toBeLessThan(sky.indexOf('texelFetch(u_planetAirs'));
    expect(sky.indexOf('      if (disc_ > 0.0) {')).toBeLessThan(sky.indexOf('textureLod(u_planetGrounds'));
  });

  it('the jumper’s HUD on its dashboard: only where the jumper itself is drawn, in the view, and only while it is on', () => {
    expect(trial).toMatch(/if \(this\.shipNow && isIn\(this\.shipNow\)\) \{\n\s+this\.drawShip\(see, v\);\n[^\n]*\n\s+if \(v\.jumper\) this\.hudPasses\.push\(/);
    expect(read('glHudPane.ts')).toContain('if (!this.shown || !program || !this.texture || gl.isContextLost()) return;');
  });

  it('the aurora, only while the eye can see it, and only along the ways that pass by its ovals', () => {
    const aurora = read('glAurora.ts');
    // (None drawn while it is too faint for the eye as it is open: by day, under a bright moon's sky; none on a world without one.)
    expect(aurora).toMatch(/if \(!aurora \|\| !view \|\| !p \|\| !this\.works \|\| seen < 3e-4\) return;/);
    // (A way that misses its layer, or passes by its ovals, is left at once; steps far from every ribbon cost nothing more.)
    expect(aurora).toContain('  if (to <= from) discard;');
    expect(aurora).toContain('      if (abs(rho - r0 - sweep) > 560.0) continue;');
    expect(trial).toContain('    this.auroraNow(seenFrom, way, w, h);');
  });

  it('the small moons as rocks (docs/real-sky-plan/11 phase 3): out of the view left out, behind a nearer body the sky\'s disc in their stead, their finest mesh only big in view', () => {
    expect(trial).toContain('for (const r of this.rocksIn) if (isIn({ x: r.at[0], y: r.at[1], z: r.at[2], r: r.reach })) this.drawRock(see, r, v);');
    expect(trial.match(/if \(this\.rocksIn\.includes\(r\) \|\| !isSeen\(planes, r\.at\[0\], r\.at\[1\], r\.at\[2\], r\.reach\)\) continue;/g)).toHaveLength(1);
    expect(trial.match(/if \(!isSeen\(planes, r\.at\[0\], r\.at\[1\], r\.at\[2\], r\.reach\)\) continue;/g)).toHaveLength(1);
    expect(read('../camera/CameraTrial.tsx')).toContain('if (rockCovered(eye, { at: b.at, reach }, others)) return [];');
    expect(read('glRock.ts')).toContain('const mesh = this.mesh(r, px >= ROCK_FINE_PX ? 6 : 5);');
  });
});
