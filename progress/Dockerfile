# The friends' page (progress/server.mjs): Node alone, no package. GitHub builds it (.github/workflows/progress.yml), CapRover only downloads it. From the repository's own folder:
#   docker build -f progress/Dockerfile .
FROM node:22-alpine
ENV NODE_ENV=production PORT=8000 DATA_DIR=/data FONTS=/app/fonts
WORKDIR /app
COPY progress/server.mjs ./
COPY progress/page ./page
COPY rust/ui/src/fonts ./fonts
RUN mkdir -p /data && chown node:node /data
# (A folder kept by CapRover is root's: given to the server's own user, which it then runs as.)
CMD ["sh", "-c", "chown -R node:node /data && exec su node -s /bin/sh -c 'exec node server.mjs'"]
EXPOSE 8000
