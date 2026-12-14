// Looking round from the puddle jumper's cockpit (src/tuner/camera/lookRound.ts; the owner, 2026-12-14: "Holding alt while panning the mouse in cockpit
// view should let you pan the camera around. Quick press of Alt recenters it"). Its wiring read as text: it needs a page.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { LOOK_AHEAD, LOOK_MOST, LOOK_TAP, lookMoved, lookStep, type Look } from '../src/tuner/camera/lookRound.ts';

const source = (file: string) => readFileSync(new URL(`../src/tuner/camera/${file}`, import.meta.url), 'utf8');
const beats = (l: Look, down: boolean, seconds: number, dt = 1 / 60) => {
  for (let t = 0; t < seconds - 1e-9; t += dt) l = lookStep(l, down, dt);
  return l;
};

describe('looking round from the cockpit (lookRound.ts)', () => {
  it('turns his head as the mouse goes while its key is held, and keeps it turned once let go', () => {
    let l = beats(LOOK_AHEAD, true, 0.2);
    l = lookMoved(l, 120, -40, 0.004);
    l = beats(l, true, 0.5);
    expect(l.yaw).toBeCloseTo(0.48, 9);
    expect(l.pitch).toBeCloseTo(-0.16, 9);
    l = beats(l, false, 2);
    expect(l.yaw).toBeCloseTo(0.48, 9);
    expect(l.pitch).toBeCloseTo(-0.16, 9);
    expect(l.back).toBe(false);
  });

  it('eases back ahead as its key is tapped, the mouse hardly moved; held again meanwhile, it stays where it got to', () => {
    const turned: Look = { ...LOOK_AHEAD, yaw: 1.2, pitch: 0.4 };
    let l = beats(turned, true, LOOK_TAP.held * 0.6);
    l = lookMoved(l, 2, 1, 0.004);
    l = lookStep(l, false, 1 / 60);
    expect(l.back).toBe(true);
    expect(Math.abs(l.yaw)).toBeLessThan(1.2);
    // (Eased, not snapped: still turned a tenth of a second on, ahead in a second.)
    const soon = beats(l, false, 0.1);
    expect(soon.yaw).toBeGreaterThan(0.3);
    expect(beats(l, false, 1)).toMatchObject({ yaw: 0, pitch: 0, back: false });
    // (Held again on the way back: stopped where it got to, and kept there once let go after a look round; tapped again, back ahead.)
    const held = beats(soon, true, 0.1);
    expect(held.back).toBe(false);
    expect(held.yaw).toBeCloseTo(soon.yaw, 9);
    expect(beats(beats(held, true, LOOK_TAP.held), false, 1).yaw).toBeCloseTo(soon.yaw, 9);
    expect(beats(held, false, 1).yaw).toBe(0);
  });

  it('is no tap once held longer, or once the mouse went round meanwhile', () => {
    const turned: Look = { ...LOOK_AHEAD, yaw: 1.2 };
    expect(lookStep(beats(turned, true, LOOK_TAP.held * 1.5), false, 1 / 60).back).toBe(false);
    expect(lookStep(lookMoved(beats(turned, true, 0.1), 30, 0, 0.004), false, 1 / 60).back).toBe(false);
  });

  it('turns no farther round, down or up than so far', () => {
    const l = lookMoved(LOOK_AHEAD, 1e5, -1e5, 0.004);
    expect(l.yaw).toBe(LOOK_MOST.yaw);
    expect(l.pitch).toBe(-LOOK_MOST.pitch);
  });

  it('is wired so in the cockpit, its key named so on the Controls page', () => {
    const page = source('CameraTrial.tsx');
    expect(page).toContain('head = lookStep(head, looking, dt);');
    expect(page).toContain('else head = lookMoved(head, dx, dy, LOOKS);');
    expect(source('binds.ts')).toContain("look: 'Look round, and at the nav (held; tapped, ahead again)',");
  });
});
