# stargate image: one Node process serves the page, /api and /socket.io. CapRover builds it on the server at each push to rebuild
# (docs/rebuild-plan/02, phase 8), in some two minutes.
FROM node:22-bookworm-slim AS base
WORKDIR /app
# compilers, in case argon2 / better-sqlite3 have no ready-made binary for this platform
RUN apt-get update && apt-get install -y --no-install-recommends python3 make g++ && rm -rf /var/lib/apt/lists/*
COPY package.json package-lock.json ./
COPY packages/shared/package.json packages/shared/
COPY server/package.json server/
COPY web/package.json web/

# The packages the server runs with, a layer of their own: the same from one build to the next while they don't change, so an
# update downloads the new code alone.
FROM base AS packages
RUN npm ci --omit=dev -w @stargate/server

# Build stage: every workspace's packages, then shared, web and server.
FROM base AS build
RUN npm ci
COPY tsconfig.base.json ./
COPY packages/shared packages/shared
COPY server server
COPY web web
RUN npm run build

# Run stage: just Node, the compiled code and its packages. No sources, no dev tools.
FROM node:22-bookworm-slim
ENV NODE_ENV=production PORT=8000 DATA_DIR=/app/data WEB_DIR=/app/web/dist TRUST_PROXY=1
WORKDIR /app
COPY --from=packages /app/node_modules ./node_modules
COPY --from=build /app/package.json ./
COPY --from=build /app/packages/shared/package.json packages/shared/
COPY --from=build /app/packages/shared/dist packages/shared/dist
COPY --from=build /app/server/package.json server/
COPY --from=build /app/server/dist server/dist
COPY --from=build /app/web/dist web/dist
# Stargate Galaxy's page, the 3D game, where one is laid in the folder galaxy/ (GitHub's image). None there, the server's own builds: it comes with a release
# (scripts/release.mjs); package.json only gives COPY something to find.
COPY package.json galaxy* web/dist/assets/tools/galaxy/
# The friends' page (server/src/friends.ts): its own files, and the game's letters.
COPY progress/page progress/page
COPY rust/ui/src/fonts rust/ui/src/fonts
# The game's download page and its privacy page (server/src/download.ts).
COPY download/page download/page
# The lore's page (server/src/lore.ts): its own files, and the docs' pages it gives to read.
COPY lore/page lore/page
COPY docs/LORE.md docs/LORE_TIMELINE.md docs/
COPY docs/lore docs/lore
COPY docs/lore-planets docs/lore-planets
# The key the game's releases are signed with, its public half (server/src/releases.ts), once there is one.
COPY docker-entrypoint.sh releases.pub* ./
RUN chmod +x docker-entrypoint.sh && mkdir -p /app/data
EXPOSE 8000
ENTRYPOINT ["./docker-entrypoint.sh"]
