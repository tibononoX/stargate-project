// The galaxy's stars round a system and its Milky Way worked out aside (galaxySky.ts: some two seconds), while the page makes its planet. Pure.
import { galaxySkyOf, type GalaxyAsked } from './galaxySky.ts';

self.onmessage = (e: MessageEvent<GalaxyAsked>) => {
  self.postMessage(galaxySkyOf(e.data));
};
