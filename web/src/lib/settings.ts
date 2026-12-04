// Player settings kept in the browser, under the old app's keys so existing players keep theirs.
/** `fpsLimit`: the most frames a second the game draws (lib/frameClock.ts), null for no limit (the screen's rate). */
export type Settings = { volume: number; chatSound: boolean; fpsLimit: number | null };

const VOLUME_KEY = 'volume';
const CHAT_SOUND_KEY = 'chatAudio';
const FPS_KEY = 'fpsLimit';
/** The frame rate limits the settings offer (null: none). 60 unless the player chooses another (the owner's rule). */
export const FPS_LIMITS: (number | null)[] = [30, 45, 60, 90, 120, 144, null];
export const DEFAULT_FPS_LIMIT = 60;
/** The old app's breakpoint (px). */
export const MOBILE_MAX = 650;

type KeyValueStore = Pick<Storage, 'getItem' | 'setItem'>;

export function readSettings(storage: KeyValueStore, viewportWidth: number): Settings {
  const rawVolume = Number.parseFloat(storage.getItem(VOLUME_KEY) ?? '');
  const volume = Number.isFinite(rawVolume) ? Math.min(1, Math.max(0, rawVolume)) : viewportWidth >= MOBILE_MAX ? 0.5 : 0.8;
  const rawSound = storage.getItem(CHAT_SOUND_KEY);
  const rawFps = storage.getItem(FPS_KEY);
  const fps = rawFps === 'none' ? null : Number(rawFps);
  return { volume, chatSound: rawSound === null ? true : rawSound === 'true', fpsLimit: FPS_LIMITS.includes(fps) ? fps : DEFAULT_FPS_LIMIT };
}

export function writeSettings(storage: KeyValueStore, settings: Settings): void {
  storage.setItem(VOLUME_KEY, String(settings.volume));
  storage.setItem(CHAT_SOUND_KEY, String(settings.chatSound));
  storage.setItem(FPS_KEY, settings.fpsLimit === null ? 'none' : String(settings.fpsLimit));
}

/** Which panels and whether the DHD were open, remembered between visits as the live app does. */
export type Layout = { panels: { addressBook: boolean; chat: boolean; users: boolean; planet: boolean }; dhdOpen: boolean };

/** The live app's keys. Everything is open on a first visit, as there. */
const LAYOUT_KEYS = { addressBook: 'addressBookOpen', chat: 'chatOpen', users: 'userListOpen', planet: 'planetDetailsOpen', dhdOpen: 'dhdOpen' } as const;

export function readLayout(storage: KeyValueStore): Layout {
  const flag = (key: string) => storage.getItem(key) !== 'false';
  return {
    // The planet details (new, in the address book's place) start closed, and close if the book is open.
    panels: {
      addressBook: flag(LAYOUT_KEYS.addressBook),
      chat: flag(LAYOUT_KEYS.chat),
      users: flag(LAYOUT_KEYS.users),
      planet: storage.getItem(LAYOUT_KEYS.planet) === 'true' && storage.getItem(LAYOUT_KEYS.addressBook) === 'false',
    },
    dhdOpen: flag(LAYOUT_KEYS.dhdOpen),
  };
}

/**
 * On a phone panels cover each other, so only one opens at a time: of the remembered ones, the chat, else
 * the address book, else the user list.
 */
export function layoutFor(layout: Layout, mobile: boolean): Layout {
  if (!mobile) return layout;
  const keep = (['chat', 'addressBook', 'users', 'planet'] as const).find((panel) => layout.panels[panel]);
  return { ...layout, panels: { addressBook: keep === 'addressBook', chat: keep === 'chat', users: keep === 'users', planet: keep === 'planet' } };
}

export function writeLayout(storage: KeyValueStore, layout: Layout): void {
  for (const panel of ['addressBook', 'chat', 'users', 'planet'] as const) storage.setItem(LAYOUT_KEYS[panel], String(layout.panels[panel]));
  storage.setItem(LAYOUT_KEYS.dhdOpen, String(layout.dhdOpen));
}
