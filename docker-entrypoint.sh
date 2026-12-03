#!/bin/sh
# The data folder is a persistent volume (created by Docker as root): hand it to the
# unprivileged "node" user, then run the server as that user, never as root.
set -e
mkdir -p "$DATA_DIR"
chown -R node:node "$DATA_DIR"
exec setpriv --reuid=node --regid=node --init-groups node server/dist/index.js
