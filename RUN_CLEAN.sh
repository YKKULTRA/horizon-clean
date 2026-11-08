#!/usr/bin/env bash
set -euo pipefail
base="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"
# This portable build has its own accounts, settings and saves. Never import Prism credentials.
export HORIZON_HOME="$base/userdata/game"
export HORIZON_LAUNCHER_HOME="$base/userdata/launcher"
export HORIZON_LAUNCHER_DESKTOP="$base/userdata/desktop"
export HORIZON_LAUNCHER_NO_SELF_UPDATE=1 HORIZON_TELEMETRY_URL=off HORIZON_NO_HEARTBEAT=1
mkdir -p "$HORIZON_HOME" "$HORIZON_LAUNCHER_HOME/versions"
# The packaged game is registered under the commit it was built from (`clean fork <commit>` in
# .installed, written by PACKAGE_CLEAN.sh): clean-<7 hex>. Update's own builds are clean-<12 hex>.
commit="$(sed -n 's/.*clean fork \([0-9a-f]\{7\}\).*/\1/p' "$base/game-build/.installed" 2>/dev/null || true)"
name="clean-${commit:-local}"
versions="$HORIZON_LAUNCHER_HOME/versions"
# Links an earlier package left to this same game folder, under another name, go.
for link in "$versions"/clean-*; do
    if [[ -L "$link" && "$(readlink -f "$link")" == "$base/game-build" && "$(basename "$link")" != "$name" ]]; then
        rm -f "$link"
    fi
done
ln -sfn "$base/game-build" "$versions/$name"
if [[ ! -e "$HORIZON_LAUNCHER_HOME/settings.json" ]]; then
    printf '{"selected":"%s","desktop_entry":false}\n' "$name" > "$HORIZON_LAUNCHER_HOME/settings.json"
fi
# Follow this PC's graphics isolation when available; do not alter system configuration.
if command -v nvidia-run >/dev/null 2>&1; then
    exec nvidia-run "$base/horizon-launcher" "$@"
fi
exec "$base/horizon-launcher" "$@"
