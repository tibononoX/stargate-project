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

The database is `server/data/stargate.db` (created on first start). Give it planets one of two ways:

```powershell
npm.cmd run seed:dev -w @stargate/server
```

adds Earth, Abydos and Tollan, so you can sign up at once. Or import a dump of the old MySQL database
(it holds real players' data, so keep it out of the repo):

```powershell
npm.cmd run import:legacy -w @stargate/server -- --dump <stargate.sql.gz> --force
```

`npm.cmd run verify-password -w @stargate/server -- --email <email>` checks an account's password at a hidden prompt.

## Scripts

- `npm run check`: typecheck and tests for every workspace (run it before every commit)
- `npm run build`: builds `packages/shared`, `web` and `server`
- `npm start`: runs the built server, which also serves the built page

## API

JSON under `/api`: `GET health`, `GET glyphs`, `GET planets`, `GET planets/:id`, `GET me` (`{ user: null }` for a guest),
`POST auth/signup` (user and planet together), `POST auth/login`, `POST auth/logout`, `POST me/planet` (for an
account without one). Errors are `{ error: { code, message, fields? } }`. The session is an httpOnly, SameSite=Strict
cookie; writes from another site are refused; login, signup and the whole API are rate-limited per IP.

## Realtime

socket.io on the same origin (`/socket.io`). The server runs every gate; the page sends intents only:
`gate:press { glyph }`, `gate:activate`, `gate:iris`, `gate:enter`, `chat:send { channel, text }` (each answered
through an ack). It receives `world:snapshot` (on arrival and after travel), `gate:state`, `gate:cue` (sounds),
`presence`, `chat:message` and `planets:changed`. Types and schemas: `packages/shared/src/protocol.ts`.

## Layout

- `packages/shared`: the game rules shared by server and page (pure TypeScript, no IO)
- `server`: Express API, realtime gates, serves the page
- `web`: React + Vite page

One image (`Dockerfile`), data in a persistent volume at `/app/data`. GitHub builds it at each push to `rebuild` and, once every check has passed, names it in
the branch `rebuild-image`, which CapRover follows: the server only downloads it (`.github/workflows/ci.yml`).
