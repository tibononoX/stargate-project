import path from 'node:path';

/** `npm run -w @stargate/server` runs in server/: resolve paths from where the command was typed. */
export function fromCaller(file: string): string {
  return path.resolve(process.env.INIT_CWD ?? process.cwd(), file);
}
