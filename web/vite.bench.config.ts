// The benches' build (development pages, never deployed): web/daynight.html as production code, in dist-bench,
// served by `vite preview` on port 5181. scripts/bench/daynight.ps1 builds and serves it.
import { defineConfig, mergeConfig } from 'vite';
import base from './vite.config.ts';

export default mergeConfig(
  base,
  defineConfig({
    build: { outDir: 'dist-bench', emptyOutDir: true, rollupOptions: { input: { daynight: 'daynight.html' } } },
    preview: { port: 5181, strictPort: true },
  }),
);
