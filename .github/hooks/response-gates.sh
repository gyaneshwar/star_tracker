#!/usr/bin/env bash
set -euo pipefail
exec node "$COPILOT_HOOK_DIR/response-gates.mjs"
