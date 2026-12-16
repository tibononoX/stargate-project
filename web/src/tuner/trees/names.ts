// A species' names (docs/seeded-trees-plan/03-colours-glow-and-names.md, "Names"): a scientific one, an invented genus and what sets it most apart from its
// world's others in Latin, and a plain one, the same in English; both true of it, from the seed alone. Kin share a genus: one form, one make of leaf. Every genus
// below was looked up, each stem with each ending, in the index of the world's real ones (GBIF, 2026-12-16: 11 of 770 were real; their stems left out), and
// read for rude words in some twelve languages. Once players have scanned one, these lists stay as they are: another list renames the worlds. Pure.
import { stream } from './growth.ts';
import type { Form, Species } from './species.ts';

/** The genera's stems; their endings by form, all feminine, as Latin's trees are (a palm's, a tree fern's, a forked tree's looked up as the others, the same day: 2 of 352 were real, both of an ending left out). */
export const STEMS = 'avel brem hask selv lorm tarn zeph gorv morv vorn fenn kelv orsk tolv dorv jorl thalv quer ister velk narv saev drav ekhel fyrl galv hest ilv jask korv lysk maern nolv ostr pyrl quel ravv sorn tesk umbr valk yelv zarn belv corm dask elv farn grev imr jarv kesk mirv neld oldr pelv skarv torv ulv verd wisk yst zorl cresk esk gresk harl ingr jeld kald lisk norv orl silv tarv undr vesk ysm zeld askel bolv thern tilv oskel dralv vask lorv stelv'.split(' ');
export const ENDINGS = { broad: 'ora', column: 'essa', flat: 'ara', giant: 'anda', small: 'ella', spire: 'issa', palm: 'una', fern: 'ossa', forked: 'ica' } as const;
const NOUN: Record<Form, string> = { broad: 'broadwood', column: 'column', flat: 'umbrella', giant: 'giant', small: 'dwarfwood', spire: 'spire', palm: 'palm', fern: 'treefern', forked: 'spearwood' };

const clamp = (x: number, a = 0, b = 1) => Math.min(b, Math.max(a, x));
type Trait = readonly [latin: string, plain: string, strength: number];
/** What one would notice of it, the strongest first: how far each is from the usual, 0 to some 1. */
export function traitsOf(s: Species): Trait[] {
  const { genes: g, matter: m, colours: c } = s, l = m.leaf, slim = g.foot / (0.0105 * g.tall ** 1.25), blade = l.long / (l.leaflets ? 2.4 : 1);
  const all: Trait[] = [
    ['sanguinea', 'Blood', c.guise === 'red' ? 1.2 : 0],
    ['argentea', 'Silver', c.guise === 'silver' ? 1.15 : 0],
    ['glauca', 'Blue-grey', c.guise === 'wax' ? 1 : 0],
    ['pendula', 'Weeping', g.riseSide < -0.07 ? 1.1 : 0],
    ['multicaulis', 'Manystem', g.stems > 1 ? 1.05 : 0],
    ['longifolia', 'Longneedle', l.needles?.make === 'tuft' ? clamp((l.needles.needle - 0.07) / 0.06, 0, 1.05) : 0],
    ['mollis', 'Softneedle', l.needles?.make === 'knot' ? 0.95 : 0],
    ['squamata', 'Scaly', l.needles?.make === 'cord' ? 1.02 : 0],
    ['penicillata', 'Brush', l.needles?.make === 'tuft' ? 0.55 : 0],
    ['cristata', 'Curtained', s.build.as === 'spire' ? clamp((s.build.spire.hang - 0.45) / 0.45) : 0],
    ['flabellata', 'Fan', s.matter.frond?.make === 'fan' ? 1.04 : 0],
    ['plumosa', 'Plumed', s.matter.frond?.make === 'feather' ? 0.5 + 0.4 * s.matter.frond.droop : 0],
    ['inclinata', 'Leaning', s.build.as === 'plume' ? clamp((s.build.plume.lean - 0.12) / 0.14) : 0],
    ['annulata', 'Ringed', m.bark.rings ? 0.35 + 0.3 * m.bark.rings[1] : 0],
    ['vestita', 'Skirted', s.matter.frond ? clamp(s.matter.frond.skirt / 12) : 0],
    ['ventricosa', 'Bottle', g.bottle ? 1.12 : 0],
    ['grallatoria', 'Stilted', g.stilts ? 1.08 : 0],
    ['alata', 'Plank-rooted', g.planks ? 0.75 : 0],
    ['papyrifera', 'Paperbark', m.bark.kind === 'paper' ? 0.95 : 0],
    ['decorticans', 'Peeling', m.bark.kind === 'shedding' ? 0.85 : 0],
    ['tessellata', 'Chequered', m.bark.kind === 'plated' ? 0.5 + 0.3 * m.bark.furrow : 0],
    ['rimosa', 'Furrowed', m.bark.kind === 'ridged' ? clamp(m.bark.furrow - 0.35, 0, 0.6) : 0],
    ['rutila', 'Red-autumn', s.habit === 'cold' && c.autumn === 'red' ? 0.9 : 0],
    ['marcescens', 'Rustleaf', c.held ? 0.7 : 0],
    ['sempervirens', 'Everleaf', !l.needles && s.habit === 'keeps' ? 0.35 : 0],
    ['pinnata', 'Feather', l.leaflets ? 0.8 : 0],
    ['lobata', 'Lobed', l.lobes ? 0.8 : 0],
    ['serrata', 'Sawleaf', l.teeth ? 0.4 + 2 * l.teeth : 0],
    ['acuminata', 'Longtip', l.tip > 0.7 ? l.tip - 0.25 : 0],
    ['macrophylla', 'Bigleaf', clamp((blade - 0.09) / 0.12, 0, 1.1)],
    ['microphylla', 'Smallleaf', l.needles ? 0 : clamp((0.055 - blade) / 0.035, 0, 1.1)],
    ['angustifolia', 'Narrowleaf', l.needles ? 0 : clamp((0.36 - l.ratio) / 0.2)],
    ['latifolia', 'Wideleaf', l.leaflets ? 0 : clamp((l.ratio - 0.6) / 0.2)],
    ['crassifolia', 'Thickleaf', l.needles ? 0 : clamp((l.mass - 150) / 80)],
    ['suberosa', 'Corky', m.bark.kind === 'corky' ? 0.8 : 0],
    ['laevis', 'Smooth', m.bark.kind === 'smooth' ? 0.6 : 0],
    ['tortuosa', 'Twisted', clamp((g.wander - 0.3) / 0.15 + g.crook - 0.4)],
    ['robusta', 'Stout', clamp((slim - 1.35) / 0.7)],
    ['gracilis', 'Slender', 0.7 * clamp((0.8 - slim) / 0.35)],
    ['patula', 'Spreading', s.form === 'flat' ? 0 : clamp((g.wide / g.tall - 0.85) / 0.4)],
    ['nigra', 'Black', clamp((-c.shade.light - 0.06) / 0.14)],
    ['pallida', 'Pale', clamp((c.shade.light - 0.06) / 0.1)],
    ['flavescens', 'Tawny', clamp((-c.shade.hue - 5) / 8)],
    ['praecox', 'Early', s.habit === 'keeps' ? 0 : clamp((s.early - 0.4) / 0.9)],
    ['tardiva', 'Late', s.habit === 'keeps' ? 0 : clamp((-s.early - 0.4) / 0.9)],
    // (Always one left, for a world's plainest.)
    ['excelsa', 'Tall', clamp(g.tall / 60)],
    ['communis', 'Common', 0.02],
    ['vulgaris', 'Plain', 0.01],
  ];
  return all.filter(([, , k]) => k > 0).sort((a, b) => b[2] - a[2]);
}

export type Name = { latin: string; plain: string };
/** The names of a world's species, in their order: the first comer takes a name; the next of its kin, its next trait; its traits all taken, another genus. */
export function namesOf(species: readonly Species[], world: number): Name[] {
  const taken = new Set<string>();
  return species.map((s) => {
    const l = s.matter.leaf, kin = s.matter.frond ? { feather: 7, lace: 8, fan: 9, sword: 10 }[s.matter.frond.make] : l.needles ? { comb: 3, tuft: 4, knot: 5, cord: 6 }[l.needles.make] : l.leaflets ? 2 : l.lobes ? 1 : 0, traits = traitsOf(s);
    for (let again = 0; ; again++) {
      const r = stream(Math.imul(world + 1, 7919) + again * 31, 17 + 8 * kin + Object.keys(NOUN).indexOf(s.form));
      const stem = STEMS[Math.floor(r() * STEMS.length)]!, genus = stem[0]!.toUpperCase() + stem.slice(1) + ENDINGS[s.form];
      for (const [latin, english] of traits) {
        const name = { latin: `${genus} ${latin}`, plain: `${english} ${s.form === 'broad' && s.matter.leaf.needles ? 'needlewood' : NOUN[s.form]}` };
        // (The plain one too is one species' alone; only where every trait is taken does another genus share it.)
        if (taken.has(name.latin) || (again === 0 && taken.has(name.plain))) continue;
        taken.add(name.latin).add(name.plain);
        return name;
      }
    }
  });
}
