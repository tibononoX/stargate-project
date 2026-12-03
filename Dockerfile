# stargate image (deployed with CapRover): one Node process serves the page, /api and /socket.io.
# Build stage: installs every workspace, builds shared, web and server, then keeps production packages only.
FROM node:22-bookworm-slim AS build
WORKDIR /app
# compilers, in case argon2 / better-sqlite3 have no ready-made binary for this platform
RUN apt-get update && apt-get install -y --no-install-recommends python3 make g++ && rm -rf /var/lib/apt/lists/*
COPY package.json package-lock.json ./
COPY packages/shared/package.json packages/shared/
COPY server/package.json server/
COPY web/package.json web/
RUN npm ci
COPY tsconfig.base.json ./
COPY packages/shared packages/shared
COPY server server
COPY web web
RUN npm run build && npm prune --omit=dev

# Run stage: just Node, the compiled code and its packages. No sources, no dev tools.
FROM node:22-bookworm-slim
ENV NODE_ENV=production PORT=8000 DATA_DIR=/app/data WEB_DIR=/app/web/dist TRUST_PROXY=1
WORKDIR /app
COPY --from=build /app/package.json ./
COPY --from=build /app/node_modules ./node_modules
COPY --from=build /app/packages/shared/package.json packages/shared/
COPY --from=build /app/packages/shared/dist packages/shared/dist
COPY --from=build /app/server/package.json server/
COPY --from=build /app/server/dist server/dist
COPY --from=build /app/web/dist web/dist
COPY docker-entrypoint.sh ./
RUN chmod +x docker-entrypoint.sh && mkdir -p /app/data
EXPOSE 8000
ENTRYPOINT ["./docker-entrypoint.sh"]
