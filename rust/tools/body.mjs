// The body a person is made of, cut out of MakeHuman's files (CC0, their licence beside the pack) into the one the game reads (`forms/src/person/made/body.pack`):
//   node tools/body.mjs <the folder of mpfb2's src/mpfb/data> [<the pack to write>]
// What it keeps: the body where a garment does not cover it, its eyes; the plain shirt and shorts, cut from the smooth suit MakeHuman hangs clothes on; the small cubes its joints are the
// middle of; each point's bones, told as ours; the shapes named in `SHAPES`, grown-ups' alone. The body under the shirt and the shorts is not in the pack at all: nobody can be shown without.
// Lengths: MakeHuman's decimetres here; in the pack whole numbers of 1/`UNITS` of one.
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import zlib from 'node:zlib';

export const UNITS = 3500;
const SIDES = [['l', 'L', 'left'], ['r', 'R', 'right']];
const SEXES = ['female', 'male'], AGES = ['young', 'old'], THREE = ['min', 'average', 'max'];
/** The shapes kept, by their files' names under targets/macrodetails: three ancestries, muscle and weight, height and proportions (these for the average build alone). */
export const SHAPES = SEXES.flatMap((s) => AGES.flatMap((a) => [
  ...['african', 'asian', 'caucasian'].map((r) => `${r}-${s}-${a}`),
  ...THREE.flatMap((m) => THREE.filter((w) => m !== 'average' || w !== 'average').map((w) => `universal-${s}-${a}-${m}muscle-${w}weight`)),
  ...['min', 'max'].map((h) => `height/${s}-${a}-averagemuscle-averageweight-${h}height`),
  ...['ideal', 'uncommon'].map((p) => `proportions/${s}-${a}-averagemuscle-averageweight-${p}proportions`),
]));

/** Our joints, each parent before its children: its name, its parent, the cubes it is in the middle of, what it does. */
export function joints() {
  const out = [
    ['hips', null, ['pelvis']], ['spine', 'hips', ['spine-4']], ['chest', 'spine', ['spine-2']], ['upperChest', 'chest', ['spine-1']],
    ['neck', 'upperChest', ['neck']], ['head', 'neck', ['head']], ['jaw', 'head', ['mouth']],
  ];
  for (const [s, , side] of SIDES) {
    const j = (n) => `${s}-${n}`;
    out.push([`${side}Eye`, 'head', [j('eye')]], [`${side}Lid`, 'head', [j('eye')]]);
    out.push([`${side}Shoulder`, 'upperChest', [j('clavicle')]], [`${side}UpperArm`, `${side}Shoulder`, [j('shoulder')]], [`${side}LowerArm`, `${side}UpperArm`, [j('elbow')]]);
    out.push([`${side}ForearmTwist`, `${side}LowerArm`, [j('elbow'), j('hand')], { twist: `${side}Hand`, share: 0.55 }], [`${side}Hand`, `${side}LowerArm`, [j('hand')]]);
    // (The middle finger first: it is the one that says which way a hand's fingers go.)
    const [fingers, tips, thumb] = [`${side}Fingers`, `${side}Fingertips`, `${side}Thumb`];
    for (const [name, k, share] of [['Middle', 3, 1], ['Index', 2, 0.85], ['Ring', 4, 1.08], ['Little', 5, 1.15]]) {
      const own = (n) => (k === 3 ? (n === 1 ? fingers : n === 2 ? tips : `${side}Middle3`) : `${side}${name}${n}`);
      out.push([own(1), `${side}Hand`, [j(`finger-${k}-1`)], k === 3 ? undefined : { bends: fingers, share }]);
      out.push([own(2), own(1), [j(`finger-${k}-2`)], k === 3 ? undefined : { bends: tips, share }]);
      out.push([own(3), own(2), [j(`finger-${k}-3`)], { bends: tips, share: 0.6 * share }]);
    }
    out.push([thumb, `${side}Hand`, [j('finger-1-1')]], [`${side}Thumb2`, thumb, [j('finger-1-2')], { bends: thumb, share: 0.5 }], [`${side}Thumb3`, `${side}Thumb2`, [j('finger-1-3')], { bends: thumb, share: 0.5 }]);
    out.push([`${side}UpperLeg`, 'hips', [j('upper-leg')]], [`${side}LowerLeg`, `${side}UpperLeg`, [j('knee')]], [`${side}Foot`, `${side}LowerLeg`, [j('ankle')]], [`${side}Toes`, `${side}Foot`, [j('toe-2-1'), j('toe-3-1')]]);
  }
  return out.map(([name, parent, cubes, does]) => ({ name, parent, cubes: cubes.map((c) => `joint-${c}`), ...does }));
}
/** Which of our joints a bone of MakeHuman's is. */
export function ours(bone) {
  const [name, s] = bone.split('.');
  const side = s === 'R' ? 'right' : 'left';
  const m = (re) => name.match(re);
  if (m(/^(root|pelvis|spine05)$/)) return 'hips';
  if (m(/^spine0[34]$/)) return 'spine';
  if (name === 'spine02') return 'chest';
  if (m(/^(spine01|breast)$/)) return 'upperChest';
  if (m(/^neck0/)) return 'neck';
  if (m(/^(clavicle|shoulder01)$/)) return `${side}Shoulder`;
  if (m(/^upperarm/)) return `${side}UpperArm`;
  if (name === 'lowerarm01') return `${side}LowerArm`;
  if (name === 'lowerarm02') return `${side}ForearmTwist`;
  if (m(/^(wrist|metacarpal)/)) return `${side}Hand`;
  const f = m(/^finger(\d)-(\d)$/);
  if (f) return side + (f[1] === '1' ? ['Thumb', 'Thumb2', 'Thumb3'][f[2] - 1] : f[1] === '3' ? ['Fingers', 'Fingertips', 'Middle3'][f[2] - 1] : ['', '', 'Index', '', 'Ring', 'Little'][f[1]] + f[2]);
  if (m(/^upperleg/)) return `${side}UpperLeg`;
  if (m(/^lowerleg/)) return `${side}LowerLeg`;
  if (name === 'foot') return `${side}Foot`;
  if (m(/^toe/)) return `${side}Toes`;
  if (name === 'eye') return `${side}Eye`;
  if (name === 'orbicularis03') return `${side}Lid`;
  if (m(/^(jaw|tongue|special04|oris0[127]|oris06)/) && !(name === 'oris06' && !s)) return 'jaw';
  return 'head';
}

const sub = (a, b) => a.map((v, k) => v - b[k]);
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const clamp = (x, a, b) => Math.min(b, Math.max(a, x));
/** The kinds of what is drawn (`made/mod.rs` `Kind`, in this order). */
export const KINDS = ['skin', 'lips', 'brows', 'hair', 'white', 'iris', 'shirt', 'shorts', 'shoes'];
const kind = (k) => KINDS.indexOf(k);

export function read(data) {
  const file = (f) => fs.readFileSync(path.join(data, f));
  const [points, faces] = [[], new Map()];
  let group = '';
  for (const line of file('3dobjs/base.obj').toString().split('\n')) {
    const t = line.trim().split(/\s+/);
    if (t[0] === 'v') points.push(t.slice(1, 4).map(Number));
    else if (t[0] === 'g') group = t[1];
    else if (t[0] === 'f') faces.set(group, [...(faces.get(group) ?? []), t.slice(1).map((c) => parseInt(c, 10) - 1)]);
  }
  const groups = Object.fromEntries(Object.entries(JSON.parse(file('mesh_metadata/basemesh_vertex_groups.json'))).map(([k, runs]) => [k, runs.flatMap(([a, b]) => Array.from({ length: b - a + 1 }, (_, i) => a + i))]));
  const bones = points.map(() => new Map());
  for (const [bone, list] of Object.entries(JSON.parse(file('rigs/standard/weights.default.json')).weights)) for (const [i, w] of list) if (w > 0) bones[i].set(ours(bone), (bones[i].get(ours(bone)) ?? 0) + w);
  const shape = (name) => {
    const by = points.map(() => [0, 0, 0]);
    for (const l of zlib.gunzipSync(file(`targets/macrodetails/${name}.target.gz`)).toString().split('\n')) {
      const t = l.trim().split(/\s+/);
      if (t.length === 4 && t[0][0] !== '#') by[+t[0]] = t.slice(1).map(Number);
    }
    return by;
  };
  return { points, faces, groups, bones, shape };
}

/** Everything drawn: its corners (two points of MakeHuman's and the share between them, how far out of them, m/10,000, what it is of, what past its edge, how far inside that), its triangles by part. */
export function drawn({ points, faces, groups, bones }) {
  const middle = (name) => [0, 1, 2].map((k) => groups[name].reduce((s, i) => s + points[i][k], 0) / groups[name].length);
  const limbs = SIDES.map(([s, , side]) => ({ arm: [middle(`joint-${s}-shoulder`), middle(`joint-${s}-elbow`)], leg: [middle(`joint-${s}-upper-leg`), middle(`joint-${s}-knee`)], side }));
  const share = (i, re) => [...bones[i]].reduce((s, [n, w]) => s + (re.test(n) ? w : 0), 0);
  const along = ([a, b], p) => { const d = sub(b, a); return dot(sub(p, a), d) / Math.sqrt(dot(d, d)); };
  // (The collar: a cone round the neck, lower ahead than behind.)
  const collar = ([x, y, z]) => { const d = z - 0.07; return y + 0.29 * d - Math.hypot(x, d * (d < 0 ? 1.6 : 1.1)) - 5.2; };
  // How far past a garment's edge a point is, dm: along the arm, up the neck, down the leg, up or down the trunk.
  const at = points.map((p, i) => {
    const l = limbs[p[0] >= 0 ? 0 : 1];
    return { arm: share(i, /Arm|arm|Hand|Thumb|Index|Middle|Ring|Little|Finger/) > 0.5 ? along(l.arm, p) : -1, leg: p[1] < 0.3 ? along(l.leg, p) : -1, neck: p[1] > 4.7 ? collar(p) : -1, y: p[1] };
  });
  const shirt = (i, more = 0) => Math.max(at[i].arm - 1.35, at[i].neck, -0.1 - at[i].y) + more;
  const shorts = (i, more = 0) => Math.max(at[i].arm > -0.5 ? 1 : -1, at[i].y - 0.75, at[i].leg - 2.55) + more;
  const shoes = (i, more = 0) => at[i].y + 7.15 + more;
  const [corners, known, parts] = [[], new Map(), []];
  const corner = (c) => { const key = c.join(); if (!known.has(key)) known.set(key, corners.push(c) - 1); return known.get(key); };
  const three = (f) => (f.length === 4 ? [[f[0], f[1], f[2]], [f[0], f[2], f[3]]] : [f]);

  // The body, where no garment covers it (well down inside the collar, which stands a little off the neck).
  const hidden = points.map((_, i) => (shirt(i, 0.25) < 0 && at[i].neck < -0.9) || shorts(i, 0.25) < 0 || shoes(i, 0.25) < 0);
  const eyes = SIDES.map(([s]) => middle(`joint-${s}-eye`));
  // (Its height by how far ahead: the nape, behind the ears, before them, the temples, the brow.)
  const HAIR = [[-0.7, 6.6], [0, 6.68], [0.4, 6.95], [0.8, 7.12], [0.9, 7.25], [1, 7.72], [1.12, 7.95], [1.4, 8.02]];
  const hairline = (z) => { const k = HAIR.findIndex((h) => h[0] > z); if (k <= 0) return HAIR.at(k === 0 ? 0 : -1)[1]; const [a, b] = [HAIR[k - 1], HAIR[k]]; return a[1] + ((b[1] - a[1]) * (z - a[0])) / (b[0] - a[0]); };
  // (How far past the hair's edge, dm: under its line, or by an ear, which it goes round.)
  const bald = ([x, y, z]) => { const steep = (hairline(z + 0.02) - hairline(z - 0.02)) / 0.04; return Math.max((hairline(z) - y) / Math.hypot(1, steep), 0.5 - Math.hypot((z - 0.52) / 0.9, y - 7.14)); };
  const paint = (i) => {
    const [x, y, z] = points[i];
    const [ex, ey] = eyes[0];
    const X = Math.abs(x);
    const spots = [
      ['lips', Math.hypot(X / 0.25, (y - 6.605) / (y > 6.605 ? 0.1 : 0.115)) - 1, 0.1, z > 1.1],
      ['brows', Math.hypot((X - ex - 0.02) / 0.2, (y - ey - 0.2 + 1.2 * Math.max(0, X - ex - 0.05) ** 2) / 0.045) - 1, 0.05, z > 0.8],
      // (The hair's edge: over the forehead, down before the ears, round to the nape.)
      ['hair', bald(points[i]) / 0.3, 0.3, y > 6.3 && share(i, /head/) > 0.4],
    ].filter((s) => s[3]);
    spots.sort((a, b) => a[1] * a[2] - b[1] * b[2]);
    return spots.length ? spots[0] : ['skin', 9, 1];
  };
  const skin = points.map((_, i) => {
    const [what, off, wide] = paint(i);
    const out = what === 'hair' ? 90 * clamp(-off * 1.2, 0, 1) : 0;
    return [i, i, 0, Math.round(out), kind('skin'), kind(what), Math.round(clamp(127.5 + (off * wide * 127.5) / 0.12, 0, 255))];
  });
  parts.push(['body', faces.get('body').filter((f) => !f.every((i) => hidden[i])).flatMap(three).map((t) => t.map((i) => corner(skin[i])))]);
  // His eyes: white, the iris past an edge at so much of a turn from ahead.
  const eye = SIDES.flatMap(([s], k) => faces.get(`helper-${s}-eye`).flatMap(three).map((t) => t.map((i) => {
    const [way, to] = [sub(points[i], eyes[k]), sub(middle(`joint-${s}-eye-target`), eyes[k])];
    const angle = Math.acos(clamp(dot(way, to) / Math.sqrt(dot(way, way) * dot(to, to)), -1, 1));
    return corner([i, i, 0, 0, kind('white'), kind('iris'), Math.round(clamp(127.5 + (angle - 0.42) * 150, 0, 255))]);
  })));
  parts.push(['eyes', eye]);

  // The garments: the suit cut where each ends (the shirt never from the body itself, which would show through it), laid so far out; its edge turned in, so that it is seen to be cloth.
  const garment = (name, past, far, edge = () => 255) => {
    const of = (i, j, t) => (t <= 0 || i === j ? [i, i, 0] : [i, j, t]);
    const cut = (i, j) => { const [a, b] = i < j ? [i, j] : [j, i]; const t = Math.round((255 * past(a)) / (past(a) - past(b))); return t >= 255 ? [b, b, 0] : of(a, b, t); };
    const [list, edges] = [[], new Map()];
    const out = ([i, j, t]) => Math.round(far(i) + ((far(j) - far(i)) * t) / 255);
    const put = (t) => {
      const c = t.map((p) => corner([...p, out(p), kind(name), kind(name), edge(p)]));
      if (new Set(c).size < 3) return;
      list.push(c);
      for (let k = 0; k < 3; k++) { const e = [t[k], t[(k + 1) % 3]]; const back = `${e[1]}|${e[0]}`; if (edges.has(back)) edges.delete(back); else edges.set(`${e[0]}|${e[1]}`, e); }
    };
    for (const t of faces.get('helper-tights').flatMap(three)) {
      const poly = [];
      for (let k = 0; k < 3; k++) { const [i, j] = [t[k], t[(k + 1) % 3]]; if (past(i) < 0) poly.push([i, i, 0]); if (past(i) < 0 !== past(j) < 0) poly.push(cut(i, j)); }
      for (let k = 2; k < poly.length; k++) put([poly[0], poly[k - 1], poly[k]]);
    }
    for (const [a, b] of edges.values()) {
      const [a0, b0, a1, b1] = [[a, out(a)], [b, out(b)], [a, 10], [b, 10]].map(([p, o]) => corner([...p, o, kind(name), kind(name), edge(p)]));
      list.push([b0, a0, a1], [b0, a1, b1]);
    }
    parts.push([name, list]);
  };
  // (In the place of an edge, how much of a point hangs: a shirt's collar lies where the neck has it.)
  // (Close to the skin at the waist, under the shirt; the shirt close at the neck, loose at the hips.)
  garment('shorts', shorts, (i) => 25 + 35 * clamp((0.3 - at[i].y) / 0.6, 0, 1));
  garment('shirt', shirt, (i) => 25 + 95 * clamp(-at[i].neck / 0.5, 0, 1) + 45 * clamp((2 - at[i].y) / 1.5, 0, 1), ([i, j, t]) => Math.round(255 * clamp(-(at[i].neck + ((at[j].neck - at[i].neck) * t) / 255) / 0.6, 0.3, 1)));
  // (Plain shoes: in the place of an edge, how much of each point is their sole, which the maker lays flat, as far under his ankle as his steps are kept from.)
  garment('shoes', shoes, () => 60, ([i, j, t]) => { const y = points[i][1] + ((points[j][1] - points[i][1]) * t) / 255; return Math.round(255 * clamp((-7.78 - y) / 0.2, 0, 1)); });
  return { corners, parts };
}

/** The pack: MAGIC, its head (JSON) and its tables, laid out as `forms::person::pack` puts back. */
export function packed(tables, head) {
  const json = Buffer.from(JSON.stringify(head));
  const front = Buffer.alloc((4 + json.length + 3) & ~3, 32);
  front.writeUInt32LE(front.length - 4, 0);
  json.copy(front, 4);
  let at = front.length;
  const [told, laid] = [[], []];
  for (const { name, width, bytes, numbers, corners } of tables) {
    const t = { name, at, rows: numbers.length / width, width, bytes, corners };
    told.push(t);
    at += (numbers.length * bytes);
    const column = (list) => {
      let [above, newest] = [0, 0];
      const codes = list.map((n) => {
        if (corners) { const c = newest - n; if (c === 0) newest++; return c & 0xffff; }
        const d = bytes === 1 ? (n - above) & 255 : ((n - above) << 16) >> 16;
        above = n;
        return bytes === 1 ? d : ((d << 1) ^ (d >> 31)) & 0xffff;
      });
      laid.push(Buffer.from(codes.map((c) => c & 255)));
      if (bytes === 2) laid.push(Buffer.from(codes.map((c) => c >> 8)));
    };
    if (corners) column(numbers);
    else for (let c = 0; c < width; c++) column(numbers.filter((_, i) => i % width === c));
  }
  const top = Buffer.from(JSON.stringify({ size: at, tables: told.map(({ name: _, ...t }) => t) }));
  const start = Buffer.alloc(8);
  start.writeUInt32LE(0x4b434150, 0);
  start.writeUInt32LE(top.length, 4);
  return zlib.gzipSync(Buffer.concat([start, top, front, ...laid]), { level: 9 });
}

export function cut(data) {
  const all = read(data);
  const { corners, parts } = drawn(all);
  const list = joints();
  const kept = [...new Set([...corners.flatMap((c) => [c[0], c[1]]), ...list.flatMap((j) => j.cubes.flatMap((c) => all.groups[c]))])].sort((a, b) => a - b);
  const now = new Map(kept.map((i, k) => [i, k]));
  // (The corners in the order the triangles first meet them, as the pack's own way of laying them out asks.)
  const order = new Map();
  for (const [, t] of parts) for (const c of t.flat()) if (!order.has(c)) order.set(c, order.size);
  const own = [...order.keys()].map((c) => { const [a, b, ...rest] = corners[c]; return [now.get(a), now.get(b), ...rest]; });
  const number = new Map(list.map((j, k) => [j.name, k]));
  const held = kept.map((i) => {
    const top = [...all.bones[i]].sort((a, b) => b[1] - a[1]).slice(0, 4);
    const sum = top.reduce((s, t) => s + t[1], 0) || 1;
    const w = top.map((t) => Math.round((t[1] / sum) * 255));
    w[0] += 255 - w.reduce((s, x) => s + x, 0);
    return [0, 1, 2, 3].map((k) => [top[k] ? number.get(top[k][0]) : 0, w[k] ?? 0]);
  });
  const whole = (list) => kept.flatMap((i) => list[i].map((v) => Math.round(v * UNITS)));
  let from = 0;
  const head = {
    units: UNITS,
    joints: list.map((j) => ({ ...j, cubes: j.cubes.map((c) => all.groups[c].map((i) => now.get(i))) })),
    parts: parts.map(([name, t]) => { const p = { name, from, count: t.length * 3 }; from += p.count; return p; }),
    shapes: SHAPES.map((s) => s.replace(/^.*\//, '')),
    points: kept.length, corners: own.length,
  };
  const i16 = (name, width, numbers) => ({ name, width, bytes: 2, numbers });
  const u8 = (name, width, numbers) => ({ name, width, bytes: 1, numbers });
  const tables = [
    i16('at', 3, whole(all.points)), u8('joints', 4, held.flatMap((h) => h.map((x) => x[0]))), u8('shares', 4, held.flatMap((h) => h.map((x) => x[1]))),
    i16('between', 2, own.flatMap((c) => c.slice(0, 2))), u8('drawn', 5, own.flatMap((c) => c.slice(2))),
    { name: 'triangles', width: 1, bytes: 2, corners: true, numbers: parts.flatMap(([, t]) => t.flat()).map((c) => order.get(c)) },
    ...SHAPES.map((s) => i16(s, 3, whole(all.shape(s)))),
  ];
  return { file: packed(tables, head), head, kept, all, own, parts };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const [data, to = 'forms/src/person/made/body.pack'] = process.argv.slice(2);
  const { file, head } = cut(data);
  fs.writeFileSync(to, file);
  console.log(`${to}: ${(file.length / 1024).toFixed(0)} KB; ${head.points} points, ${head.corners} corners, ${head.parts.map((p) => `${p.name} ${p.count / 3}`).join(', ')} triangles, ${head.joints.length} joints, ${head.shapes.length} shapes`);
}
