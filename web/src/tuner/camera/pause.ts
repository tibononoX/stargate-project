// Play in 3D's pause menu (PauseMenu.tsx; the owner's request, 2026-12-11: "a proper pause menu for the 3d world, when pressing ESC ... quit,
// resume, options"; the options in Graphics, Sound and Debug; Game added at their request, 2026-12-12; Controls, the keys and the devices bound, 2026-12-14: ControlsPage.tsx). Which page of it shows, and what Esc does there: a step back each time, from
// the options to the menu, from the menu back to the game. Pure, tested (test/cameraPause.test.ts).

/** The options' pages. */
export const TABS = ['game', 'controls', 'graphics', 'sound', 'debug'] as const;
export type Tab = (typeof TABS)[number];
/** What shows: nothing (playing), the menu, or one page of the options. */
export type Menu = null | 'main' | Tab;

export const TAB_NAMES: Record<Tab, string> = { game: 'Game', controls: 'Controls', graphics: 'Graphics', sound: 'Sound', debug: 'Debug' };

/** Esc: the menu while playing; a step back from it or from the options. */
export const escaped = (menu: Menu): Menu => (menu === null ? 'main' : menu === 'main' ? null : 'main');

/**
 * The browser gave the mouse back (Esc while it held it: the page never hears that Esc): the menu, unless it shows already, or the view is
 * still being prepared (nothing taken from the player then).
 */
export const mouseGiven = (menu: Menu, preparing: boolean): Menu => menu ?? (preparing ? null : 'main');

/**
 * The desktop app's dev build ("Stargate 3D Dev", desktop/dev.js) adds this word to its pages' user agent: the menu then has "Server list", which asks it
 * for its list of the servers on this machine (its F2) by going to `SERVER_LIST`, an address it catches and no server ever sees. A change here is a
 * change there.
 */
export const DEV_APP = 'StargateDev';
export const SERVER_LIST = '/__stargate-dev/servers';
export const inDevApp = (userAgent: string) => userAgent.split(' ').includes(DEV_APP);

/** Some browsers send that Esc as well, just after giving the mouse back: within so long it is the same press, ms. */
export const SAME_PRESS = 400;

/** What an Esc does at `now`, the mouse last given back by the browser at `given`. */
export const escapedAt = (menu: Menu, now: number, given: number): Menu => (now - given < SAME_PRESS ? menu : escaped(menu));
