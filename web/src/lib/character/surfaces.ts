// What a character's feet and hands come down on (docs/CHARACTER_PLAN.md): what people built where he is on it, else the
// world's ground by its biome and look, under whatever lies on it now (snow, ice, standing water). It decides what is
// heard (lib/ambience/foley.ts) and what is thrown up or left behind (effects.ts). Pure.
import type { Biome, Variant } from '@stargate/shared';
import type { SurfaceKind } from './cues.ts';
import type { Ground, Place } from './ground.ts';

/** The ground of a world now: how wet it is, how much snow lies on it, how full its hollows are, 0 to 1 each, and how frozen. */
export type Under = { biome: Biome; variant: Variant; wet: number; snow: number; puddles: number; ice: number };

const BY_BIOME: Record<Biome, SurfaceKind> = {
  desert: 'sand', forest: 'leaves', jungle: 'leaves', plains: 'grass', ice: 'ice', beach: 'sand', volcanic: 'ash', rocky: 'gravel', crystal: 'crystal', swamp: 'mud',
  savanna: 'grass', taiga: 'leaves', tundra: 'moss', mediterranean: 'gravel', fungal: 'moss', frond: 'leaves', lantern: 'mud',
  heath: 'grass', saltflat: 'salt', geothermal: 'gravel', floaters: 'soil', spires: 'soil', undersea: 'seabed', cavern: 'rock', icecave: 'ice',
};
/** A look whose ground is not its biome's. */
const BY_LOOK: Partial<Record<Variant, SurfaceKind>> = { canyon: 'rock', cliffs: 'gravel', lava: 'rock', winter: 'snow', snowbound: 'snow', polar: 'snow', glacier: 'snow', lakes: 'mud', bog: 'mud', mirror: 'puddle', lichen: 'rock', dry: 'soil', reef: 'rock' };

/** The bare ground of a world. */
export const groundKind = (biome: Biome, variant?: Variant): SurfaceKind => (variant && BY_LOOK[variant]) ?? BY_BIOME[biome];

/** What is under a foot at a place, his feet there; `under` null: Earth's gate room. `pooled`: whether water stands just there. */
export function surfaceKind(g: Ground, at: Place, under: Under | null, pooled: boolean): { kind: SurfaceKind; wet: number } {
  const raised = at.y > g.earth(at.x, at.z) + 0.06;
  if (raised || g.footing === 'floor') return { kind: g.footing === 'sgc' ? 'grating' : g.footing === 'ramp' ? 'slab' : 'concrete', wet: under?.wet ?? 0 };
  if (!under) return { kind: 'concrete', wet: 0 };
  const bare = groundKind(under.biome, under.variant);
  if (under.biome === 'undersea') return { kind: 'seabed', wet: 1 };
  if (under.snow > 0.22) return { kind: 'snow', wet: 0 };
  if (pooled) return { kind: under.ice > 0.6 ? 'ice' : 'puddle', wet: 1 };
  return { kind: bare, wet: under.wet };
}
/** What a hand holds on to. */
export const gripKind = (g: Ground): SurfaceKind => (g.footing === 'sgc' ? 'steel' : 'slab');
