// The puddle jumper parked in Play in 3D (src/tuner/camera/jumperHere.ts, glShip.ts's in-world part; docs/jumper-plan/09-flight.md, phase 1): where it
// stands, its foot on the highest ground under it, square to the chart; one starts behind its ramp, looking at it; its own frame to the chart and back; the
// world's day as the ship takes it (a clear day its own, as in the viewer); drawn in the scene only where the chart is the gate's, culled by its sphere, its
// shadow in the land's maps.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { CABIN, DOWN, FLOWN_TIME, dimFlown, flownOn, lampsSoon, blockOf, lowOf, LAMPS_AFTER, LAMPS_ALL, LAMPS_AT, LAMPS_DARK, LAMPS_OUT, LAMPS_DIM, LAMPS_TIME, cabinFor, lampsDim, lampsKept, panelsDim, type LampsKept, PARKED_LOOK, PARKING, STANDS, lampsAsked, lampsLook, lampsOn, lampsShown, parkedOn, startBy, type Lamps } from '../src/tuner/camera/jumperHere.ts';
import { HUNG, SEATS } from '../src/tuner/ships/cockpit.ts';
import { LAMP_SOUNDS } from '../src/tuner/camera/jumperLampSounds.ts';
import { DASH } from '../src/tuner/ships/dash.ts';
import { tubesOf } from '../src/tuner/ships/room.ts';
import { BULKHEAD, FLOOR } from '../src/tuner/ships/cabin.ts';
import { APRON, KAWOOSH, KAWOOSH_MARGIN, SHIP_MARGIN, SHIP_ROOM, SHIP_SPOT, clearBy, clearOfGate, onShip } from '../src/tuner/camera/land.ts';
import { RAMP, rampDown } from '../src/tuner/ships/ramp.ts';
import { COCKPIT_GLOWS, SIDE_WARM, WORLD_FS, WORLD_VS, intoShip, outOfShip, parkedMatrix } from '../src/tuner/ships/glShip.ts';
import { SHIP_GRASS } from '../src/tuner/camera/turf.ts';
import { JUMPER } from '../src/tuner/ships/shape.ts';

type V3 = readonly [number, number, number];
const near = (a: V3, b: V3, by = 1e-9) => a.every((v, i) => Math.abs(v - b[i]!) < by);

describe('the jumper parked in Play in 3D', () => {
  it('stands by every gate, beside it on its flat ground, its nose along -z, its foot on the highest ground under its hull', () => {
    expect(PARKING).toBe(SHIP_SPOT);
    expect(SHIP_SPOT).toEqual({ x: 11, z: 2, yaw: Math.PI });
    expect(parkedOn(() => 2.5).at).toEqual([11, 2.5, 2]);
    // (On ground rising towards +x and +z: its highest corner, half its width and half its length from its middle.)
    const p = parkedOn((x, z) => 0.01 * x + 0.02 * z);
    expect(p.at[1]).toBeCloseTo(0.01 * (11 + JUMPER.wide / 2) + 0.02 * (2 + JUMPER.long / 2), 9);
    expect(STANDS).toBeCloseTo(JUMPER.hang + 0.03, 9);
  });

  it('has one start behind its ramp, down its middle, looking at it', () => {
    const p = parkedOn(() => 0);
    const s = startBy(p);
    expect(s.x).toBeCloseTo(11, 9);
    // (Its rear towards +z: half its length, the ramp's length and 3 m more.)
    expect(s.z).toBeCloseTo(2 + JUMPER.long / 2 + RAMP.long + 3, 9);
    expect(s.facing).toBe(p.yaw);
  });

  it('is shown parked with its lamps out, its ramp shut (lowered to the ground when asked) and its door open, nothing out', () => {
    expect(DOWN).toBe(rampDown(STANDS));
    expect(PARKED_LOOK).toEqual({ lift: STANDS, power: { cockpit: 0, aft: 0 }, drive: 0, turn: 0, pods: 0, door: 1, head: 0, weapons: 0 });
  });

  it('turns its own frame onto the chart and back, its nose where its yaw points', () => {
    for (const yaw of [0, Math.PI, 0.7, -2.1]) {
      const parked = { at: [3, 1.5, -7] as V3, yaw };
      const m = parkedMatrix(parked);
      const p: V3 = [0.4, 1.2, -2.6];
      const o = outOfShip(parked, p);
      const viaMatrix: V3 = [0, 1, 2].map((r) => m[r]! * p[0] + m[4 + r]! * p[1] + m[8 + r]! * p[2] + m[12 + r]!) as unknown as V3;
      expect(near(o, viaMatrix)).toBe(true);
      expect(near(intoShip(parked, o), p)).toBe(true);
      // (A way: turned, not moved.)
      expect(near(intoShip(parked, [Math.sin(yaw), 0, Math.cos(yaw)], true), [0, 0, 1])).toBe(true);
    }
    expect(near(outOfShip({ at: [16, 0, 16], yaw: Math.PI }, [0, 0, 1]), [16, 0, 15])).toBe(true);
  });

  it('takes the world’s light as the land does: what its colours reflect, the star’s, the sky’s and the ground’s, its own lamps in lux, the eye’s curve', () => {
    // (docs/real-sky-plan/05; the owner, 2026-12-14: "light the jumper properly and efficiently". No 2D wash, no 0.44 sun share, no blue by hand.)
    expect(WORLD_FS).toContain('#define WORLD');
    for (const u of ['uniform vec3 u_direct;', 'uniform vec3 u_ambient;', 'uniform vec3 u_groundLight;', 'uniform vec2 u_adapted;', 'vec3 asSeen(vec3 x)', 'vec3 reflects(vec3 c)'])
      expect(WORLD_FS, u).toContain(u);
    expect(WORLD_FS).toContain('vec3 open_(vec3 n) { return u_ambient * (0.5 + 0.5 * n.y) + u_groundLight * (0.5 - 0.5 * n.y); }');
    expect(WORLD_FS).toContain('vec3 lit = reflects(col) * (open_(n) + u_direct * max(nl, 0.0) * v_shine.w + lamps_(n));');
    expect(WORLD_FS).toContain('vec3 lit = reflects(col) * (open_(n) * min(day, 1.0) + u_direct * sun + LUX(lamp) + lamps_(n));');
    const trial = readFileSync(new URL('../src/tuner/camera/glTrial.ts', import.meta.url), 'utf8');
    // (The sky's light on it as much as there is air over it: docs/jumper-plan/12 phase 1.)
    // (Out of its air, space's light on it rather than the land's: glTrial.ts spaceLit, docs/jumper-plan/12 phase 2.)
    expect(trial).toContain('const light = v.jumper?.lit ?? v.light;');
    expect(trial).toContain('{ ...light, ambient: light.ambient.map((c) => c * skyShare) as unknown as [number, number, number], adapt: this.sky.adapt, cd: this.eyeOpen > 0 ? this.eyeOpen / SUN_CD : 0 }');
    expect(trial).not.toContain('shipDay');
  });

  it('takes the place’s lamps and the air before it as the land does, out of its own frame into the chart’s (docs/real-sky-plan/09)', () => {
    // (The owner, 2026-12-14: "The jumper isn't lit by the flashlight", then "Can't we have a common renderer for everything in the world?": lamps.ts,
    // the flashlight's and the gate's light in the blocks every program of the scene reads; glsl.ts round_, the air.)
    expect(WORLD_FS).toContain('uniform Torch_');
    expect(WORLD_FS).toContain('uniform Gate_');
    // (The gate's light from where it truly is, far out too: farOrigin.ts.)
    expect(WORLD_FS).toContain('vec3 lamps_(vec3 n) { return lampsOn(v_chart + u_away, v_chart - u_eyeAt, mat3(u_park) * n, 0.0); }');
    expect(WORLD_FS).toContain('vec3 seen_(vec3 x, float shows) { return dithered(asSeen(x * v_shine.rgb + v_air.rgb * shows)); }');
    expect(WORLD_VS).toContain('  v_chart = (u_park * vec4(q, 1.0)).xyz;\n  round_(v_chart);');
    // (Its own frame to the chart's as outOfShip turns it: the matrix the chart's view is made with.)
    for (const yaw of [0, 0.7, Math.PI, -2.1]) {
      const parked = { at: [3, 1, -2] as const, yaw };
      const m = parkedMatrix(parked);
      const p: V3 = [0.4, 2, -1.3];
      const viaMatrix = [0, 1, 2].map((r) => m[r]! * p[0] + m[4 + r]! * p[1] + m[8 + r]! * p[2] + m[12 + r]!) as unknown as V3;
      expect(near(viaMatrix, outOfShip(parked, p), 1e-12)).toBe(true);
    }
    const ship = readFileSync(new URL('../src/tuner/ships/glShip.ts', import.meta.url), 'utf8');
    expect(ship).toContain('gl.uniformMatrix4fv(u.u_park!, false, parkedMatrix(parked));');
    // (Its eye in its own frame named apart: the scene gives its programs u_eye as the eye's opening.)
    expect(WORLD_FS).not.toMatch(/\bu_eye\b/);
    // (Every face of it in the lamps: the glass's tint, the lamps', the beacon's, the nozzles' and the headlight's too; all through the air, nothing
    // past it; the sun where the land leaves it.)
    expect(WORLD_FS.split('lamps_(n)').length - 1).toBe(7);
    expect(WORLD_FS).not.toMatch(/[^_]asSeen\(CD|o = vec4\(asSeen/);
    expect(WORLD_FS).toContain('u_direct * max(nl, 0.0) * v_shine.w');
    // (Its program given the scene's uniforms with every other's each beat.)
    const trial = readFileSync(new URL('../src/tuner/camera/glTrial.ts', import.meta.url), 'utf8');
    expect(trial).toContain('...(this.ship?.lit ? [this.ship.lit] : [])], v, bare);');
  });

  it('meters the eye inside by its cabin: all of it within, none outside, its lamps’ light and its openings’ share of the day', () => {
    const parked = { at: [0, 0, 0] as const, yaw: 0 };
    const eye = (z: number, x = 0) => ({ x, y: STANDS + FLOOR + 1.6, z });
    const on = { cockpit: 1, aft: 0.5 };
    expect(cabinFor(parked, on, eye(-1))).toEqual({ share: 1, lux: CABIN.lux * 0.5, day: CABIN.day.aft });
    expect(cabinFor(parked, on, eye(2))).toEqual({ share: 1, lux: CABIN.lux, day: CABIN.day.cockpit });
    // (Flown at night, its lamps overhead out, its panels and strips its light alone: the eye kept for their glow. Parked, or by day, as before.)
    expect(cabinFor(parked, { ...on, cockpit: 0 }, eye(2), 0.001).lux).toBeCloseTo(CABIN.glow * 0.001, 9);
    expect(cabinFor(parked, { ...on, cockpit: 0.3 }, eye(2), 0.3).lux).toBeCloseTo(CABIN.lux * 0.3, 9);
    // (Parked at night, its lamps low: the eye by its walls they light, not by the lamps' own glow: "as soon as I step it everything becomes overly dark".)
    expect(cabinFor(parked, { cockpit: 0.001, aft: 0.001 }, eye(2), 0.001).lux).toBeCloseTo(CABIN.lux * 0.001, 9);
    expect(cabinFor(parked, { cockpit: 0.001, aft: 0.001 }, eye(-1), 0.001).lux).toBeCloseTo(CABIN.lux * 0.001, 9);
    expect(cabinFor(parked, on, eye(-7)).share).toBe(0);
    expect(cabinFor(parked, on, eye(0, 2.5)).share).toBe(0);
    const sky = readFileSync(new URL('../src/tuner/camera/glSky360.ts', import.meta.url), 'utf8');
    expect(sky).toContain('want = Math.exp(Math.log(want) + (Math.log(inside) - Math.log(want)) * this.room.share);');
  });

  it('looks in the viewer as it did (its day 1, its sun whole), lamps and glows not dimmed by the day', () => {
    const shader = readFileSync(new URL('../src/tuner/ships/glShip.ts', import.meta.url), 'utf8');
    expect(shader).toContain('gl.uniform3f(u.u_day!, 1, 1, 1);');
    expect(shader).toContain('gl.uniform1f(u.u_strong!, 1);');
    expect(shader).toContain('vec3 lit = mix(col * around, col * vec3(1.27, 1.2, 0.98), d) * u_day;');
    const within = shader.slice(shader.indexOf('vec3 within('), shader.indexOf('\n}', shader.indexOf('vec3 within(')));
    expect(within).toContain('lit += col * (vec3(1.0, 0.9, 0.74) * (0.68 * lamps(n, 1.0 - outside) + beams(n))');
    expect(within.slice(within.indexOf('lit += col * (vec3(1.0, 0.9, 0.74)'))).not.toContain('u_day');
  });

  it('is drawn in the scene only where the chart is the gate’s, near the ground, culled by its sphere, casting into the land’s shadows', () => {
    const trial = readFileSync(new URL('../src/tuner/camera/glTrial.ts', import.meta.url), 'utf8');
    // (High up, where nothing near is drawn, still drawn near the eye: flown out of the air, docs/jumper-plan/12 phase 1.)
    expect(trial).toContain('if (!v.jumper || v.plain) return;');
    expect(trial).toContain('if (bare && far > SHIP_BARE) return;');
    // (Its HUD on its dashboard drawn once all the rest is, in each range it was drawn in: glHudPane.ts.)
    expect(trial).toContain('if (v.jumper) this.hudPasses.push({ see, range, parked: v.jumper.parked, lift: v.jumper.look.lift });');
    expect(trial).toContain('this.huds?.draw(s, parked, lift, this.hudBright, this.hudSeen);');
    expect(trial).toContain('if (this.shipNow && isIn(this.shipNow)) {\n      this.drawShip(see, v);');
    // (Far out, the planet a disc, its HUD and nav still with it: the owner, "the UI disappeared completely".)
    expect(trial).toContain('this.drawShip(shipSee, v);\n        gl.depthRange(0, 1);');
    expect(trial).toContain('if (v.jumper) this.hudPasses.push({ see: shipSee, range: [0, 0.5], parked: v.jumper.parked, lift: v.jumper.look.lift });');
    expect(trial).toContain('if (this.shipNow && casts(this.shipNow, at, to, deep)) this.ship!.cast(seenFrom(see, v.origin ?? null));');
    expect(trial.match(/casting\(s[12]\.see, /g)?.length).toBe(2);
    expect(trial).toContain('this.ship?.dispose();');
    // (Its own canvas's context is never lost from in there: it has none.)
    const ship = readFileSync(new URL('../src/tuner/ships/glShip.ts', import.meta.url), 'utf8');
    expect(ship).toContain('if (this.surface) releaseSurface(this.surface);');
  });
});

describe('the jumper parked by every gate, kept clear', () => {
  // (The owner, 2026-12-14: "Put a jumper down near all gates for testing purposes. Make an exclusion zone for trees etc, so it doesn't spawn inside one".)
  const S = SHIP_SPOT;
  it('covers what it stands on with its ramp down: its width, from its nose to its ramp’s end', () => {
    expect(SHIP_ROOM.half).toBeGreaterThanOrEqual(JUMPER.wide / 2);
    expect(SHIP_ROOM.nose).toBeGreaterThanOrEqual(JUMPER.long / 2);
    expect(SHIP_ROOM.ramp).toBeGreaterThanOrEqual(JUMPER.long / 2 + RAMP.long);
    expect(SHIP_ROOM.ramp).toBeLessThan(JUMPER.long / 2 + RAMP.long + 0.02);
  });

  it('stands within the gate’s flat ground, clear of its ring, its DHD and where the kawoosh comes out', () => {
    const [x0, x1] = [S.x - SHIP_ROOM.half - SHIP_MARGIN.side, S.x + SHIP_ROOM.half + SHIP_MARGIN.side];
    const [z0, z1] = [S.z - SHIP_ROOM.nose - SHIP_MARGIN.side, S.z + SHIP_ROOM.ramp + SHIP_MARGIN.ramp];
    for (const [x, z] of [[x0, z0], [x1, z0], [x1, z1], [x0, z1]] as const) expect(Math.hypot(x, z)).toBeLessThan(APRON[0]);
    expect(x0).toBeGreaterThan(KAWOOSH.wide + KAWOOSH_MARGIN + 1);
    expect(Math.hypot(x0 + 4.1, z0 - 4.6)).toBeGreaterThan(5);
    expect(Math.hypot(x0, Math.max(0, z0))).toBeGreaterThan(3.6 + 2);
  });

  it('keeps rocks and what else lies about off it, and trees, their crowns too; not beyond its margin', () => {
    for (const [x, z] of [[S.x, S.z], [S.x - SHIP_ROOM.half, S.z - SHIP_ROOM.nose], [S.x + SHIP_ROOM.half, S.z + SHIP_ROOM.ramp], [S.x, S.z + SHIP_ROOM.ramp + 1.5]] as const) {
      expect(onShip(x, z, 0), `${x}, ${z}`).toBe(true);
      expect(clearBy(x, z, 0.3), `${x}, ${z}`).toBe(false);
      expect(clearOfGate(x, z, 2), `${x}, ${z}`).toBe(false);
    }
    // (A tree whose crown reaches 6 m, its foot 3.5 m off its side: half its crown over its margin, kept off.)
    expect(clearOfGate(S.x + SHIP_ROOM.half + 3.5, S.z, 6)).toBe(false);
    expect(clearOfGate(S.x + SHIP_ROOM.half + 6, S.z, 6)).toBe(true);
    expect(clearBy(S.x + SHIP_ROOM.half + SHIP_MARGIN.side + 0.5, S.z, 0.3)).toBe(true);
    expect(clearBy(S.x, S.z - SHIP_ROOM.nose - SHIP_MARGIN.side - 0.5, 0.3)).toBe(true);
  });

  it('has its grass bent under it as under one’s feet, never into its cabin, and under its lowered ramp at its tip alone (turf.ts); in Play in 3D, by every gate', () => {
    // (The owner, 2026-12-14: "remove the dirt patch completely under the jumper, just leave normal grass ... bend it properly (like player's feet does)",
    // then "Make the grass bend under the lowered ramp, on its tip only".)
    expect(SHIP_GRASS.under).toBeLessThan(FLOOR + STANDS - 0.2);
    expect(SHIP_GRASS.back).toBeCloseTo(RAMP.hinge[1], 2);
    expect(SHIP_GRASS.ramp.tip).toBeLessThan(0.05);
    expect(SHIP_GRASS.ramp.hinge).toBeLessThan(FLOOR + STANDS - 0.1);
    const turf = readFileSync(new URL('../src/tuner/camera/turf.ts', import.meta.url), 'utf8');
    expect(turf).not.toContain('byShip');
    expect(turf).toContain('uniform vec3 u_shipAt;');
    expect(turf).toContain('tall = mix(tall, min(tall, cap), min(1.0, max(hull, ramp)));');
    const trial = readFileSync(new URL('../src/tuner/camera/glTrial.ts', import.meta.url), 'utf8');
    expect(trial).toContain('u_shipAt: v.jumper && v.jumper.presses !== false ? [v.jumper.parked.at[0], v.jumper.parked.at[2], v.jumper.look.turn / DOWN] : [1e6, 1e6, 0],');
    expect(trial).toContain('if (u.u_shipYaw) gl.uniform2f(u.u_shipYaw, Math.cos(v.jumper?.parked.yaw ?? Math.PI), Math.sin(v.jumper?.parked.yaw ?? Math.PI));');
    expect(turf).toContain('uniform vec2 u_shipYaw;');
    const page = readFileSync(new URL('../src/tuner/camera/CameraTrial.tsx', import.meta.url), 'utf8');
    // (By the gate: none on another planet, docs/real-sky-plan/10 phase 8; but a trial's start: docs/jumper-plan/12 phase 3.)
    expect(page).toContain("let ship: Body | null = !jumped && (GATED || (PILOT_ASKED && asked.has('aloft'))) ? bodyAt(parkedOn(groundAt)) : null;");
    expect(page).toContain('const byShip = parked && JUMPER_ASKED && !cameBy');
    expect(page).toContain('let shipTo = { ramp: 0, door: 1 };');
  });
});

describe('the wall between its rooms, walked up to', () => {
  it('stops one where one\'s head would meet it, never making one crouch (the owner: "inside wall makes the player crouch when too close")', () => {
    const box = (z: number, low: number) => ({ x0: 0.5, x1: 0.55, z0: z, z1: z + 0.05, low, top: FLOOR + 2.1 });
    // (Its head leaning over the aft cabin's floor: a wall down to the floor.)
    expect(lowOf(box(BULKHEAD + 0.3, FLOOR + 1.3))).toBe(FLOOR);
    // (The lamps under its vaults by its walls too; not what is out of its walls, nor behind its ramp's hinge.)
    expect(lowOf({ ...box(BULKHEAD - 1, FLOOR + 1.75), x0: 0.96, x1: 1.04 })).toBe(FLOOR);
    expect(lowOf({ ...box(BULKHEAD + 0.3, FLOOR + 1.3), x0: 1.2, x1: 1.3 })).toBe(FLOOR + 1.3);
    expect(lowOf(box(RAMP.hinge[1] - 1, FLOOR + 1.3))).toBe(FLOOR + 1.3);
    // (Its doorway's head, over a man's height: as it is; anything away from it, or on the floor: as it is.)
    expect(lowOf(box(BULKHEAD + 0.3, FLOOR + 1.886))).toBe(FLOOR + 1.886);
    expect(lowOf(box(BULKHEAD + 0.3, FLOOR))).toBe(FLOOR);
    // (The walker takes it so: blockOf.)
    expect(blockOf(box(BULKHEAD + 0.3, FLOOR + 1.3), { at: [0, 0, 0], yaw: 0 }, { x: 0, z: 0 }).low).toBeCloseTo(STANDS + FLOOR, 9);
  });
});

describe('the jumper’s lamps, lit as one comes in', () => {
  // (The owner, 2026-12-14: the aft cabin's as he reaches the ramp's way in, the cockpit's at the door between them; both out again once he leaves. Then,
  // "going in the aft = roof aft lights turns on / Entering the cockpit = cockpit roof lights turns on / Approching the chairs = side lights turn on /
  // Sitting in pilot/copilot seat = dashboard turns on".)
  const parked = { at: [3, 1.5, -7] as const, yaw: Math.PI / 3 };
  const feet = (z: number, x = 0, over = 0) => {
    const [cx, cy, cz] = outOfShip(parked, [x, FLOOR + over, z]);
    return { x: cx, y: cy + STANDS, z: cz };
  };
  /** Lamps: the aft cabin's, the cockpit's overhead, its side lamps, its dashboard. */
  const L = (aft: boolean, cockpit = false, sides = false, dash = false): Lamps => ({ aft, cockpit, sides, dash });
  /** The lamps asked for after walking along its middle through so many places, from none lit; seated at the last if so. */
  const along = (zs: readonly number[], x = 0, over = 0, seated = false) =>
    zs.reduce<Lamps>((was, z, i) => lampsAsked(was, parked, feet(z, x, over), seated && i === zs.length - 1), LAMPS_OUT);
  const hinge = RAMP.hinge[1];

  it('lights the aft cabin’s at its way in, the cockpit’s overhead at the door between its rooms, its side lamps by the seats, its dashboard once one sits', () => {
    expect(along([hinge - 2])).toEqual(LAMPS_OUT);
    expect(along([hinge - 2, hinge - LAMPS_AT.on + 0.05])).toEqual(L(true));
    expect(along([hinge - 2, hinge + 1, BULKHEAD - LAMPS_AT.on + 0.05])).toEqual(L(true, true));
    expect(along([hinge - 2, hinge + 1, BULKHEAD + LAMPS_AT.sides - 0.05])).toEqual(L(true, true));
    expect(along([hinge - 2, hinge + 1, BULKHEAD + LAMPS_AT.sides + 0.05])).toEqual(L(true, true, true));
    expect(along([hinge - 2, hinge + 1, BULKHEAD + 1.5])).toEqual(L(true, true, true));
    expect(along([hinge - 2, hinge + 1, BULKHEAD + 1.5, BULKHEAD + 1.7], 0, 0, true)).toEqual(LAMPS_ALL);
    // (The side lamps where the chairs are: the cockpit's seats, all forward of where they come on.)
    for (const seat of SEATS) expect(seat.d).toBeGreaterThan(LAMPS_AT.sides);
  });

  it('keeps all lit till one leaves the ship, then puts all out; not on and off where one stands at its way in', () => {
    // (The owner, 2026-12-14: "once the two inside lights have been turned on, they only turn off when the player leaves the jumper".)
    const inside = [hinge - 2, hinge + 1, BULKHEAD + 1];
    const seated = (zs: readonly number[]) => zs.reduce<Lamps>((was, z) => lampsAsked(was, parked, feet(z)), along([...inside, BULKHEAD + 1.7], 0, 0, true));
    // (Its dashboard out once he is up from the seat: "if those seats are empty then the dashboard is powered off".)
    expect(seated([BULKHEAD + 1.7])).toEqual(L(true, true, true));
    expect(seated([BULKHEAD - LAMPS_AT.off - 0.05])).toEqual(L(true, true, true));
    expect(seated([hinge + 0.1])).toEqual(L(true, true, true));
    expect(seated([hinge - LAMPS_AT.on - 0.2])).toEqual(L(true, true, true));
    expect(seated([hinge - LAMPS_AT.off - 0.05])).toEqual(LAMPS_OUT);
    expect(seated([hinge - LAMPS_AT.off - 0.05, hinge + 0.1])).toEqual(L(true));
    expect(along([hinge - 2, hinge + 1, hinge - LAMPS_AT.off - 0.05])).toEqual(LAMPS_OUT);
  });

  it('lights each only with those before it, in their order', () => {
    expect(along([BULKHEAD + 1])).toEqual(L(true, true, true));
    expect(lampsAsked(L(false, true, true, true), parked, feet(hinge - 2))).toEqual(LAMPS_OUT);
    // (Its dashboard not for one seated before the side lamps are lit, nor out of its cockpit.)
    expect(lampsAsked(L(true, true), parked, feet(BULKHEAD + 0.2), true)).toEqual(L(true, true));
    expect(lampsAsked(L(true), parked, feet(hinge + 1), true)).toEqual(L(true));
  });

  it('lights nothing for one beside it or on its roof', () => {
    expect(along([hinge + 1, BULKHEAD + 1], 2.4)).toEqual(LAMPS_OUT);
    expect(along([hinge + 1, BULKHEAD + 1], 0, 2.3)).toEqual(LAMPS_OUT);
  });

  it('brings them up and lets them die down in their own time, each apart', () => {
    const half = lampsOn(LAMPS_DARK, L(true), LAMPS_TIME.up.aft / 2);
    expect(half).toEqual({ ...LAMPS_DARK, aft: expect.closeTo(0.5, 9) });
    expect(lampsOn(half, L(true), LAMPS_TIME.up.aft)).toEqual({ ...LAMPS_DARK, aft: 1 });
    // (Each as its sound swells: "make the lamps follow the hum when they turn on, progressively".)
    for (const k of ['aft', 'cockpit', 'sides', 'dash'] as const) {
      expect(lampsOn(LAMPS_DARK, LAMPS_ALL, LAMPS_TIME.up[k] * 0.98)[k]).toBeLessThan(1);
      expect(LAMPS_TIME.up[k]).toBeGreaterThan(0.4);
      expect(LAMPS_TIME.up[k]).toBeLessThanOrEqual(LAMP_SOUNDS[k].length);
    }
    expect(lampsOn({ aft: 1, cockpit: 1, sides: 1, dash: 1 }, L(true, true, true), LAMPS_TIME.down / 4)).toEqual({ aft: 1, cockpit: 1, sides: 1, dash: expect.closeTo(0.75, 9) });
    // (Out in 100 ms, eased in and out: the owner, "bring down the light turn on animation easeinout to 100ms".)
    expect(LAMPS_TIME.down).toBe(0.1);
    expect(lampsShown({ aft: 0.1, cockpit: 0.5, sides: 1, dash: 0 })).toEqual({ aft: expect.closeTo(0.028, 9), cockpit: expect.closeTo(0.5, 9), sides: 1, dash: 0 });
    // (As its look takes them: those overhead its power, the cockpit's side lamps and dashboard its panels.)
    expect(lampsLook({ aft: 0.2, cockpit: 0.4, sides: 0.6, dash: 0.8 })).toEqual({ power: { cockpit: 0.4, aft: 0.2 }, panels: { sides: 0.6, dash: 0.8 } });
  });

  it('draws each group of its cockpit’s lit parts and their light with its own lamps', () => {
    // (Its hung lamps in its roof; its white panels on the walls, its bays' lamps and their grooves under it; its desks, its console, its dash low and forward.)
    expect(HUNG.high).toBeGreaterThan(COCKPIT_GLOWS.roof);
    for (const tube of tubesOf({ side: 1, floor: FLOOR, wider: () => 0 }, { post: BULKHEAD + 1, shell: 0.3, to: BULKHEAD })) expect(tube.a[1] - FLOOR).toBeLessThan(COCKPIT_GLOWS.roof);
    expect(DASH.board).toBeGreaterThan(COCKPIT_GLOWS.dash.along);
    // (The aft cabin's side lamps with the cockpit's: "Side lamps from the aft should be part of the same group as cockpit side lights".)
    expect(WORLD_FS).toContain('vec2 panels(vec3 p, vec3 n) { return side(p, n) >= 0.0 ? u_panels : vec2(u_panels.x, u_power.y); }');
    expect(WORLD_FS).toContain('if (p.y > 1.');
    expect(WORLD_FS).toContain(') return fore ? u_power.x : u_power.y;');
    expect(WORLD_FS).toContain('SIDE_WARM * (1.5 * near.x) * panels(v_hull, n).x + paleOf(v_hull, n) * near.y * panels(v_hull, n).y');
    // (The side lamps a tad warmer, their light and their faces: "make the side lights a tad warmer".)
    expect(SIDE_WARM.light[2]).toBeLessThan(0.65);
    expect(WORLD_FS).toMatch(/\* glowing\(v_hull, n\)\) \* glowTint\(v_hull, n\)/);
    expect(WORLD_FS).toMatch(/CD\([\d.]+ \* glowing\(v_hull, n\)\)/);
  });

  it('keeps them lit a few seconds after one leaves, as they were if one comes back before', () => {
    // (The owner, 2026-12-14: "When you leave the jumper, the lights should turn off after a few seconds".)
    /** Beats of so long, with the lamps asked as from where he is each, from these kept. */
    const beats = (from: LampsKept, at: readonly number[], dt = 0.5) =>
      at.reduce<LampsKept>((was, z) => lampsKept(was, lampsAsked(was.lamps, parked, feet(z)), dt), from);
    const inside = beats({ lamps: LAMPS_OUT, away: LAMPS_AFTER }, [hinge - 2, hinge + 1, BULKHEAD + 1]);
    const lit = L(true, true, true);
    expect(inside.lamps).toEqual(lit);
    const out = hinge - 3;
    expect(beats(inside, [out]).lamps).toEqual(lit);
    expect(beats(inside, Array(LAMPS_AFTER / 0.5 - 1).fill(out)).lamps).toEqual(lit);
    expect(beats(inside, Array(LAMPS_AFTER / 0.5).fill(out)).lamps).toEqual(LAMPS_OUT);
    // (Back in before then, at the ramp's way in: all still lit, and kept so inside.)
    expect(beats(inside, [out, out, hinge + 0.2, hinge + 1]).lamps).toEqual(lit);
    expect(beats(inside, [...Array(LAMPS_AFTER / 0.5).fill(out), hinge + 1]).lamps).toEqual(L(true));
  });

  it('dims them by the light outside: full by day, a soft night level after dusk', () => {
    // (The owner, 2026-12-14: "the lamps will need to adapt to ambient light ... (think photosentitiveness etc)", then "Dim at night".)
    expect(lampsDim(100_000)).toBe(1);
    expect(lampsDim(LAMPS_DIM.full)).toBe(1);
    // (Steeper than before at dusk, lower at night: "You need to rework how dim the lights are at night tho, right now it's still too bright".)
    expect(lampsDim(10)).toBeCloseTo(0.01 ** LAMPS_DIM.power, 9);
    expect(lampsDim(10)).toBeLessThan(0.06);
    expect(lampsDim(0.01)).toBe(LAMPS_DIM.least);
    // (Yet its walls seen in colour, over 0.3 cd/m² where the rods take over, some 0.25 of the light reflected: "They should light up with their color's warmth".)
    expect((LAMPS_DIM.least * CABIN.lux * 0.25) / Math.PI).toBeGreaterThan(0.3);
    expect(LAMPS_DIM.least * CABIN.lux).toBeLessThan(15);
    expect(lampsDim(0)).toBe(LAMPS_DIM.least);
    for (let lux = 0.01; lux < 1e5; lux *= 1.5) expect(lampsDim(lux * 1.5)).toBeGreaterThanOrEqual(lampsDim(lux));
    const trial = readFileSync(new URL('../src/tuner/camera/glTrial.ts', import.meta.url), 'utf8');
    // (Out of its air, by space's light on it, the sun's from wherever it is: docs/jumper-plan/12 phase 2.)
    expect(trial).toContain('const outside = star ? SUN_CD * Math.PI * (lux(star.direct) * (view.jumper?.out ? 1 : Math.max(0, star.from[1])) + lux(star.ambient)) : Infinity;');
    expect(trial).toContain('const cockpit = dimFlown(dim, lampsDim(outside, true), flown);');
    // (Flown, its cockpit's lower still at night: the owner, "Dashboard lights are too bright during nighttime, dim them even more when in flight".)
    expect(lampsDim(100_000, true)).toBe(1);
    expect(lampsDim(10, true)).toBeCloseTo(0.01, 9);
    expect(lampsDim(0.07, true)).toBeCloseTo(0.00007, 12);
    // (And on a moonless night out, its panels and strips its light: "Cockpit light should be more like ambient lights at night than this kind of "dome light"".)
    expect(lampsDim(0, true)).toBe(LAMPS_DIM.flying);
    expect(LAMPS_DIM.flying).toBe(0);
    expect(panelsDim(0)).toBe(LAMPS_DIM.panels);
    expect(panelsDim(100_000)).toBe(1);
    for (const lux of [0, 0.002, 0.07, 1, 10, 100, 999]) expect(panelsDim(lux)).toBeGreaterThan(lampsDim(lux, true));
    expect(trial).toContain('const panels = dimFlown(dim, panelsDim(outside), flown);');
    for (const lux of [0.05, 1, 10, 100, 999]) expect(lampsDim(lux, true)).toBeLessThan(lampsDim(lux));
  });

  it('goes over to the night outside by degrees as one sits down to fly, not at once as its power comes on; the eye closing with its lamps as they come on', () => {
    // (The owner's video, 2026-12-16: "turning on the power changes the eye adaptation to see outside"; "Jumper lights turn on bright then dim right after".)
    let way = 0;
    for (let t = 0; t < FLOWN_TIME - 0.01; t += 0.05) way = flownOn(way, true, 0.05);
    expect(way).toBeCloseTo(1, 5);
    expect(flownOn(1, false, FLOWN_TIME / 2)).toBeCloseTo(0.5, 9);
    const parked = { at: [0, 0, 0] as const, yaw: 0 };
    const eye = { x: 0, y: STANDS + FLOOR + 1.6, z: 2 };
    const share = (flown: number) => cabinFor(parked, { cockpit: 1, aft: 1 }, eye, 1, flown).share;
    expect(share(0)).toBe(1);
    expect(share(1)).toBeCloseTo(CABIN.flown, 9);
    expect(share(0.5)).toBeCloseTo((1 + CABIN.flown) / 2, 9);
    expect([dimFlown(0.03, 0, 0), dimFlown(0.03, 0, 1)]).toEqual([0.03, 0]);
    for (let k = 0.1; k < 1; k += 0.1) expect(dimFlown(0.03, 0.001, k)).toBeLessThan(dimFlown(0.03, 0.001, k - 0.1));
    // (Its lamps as they are asked to be, what the eye goes by.)
    expect(lampsSoon({ ...LAMPS_OUT, aft: true })).toEqual({ aft: 1, cockpit: 0, sides: 0, dash: 0 });
    const page = readFileSync(new URL('../src/tuner/camera/CameraTrial.tsx', import.meta.url), 'utf8');
    expect(page).toContain('shipFlown = flownOn(shipFlown, !!ship?.on || pilotSeat, dt);');
    expect(page).toContain('soon: lampsLook(lampsSoon(shipLamps.lamps))');
    const trial = readFileSync(new URL('../src/tuner/camera/glTrial.ts', import.meta.url), 'utf8');
    expect(trial).toContain('const soon = view.jumper && dimmed({ ...view.jumper.look, ...view.jumper.soon });');
    expect(trial).toContain('cabinFor(jumper.parked, soon.power, view.eye, Math.max(soon.panels.sides, soon.panels.dash), flown)');
  });

  it('shows him in his seat from outside, whatever his own camera behind him has for room in the cabin', () => {
    const page = readFileSync(new URL('../src/tuner/camera/CameraTrial.tsx', import.meta.url), 'utf8');
    expect(page).toContain('const outside = !free && !!chase && !!piloted;');
    expect(page).toContain('const inside = !free && !outside && rig.far < 0.6 && rig.map < 0.02;');
  });

  it('in Play in 3D: asked for where his feet are each beat, eased on their way', () => {
    const page = readFileSync(new URL('../src/tuner/camera/CameraTrial.tsx', import.meta.url), 'utf8');
    expect(page).toContain('shipLamps = ship?.on ? { lamps: { ...LAMPS_ALL, dash: pilotSeat }, away: 0 } : lampsKept(shipLamps, lampsAsked(shipLamps.lamps, parked, { x: him_.x, y: m.y, z: him_.z }, pilotSeat), dt);');
    expect(page).toContain('shipLampsWay = lampsOn(shipLampsWay, shipLamps.lamps, dt);');
    expect(page).toContain('...lampsLook(lampsShown(shipLampsWay))');
  });
});

