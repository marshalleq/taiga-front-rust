#!/usr/bin/env bash
# Starts the built image and checks it serves the app shell and its config.
set -euo pipefail
image=$1
name=smoke-front-rust
trap 'docker logs "$name" 2>&1 | tail -20; docker rm -f "$name" >/dev/null' EXIT
docker run -d --name "$name" -p 127.0.0.1:18081:80 \
  -e TAIGA_API_URL=http://localhost:9000/api/v1 \
  "$image" >/dev/null
base=http://127.0.0.1:18081
curl -s -o /dev/null --retry 30 --retry-delay 1 --retry-all-errors "$base/"

expect() {
  local want=$1 url=$2 got
  got=$(curl -s -o /dev/null -w '%{http_code}' "$url")
  [ "$got" = "$want" ] || { echo "FAILED: $url returned $got, expected $want"; exit 1; }
}

expect 200 "$base/"
expect 200 "$base/conf.json"
curl -s "$base/conf.json" | grep -q 'apiUrl' || { echo "FAILED: conf.json missing apiUrl key"; exit 1; }

js_path=$(curl -s "$base/" | grep -o '/assets/[^"]*\.js' | head -1)
[ -n "$js_path" ] || { echo "FAILED: index.html doesn't reference a JS bundle"; exit 1; }
expect 200 "$base$js_path"
curl -s "$base$js_path" | grep -q '\.wasm' || { echo "FAILED: JS bundle doesn't reference a wasm file"; exit 1; }
echo "Smoke test passed"
