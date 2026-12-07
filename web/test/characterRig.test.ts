// The characters' files and skeletons (lib/character/rig/), and what their feet come down on and leave behind.
import { BIOMES, VARIANTS } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { actAhead, edgeAhead, endOf, railAhead } from '../src/lib/character/acts.ts';
import { SURFACES, onCue, sayCue, type CharacterCue } from '../src/lib/character/cues.ts';
import { Traces, type Traced } from '../src/lib/character/effects.ts';
import { runsOf } from '../src/lib/character/glPerson.ts';
import { groundOf } from '../src/lib/character/ground.ts';
import { STILL, moved, standing, type Input } from '../src/lib/character/moves.ts';
import { laidOut, putBack, unpacked, type Table } from '../src/lib/character/pack.ts';
import { readGlb } from '../src/lib/character/rig/glb.ts';
import { blend, turn, turnX, turnY, type Quat, type V3 } from '../src/lib/character/rig/math.ts';
import { MOST_JOINTS, STRIDE, boneNamed, modelOf, readModel, skinOf } from '../src/lib/character/rig/model.ts';
import { BONE, BONES, PARENTS } from '../src/lib/character/rig/skeleton.ts';
import { groundKind, surfaceKind } from '../src/lib/character/surfaces.ts';
import { cutAlong } from '../src/tuner/people/sculpt.ts';
import { fileOf, people, sent } from './people.ts';

const view = { width: 2518, height: 1298 };
const gate = { cx: 1259, top: 78, size: 650 };
const sgc = groundOf({ gate, footing: 'sgc', view });
const flat = groundOf({ gate, footing: 'buried', view, edge: [[0, 560], [2518, 560]] });

describe("a character's file", () => {
  it('knows whose bone a joint is, whoever made it', () => {
    const same: [string, string][] = [['leftUpperArm', 'leftUpperArm'], ['mixamorig:LeftArm', 'leftUpperArm'], ['mixamorig:LeftForeArm', 'leftLowerArm'], ['mixamorig:Spine', 'spine'], ['mixamorig:Spine1', 'chest'], ['mixamorig:Spine2', 'upperChest'], ['mixamorig:LeftUpLeg', 'leftUpperLeg'], ['mixamorig:RightLeg', 'rightLowerLeg'], ['mixamorig:RightToeBase', 'rightToes'], ['mixamorig:LeftHandIndex1', 'leftFingers'], ['J_Bip_C_Hips', 'hips'], ['J_Bip_L_UpperLeg', 'leftUpperLeg'], ['J_Bip_R_Hand', 'rightHand'], ['thigh_l', 'leftUpperLeg'], ['calf_r', 'rightLowerLeg'], ['clavicle_l', 'leftShoulder'], ['upper_arm.L', 'leftUpperArm'], ['DEF-forearm.R', 'rightLowerArm'], ['pelvis', 'hips'], ['ball_l', 'leftToes'], ['Head', 'head']];
    for (const [name, bone] of same) expect(boneNamed(name), name).toBe(bone);
    for (const name of ['Camera', 'leftHead', 'hand', 'hair1', 'pack', 'leftForearmTwist', 'thigh']) expect(boneNamed(name), name).toBeNull();
  });

  it('is whole: the game\'s two, their joints within what a card holds, every corner carried, each part by its name', () => {
    for (const who of ['man', 'woman'] as const) {
      const m = people[who];
      expect(m.nodes.length).toBeLessThanOrEqual(MOST_JOINTS);
      for (const b of BONES) expect(m.nodes.some((n) => n.by === BONE[b]), `${who} ${b}`).toBe(true);
      const v = new DataView(m.corners);
      const count = m.corners.byteLength / STRIDE;
      expect(m.triangles.every((t) => t < count)).toBe(true);
      for (let i = 0; i < count; i++) {
        let sum = 0;
        for (let k = 0; k < 4; k++) {
          sum += v.getUint8(i * STRIDE + 32 + k);
          expect(v.getUint8(i * STRIDE + 28 + k)).toBeLessThan(m.nodes.length);
        }
        if (sum < 253 || sum > 257) throw new Error(`${who} corner ${i}: ${sum}`);
      }
      expect(new Set(m.parts.map((p) => p.name))).toEqual(new Set(['jacket', 'trousers', 'boots', 'hands', 'head', 'hair', 'cap', 'vest', 'belt', 'holster', 'pack', 'gdo']));
      const all = runsOf(m).reduce((n, r) => n + r[1], 0);
      expect(all).toBe(m.triangles.length);
      expect(runsOf(m, ['cap', 'pack']).reduce((n, r) => n + r[1], 0)).toBeLessThan(all);
      expect(runsOf(m)).toHaveLength(1);
      // Light files: they are read over the network.
      expect(sent(who).byteLength).toBeLessThan(180_000);
    }
    expect(sent('motion').byteLength).toBeLessThan(300_000);
    expect(people.man.tall).toBeGreaterThan(1.8);
    expect(people.woman.tall / people.man.tall).toBeCloseTo(1.69 / 1.8, 2);
  });

  it('stands straight with its arms down, whatever pose it was made in', () => {
    const { offsets, made, nodes } = people.man;
    // (Sculpted with the arms out.)
    expect(nodes.find((n) => n.by === BONE.leftHand)!.at[0]).toBeGreaterThan(0.45);
    expect(made[BONE.leftUpperArm]![3]).toBeLessThan(0.96);
    for (const b of ['leftLowerArm', 'leftHand', 'rightLowerLeg', 'rightFoot'] as const) {
      const [x, y, z] = offsets[BONE[b]]!;
      expect(Math.hypot(x, z)).toBeLessThan(0.01);
      expect(y).toBeLessThan(-0.2);
    }
    // In that pose, every corner of his is where it was made.
    const skin = skinOf(people.man, made, nodes[0]!.at);
    nodes.forEach((n, i) => {
      const o = i * 12;
      for (const [r, v] of n.at.entries()) expect(skin[o + r * 4]! * n.at[0] + skin[o + r * 4 + 1]! * n.at[1] + skin[o + r * 4 + 2]! * n.at[2] + skin[o + r * 4 + 3]!, n.name).toBeCloseTo(v, 4);
      expect(skin[o]).toBeCloseTo(1, 3);
    });
  });

  it('comes packed or as it was made, the same either way', async () => {
    expect(sent('man').byteLength * 3).toBeLessThan(fileOf('man').byteLength);
    const [packed, plain] = [await readModel(sent('man')), await readModel(fileOf('man').slice(0))];
    expect(new Uint8Array(packed.corners)).toEqual(new Uint8Array(plain.corners));
    expect(packed.triangles).toEqual(plain.triangles);
    expect(await unpacked(fileOf('man'))).toBe(fileOf('man'));
  });

  it('is put back to the byte, whatever its tables hold', () => {
    // Bytes, 16-bit numbers that jump from one end to the other, ones that move, triangles; loose bytes round them.
    const file = new Uint8Array(3 + 40 + 120 + 120 + 24 + 2).map((_, i) => (i * i * 37 + (i >> 2) * 91) & 255);
    const corners = [0, 1, 2, 2, 1, 3, 3, 1, 0, 4, 5, 3];
    const tables: Table[] = [{ at: 3, rows: 10, width: 4, bytes: 1 }, { at: 43, rows: 20, width: 3, bytes: 2 }, { at: 163, rows: 20, width: 3, bytes: 2, moves: true }, { at: 283, rows: 4, width: 3, bytes: 2, corners: true }];
    const v = new DataView(file.buffer);
    [-32768, 32767, 0, 32767, -32768].forEach((n, r) => {
      v.setInt16(43 + r * 6, n, true);
      v.setInt16(163 + r * 6, n, true);
    });
    corners.forEach((c, i) => v.setUint16(283 + i * 2, c, true));
    expect(new Uint8Array(putBack(laidOut(file, tables)))).toEqual(file);
    v.setUint16(283, 7, true);
    expect(() => laidOut(file, tables)).toThrow(/order they are met/);
  });

  it('has its mesh cut along a line of paint: each triangle on one side, none lost', () => {
    const at: V3[] = [[0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0]];
    const cut = cutAlong({ at, out: at.map((): V3 => [0, 0, 1]), triangles: [0, 1, 2, 0, 2, 3] }, (p) => p[0] + 0.3 * p[1] - 0.6);
    let area = 0;
    for (let i = 0; i < cut.triangles.length; i += 3) {
      const t = cut.triangles.slice(i, i + 3);
      const [a, b, c] = t.map((k) => cut.at[k]!) as [V3, V3, V3];
      const twice = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
      expect(twice).toBeGreaterThan(0);
      area += twice / 2;
      const signs = new Set(t.map((k) => Math.sign(cut.edges[k]!)).filter((s) => s !== 0));
      expect(signs.size).toBe(1);
    }
    expect(area).toBeCloseTo(1, 6);
    expect(cut.triangles.length / 3).toBeGreaterThan(4);
    cut.at.forEach((p, i) => cut.edges[i] === 0 && expect(p[0] + 0.3 * p[1]).toBeCloseTo(0.6, 3));
  });

  it('says what is wrong with one it can\'t use', () => {
    expect(() => readGlb(new ArrayBuffer(8))).toThrow(/Not a glTF/);
    const odd = new Uint8Array(fileOf('man').slice(0));
    const text = new TextDecoder().decode(odd.subarray(20, 20 + new DataView(odd.buffer).getUint32(12, true)));
    const write = (t: string) => {
      const out = odd.slice();
      out.set(new TextEncoder().encode(t.padEnd(text.length).slice(0, text.length)), 20);
      return out.buffer;
    };
    expect(() => modelOf(write(text.replace('"extensionsRequired":["KHR_mesh_quantization"]', '"extensionsRequired":["KHR_draco_compressed"]')))).toThrow(/without compression/);
    expect(() => modelOf(write(text.replace('"name":"leftHand"', '"name":"leftHook"')))).toThrow(/no leftHand/);
  });

  it('has every bone after its parent, and turns that blend the short way', () => {
    PARENTS.forEach((p, i) => expect(p).toBeLessThan(i));
    const half = blend(turnY(0.2), turnY(1) as Quat, 0.5);
    expect(turn(half, [0, 0, 1])[0]).toBeCloseTo(Math.sin(0.6), 2);
    const far = blend(turnX(0.1), turnX(0.1).map((v) => -v) as unknown as Quat, 0.5);
    expect(turn(far, [0, 1, 0])[2]).toBeCloseTo(Math.sin(0.1), 5);
  });
});

describe('what can be climbed', () => {
  const deck = { x: 0.9, y: 1.1, z: 3 };
  it("is the ramp's side, over its railing; its railing from the deck; not its steps, nor a wall", () => {
    const side = actAhead(sgc, { x: -1.9, y: 0, z: 3 }, { x: 1, z: 0 })!;
    expect(side.kind).toBe('over');
    expect(side.rail).toBeGreaterThan(0.6);
    expect(endOf(side).x).toBeGreaterThan(-1.1);
    expect(railAhead(sgc, deck, { x: 1, z: 0 })!.rail).toBeGreaterThan(0.6);
    expect(actAhead(sgc, deck, { x: 1, z: 0 })!.kind).toBe('vault');
    expect(actAhead(sgc, { x: 0, y: 0, z: 7.6 }, { x: 0, z: -1 })).toBeNull();
    expect(edgeAhead(sgc, { x: -4, y: 0, z: 0.8 }, { x: 0, z: -1 })).toBeNull();
    expect(actAhead(flat, { x: 0, y: 0, z: 3 }, { x: 1, z: 0 })).toBeNull();
  });

  it('waits where he holds on: he goes along it, over it, or lets go', () => {
    const go = (x: number, z: number, more: Partial<Input> = {}): Input => ({ ...STILL, x, z, pace: 'walk', ...more });
    const run = (m: ReturnType<typeof standing>, input: Input, s: number) => {
      for (let t = 0; t < s; t += 1 / 60) m = moved(m, input, sgc, 1 / 60);
      return m;
    };
    const held = run(run(standing({ x: -1.95, y: 0, z: 3 }, Math.PI / 2), go(1, 0, { jump: true }), 0.1), STILL, 3);
    expect(held.act).toMatchObject({ kind: 'over', clings: true });
    const along = run(held, go(0, 1), 1);
    expect(along.act!.z).toBeCloseTo(3.75, 1);
    // (The ramp slopes: the edge with it.)
    expect(along.act!.top).toBeLessThan(held.act!.top);
    const over = run(along, go(1, 0), 2);
    expect(over.act).toBeNull();
    expect(over.grounded).toBe(true);
    expect(over.y).toBeGreaterThan(0.8);
    const off = run(held, { ...STILL, crouch: true }, 1.5);
    expect([off.act, off.grounded, off.y]).toEqual([null, true, 0]);
    expect(off.x).toBeLessThan(-1.5);
  });
});

describe('what is underfoot', () => {
  const under = { wet: 0, snow: 0, puddles: 0, ice: 0 };
  it('is a known ground in every look of every world; what people built, where there is some; what lies on it', () => {
    for (const biome of BIOMES) for (const variant of VARIANTS[biome]) expect(SURFACES).toContain(groundKind(biome, variant));
    expect(surfaceKind(sgc, { x: 0, y: 1, z: 3 }, null, false).kind).toBe('grating');
    expect(surfaceKind(sgc, { x: 3, y: 0, z: 5 }, null, false).kind).toBe('concrete');
    const at = { x: 0, y: 0, z: 4 };
    const desert = { ...under, biome: 'desert', variant: 'erg' } as const;
    expect(surfaceKind(flat, at, desert, false).kind).toBe('sand');
    expect(surfaceKind(flat, at, { ...desert, snow: 0.6 }, false).kind).toBe('snow');
    expect(surfaceKind(flat, at, desert, true).kind).toBe('puddle');
  });

  it('keeps boot prints and throws up dust where it would, for a while', () => {
    const w: Traced = { ground: [0.8, 0.7, 0.5], dust: [0.9, 0.8, 0.6], snow: [1, 1, 1], water: [0.7, 0.8, 0.9], air: [1, 1, 1], celsius: -15, wind: { x: 3, z: 0 }, gravity: 1, thick: 1, snowing: 0 };
    const cue: CharacterCue = { kind: 'step', who: '', figure: 'man', x: 0, y: 0, z: 4, behind: false, surface: 'sand', wet: 0, force: 0.85, side: 0, vx: 6, vz: 0, n: 1 };
    const t = new Traces();
    t.take(cue, w, 1.57, 1, flat);
    expect(t.prints).toHaveLength(1);
    const made = t.prints.length;
    t.take({ ...cue, part: 'ball', force: 0.3 }, w, 1.57, 1, flat);
    expect(t.prints).toHaveLength(made);
    for (let i = 0; i < 4; i++) t.take({ ...cue, kind: 'land', force: 1 }, w, 1.57, 1, flat);
    expect(t.puffs.length).toBeGreaterThan(3);
    t.take({ ...cue, surface: 'rock' }, w, 1.57, 1, flat);
    expect(t.prints).toHaveLength(1);
    for (let i = 0; i < 180; i++) t.step(1 / 60, w, flat);
    expect([t.puffs.length, t.prints.length]).toEqual([0, 1]);
    t.take({ ...cue, kind: 'exhale' }, w, 0, 1, flat);
    expect(t.puffs.length).toBeGreaterThan(0);
    t.clear();
    t.take({ ...cue, kind: 'exhale' }, { ...w, celsius: 20 }, 0, 1, flat);
    expect(t.puffs).toHaveLength(0);
    for (let i = 0; i < 900; i++) t.take({ ...cue, kind: i % 2 ? 'step' : 'land', force: 1 }, w, 0, 1, flat);
    expect(t.puffs.length).toBeLessThanOrEqual(260);
    expect(t.prints.length).toBeLessThanOrEqual(180);
  });

  it('is told to whoever listens, until they stop', () => {
    const heard: number[] = [];
    const stop = onCue((c) => heard.push(c.n));
    const cue = { kind: 'step', n: 4 } as CharacterCue;
    sayCue(cue);
    stop();
    sayCue(cue);
    expect(heard).toEqual([4]);
  });
});
