// The build: the tools' code (the hub, the viewer, the galaxy explorer, the tuners and benches: shared tools.ts) in a folder of its
// own, assets/tools, which the server gives to admins only (server app.ts guardTools). The game is all that src/main.tsx
// leads to without going through a tool's folder; what it starts with is one file, however much of it the tools use too.
// The build fails if a tool's module ends up with the game. A tool's workers (camera/mapWorker.ts) go with the tools too.
import type { Plugin } from 'vite';

const TOOL_FOLDERS = /[/]web[/]src[/](hub|viewer|galaxy|tuner|bench)[/]/;
const isTool = (id: string) => TOOL_FOLDERS.test(id.replaceAll(String.fromCharCode(92), '/'));

export function toolsApart(): Plugin {
  /** The game's modules, and those of them it starts with; none: another page's build (vite.bench.config.ts). */
  const game = new Set<string>();
  const first = new Set<string>();
  const forTools = (ids: readonly string[]) => game.size > 0 && ids.some((id) => !game.has(id) && !id.startsWith(String.fromCharCode(0)));
  return {
    name: 'stargate-tools-apart',
    apply: 'build',
    config: () => ({
      build: {
        rolldownOptions: {
          output: {
            chunkFileNames: (chunk) => (forTools(chunk.moduleIds) ? 'assets/tools/[name]-[hash].js' : 'assets/[name]-[hash].js'),
            assetFileNames: (asset) => (game.size > 0 && asset.originalFileNames.some((f) => isTool('/web/' + f)) ? 'assets/tools/[name]-[hash][extname]' : 'assets/[name]-[hash][extname]'),
            codeSplitting: { groups: [{ debugName: 'game', name: (id) => (first.has(id) ? 'game' : null) }] },
          },
        },
      },
      worker: {
        rolldownOptions: {
          output: {
            entryFileNames: (chunk) => (chunk.facadeModuleId && isTool(chunk.facadeModuleId) ? 'assets/tools/[name]-[hash].js' : 'assets/[name]-[hash].js'),
            chunkFileNames: (chunk) => (chunk.moduleIds.some(isTool) ? 'assets/tools/[name]-[hash].js' : 'assets/[name]-[hash].js'),
          },
        },
      },
    }),
    buildEnd() {
      game.clear();
      first.clear();
      const main = [...this.getModuleIds()].find((id) => /[/]web[/]src[/]main[.]tsx$/.test(id.replaceAll(String.fromCharCode(92), '/')));
      if (!main) return;
      const follow = (set: Set<string>, next: (id: string) => readonly string[]) => {
        const left = [main];
        for (let id = left.pop(); id !== undefined; id = left.pop()) {
          if (set.has(id) || isTool(id)) continue;
          set.add(id);
          left.push(...next(id));
        }
      };
      follow(first, (id) => this.getModuleInfo(id)?.importedIds ?? []);
      follow(game, (id) => [...(this.getModuleInfo(id)?.importedIds ?? []), ...(this.getModuleInfo(id)?.dynamicallyImportedIds ?? [])]);
    },
    generateBundle(_, bundle) {
      if (game.size === 0) return;
      for (const file of Object.values(bundle)) {
        const tool = file.type === 'chunk' && !file.fileName.startsWith('assets/tools/') && file.moduleIds.find(isTool);
        if (tool) this.error(`A tool's code would be given to every player, in ${file.fileName}: ${tool}`);
      }
    },
  };
}
