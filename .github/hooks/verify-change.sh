#!/usr/bin/env bash
set -euo pipefail
exec node "$COPILOT_HOOK_DIR/verify-change.mjs"
