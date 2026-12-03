import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

// Port 5180 so it can run next to Questline's web dev servers (5173 and 5174).
// The page, the API and the socket share one origin in production; in development Vite forwards
// /api and /socket.io to the server (npm run dev starts both).
const server = 'http://localhost:8000';

export default defineConfig({
  plugins: [react()],
  server: {
    port: 5180,
    strictPort: true,
    proxy: {
      '/api': server,
      '/socket.io': { target: server, ws: true },
    },
  },
  preview: { port: 5180, strictPort: true, proxy: { '/api': server } },
  build: { sourcemap: false, assetsInlineLimit: 0 }, // fonts and sounds stay files (CSP: font-src, media-src 'self')
});
