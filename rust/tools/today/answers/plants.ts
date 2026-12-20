// Today's plants among the things (camera/things.ts PLANTS: the flora's grown ones, trees/kinds.ts by trees/make.ts's makers). Two things written:
// `plants.jsonl`: what each model tells of itself in full and at its middle level (how many numbers, each column's sum, a number made of all its bytes,
// eight corners whole), its bounds, its crown, how many times smaller it is drawn; and `rust/forms/src/flora/kinds.rs`: each plant's maker, its seed and
// its numbers, read off today's own text so that none is typed by hand.
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { ballOf, KINDS as THINGS, PLANTS, plantOf, scaleOf, thingMesh, type Plant } from '../../../../web/src/tuner/camera/things.ts';
import { BIG, classOf, ROOMS, SIZED, wideOf } from '../../../../web/src/tuner/camera/thingPlaces.ts';
import { STRIDE } from '../../../../web/src/tuner/trees/make.ts';
import { KINDS as FLORA, type Look } from '../../../../web/src/tuner/trees/kinds.ts';
import { meanLeafOf, pictureLook, plantLooks, speckLooks } from '../../../../web/src/tuner/camera/plants.ts';
import { formsOf } from '../../../../web/src/tuner/camera/forms.ts';
import type { Out } from './out.ts';

const fnv = (bytes: Uint8Array) => {
  let h = 0x811c9dc5;
  for (const b of bytes) h = Math.imul(h ^ b, 0x01000193) >>> 0;
  return h;
};
function told(a: Float32Array) {
  const sums = new Array<number>(STRIDE).fill(0);
  for (let i = 0; i < a.length; i++) sums[i % STRIDE]! += a[i]!;
  const corners = a.length / STRIDE;
  const some = corners ? Array.from({ length: 8 }, (_, k) => Math.floor((k * (corners - 1)) / 7)).map((c) => Array.from(a.subarray(c * STRIDE, (c + 1) * STRIDE))) : [];
  return { n: a.length, sums, hash: fnv(new Uint8Array(a.buffer, a.byteOffset, a.byteLength)), some };
}

const MAKERS = ['bamboo', 'beads', 'bracken', 'bush', 'cactus', 'conifer', 'domes', 'flower', 'lilies', 'log', 'matStone', 'mound', 'mushrooms', 'palm', 'pads', 'pencils', 'runners', 'stalks', 'stump', 'tuft', 'twiggy', 'wrack', 'witnessBroadleaf'];
type Call = { maker: string; seed: number; o: Record<string, unknown> };

/** Each kind's grown age as its maker is called: today's kinds, their makers swapped for ones that say what they were asked. */
async function calls(top: string): Promise<Record<string, Call>> {
  const trees = join(top, 'web/src/tuner/trees');
  const make = pathToFileURL(join(trees, 'make.ts')).href;
  const text = readFileSync(join(trees, 'kinds.ts'), 'utf8').replace(
    /^import \{[^}]*\} from '\.\/make\.ts';$/m,
    `import { BARK, LEAF, LEAF2, MAT, TUFT, type Broadleaf, type Conifer, type Tree } from '${make}';\n` +
      `const said = (maker: string) => (seed: number, o: unknown) => ({ maker, seed, o }) as unknown as never;\n` +
      MAKERS.map((m) => `const ${m} = said('${m}');`).join('\n') +
      `\nconst treeOf = (grow: () => unknown, ..._: unknown[]) => grow() as unknown as Tree;`,
  );
  if (!text.includes("said('bush')")) throw new Error('kinds.ts: its makers are imported another way now');
  const file = join(top, 'rust/out/kinds-said.ts');
  writeFileSync(file, text);
  const { KINDS } = (await import(pathToFileURL(file).href)) as { KINDS: Record<string, { ages: (() => unknown)[] }> };
  return Object.fromEntries(Object.entries(PLANTS).map(([kind, name]) => [kind, KINDS[name]!.ages[1]!() as Call]));
}

// ------------------------------------------------------------------------------------------------ the Rust's numbers

const snake = (n: string) => n.replace(/[A-Z]/g, (c) => `_${c.toLowerCase()}`);
const num = (v: number) => (Number.isInteger(v) ? `${v}.0` : String(v));
const v3 = (v: readonly number[]) => `[${v.map(num).join(', ')}]`;
/** What each maker's numbers are, by name: those it may leave out; those that are yes or no; a form by name. */
const SHAPES: Record<string, { name: string; maybe: string[]; flags: string[]; forms?: Record<string, string> }> = {
  bush: { name: 'Bush', maybe: [], flags: [] },
  palm: { name: 'Palm', maybe: ['barkMat', 'lean', 'skirt'], flags: [] },
  flower: { name: 'Flower', maybe: ['upright'], flags: [], forms: { cup: 'Head::Cup', spike: 'Head::Spike', umbel: 'Head::Umbel', globe: 'Head::Globe' } },
  mushrooms: { name: 'Mushrooms', maybe: [], flags: [], forms: { dome: 'Cap::Dome', plate: 'Cap::Plate', funnel: 'Cap::Funnel' } },
  stump: { name: 'Stump', maybe: [], flags: [] },
  tuft: { name: 'Tuft', maybe: ['dead', 'deadCol', 'stems', 'stemHigh', 'patch', 'mat', 'head', 'headLong', 'headWide', 'clumps', 'stemThick', 'nod'], flags: [] },
  domes: { name: 'Domes', maybe: [], flags: [] },
  twiggy: { name: 'Twiggy', maybe: ['barkMat', 'leaves', 'leafLong', 'leafMat', 'trunk', 'trunkR', 'tips', 'along', 'droop'], flags: ['straight', 'ball'] },
  mound: { name: 'Mound', maybe: [], flags: [] },
  log: { name: 'Log', maybe: ['barkMat', 'antlers'], flags: ['mossy'] },
  bracken: { name: 'Bracken', maybe: [], flags: [] },
  beads: { name: 'Beads', maybe: [], flags: [] },
  lilies: { name: 'Lilies', maybe: [], flags: [] },
  stalks: { name: 'Stalks', maybe: ['blades', 'every', 'head', 'headLong', 'headWide', 'club', 'mop', 'straw'], flags: [] },
  pencils: { name: 'Pencils', maybe: [], flags: [] },
};
const ROSETTE = { name: 'Rosette', maybe: ['stalk', 'thick', 'hang'], flags: ['stiff'] };
/** A maker's numbers as the Rust writes them: each by its name, what may be left out said so, the rest as they are when not said. */
function written(o: Record<string, unknown>, shape: { name: string; maybe: string[]; flags: string[]; forms?: Record<string, string> }, where: string): string {
  const parts = Object.entries(o).map(([k, v]) => {
    const some = (s: string) => (shape.maybe.includes(k) ? `Some(${s})` : s);
    if (k === 'form' && shape.forms) return `form: ${shape.forms[v as string] ?? ''}`;
    if (k === 'crown' || k === 'skirt') return `${k}: ${some(written(k === 'skirt' ? { ...(o.crown as object), ...(v as object) } : (v as Record<string, unknown>), ROSETTE, `${where}.${k}`))}`;
    if (shape.flags.includes(k)) return `${snake(k)}: ${v ? 'true' : 'false'}`;
    if (typeof v === 'number') return `${snake(k)}: ${some(num(v))}`;
    if (Array.isArray(v) && typeof v[0] === 'number') return `${snake(k)}: ${some(v3(v as number[]))}`;
    if (Array.isArray(v) && Array.isArray(v[0])) return `${snake(k)}: [${(v as number[][]).map(v3).join(', ')}]`;
    throw new Error(`${where}: ${k} is told in a way the Rust has no word for (${JSON.stringify(v)})`);
  });
  return `${shape.name} { ${parts.join(', ')}, ..Default::default() }`;
}

/** A moment of a plant's year as the Rust writes it. */
const look = (l: Look) => {
  const bit = (b: Look['bloom']) => (b ? `Some((${v3(b.colour)}, ${num(b.share)}))` : 'None');
  return `Look { tone: [${v3(l.tone[0])}, ${v3(l.tone[1])}], leaves: ${num(l.leaves)}, bloom: ${bit(l.bloom)}, fruit: ${bit(l.fruit)}, on_buds: ${l.onBuds ? 'true' : 'false'} }`;
};
/** Which of a world's flowers' colours each flowering plant takes (today's plants.ts BLOOM_OF), by its place among cup, globe, umbel, blossom. */
const BLOOM_OF: Record<string, number> = { yellow: 0, orange: 1, white: 2, spike: 1 };

export async function plants(out: Out, top: string): Promise<void> {
  const put = out.lines('plants');
  const asked = await calls(top);
  const rows: string[] = [];
  for (const kind of Object.keys(PLANTS) as Plant[]) {
    const tree = plantOf(kind), call = asked[kind]!;
    const shape = SHAPES[call.maker];
    if (!shape) throw new Error(`${kind}: made by ${call.maker}, which the Rust has not`);
    put({ kind, flora: PLANTS[kind], maker: call.maker, seed: call.seed, scale: scaleOf(kind), full: told(tree.full), mid: told(tree.mid), bark: tree.bark, crown: tree.crown, crownSize: tree.crownSize, centre: tree.centre, radius: tree.radius });
    rows.push(`        Kind { name: "${kind}", seed: ${num(call.seed)}, scale: ${num(scaleOf(kind))}, made: Made::${shape.name}(${written(call.o, shape, kind)}), year: [${(FLORA[PLANTS[kind]].year as readonly Look[]).map(look).join(', ')}], bloom: ${kind in BLOOM_OF ? `Some(${BLOOM_OF[kind]})` : 'None'} },`);
  }
  // (Their year: each one's look at some moments, in the north and half a year on, in a world's flowers' colours; their pictures' numbers then; the
  // mean of each one's leaves; the look its picture is painted in. And some worlds' flowers' colours.)
  const year = out.lines('plantYear');
  for (const seed of [3000, 114, 7]) year({ seed, blooms: formsOf(seed).blooms });
  const blooms = formsOf(3000).blooms;
  for (const phase of [0, 0.1, 0.3, 0.55, 0.8, -0.2]) {
    const [north, south] = [plantLooks(phase, blooms), plantLooks(phase + 0.5, blooms)];
    year({ phase, north, south, specks: Array.from(speckLooks(north, south)) });
  }
  for (const kind of Object.keys(PLANTS) as Plant[]) year({ kind, mean: meanLeafOf(kind), picture: pictureLook(kind, blooms) });
  // (Every kind of thing: the ball it fills, how big it is, the room a big one takes, which class its width is of at its least and at its most.)
  const say = out.lines('things');
  THINGS.forEach((kind, k) => {
    const ball = ballOf(kind), room = (BIG as readonly string[]).includes(kind) ? ROOMS[kind as (typeof BIG)[number]] : null;
    say({ kind, k, centre: ball.centre, radius: ball.radius, sized: SIZED[kind], room, classes: [0, 255].map((b) => classOf(wideOf(kind, SIZED[kind][0] + (SIZED[kind][1] * b) / 255))) });
  });
  const t = thingMesh('tuft');
  say({ kind: 'tuft model', n: t.length, hash: fnv(new Uint8Array(t.buffer, t.byteOffset, t.byteLength)) });
  const text = `//! Each plant among the things: its maker, its seed and its numbers at its grown age, and how many times smaller it is drawn than it is made
//! (today's \`camera/things.ts\` \`PLANTS\`, \`scaleOf\`; \`trees/kinds.ts\`). Written by \`tools/today/answers/plants.ts\` from today's own text: not by hand.
// (Each is told the rest as it is when not said, whether or not it leaves any out.)
#![allow(clippy::needless_update)]
use super::makers::{Bush, Cap, Domes, Flower, Head, Mushrooms, Palm, Stump, Tuft, bush, domes, flower, mushrooms, palm, stump, tuft};
use super::more::{Beads, Bracken, Lilies, Log, Mound, Pencils, Stalks, Twiggy, beads, bracken, lilies, log, mound, pencils, stalks, twiggy};
use super::parts::Rosette;
use super::year::Look;
use super::{Plant, plant_of};

/// What a plant is made by, with its numbers.
#[derive(Clone, Debug)]
pub enum Made {
${Object.values(SHAPES).map((s) => `    ${s.name}(${s.name}),`).join('\n')}
}
/// A plant: its name among the things, its maker's seed, how many times smaller it is drawn, what it is made by, its year.
#[derive(Clone, Debug)]
pub struct Kind {
    pub name: &'static str,
    pub seed: f64,
    pub scale: f64,
    pub made: Made,
    /// Its year's four moments: its spring's equinox, its summer's solstice, its autumn's equinox, its winter's solstice.
    pub year: [Look; 4],
    /// Which of its world's flowers' colours its flowers take, if any: of the cups', the globes', the umbels'.
    pub bloom: Option<usize>,
}
impl Kind {
    /// Its model, in full and at its middle level.
    pub fn plant(&self) -> Plant {
        plant_of(|l| match &self.made {
${Object.entries(SHAPES).map(([maker, s]) => `            Made::${s.name}(o) => ${maker}(self.seed, o, l),`).join('\n')}
        })
    }
}

/// All of them, in the things' own order.
#[rustfmt::skip]
pub fn kinds() -> Vec<Kind> {
    vec![
${rows.join('\n')}
    ]
}
`;
  writeFileSync(join(top, 'rust/forms/src/flora/kinds.rs'), text);
}
