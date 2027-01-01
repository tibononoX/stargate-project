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
export const KINDS = ['skin', 'lips', 'brows', 'hair', 'white', 'iris', 'shirt', 'shorts', 'shoes', 'glove', 'lash'];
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
  // (The mouth's corners up 3 mm: at rest, not sad, as MakeHuman's droop.)
  for (const p of points) {
    const near = Math.exp(-(((Math.abs(p[0]) - 0.255) / 0.09) ** 2 + ((p[1] - 6.61) / 0.09) ** 2 + ((p[2] - 1.41) / 0.12) ** 2));
    p[1] += 0.03 * near;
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

const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a) => { const l = Math.sqrt(dot(a, a)) || 1; return a.map((v) => v / l); };
/** How shut in each of these points is (0 open, 255 shut): so many ways out of it, how soon each meets the body or an eye, within `FAR` dm. */
function shut({ points, faces }, which) {
  const [FAR, WAYS] = [0.45, 48];
  const triangles = ['body', 'helper-l-eye', 'helper-r-eye'].flatMap((g) => faces.get(g)).flatMap((f) => [[f[0], f[1], f[2]], [f[0], f[2], f[3] ?? f[2]]]).filter((t) => t[1] !== t[2]);
  const out = points.map(() => [0, 0, 0]);
  const solid = triangles.map((t) => {
    const [a, b, c] = t.map((i) => points[i]);
    const [u, v] = [sub(b, a), sub(c, a)];
    const n = cross(u, v);
    for (const i of t) out[i] = out[i].map((x, k) => x + n[k]);
    const at = [0, 1, 2].map((k) => (a[k] + b[k] + c[k]) / 3);
    return { a, u, v, at, r: Math.max(...[a, b, c].map((p) => Math.hypot(...sub(p, at)))) };
  });
  // (Each triangle under the cell its middle is in; none is as large as one.)
  const cell = (p, by = [0, 0, 0]) => p.map((v, k) => Math.floor(v / FAR) + by[k]).join();
  const cells = new Map();
  for (const s of solid) { const key = cell(s.at); if (cells.has(key)) cells.get(key).push(s); else cells.set(key, [s]); }
  const ROUND = [-1, 0, 1].flatMap((x) => [-1, 0, 1].flatMap((y) => [-1, 0, 1].map((z) => [x, y, z])));
  const shares = new Map();
  for (const i of which) {
    const n = unit(out[i]);
    const from = points[i].map((v, k) => v + 0.006 * n[k]);
    const near = [];
    for (const by of ROUND)
      for (const s of cells.get(cell(from, by)) ?? []) {
        const to = sub(s.at, from);
        const far = dot(to, to);
        if (far < (FAR + s.r) ** 2 && dot(to, n) > -s.r) near.push({ ...s, to, far, rr: s.r * s.r });
      }
    const side = unit(cross(n, Math.abs(n[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0]));
    const up = cross(n, side);
    let sum = 0;
    for (let w = 0; w < WAYS; w++) {
      // (More of them straight out, as the light that falls there counts.)
      const [r, turn] = [Math.sqrt((w + 0.5) / WAYS), w * 2.399963];
      const d = [0, 1, 2].map((k) => r * Math.cos(turn) * side[k] + r * Math.sin(turn) * up[k] + Math.sqrt(1 - r * r) * n[k]);
      let met = FAR;
      for (const { a, u, v, to, far, rr } of near) {
        const along = to[0] * d[0] + to[1] * d[1] + to[2] * d[2];
        if (far - along * along > rr) continue;
        const p = cross(d, v), det = dot(u, p);
        if (Math.abs(det) < 1e-9) continue;
        const s = sub(from, a), x = dot(s, p) / det;
        if (x < 0 || x > 1) continue;
        const q = cross(s, u), y = dot(d, q) / det;
        if (y < 0 || x + y > 1) continue;
        const t = dot(v, q) / det;
        if (t > 1e-4 && t < met) met = t;
      }
      sum += 1 - met / FAR;
    }
    shares.set(i, Math.round((255 * sum) / WAYS));
  }
  return shares;
}

/** Everything drawn: its corners (two points of MakeHuman's and the share between them; how far out of them, m/10,000; what it is of, what past its edge, how far inside that; how red it is, how much
 *  beard grows there, how shut in it is), its triangles by part. */
export function drawn(all) {
  const { points, faces, groups, bones } = all;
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
  const HAIR = [[-0.7, 6.6], [0, 6.78], [0.3, 7.02], [0.4, 7.05], [0.8, 7.12], [0.9, 7.25], [1, 7.72], [1.12, 7.95], [1.4, 8.02]];
  const hairline = (z) => { const k = HAIR.findIndex((h) => h[0] > z); if (k <= 0) return HAIR.at(k === 0 ? 0 : -1)[1]; const [a, b] = [HAIR[k - 1], HAIR[k]]; return a[1] + ((b[1] - a[1]) * (z - a[0])) / (b[0] - a[0]); };
  // (How far past the hair's edge, dm: under its line, or by an ear, which it goes round.)
  const bald = ([x, y, z]) => { const steep = (hairline(z + 0.02) - hairline(z - 0.02)) / 0.04; return Math.max((hairline(z) - y) / Math.hypot(1, steep), 0.5 - Math.hypot((z - 0.52) / 0.9, y - 7.14)); };
  // (How far past a fingerless glove a point of a hand is, dm: beyond the middle of its finger's first piece, the thumb's second.)
  const HANDS = /Hand|Thumb|Finger|Index|Middle|Ring|Little/;
  const fingers = SIDES.map(([s]) => [1, 2, 3, 4, 5].map((k) => { const [a, b] = k === 1 ? [2, 3] : [1, 2]; return [middle(`joint-${s}-finger-${k}-${a}`), middle(`joint-${s}-finger-${k}-${b}`)]; }));
  const gloved = (i) => {
    const which = [/Thumb/, /Index/, /Finger|Middle/, /Ring/, /Little/].map((re) => share(i, re));
    const k = which.indexOf(Math.max(...which));
    if (which[k] < 0.3) return -0.3;
    const line = fingers[points[i][0] >= 0 ? 0 : 1][k];
    return along(line, points[i]) - 0.6 * Math.hypot(...sub(line[1], line[0]));
  };
  const paint = (i) => {
    const [x, y, z] = points[i];
    const [ex, ey, ez] = eyes[0];
    const X = Math.abs(x);
    const spots = [
      ['lash', (Math.hypot(...sub(points[i], X === x ? eyes[0] : eyes[1])) - 0.1815) / 0.01, 0.01, z > ez + 0.08 && y > ey + 0.012 && y < ey + 0.075],
      ['lips', Math.hypot(X / 0.25, (y - 6.605) / (y > 6.605 ? 0.1 : 0.115)) - 1, 0.1, z > 1.1],
      ['brows', Math.hypot((X - ex - 0.02) / 0.21, (y - ey - 0.2 + 1.2 * Math.max(0, X - ex - 0.05) ** 2) / 0.052) - 1, 0.05, z > 0.8],
      // (The hair's edge: over the forehead, down before the ears, round to the nape.)
      ['hair', bald(points[i]) / 0.3, 0.3, y > 6.3 && share(i, /head/) > 0.4],
      ['glove', gloved(i) / 0.3, 0.3, share(i, HANDS) > 0.02],
    ].filter((s) => s[3]);
    spots.sort((a, b) => a[1] * a[2] - b[1] * b[2]);
    return spots.length ? spots[0] : ['skin', 9, 1];
  };
  // How red he is there (cheeks, nose, ears, knuckles, finger tips), how much beard grows, how shut in the place is.
  const seen = [...new Set(faces.get('body').flat())].filter((i) => !hidden[i]);
  const dim = shut(all, [...seen.filter((i) => share(i, /head|jaw|neck|Lid|Eye/) > 0.3 || share(i, HANDS) > 0.3), ...SIDES.flatMap(([s]) => [...new Set(faces.get(`helper-${s}-eye`).flat())])]);
  const nose = seen.filter((i) => points[i][1] > 6.7 && points[i][1] < 7.1 && Math.abs(points[i][0]) < 0.1).reduce((a, i) => (points[i][2] > points[a][2] ? i : a));
  const by = (p, q, r) => Math.exp(-(p.reduce((s, v, k) => s + ((v - q[k]) / r[k]) ** 2, 0)));
  const knuckles = SIDES.flatMap(([s]) => [2, 3, 4, 5].flatMap((k) => [1, 2, 3].map((n) => middle(`joint-${s}-finger-${k}-${n}`))));
  const tones = (i) => {
    const [x, y, z] = points[i];
    const p = [Math.abs(x), y, z];
    const face = share(i, /head|jaw|Lid|Eye/);
    const cheek = by(p, [0.46, 6.93, 1.2], [0.22, 0.2, 0.4]);
    const red = face > 0.3 ? 0.3 * cheek + 0.35 * by(p, points[nose], [0.16, 0.14, 0.3]) + 0.5 * clamp((p[0] - 0.74) / 0.08, 0, 1) * (Math.abs(y - 7.1) < 0.4 ? 1 : 0) + 0.25 * by(p, [0, 6.3, 1.3], [0.2, 0.15, 0.4])
      : share(i, HANDS) > 0.3 ? knuckles.reduce((m, k) => Math.max(m, 0.5 * by(points[i], k, [0.12, 0.12, 0.12])), 0) : 0;
    // (Under a line from the ear to the nose, over the throat; not under the nose's own sides.)
    const over = 6.62 + 0.28 * clamp((p[0] - 0.2) / 0.55, 0, 1) + (p[0] < 0.22 && z > 1.2 ? 0.14 : 0);
    const beard = face > 0.3 ? clamp((over - y) / 0.14, 0, 1) * clamp((y - 6.02) / 0.2, 0, 1) * clamp((z - 0.35) / 0.3, 0, 1) : 0;
    return [red, beard].map((v) => Math.round(255 * clamp(v, 0, 1))).concat(dim.get(i) ?? 0);
  };
  const skin = points.map((_, i) => {
    const [what, off, wide] = paint(i);
    const out = what === 'hair' ? 90 * clamp(-off * 1.2, 0, 1) : what === 'glove' ? 14 * clamp(0.5 - off * 4, 0, 1) : 0;
    return [i, i, 0, Math.round(out), kind('skin'), kind(what), Math.round(clamp(127.5 + (off * wide * 127.5) / 0.12, 0, 255)), ...tones(i)];
  });
  // (By what a set of clothes leaves out of him: under the uniform, only his head and his hands, with what of the wrists goes up a sleeve.)
  const REGIONS = [['head', (i) => points[i][1] > 5 && Math.abs(points[i][0]) < (points[i][1] > 6 ? 9 : 0.72)], ['hands', (i) => points[i][1] < 5 && (share(i, HANDS) > 0.02 || share(i, /Twist/) > 0.5)], ['arms', (i) => at[i].arm > -0.5], ['legs', () => true]];
  const shown = faces.get('body').filter((f) => !f.every((i) => hidden[i]));
  const region = (f) => REGIONS.find(([, is]) => f.every(is))?.[0];
  for (const [name] of REGIONS) parts.push([name, shown.filter((f) => region(f) === name).flatMap(three).map((t) => t.map((i) => corner(skin[i])))]);
  // His eyes: white, the iris past an edge at so much of a turn from ahead.
  const eye = SIDES.flatMap(([s], k) => {
    const round = faces.get(`helper-${s}-eye`);
    const way = (i) => unit(sub(points[i], eyes[k]));
    const target = unit(sub(middle(`joint-${s}-eye-target`), eyes[k]));
    // (The ring round the very middle, where MakeHuman has no point: one is put there, between two that face each other.)
    const ring = [...new Set(round.flat())].filter((i) => dot(way(i), target) > Math.cos(0.3));
    const ahead = unit(ring.reduce((sum, i) => sum.map((v, c) => v + way(i)[c]), [0, 0, 0]));
    const turn = (i) => Math.atan2(way(i)[1] - ahead[1], way(i)[0] - ahead[0]);
    ring.sort((a, b) => turn(a) - turn(b));
    const at = (i) => corner([i, i, 0, 0, kind('white'), kind('iris'), Math.round(clamp(127.5 + (Math.acos(clamp(dot(way(i), ahead), -1, 1)) - 0.42) * 150, 0, 255)), 0, 0, dim.get(i)]);
    const pole = corner([ring[0], ring[ring.length / 2], 128, 3, kind('white'), kind('iris'), Math.round(127.5 - 0.42 * 150), 0, 0, dim.get(ring[0])]);
    return [...round.filter((f) => !f.every((i) => ring.includes(i))).flatMap(three).map((t) => t.map(at)), ...ring.map((i, n) => [pole, at(i), at(ring[(n + 1) % ring.length])])];
  });
  parts.push(['eyes', eye]);

  // The garments: the suit cut where each ends (the shirt never from the body itself, which would show through it), laid so far out; its edge turned in, so that it is seen to be cloth.
  const garment = (name, past, far, edge = () => 255) => {
    const of = (i, j, t) => (t <= 0 || i === j ? [i, i, 0] : [i, j, t]);
    const cut = (i, j) => { const [a, b] = i < j ? [i, j] : [j, i]; const t = Math.round((255 * past(a)) / (past(a) - past(b))); return t >= 255 ? [b, b, 0] : of(a, b, t); };
    const [list, edges] = [[], new Map()];
    const out = ([i, j, t]) => Math.round(far(i) + ((far(j) - far(i)) * t) / 255);
    const put = (t) => {
      const c = t.map((p) => corner([...p, out(p), kind(name), kind(name), edge(p), 0, 0, 0]));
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
      const [a0, b0, a1, b1] = [[a, out(a)], [b, out(b)], [a, 10], [b, 10]].map(([p, o]) => corner([...p, o, kind(name), kind(name), edge(p), 0, 0, 0]));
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
  const json = Buffer.isBuffer(head) ? head : Buffer.from(JSON.stringify(head));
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
    i16('between', 2, own.flatMap((c) => c.slice(0, 2))), u8('drawn', 8, own.flatMap((c) => c.slice(2))),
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
