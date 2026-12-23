import { defineConfig } from 'vitest/config';

// `npm run check` runs every workspace's tests in one vitest run, each with its own config (web's vite.config.ts), side by side:
// one after the other, shared's and the server's few long files left most of the cores idle (some 50 s in all; together some 30).
// Each file still runs alone in its own process (`isolate`, vitest's default): with modules shared between files, a test could
// pass or fail by what an earlier file left in a module, or by its `vi.mock`s. `npm run check -w <workspace>` runs one alone.
export default defineConfig({ test: { projects: ['packages/shared', 'server', 'web', { test: { name: 'scripts', include: ['scripts/*.test.mjs'] } }] } });
