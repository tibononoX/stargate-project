// The land up close's salts (docs/LAND_UP_CLOSE_PLAN.md, the owner's D5; docs/terrain/8-9-seeds-3d.md: 2090 to 2099 are its own): each place's
// hashes for one rule only, written nowhere else (test/landSalts.test.ts).
export const SALTS = {
  /** Mountains' features: cirques, cones, cornices, avalanche paths. */
  features: 2090,
  /** Plants' patches, the ages of their stands, tree islands. */
  patches: 2091,
  /** Dry lands' bands and spots. */
  dryland: 2092,
  /** The ground's choosing field (cover.ts). */
  choice: 2093,
  /** Each tree's place, size, kind and order (treePlaces.ts). */
  trees: 2094,
  /** Each rock's, bush's and stump's, then each fern's, flower's and stone's, the same (thingPlaces.ts). */
  things: 2096,
  smalls: 2097,
} as const;
