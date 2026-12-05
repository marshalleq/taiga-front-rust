#!/bin/sh
# Renders /conf.json from TAIGA_API_URL at container start, so the same
# image works against any backend without a rebuild.
set -eu

if [ -z "${TAIGA_API_URL:-}" ]; then
    export TAIGA_API_URL="/api/v1"
fi

envsubst '${TAIGA_API_URL}' < /usr/share/nginx/html/conf.json.template \
         > /usr/share/nginx/html/conf.json
