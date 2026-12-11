// The land's shots' build (scripts/bench/landShots.mjs; docs/LAND_UP_CLOSE_PLAN.md phase 0): Play in 3D (web/camera.html) as production code, in
// dist-land, served by `vite preview` on port 5184, so that the shots are of one version of the code however long they take, never reloaded by an
// edit while they run. Never deployed.
import { defineConfig, mergeConfig } from 'vite';
import base from './vite.config.ts';

export default mergeConfig(
  base,
  defineConfig({
    build: { outDir: 'dist-land', emptyOutDir: true, rollupOptions: { input: { camera: 'camera.html' } } },
    preview: { port: 5184, strictPort: true },
  }),
);
