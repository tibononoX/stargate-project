// Every tool of the game, for the hub to list and open.ts to open (the owner's rule, 2026-12-07: whatever tool gets made
// ends up here; test/hub.test.ts fails for a development page that isn't). Part of the tools' own code,
// which the server gives to admins only (shared tools.ts). Those under /tools are pages of their own in development too
// (web/sound.html and the others): `open` starts the same one.

export type Tool = {
  path: string;
  /** What its address needs to show something. */
  query?: string;
  name: string;
  about: string;
  /** Its glyph on the hub (the sg1Glyph font's letter). */
  glyph: string;
  /** Starts a page under /tools. */
  open?: () => Promise<unknown>;
};

/** Each tool's description: two lines on the hub at most (the owner's request, 2026-12-09), so this many characters. */
export const ABOUT = 72;

export const TOOLS: readonly { title: string; tools: readonly Tool[] }[] = [
  {
    title: 'The game',
    tools: [
      { path: '/play', name: 'Play', about: 'The gate, the DHD and everyone who is there.', glyph: 'A' },
      { path: '/tools/camera', name: 'Stargate Galaxy', about: 'Walk a whole planet, dial its gate, step through to another. A trial.', glyph: 'K', open: () => import('../tuner/cameraMain.tsx') },
      { path: '/planet', name: 'Planet editor', about: 'Your planet, or any of them for the super admin.', glyph: 'n' },
    ],
  },
  {
    // (From the galaxy down to one place on one world.)
    title: 'Worlds',
    tools: [
      { path: '/galaxyexplorer', name: 'Galaxy explorer', about: 'The gates, their addresses, and who held what in each era.', glyph: 'L' },
      { path: '/tools/system', name: 'Star system viewer', about: "A seed's stars, planets and moons, each with its card.", glyph: 'T', open: () => import('../tuner/system/systemMain.tsx') },
      { path: '/tools/planet3d', name: '3D planet viewer', about: 'A planet step by step as it is made, its numbers set by hand.', glyph: 'U', open: () => import('../tuner/planet3d/planet3dMain.tsx') },
      { path: '/viewer', name: 'Scene viewer', about: 'Any planet or seed, at any hour, season and weather.', glyph: 'd' },
      { path: '/tools/biomes', name: 'Biome explorer', about: 'Every biome and its looks on real worlds, one or all at once.', glyph: 'a', open: () => import('../tuner/Land.tsx') },
      { path: '/tools/ground', name: 'Ground textures', about: "The ground's textures, painted in code for each world, laid as in 3D.", glyph: 'c', open: () => import('../tuner/ground/groundMain.tsx') },
      { path: '/tools/trees', name: 'Tree maker', about: "Trees grown from a seed: any world's own, by its air, gravity and star.", glyph: 'b', open: () => import('../tuner/trees/treeMakerMain.tsx') },
    ],
  },
  {
    title: 'Sky, sea and sun',
    tools: [
      { path: '/tools/skies', name: 'Skies', about: 'Dozens of real skies at once, each with its own weather.', glyph: 'M', open: () => import('../tuner/skies.ts') },
      { path: '/tools/seas', name: 'Seas', about: 'Real beaches at their own hours, one or all at once.', glyph: 'R', open: () => import('../tuner/Seas.tsx') },
      { path: '/tools/sun', name: 'Low sun', about: 'How the setting sun flattens and shimmers.', glyph: 'm', open: () => import('../tuner/sunMain.tsx') },
    ],
  },
  {
    title: 'The gate',
    tools: [
      { path: '/tools/gate', name: 'The two gates', about: 'Our own gate and the SVG one, side by side, on real worlds.', glyph: 'W', open: () => import('../tuner/gateMain.tsx') },
      { path: '/tools/horizon', name: 'Event horizon', about: 'How it opens and closes along its sound: kawoosh, ripples, light.', glyph: 'E', open: () => import('../tuner/main.tsx') },
      { path: '/tools/wormhole', name: 'Wormhole travel', about: 'The tunnel between two gates, along the way its address draws.', glyph: 'O', open: () => import('../tuner/wormhole/wormholeMain.tsx') },
      { path: '/tools/models', name: '3D models', about: 'Our gate, DHD, keyboard, people, trees by season, rocks, the jumper.', glyph: 'P', open: () => import('../tuner/models/modelsMain.tsx') },
      { path: '/tools/match', name: 'Camera match', about: 'A 3D model over a picture of the real thing: fit its camera by hand.', glyph: 'c', open: () => import('../tuner/match/matchMain.tsx') },
      { path: '/tools/textures', name: 'Gate textures', about: 'Click a part of our gate to change its colour, patina and wear.', glyph: 'S', open: () => import('../tuner/models/modelsMain.tsx') },
    ],
  },
  {
    title: 'Characters and sound',
    tools: [
      { path: '/tools/character', name: 'Character', about: 'His test planet and obstacle course; how he walks, runs and jumps.', glyph: 'g', open: () => import('../tuner/characterMain.tsx') },
      { path: '/tools/sound', name: 'Sound tester', about: 'Every sound, the mix, thunder where you click, a gate to dial.', glyph: 'G', open: () => import('../tuner/soundMain.tsx') },
    ],
  },
  {
    title: 'Measure',
    tools: [
      { path: '/tools/daynight', name: 'Frame rate', about: 'Each biome at its heaviest, a whole day in a minute. Takes a while.', glyph: 'h', open: () => import('../bench/DayNight.tsx') },
      { path: '/tools/soundbench', query: '?run', name: 'Sound cost', about: 'What each soundscape asks of the processor. Takes a few minutes.', glyph: 'f', open: () => import('../tuner/soundBenchMain.ts') },
    ],
  },
];

/** The tool at an address under /tools, if there is one. */
export const toolAt = (pathname: string): Tool | undefined => {
  const path = pathname.replace(/\/+$/, '').toLowerCase();
  return TOOLS.flatMap((g) => g.tools).find((t) => t.open && t.path === path);
};
