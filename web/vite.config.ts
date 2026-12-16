/// <reference types="vitest/config" />
import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import { playLog } from './playLog.ts';
import { references } from './references.ts';
import { saveDefaults } from './saveDefaults.ts';
import { toolsApart } from './toolsApart.ts';

// Port 5180 so it can run next to Questline's web dev servers (5173 and 5174).
// The page, the API and the socket share one origin in production; in development Vite forwards
// /api and /socket.io to the server (npm run dev starts both).
// changeOrigin stays false: the server checks that a write's Origin matches its Host, so the Host the
// browser sent (localhost:5180) must reach it unchanged, as CapRover's nginx does in production.
// (Vite's string shorthand `'/api': url` would turn changeOrigin on.)
const target = 'http://localhost:8000';
const api = { target, changeOrigin: false };

export default defineConfig({
  plugins: [react(), toolsApart(), saveDefaults(), playLog(), references()],
  server: {
    port: 5180,
    strictPort: true,
    proxy: {
      '/api': api,
      '/socket.io': { ...api, ws: true },
    },
  },
  preview: { port: 5180, strictPort: true, proxy: { '/api': api } },
  build: { sourcemap: false, assetsInlineLimit: 0 }, // fonts and sounds stay files (CSP: font-src, media-src 'self')
  // (A test's time, unless it says its own: those that make a world or a galaxy take a second or two alone, and ran past vitest's 5 s beside the others on GitHub's
  // slower machine, which holds the test site back.)
  test: { testTimeout: 30_000 },
});
