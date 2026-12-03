// Everything the server and the web app must agree on. Pure TypeScript: no Node, no DOM, no IO.
// Phase 2 adds the glyph catalog, address rules, gate engine and socket event types here.

// Bumped when the socket protocol changes in a way old pages can't follow (they reload).
export const PROTOCOL_VERSION = 1;
