// Looking round from the puddle jumper's cockpit (src/tuner/camera/lookRound.ts; the owner, 2026-12-14: "Holding alt while panning the mouse in cockpit
// view should let you pan the camera around"; 2026-12-15: let go, it recenters itself; tapped, free view on or off). Its wiring read as text: it needs a page.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { LOOK_AHEAD, LOOK_MOST, LOOK_TAP, homed, lookFree, lookFrom, lookMoved, lookStep, LOOK_ZOOM, zoomBy, zoomStep, type Look } from '../src/tuner/camera/lookRound.ts';

const source = (file: string) => readFileSync(new URL(`../src/tuner/camera/${file}`, import.meta.url), 'utf8');
const beats = (l: Look, down: boolean, seconds: number, dt = 1 / 60) => {
  for (let t = 0; t < seconds - 1e-9; t += dt) l = lookStep(l, down, dt);
  return l;
};

describe('looking round from the cockpit (lookRound.ts)', () => {
  it('turns his head as the mouse goes while its key is held, and eases back ahead by itself once let go (the owner: "the view recenters itself (without needing a tap)")', () => {
    let l = beats(LOOK_AHEAD, true, 0.2);
    expect(lookFree(l)).toBe(true);
    l = lookMoved(l, 120, -40, 0.004);
    l = beats(l, true, 0.5);
    expect(l.yaw).toBeCloseTo(0.48, 9);
    expect(l.pitch).toBeCloseTo(-0.16, 9);
    l = lookStep(l, false, 1 / 60);
    expect(lookFree(l)).toBe(false);
    // (Eased, not snapped.)
    expect(l.yaw).toBeGreaterThan(0.3);
    expect(beats(l, false, 1)).toMatchObject({ yaw: 0, pitch: 0, back: false, on: false });
    // (Held again on the way back: stopped where it got to.)
    const soon = beats(l, false, 0.1);
    expect(beats(soon, true, 0.5).yaw).toBeCloseTo(soon.yaw, 9);
  });

  it('tapped, free view stays on, the mouse turning the view, till it is tapped again (the owner: "Simple tapping Lalt should toggle the "Free view" instead"), or held and let go', () => {
    const tap = (l: Look) => lookStep(beats(l, true, LOOK_TAP * 0.6), false, 1 / 60);
    let l = tap(LOOK_AHEAD);
    expect(lookFree(l)).toBe(true);
    l = beats(lookMoved(l, 200, 50, 0.004), false, 3);
    expect([l.yaw, l.pitch]).toEqual([expect.closeTo(0.8, 9), expect.closeTo(0.2, 9)]);
    const off = tap(l);
    expect(lookFree(off)).toBe(false);
    expect(beats(off, false, 1)).toMatchObject({ yaw: 0, pitch: 0 });
    const held = lookStep(beats(l, true, LOOK_TAP * 2), false, 1 / 60);
    expect(lookFree(held)).toBe(false);
    expect(beats(held, false, 1).yaw).toBe(0);
    // (The mouse moving as it is tapped, a tap all the same.)
    expect(lookFree(lookStep(lookMoved(beats(LOOK_AHEAD, true, 0.1), 60, 0, 0.004), false, 1 / 60))).toBe(true);
    // (Let go by Alt+Tab: no tap.)
    expect(lookFree(lookStep(beats(LOOK_AHEAD, true, 0.1), false, 1 / 60, true))).toBe(false);
  });

  it('zooms in while the right button is held in free view, eased, the mouse turning it as much less (the owner: "holding right click in free view mode zooms in")', () => {
    let z = 0;
    for (let i = 0; i < 6; i++) z = zoomStep(z, true, 1 / 60);
    expect(z).toBeGreaterThan(0.4);
    expect(z).toBeLessThan(0.9);
    for (let i = 0; i < 60; i++) z = zoomStep(z, true, 1 / 60);
    expect(zoomBy(z)).toBe(LOOK_ZOOM.by);
    for (let i = 0; i < 60; i++) z = zoomStep(z, false, 1 / 60);
    expect(zoomBy(z)).toBe(1);
    const page = source('CameraTrial.tsx');
    expect(page).toContain('lookZoom = zoomStep(lookZoom, looking && height.right, dt);');
    expect(page).toContain('const turns = LOOKS / zoomBy(lookZoom);');
    expect(page).toContain('(zoomBy(lookZoom) * Math.min(size.h, size.w * 0.95)) / 2 / Math.tan(');
  });

  it('eases a view home the short way round', () => {
    let at = { yaw: 2 * Math.PI - 0.5, pitch: 1, there: false };
    for (let i = 0; i < 6; i++) at = homed(at, { yaw: 0, pitch: 0.06 }, 1 / 60);
    expect(at.yaw).toBeLessThan(0);
    expect(at.yaw).toBeGreaterThan(-0.5);
    for (let i = 0; i < 90; i++) at = homed(at, { yaw: 0, pitch: 0.06 }, 1 / 60);
    expect(at).toEqual({ yaw: 0, pitch: 0.06, there: true });
  });

  it('turns no farther round, down or up than so far', () => {
    const l = lookMoved(LOOK_AHEAD, 1e5, -1e5, 0.004);
    expect(l.yaw).toBe(LOOK_MOST.yaw);
    expect(l.pitch).toBe(-LOOK_MOST.pitch);
  });

  it('holds his view in a pilot\'s seat, powered or not, eased ahead from where he looked as he sat (the owner: "Getting into the pilot seat should lock your view")', () => {
    // (In the jumper's own frame: its port +x, up, its nose +z.)
    const c = Math.cos(0.4);
    const l = lookFrom([-Math.sin(1.1) * c, -Math.sin(0.4), Math.cos(1.1) * c]);
    expect(l.yaw).toBeCloseTo(1.1, 9);
    expect(l.pitch).toBeCloseTo(0.4, 9);
    expect(beats(l, false, 2)).toMatchObject({ yaw: 0, pitch: 0, back: false });
    const page = source('CameraTrial.tsx');
    expect(page).toContain('const looking = pilots && lookFree(head);');
    expect(page).toContain('(ship.on || !ship.asleep || PILOTS.includes(sitting.place)) && rig.eyes > 0.5');
    expect(page).toContain('if (PILOTS.includes(sitting.place) && lastEye) head = lookFrom(');
  });

  it('is wired so in the cockpit, its key named so on the Controls page', () => {
    const page = source('CameraTrial.tsx');
    expect(page).toContain('head = lookStep(head, pilots && heldOf(binds.buttons.look, flyNow), dt, flyHand.cut());');
    // (The jumper's stick in its middle meanwhile: "the mouse inputs to control the jumper should be recentered, not kept as it is right now".)
    expect(page).toContain('if (!piloting || looking) flyHand.mouse = { x: 0, y: 0 };');
    expect(page).toContain("what: 'to steer again'");
    expect(page).toContain('else head = lookMoved(head, dx, dy, turns);');
    expect(source('binds.ts')).toContain("look: 'Free view, and the nav (held; tapped, on or off)',");
  });
});
