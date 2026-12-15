// Another world's air's many-times-scattered light worked out aside, as the ship nears it (skyLight.ts manyValues: some half a second), so that the page
// placed over it in place does not stop for it (docs/ONE_SYSTEM_PLAN.md phase 3; world.ts airAhead). Pure.
import type { AirLayers } from './air.ts';
import { manyValues } from './skyLight.ts';

self.onmessage = (e: MessageEvent<{ air: AirLayers }>) => {
  self.postMessage({ air: e.data.air, values: manyValues(e.data.air) });
};
