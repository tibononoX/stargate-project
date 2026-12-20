// Everything the server and the web app must agree on. Pure TypeScript: no Node, no DOM, no IO.

// Bumped when the socket protocol changes in a way old pages can't follow (they reload).
export const PROTOCOL_VERSION = 3;

export * from './glyphs.js';
export * from './origin.js';
export * from './ring.js';
export * from './address.js';
export * from './lore.js';
export * from './loreFactions.js';
export * from './loreFit.js';
export * from './loreSeeds.js';
export * from './loreWorlds.js';
export * from './timings.js';
export * from './gate.js';
export * from './planet.js';
export * from './protocol.js';
export * from './color.js';
export * from './environment.js';
export * from './palette.js';
export * from './tools.js';
export * from './weather.js';
export * from './ground.js';
export * from './lightning.js';
export * from './giant.js';
export * from './calendar.js';
export * from './stars.js';
export * from './system.js';
export * from './limits.js';
export * from './sky.js';
export * from './solar.js';
export * from './moons.js';
export * from './bodies.js';
export * from './vec3.js';
export * from './geology.js';
export * from './history.js';
export { EARTH_GATE_LONGITUDE, EARTH_PACE, solarTime } from './ephemeris.js';
export { solarBodies } from './solarBodies.js';
