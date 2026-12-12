#!/usr/bin/env bash
# Launch test used by CI: starts the browser, checks it is still running after a
# while (i.e. it didn't crash on startup), and takes a screenshot of the screen.
#
#   ./scripts/smoke-test-macos.sh target/release/skopia-browser
set -uo pipefail

BINARY="${1:-target/release/skopia-browser}"
"$BINARY" > smoke-test.log 2>&1 &
PID=$!
sleep 25

if ! kill -0 "$PID" 2>/dev/null; then
  echo "::error::The browser exited during startup. Its output:"
  cat smoke-test.log
  exit 1
fi
echo "The browser started and is still running after 25 seconds."

screencapture -x screenshot.png && sips -Z 1200 -s format jpeg screenshot.png --out screenshot.jpg >/dev/null
if [ -f screenshot.jpg ]; then
  echo "::group::Screenshot (base64 JPEG)"
  echo "SCREENSHOT-BEGIN"; base64 -i screenshot.jpg; echo "SCREENSHOT-END"
  echo "::endgroup::"
fi

kill "$PID"
echo "--- browser log (last 20 lines) ---"
tail -20 smoke-test.log
