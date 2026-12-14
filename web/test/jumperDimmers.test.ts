// The jumper's dimmers (ships/controls.ts DIMMERS; the owner, 2026-12-14: "add three knobs on the bottom left and top left of the dashboard, they need to be
// scrollable with the mouse to dim the cockpit lights and control HUD brightness manually"): where they are, what they let through, the wheel turning
// them, and what reads them.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { DIMMED, DIMMER_NAMES, cabinFor, dimmerShare, dimmerTurned, hudSeen } from '../src/tuner/camera/jumperHere.ts';
import { DIMMERS } from '../src/tuner/ships/controls.ts';
import { DASH, dimmersAt } from '../src/tuner/ships/dash.ts';
import { BULKHEAD, FLOOR } from '../src/tuner/ships/cabin.ts';
import { MAT } from '../src/tuner/ships/mesh.ts';
import { WORLD_FS, dialTurn } from '../src/tuner/ships/glShip.ts';

const read = (path: string) => readFileSync(new URL(path, import.meta.url), 'utf8');

describe('the jumper’s dimmers', () => {
  it('are three, by the brown marks at the outer end of the port seat’s desk: one under the top mark, two between and under the lower two', () => {
    expect(DIMMERS.at).toHaveLength(3);
    const controls = read('../src/tuner/ships/controls.ts');
    expect(controls).toContain('for (const [x, y] of [[0.69, 0.052], [0.69, 0.085], [0.69, 0.255]] as const) d.patch(bar(x, y, 0.04, 0.01), 0, [0.42, 0.3, 0.26]);');
    const [lamps, panels, hud] = DIMMERS.at;
    for (const [x] of DIMMERS.at) expect(x).toBeGreaterThan(0.69);
    expect(lamps[1]).toBeGreaterThan(0.062);
    expect(lamps[1]).toBeLessThan(0.085);
    expect(panels[1]).toBeLessThan(0.052);
    expect(hud[1]).toBeLessThan(0.255);
    expect(hud[1]).toBeGreaterThan(0.2);
    expect(controls).toContain('for (const [x, y] of DIMMERS.at) d.dimmer(x, y, DIMMERS.r, DIMMERS.high);');
  });

  it('stand on the port desk in the cockpit, their tops facing up off it', () => {
    const spots = dimmersAt(FLOOR, BULKHEAD);
    expect(spots).toHaveLength(3);
    for (const { at, out, across } of spots) {
      // (Port, +x; fore of the bulkhead, aft of the dashboard's edge.)
      expect(at[0]).toBeGreaterThan(0.9);
      expect(at[2] - BULKHEAD).toBeGreaterThan(2.23);
      expect(at[2] - BULKHEAD).toBeLessThan(DASH.aft);
      expect(out[1]).toBeGreaterThan(0.8);
      expect(Math.hypot(...across)).toBeCloseTo(1, 9);
      expect(across[0]).toBeCloseTo(1, 9);
    }
  });

  it('let their light through as an eye sees it, the lamps down to dark, the desks never wholly; the holographic displays fade till they are gone, never darker', () => {
    expect(dimmerShare(undefined, 0.3)).toBe(1);
    expect(dimmerShare(1, DIMMED.panels)).toBe(1);
    expect(dimmerShare(0, DIMMED.lamps)).toBe(0);
    expect(dimmerShare(0, DIMMED.panels)).toBe(DIMMED.panels);
    expect(dimmerShare(0.5, 0)).toBeCloseTo(0.25, 12);
    expect(DIMMED.panels).toBeGreaterThan(0);
    expect(DIMMER_NAMES).toEqual(['Cockpit lamps', 'Desk lights', 'Holo displays']);
    expect([hudSeen(undefined), hudSeen(1), hudSeen(0.4), hudSeen(0)]).toEqual([1, 1, 0.4, 0]);
  });

  it('turn a tenth a notch of the wheel, up brighter, between none and all', () => {
    expect(dimmerTurned(1, 1)).toBe(0.9);
    expect(dimmerTurned(0.5, -2)).toBe(0.7);
    expect(dimmerTurned(0.05, 3)).toBe(0);
    expect(dimmerTurned(0.95, -3)).toBe(1);
    let set = 1;
    for (let k = 0; k < 7; k++) set = dimmerTurned(set, 1);
    expect(set).toBe(0.3);
    // (Up clockwise, as a dimmer's ("The knobs turns the wrong way"): its turn, anticlockwise, the less the higher it is set.)
    expect(dialTurn(1)).toBe(DIMMERS.up);
    expect(dialTurn(0)).toBeCloseTo(DIMMERS.up + DIMMERS.sweep, 12);
    expect(dialTurn(0.7)).toBeLessThan(dialTurn(0.3));
    expect(DIMMERS.sweep).toBeLessThan(2 * Math.PI);
  });

  it('dim the lamps the eye is metered by, so the night outside reads brighter', () => {
    const parked = { at: [0, 0, 0] as const, yaw: 0 } as unknown as Parameters<typeof cabinFor>[0];
    const eye = { x: 0.5, y: FLOOR + 1.1, z: BULKHEAD + 1.9 };
    const full = cabinFor(parked, { cockpit: 1, aft: 1 }, eye);
    const dimmed = cabinFor(parked, { cockpit: dimmerShare(0.3, DIMMED.lamps), aft: 1 }, eye);
    expect(dimmed.lux).toBeLessThan(full.lux * 0.2);
  });

  it('are read where the jumper is drawn and seated with the mouse out', () => {
    const trial = read('../src/tuner/camera/glTrial.ts');
    expect(trial).toContain('power: { cockpit: view.jumper.look.power.cockpit * cockpit * dimmerShare(view.jumper.look.dials?.[0], DIMMED.lamps)');
    expect(trial).toContain('* panels * dimmerShare(view.jumper.look.dials?.[1], DIMMED.panels)');
    expect(trial).toContain('this.hudSeen = hudSeen(view.jumper?.look.dials?.[2]);');
    expect(trial).toContain('this.huds?.draw(s, parked, lift, this.hudBright, this.hudSeen);');
    expect(trial).toContain('this.navs?.draw(s, parked, lift, this.hudBright, this.hudSeen);');
    expect(trial).toContain('this.hudBright, this.hudSeen);');
    expect(trial).toContain('if (v.jumper?.nav && this.hudSeen > 0) this.navSeen ??=');
    expect(read('../src/tuner/camera/glHudPane.ts')).toContain('  o = vec4(lit, c.a * 0.9) * u_seen;');
    expect(read('../src/tuner/camera/glNavPane.ts')).toContain('  o = vec4((c.rgb + glow * 0.07) * u_bright, c.a * 0.9) * u_seen;');
    expect(trial).toContain('this.shipSeen ??= { view: viewOfShip(s, parked), lift };');
    const page = read('../src/tuner/camera/CameraTrial.tsx');
    // (Looked at, as its nav is: the look-round key held, the middle of the view on it; the wheel its alone then.)
    expect(page).toContain('dimmerOver = navOn && looking && middle && cv && r ? r.dimmerAt(middle.x, middle.y, cv.clientWidth, cv.clientHeight) : null;');
    expect(page).toContain('const gazed = navOn && looking && middle && dimmerOver === null ? navUnder(middle) : null;');
    expect(page).toContain(': wheelTaken ? { ...asks, wheel: 0 } : asks;');
    expect(page).toContain('if (dimmerOver !== null && asks.wheel) dials[dimmerOver!] = dimmerTurned(dials[dimmerOver!]!, asks.wheel);');
    expect(page).toContain('dials: [...dials] as const, drive:');
    // (The wheel counted with the mouse out, for what is under it alone: the nav's list scrolled so too.)
    expect(read('../src/tuner/camera/hand.ts')).toMatch(/ {4}if \(this\.locked\) return;\r?\n {4}this\.turns \+= Math\.sign\(e\.deltaY\);/);
    expect(page).toContain('const ask = dhd.points ? { ...asks, way: 0, turn: 0, drag: { x: 0, y: 0 }, faster: 0, wheel: 0 } : asks;');
    // (Their pointers drawn turned: a material of their own, lit as the desk's lit faces.)
    expect(WORLD_FS).toContain(`if (mat == ${MAT.dial}) {`);
    expect(WORLD_FS).toContain('uniform vec3 u_dials;');
    // (Said in the interaction key's "?".)
    expect(page).toContain('the wheel turning the one looked at, clockwise up (top: its holographic displays, the HUD and the nav, fading till they are gone;');
  });
});
