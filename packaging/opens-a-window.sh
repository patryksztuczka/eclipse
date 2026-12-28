#!/bin/bash
set -euo pipefail
if [ "${1:-}" != --inside ]; then
  runtime="$(mktemp -d)"
  XDG_RUNTIME_DIR="$runtime" exec xvfb-run -a "$0" --inside
fi
eclipse-panel &
app=$!
for _ in $(seq 30); do
  sleep 1
  kill -0 "$app"
  if xwininfo -root -tree | grep dev.eclipse-panel.app; then
    kill "$app"
    exit 0
  fi
done
echo "eclipse-panel opened no window in 30 seconds"
kill "$app"
exit 1
