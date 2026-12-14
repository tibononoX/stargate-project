// The puddle jumper's HUD on its dashboard (glHudPane.ts, hudPicture.ts; the owner, 2026-12-14: "the hud should be physicalized and "mounted"/"displayed"
// on the dashboard's itself", "In front of the pilot seat, but if you pilot from the copilot, it should have its own as well").
import { describe, expect, it } from 'vitest';
import { BULKHEAD, FLOOR } from '../src/tuner/ships/cabin.ts';
import { SEATS } from '../src/tuner/ships/cockpit.ts';
import { PANE, panes } from '../src/tuner/camera/glHudPane.ts';
import { COMING, HUD_SIZE, drawHud } from '../src/tuner/camera/hudPicture.ts';
import type { Hud } from '../src/tuner/camera/jumperHud.ts';

type V3 = readonly [number, number, number];
const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const norm = (a: V3) => Math.hypot(...a);

describe('the HUD on the dashboard', () => {
  it('stands before each pilot’s seat, its foot on the dash, leaning to face the seated eyes', () => {
    const all = panes();
    const pilots = SEATS.filter((s) => s.d > 1.5);
    expect(all).toHaveLength(2);
    all.forEach(([tl, tr, bl, br], i) => {
      const seat = pilots[i]!;
      // (Its foot's middle where it stands, on its pilot's side.)
      const foot: V3 = [(bl[0] + br[0]) / 2, (bl[1] + br[1]) / 2, (bl[2] + br[2]) / 2];
      expect(foot[0]).toBeCloseTo(Math.sign(seat.x) * PANE.foot.across, 9);
      expect(foot[1]).toBeCloseTo(FLOOR + PANE.foot.up, 9);
      expect(foot[2]).toBeCloseTo(BULKHEAD + PANE.foot.along, 9);
      // (As wide as it is, as tall as its picture's share of that; its right to starboard as its pilot sees it.)
      expect(norm(sub(br, bl))).toBeCloseTo(PANE.wide, 9);
      expect(norm(sub(tl, bl))).toBeCloseTo((PANE.wide * HUD_SIZE.h) / HUD_SIZE.w, 9);
      expect(tr[0]).toBeLessThan(tl[0]);
      // (Its face turned to its pilot's eyes, its top leaning towards the nose.)
      const facing = cross(sub(tr, tl), sub(tl, bl));
      const eye: V3 = [foot[0], FLOOR + PANE.eyes.up, BULKHEAD + seat.d + (PANE.eyes.along - 1.7)];
      const to = sub(eye, foot);
      expect(Math.abs(dot(facing, to)) / (norm(facing) * norm(to))).toBeGreaterThan(0.99);
      expect(tl[2]).toBeGreaterThan(bl[2]);
    });
  });

  it('comes on as the show’s does, then fills in; gone once it has gone off', () => {
    const calls: [string, ...unknown[]][] = [];
    const ctx = new Proxy({} as Record<string, unknown>, {
      get: (_, k) => (k === 'createLinearGradient' ? () => ({ addColorStop() {} }) : (...a: unknown[]) => void calls.push([String(k), ...a])),
      set: () => true,
    }) as unknown as CanvasRenderingContext2D;
    const hud: Hud = { speed: 412.3, altitude: 1873, radio: 302.4, pressure: 812, g: 1.4, throttle: 0.62, mode: 'FLIGHT', reversed: false, roll: 12, pitch: 6, axes: [[0.9, 0.1], [0.1, 0.8], [-0.3, -0.2]], going: [0.2, 0.7], pushed: [-0.3, 0.4] } as unknown as Hud;
    const texts = () => calls.filter(([k]) => k === 'fillText').map(([, s]) => s);
    // (A shimmer across it first: nothing written.)
    drawHud(ctx, hud, [], { since: COMING.shimmer / 2, off: null });
    expect(calls[0]![0]).toBe('clearRect');
    expect(calls.some(([k]) => k === 'fillRect')).toBe(true);
    expect(texts()).toHaveLength(0);
    // (Then on, its numbers all there.)
    calls.length = 0;
    drawHud(ctx, hud, [300, 400], { since: 3, off: null });
    expect(texts()).toContain('412.3 m/s');
    expect(texts()).toContain('FLIGHT MODE');
    expect(texts()).toContain('812 hPa');
    // (Gone off: cleared, nothing more.)
    calls.length = 0;
    drawHud(ctx, hud, [], { since: 9, off: COMING.off + 0.01 });
    expect(calls.map(([k]) => k)).toEqual(['clearRect']);
  });
});
