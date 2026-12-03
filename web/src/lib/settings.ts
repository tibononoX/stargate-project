// Player settings kept in the browser, under the old app's keys so existing players keep theirs.
export type Settings = { volume: number; chatSound: boolean };

const VOLUME_KEY = 'volume';
const CHAT_SOUND_KEY = 'chatAudio';
/** The old app's breakpoint (px). */
export const MOBILE_MAX = 650;

type KeyValueStore = Pick<Storage, 'getItem' | 'setItem'>;

export function readSettings(storage: KeyValueStore, viewportWidth: number): Settings {
  const rawVolume = Number.parseFloat(storage.getItem(VOLUME_KEY) ?? '');
  const volume = Number.isFinite(rawVolume) ? Math.min(1, Math.max(0, rawVolume)) : viewportWidth >= MOBILE_MAX ? 0.5 : 0.8;
  const rawSound = storage.getItem(CHAT_SOUND_KEY);
  return { volume, chatSound: rawSound === null ? true : rawSound === 'true' };
}

export function writeSettings(storage: KeyValueStore, settings: Settings): void {
  storage.setItem(VOLUME_KEY, String(settings.volume));
  storage.setItem(CHAT_SOUND_KEY, String(settings.chatSound));
}
