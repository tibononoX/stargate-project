// Which addresses are tools (the owner's request, 2026-12-07): the hub, which is the site's home page, the scene viewer, the galaxy
// explorer and everything under /tools. For the admins and the super admin only: anyone else is sent to the game, and the
// server gives them none of the tools' code (server app.ts guardTools; the web build puts it in TOOL_CODE). Pure.

/** Where the game is. */
export const GAME_PATH = '/play';
/** Where the web build puts the tools' code. */
export const TOOL_CODE = '/assets/tools/';

const PAGES = new Set(['', '/viewer', '/galaxyexplorer', '/tools']);

export function isToolPath(pathname: string): boolean {
  const path = pathname.replace(/\/+$/, '').toLowerCase();
  return PAGES.has(path) || path.startsWith('/tools/');
}
