# Stargate

A multiplayer Stargate dial simulator: dial addresses on the DHD, open wormholes, travel between player-made planets, chat.
This branch is a clean rebuild ([plan](docs/REBUILD_PLAN.md)). The original app lives in [`legacy/`](legacy/README.md)
until the rebuild reaches feature parity.

Live: https://stargate.tibuntu.fr

## Run it locally

Node 22 or newer.

```powershell
npm.cmd install
npm.cmd run dev
```

Open http://localhost:5180. The server runs on port 8000; Vite forwards `/api` and `/socket.io` to it.
Server settings: copy `server/.env.example` to `server/.env`.

## Scripts

- `npm run check`: typecheck and tests for every workspace (run it before every commit)
- `npm run build`: builds `packages/shared`, `web` and `server`
- `npm start`: runs the built server, which also serves the built page

## Layout

- `packages/shared`: the game rules shared by server and page (pure TypeScript, no IO)
- `server`: Express API, realtime gates, serves the page
- `web`: React + Vite page

Deployed with CapRover from the `Dockerfile` (one image; data in a persistent volume at `/app/data`).
