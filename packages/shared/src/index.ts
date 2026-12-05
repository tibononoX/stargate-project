// Everything the server and the web app must agree on. Pure TypeScript: no Node, no DOM, no IO.

// Bumped when the socket protocol changes in a way old pages can't follow (they reload).
export const PROTOCOL_VERSION = 1;

export * from './glyphs.js';
export * from './address.js';
export * from './lore.js';
export * from './timings.js';
export * from './gate.js';
export * from './planet.js';
export * from './protocol.js';
export * from './color.js';
export * from './environment.js';
export * from './palette.js';
export * from './weather.js';
export * from './giant.js';
export * from './calendar.js';
export * from './stars.js';
export * from './system.js';
export * from './limits.js';
export * from './sky.js';
