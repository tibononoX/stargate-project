// Play in 3D's star system map moved by the right button, turned by the left (src/tuner/camera/maps/slide.ts; the owner, 2026-12-14: "in the star map
// and galaxy map, holding right click should allow you to pan the view, while holding left click lets you rotate"). Its wiring read as text.
import { readFileSync } from 'node:fs';
import type { Vec3 } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { project, viewOf } from '../src/lib/starMap.ts';
import { slid, slides } from '../src/tuner/camera/maps/slide.ts';

const read = (file: string) => readFileSync(new URL(`../src/${file}`, import.meta.url), 'utf8');

describe('the star system map moved and turned (maps/slide.ts)', () => {
  it('moves with the right or the middle button held, or Shift; turns with the left; a finger turns it', () => {
    const mouse = { pointerType: 'mouse', shiftKey: false };
    expect(slides({ ...mouse, buttons: 2 })).toBe(true);
    expect(slides({ ...mouse, buttons: 4 })).toBe(true);
    expect(slides({ ...mouse, buttons: 1 })).toBe(false);
    expect(slides({ ...mouse, buttons: 1, shiftKey: true })).toBe(true);
    expect(slides({ pointerType: 'touch', buttons: 1, shiftKey: false })).toBe(false);
  });

  it('keeps what was under the pointer under it, wherever the map is turned and however near', () => {
    const [width, height] = [1000, 600];
    const focus: Vec3 = [3, -2, 1];
    for (const cam of [
      { yaw: 0.7, pitch: 0.4, distance: 50 },
      { yaw: -2.1, pitch: 1.2, distance: 0.3 },
      { yaw: 3, pitch: -0.9, distance: 4000 },
    ]) {
      const offset: Vec3 = [0.5, 0.2, -0.1];
      const at = (o: readonly number[]) => viewOf({ target: [focus[0] + o[0]!, focus[1] + o[1]!, focus[2] + o[2]!], ...cam }, width, height);
      // (A point where the map looked: in the middle of the view; dragged by 40 px right and 25 up, as far.)
      const p: Vec3 = [focus[0] + offset[0], focus[1] + offset[1], focus[2] + offset[2]];
      const before = project(at(offset), p);
      const after = project(at(slid(offset, cam, 40, -25, width, height)), p);
      expect(after.x - before.x).toBeCloseTo(40, 6);
      expect(after.y - before.y).toBeCloseTo(-25, 6);
      expect(after.depth).toBeCloseTo(before.depth, 6);
    }
  });

  it('is wired so: the star map slides on its drag and picks by the left button alone, no menu on a right click; the galaxy map already slides so', () => {
    const map = read('tuner/camera/maps/StarMap.tsx');
    expect(map).toContain('if (touches.length === 1 && slides(e)) {');
    expect(map).toContain('cam.offset = slid(cam.offset, cam, dx, dy, l.width, l.height);');
    expect(map).toContain("e.type === 'pointercancel' || e.button !== 0) return;");
    expect(map).toContain('onContextMenu={(e) => e.preventDefault()}');
    // (Play in 3D's galaxy map is the game's own, features/GalaxyMap.tsx: the right or middle button, or Shift, already move it, the left turns it.)
    const galaxy = read('features/GalaxyMap.tsx');
    expect(galaxy).toContain('} else if (e.buttons & 6 || e.shiftKey) slide(was, p);');
    expect(galaxy).toContain('onContextMenu={(e) => e.preventDefault()}');
    expect(read('tuner/camera/maps/Maps.tsx')).toContain("import { Destination, GalaxyMap, type GalaxyMemory } from '../../../features/GalaxyMap.tsx';");
  });
});
