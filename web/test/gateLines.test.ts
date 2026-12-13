import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { gateSources } from '../src/lib/gate3d/glGate3d.ts';

const HOOKS = { eye: '', vs: '', round: '', fs: '', light: '', line: '' };

describe('the gate’s engraved lines', () => {
  it('are as they were where nothing else is asked of them: the game’s gate, the viewers', () => {
    const [, [vs, fs]] = gateSources();
    expect(vs).not.toContain('lined(');
    expect(fs).not.toContain('v_air');
  });

  it('can be given each end’s place in the world, and their pixels more to read', () => {
    const [, [vs, fs]] = gateSources({ ...HOOKS, lineVs: 'void lined(vec3 world) {}', lineFs: 'uniform float u_more;' });
    expect(vs).toContain('void lined(vec3 world) {}');
    expect(vs).toMatch(/lined\(u_place \* vec4\(/);
    expect(fs).toContain('uniform float u_more;');
  });

  it('are, in Play in 3D, in the land’s shadows and its air as the stone under them is: never lit on stone gone dark at night, as a trip ends', () => {
    const world = readFileSync(new URL('../src/tuner/camera/gateWorld.ts', import.meta.url), 'utf8');
    const hooks = world.slice(world.indexOf('const [FACES, CUTS] = gateSources('), world.indexOf('const DHD = '));
    const line = hooks.slice(hooks.indexOf('  line: `'));
    expect(hooks).toContain('lineVs: `${FACING}');
    expect(line).toContain('openAt(v_world');
    expect(line).toContain('v_shine.w');
    expect(line).toContain('v_air.a');
  });
});
